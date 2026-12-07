#!/usr/bin/env node
/**
 * `pnpm operator` — deploy your own NPort node from `operator.toml` with wrangler, nothing else.
 *
 *   cp operator.example.toml operator.toml      # then fill it in
 *   pnpm exec wrangler login                    # once, as the account in operator.toml
 *   NPORT_TOKEN=… pnpm operator
 *
 * Deploys node → gateway → updater (the gateway binds to the node, so the node goes first), sets
 * their secrets with the deploy, publishes the `_nport-node` TXT record a public node needs, and
 * checks the result from the outside. Safe to re-run: generated secrets are kept, the tokens are
 * only needed again to rotate them. `--dry-run` builds everything and uploads nothing.
 *
 * docs/SELF_HOSTING.md § Setup is the prose for this.
 */

import { spawnSync } from "node:child_process"
import { randomBytes } from "node:crypto"
import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs"
import { tmpdir } from "node:os"
import { join } from "node:path"

import {
  certificateProblem,
  nodeIdFor,
  parseToml,
  publicUrl,
  validate,
  wranglerConfigs,
} from "./lib/operator-config.mjs"
import { ROOT } from "./lib/wrangler-config.mjs"

const DRY_RUN = process.argv.includes("--dry-run")
// One token for both (docs/SELF_HOSTING.md § 1). The two names still win, for an operator who keeps
// the node's and the updater's permissions apart.
const TOKENS = {
  node: process.env.NPORT_NODE_TOKEN || process.env.NPORT_TOKEN,
  updater: process.env.NPORT_UPDATER_TOKEN || process.env.NPORT_TOKEN,
}

function fail(message) {
  console.error(`\n✗ ${message}`)
  process.exit(1)
}

/** wrangler from the app's own install, so its version is the one CI deploys with. */
function wrangler(app, args, { quiet = false } = {}) {
  const result = spawnSync(
    "pnpm",
    ["--dir", join(ROOT, "apps", app), "exec", "wrangler", ...args],
    {
      encoding: "utf8",
      stdio: quiet ? "pipe" : "inherit",
    },
  )
  return { ok: result.status === 0, stdout: result.stdout ?? "" }
}

/** Secret names a deployed Worker already has; none when it does not exist yet. */
function existingSecrets(app, configPath) {
  const { ok, stdout } = wrangler(
    app,
    ["secret", "list", "--config", configPath, "--format", "json"],
    {
      quiet: true,
    },
  )
  if (!ok) return new Set()
  try {
    return new Set(JSON.parse(stdout).map((secret) => secret.name))
  } catch {
    return new Set()
  }
}

/**
 * What each Worker gets. A random secret is generated only when the Worker lacks it, because
 * rotating `IP_HASH_SECRET` on every deploy would reset every per-source quota.
 */
function secretsFor(app, config, has) {
  const random = (name) => (has.has(name) ? {} : { [name]: randomBytes(32).toString("hex") })
  const token = (name, value, label) => {
    if (value) return { [name]: value }
    if (has.has(name) || DRY_RUN) return {}
    fail(
      `${label} is not set and ${app} has no ${name} yet (docs/SELF_HOSTING.md § 1 says which token)`,
    )
  }
  switch (app) {
    case "node":
      return {
        ...token("CF_API_TOKEN", TOKENS.node, "NPORT_TOKEN"),
        CF_ACCOUNT_ID: config.account_id,
        CF_ZONE_ID: config.zone_id,
        CF_DOMAIN: config.domain,
        ...random("POW_SECRET"),
      }
    case "gateway":
      return random("IP_HASH_SECRET")
    case "updater":
      return {
        ...token("CF_API_TOKEN", TOKENS.updater, "NPORT_TOKEN"),
        CF_ACCOUNT_ID: config.account_id,
      }
  }
}

/** TXT values at a name, from public DNS — what the registry itself will see. */
async function publicTxt(name) {
  const response = await fetch(`https://cloudflare-dns.com/dns-query?name=${name}&type=TXT`, {
    headers: { accept: "application/dns-json" },
  })
  const body = await response.json()
  return (body.Answer ?? [])
    .filter((answer) => answer.type === 16)
    .map((answer) => answer.data.replaceAll('"', ""))
}

/**
 * The domain proof (ADR-0096). Only ever created, never changed or deleted: a record at that name
 * with another value is the operator's to look at (invariant 8).
 */
async function publishProof(config) {
  const name = `_nport-node.${config.domain}`
  const value = `nport-node=${nodeIdFor(config.domain)}`
  if ((await publicTxt(name)).includes(value)) return console.log(`✓ ${name} already says ${value}`)
  if (DRY_RUN) return console.log(`· would create TXT ${name} "${value}"`)
  if (!TOKENS.node)
    fail(`TXT ${name} "${value}" is missing: set NPORT_TOKEN (it has DNS Edit) or add it yourself`)

  const api = async (path, init = {}) => {
    const response = await fetch(
      `https://api.cloudflare.com/client/v4/zones/${config.zone_id}${path}`,
      {
        ...init,
        headers: { authorization: `Bearer ${TOKENS.node}`, "content-type": "application/json" },
      },
    )
    const body = await response.json()
    if (!body.success) fail(`Cloudflare refused ${path}: ${JSON.stringify(body.errors)}`)
    return body.result
  }
  const existing = await api(`/dns_records?type=TXT&name=${name}`)
  if (existing.some((record) => record.content.replaceAll('"', "") === value)) {
    return console.log(`✓ ${name} exists, public DNS has not caught up yet`)
  }
  if (existing.length > 0)
    fail(`${name} already has another TXT value; fix it by hand to "${value}"`)
  await api("/dns_records", {
    method: "POST",
    body: JSON.stringify({
      type: "TXT",
      name,
      content: `"${value}"`,
      ttl: 1,
      comment: "NPort node proof",
    }),
  })
  console.log(`✓ created TXT ${name} "${value}"`)
}

/** The gateway's custom domain needs a certificate first, which takes up to a couple of minutes. */
async function waitFor(url, init) {
  for (let attempt = 0; attempt < 24; attempt++) {
    try {
      const response = await fetch(url, init)
      if (response.ok) return true
    } catch {
      // Not resolvable or no certificate yet.
    }
    await new Promise((resolve) => setTimeout(resolve, 5000))
  }
  return false
}

const tomlPath = join(ROOT, "operator.toml")
if (!existsSync(tomlPath))
  fail("no operator.toml: copy operator.example.toml to operator.toml and fill it in")
let config
try {
  config = validate(parseToml(readFileSync(tomlPath, "utf8")))
} catch (error) {
  fail(error.message)
}
const url = publicUrl(config)
const id = nodeIdFor(config.domain)
console.log(
  `node ${id} for ${config.domain} at ${url}${config.public ? `, listed in ${config.registry}` : ", private"}`,
)

// Generated configs live under .wrangler/, which is gitignored: operator.toml is the only source.
const outDir = join(ROOT, ".wrangler", "operator")
mkdirSync(outDir, { recursive: true })
const plan = Object.entries(wranglerConfigs(config)).map(([app, wranglerConfig]) => {
  const configPath = join(outDir, `${app}.json`)
  writeFileSync(configPath, `${JSON.stringify(wranglerConfig, null, 2)}\n`)
  const has = DRY_RUN ? new Set() : existingSecrets(app, configPath)
  return { app, configPath, secrets: secretsFor(app, config, has) }
})

/** The zone's own name, to check `domain` against it; `null` without a token to ask with. */
async function zoneName(config) {
  if (!TOKENS.node) return null
  const response = await fetch(`https://api.cloudflare.com/client/v4/zones/${config.zone_id}`, {
    headers: { authorization: `Bearer ${TOKENS.node}` },
  })
  const body = await response.json()
  return body.success ? body.result.name : null
}

const zone = await zoneName(config)
const problem = zone && certificateProblem(config.domain, zone)
// A warning, not a stop: a zone with Advanced Certificate Manager does cover the deeper names.
if (problem) console.warn(`\n! ${problem}\n`)

if (config.public) await publishProof(config)

const secretDir = mkdtempSync(join(tmpdir(), "nport-operator-"))
try {
  for (const { app, configPath, secrets } of plan) {
    console.log(`\n── ${app}: ${Object.keys(secrets).join(", ") || "no secret changes"}`)
    const secretsPath = join(secretDir, `${app}.json`)
    writeFileSync(secretsPath, JSON.stringify(secrets), { mode: 0o600 })
    const args = DRY_RUN
      ? ["deploy", "--config", configPath, "--dry-run", "--outdir", join(outDir, "dist", app)]
      : ["deploy", "--config", configPath, "--secrets-file", secretsPath]
    if (!wrangler(app, args).ok)
      fail(`wrangler deploy failed for ${app}; nothing after it was deployed`)
  }
} finally {
  rmSync(secretDir, { recursive: true, force: true })
}

if (DRY_RUN) {
  console.log(`\n✓ dry run: configs in ${outDir}, nothing uploaded`)
  process.exit(0)
}

console.log(`\nwaiting for ${url} …`)
if (!(await waitFor(`${url}/v1/health`)))
  fail(`${url}/v1/health never answered; is the zone active?`)
// /v1/meta crosses the service binding, so it is the check that gateway and node are wired together.
const userAgent = { headers: { "user-agent": "nport/3.0.0 (operator; check)" } }
if (!(await waitFor(`${url}/v1/meta`, userAgent)))
  fail(`${url}/v1/meta failed: the gateway cannot reach the node`)
console.log(`✓ ${url} is serving`)
console.log(`  try it:  nport 3000 --backend ${url}`)
if (config.public) {
  console.log(`  listing: within 5 minutes ${config.registry}/v1/nodes shows "${id}"`)
}
