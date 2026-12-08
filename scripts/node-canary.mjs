#!/usr/bin/env node
/**
 * The staging canary every node release must pass before it reaches `node-stable` (ADR-0098).
 *
 *   node scripts/node-canary.mjs setup              # (re)deploy the canary pair at 0.0.0
 *   node scripts/node-canary.mjs verify <version>   # wait until the canary runs <version>
 *   node scripts/node-canary.mjs --selftest
 *
 * Runs in `node-canary.yml`, with `CLOUDFLARE_API_TOKEN` and `CLOUDFLARE_ACCOUNT_ID` for the
 * staging account, plus `CANARY_CF_API_TOKEN` for setup.
 *
 * **The canary is an operator's deployment in everything but the channel**: a node, its gateway and
 * the updater beside them (ADR-0100). It is deployed once, from git, and from then on changes only
 * through its updater, exactly like a deployment in a stranger's account. The updater follows
 * `node-staging` (`UPDATE_CHANNEL`), so `pnpm node:release` publishes there first, waits for this
 * script's `verify`, and promotes to `node-stable` only when the canary has installed the release. A
 * release the canary cannot install is a release nobody else could either.
 *
 * **Only the updater holds a real token**, `CANARY_CF_API_TOKEN`, and it needs Workers Scripts: Edit
 * alone. The canary node gets a dummy one and no cron: it provisions nothing, and a node with a real
 * tunnel token in the staging account would reap staging's tunnels as orphans of its own.
 */

import { execFileSync } from "node:child_process"
import { randomBytes } from "node:crypto"
import { mkdtempSync, rmSync, writeFileSync } from "node:fs"
import { tmpdir } from "node:os"
import { join } from "node:path"

import { loadWranglerConfig, ROOT, varsFor } from "./lib/wrangler-config.mjs"

const REPO = "tuanngocptn/nport"
export const NODE = "nport-node-canary"
export const GATEWAY = "nport-gateway-canary"
export const UPDATER = "nport-updater-canary"
const VERIFY_MINUTES = 15

/** Wrangler configs for the canary pair, derived from the real ones so they cannot drift. */
export function canaryConfigs() {
  const node = loadWranglerConfig("apps/node/wrangler.jsonc")
  const gateway = loadWranglerConfig("apps/gateway/wrangler.jsonc")
  const updater = loadWranglerConfig("apps/updater/wrangler.jsonc")
  const vars = { ...varsFor(node, "staging") }
  // Private: no listing, so no id, no public URL, no registry.
  for (const name of ["NODE_ID", "PUBLIC_URL", "REGISTRY_URL", "EXTRA_REGISTRY_URLS"])
    delete vars[name]
  return {
    node: {
      ...node,
      $schema: undefined,
      name: NODE,
      main: join(ROOT, "apps/node", node.main),
      routes: undefined,
      workers_dev: false,
      env: undefined,
      // Nothing to reconcile, and the one cron slot it would take is the updater's.
      triggers: { crons: [] },
      vars: { ...vars, NODE_VERSION: "0.0.0" },
    },
    gateway: {
      ...gateway,
      $schema: undefined,
      name: GATEWAY,
      main: join(ROOT, "apps/gateway", gateway.main),
      routes: undefined,
      workers_dev: false,
      env: undefined,
      services: [{ binding: "NODE", service: NODE }],
      // Its own namespace, so canary traffic (there is none) never shares a bucket with staging.
      ratelimits: (gateway.ratelimits ?? []).map((r) => ({ ...r, namespace_id: "1098" })),
      vars: varsFor(gateway, "staging"),
    },
    updater: {
      ...updater,
      $schema: undefined,
      name: UPDATER,
      main: join(ROOT, "apps/updater", updater.main),
      vars: { UPDATE_CHANNEL: "staging", NODE_SCRIPT_NAME: NODE, GATEWAY_SCRIPT_NAME: GATEWAY },
    },
  }
}

function env(name) {
  const value = process.env[name]
  if (!value) throw new Error(`${name} is not set`)
  return value
}

async function cf(path, init = {}) {
  return fetch(
    `https://api.cloudflare.com/client/v4/accounts/${env("CLOUDFLARE_ACCOUNT_ID")}${path}`,
    {
      ...init,
      headers: { authorization: `Bearer ${env("CLOUDFLARE_API_TOKEN")}`, ...init.headers },
    },
  )
}

async function setup() {
  const token = env("CANARY_CF_API_TOKEN")
  const account = env("CLOUDFLARE_ACCOUNT_ID")
  const as = (path) =>
    fetch(`https://api.cloudflare.com/client/v4/accounts/${account}${path}`, {
      headers: { authorization: `Bearer ${token}` },
    })
  if (!(await as("/workers/scripts")).ok) {
    throw new Error("CANARY_CF_API_TOKEN cannot read Workers: it needs Workers Scripts: Edit")
  }

  const dir = mkdtempSync(join(tmpdir(), "nport-canary-"))
  try {
    const configs = canaryConfigs()
    const secrets = {
      node: {
        POW_SECRET: randomBytes(32).toString("hex"),
        // Present because the node requires them, and useless on purpose: it provisions nothing.
        CF_API_TOKEN: "canary-provisions-nothing",
        CF_ACCOUNT_ID: account,
        CF_ZONE_ID: "0".repeat(32),
        CF_DOMAIN: "canary.invalid",
      },
      gateway: { IP_HASH_SECRET: randomBytes(32).toString("hex") },
      updater: { CF_API_TOKEN: token, CF_ACCOUNT_ID: account },
    }
    // Node first: the gateway's service binding must resolve at deploy time. Updater last, so its
    // first tick finds both.
    for (const app of ["node", "gateway", "updater"]) {
      const config = join(dir, `${app}.json`)
      const secretFile = join(dir, `${app}-secrets.json`)
      writeFileSync(config, JSON.stringify(configs[app]))
      writeFileSync(secretFile, JSON.stringify(secrets[app]), { mode: 0o600 })
      const wrangler = (...args) =>
        execFileSync("pnpm", ["--filter", `@nport/${app}`, "exec", "wrangler", ...args], {
          cwd: ROOT,
          stdio: "inherit",
        })
      wrangler("deploy", "-c", config)
      wrangler("secret", "bulk", secretFile, "--name", configs[app].name)
    }
  } finally {
    rmSync(dir, { recursive: true, force: true })
  }
  console.log(`\nCanary deployed, following node-staging: ${NODE} + ${GATEWAY} + ${UPDATER}`)
}

async function verify(version) {
  if (!/^\d+\.\d+\.\d+$/.test(version ?? "")) throw new Error(`not a release version: ${version}`)
  const url = `https://github.com/${REPO}/releases/download/node-v${version}/node-${version}.json`
  const response = await fetch(url)
  if (!response.ok) throw new Error(`no bundle at ${url}`)
  const bundle = await response.json()

  const runs = async (script, source) => {
    const content = await cf(`/workers/scripts/${script}/content/v2`)
    // The body may be multipart; the module text sits inside it verbatim either way.
    return content.ok && (await content.text()).includes(source)
  }
  const deadline = Date.now() + VERIFY_MINUTES * 60_000
  while (Date.now() < deadline) {
    const [node, gateway] = await Promise.all([
      runs(NODE, bundle.node.source),
      runs(GATEWAY, bundle.gateway.source),
    ])
    console.log(
      `${new Date().toISOString()} canary node ${node ? "on" : "not on"} ${version}, gateway ${gateway ? "on" : "not on"}`,
    )
    if (node && gateway) {
      console.log(`\nThe canary installed ${version} by itself. Safe to promote to node-stable.`)
      return
    }
    await new Promise((resolve) => setTimeout(resolve, 30_000))
  }
  console.error(
    `\nThe canary did not install ${version} within ${VERIFY_MINUTES} minutes. node-stable was not touched.\n` +
      `Read why: wrangler tail ${UPDATER} (staging account). "needs a manual deploy" means the release adds a\n` +
      "binding or a migration: run node-canary.yml with mode=setup, then publish again, and tell operators.",
  )
  process.exit(1)
}

const [mode, version] = process.argv.slice(2)
if (mode === "--selftest") {
  const { node, gateway, updater } = canaryConfigs()
  const problems = [
    node.routes || gateway.routes || updater.routes ? "a canary has routes" : "",
    updater.vars.UPDATE_CHANNEL !== "staging" ? "the updater does not follow node-staging" : "",
    updater.vars.NODE_SCRIPT_NAME !== NODE || updater.vars.GATEWAY_SCRIPT_NAME !== GATEWAY
      ? "the updater would update the wrong scripts"
      : "",
    node.triggers.crons.length ? "the canary node has a cron" : "",
    node.vars.REGISTRY_URL || node.vars.PUBLIC_URL ? "the node would register" : "",
    gateway.services.length !== 1 || gateway.services[0].service !== NODE
      ? "gateway not bound to the canary node"
      : "",
    !node.migrations?.length ? "the node lost its migrations" : "",
  ].filter(Boolean)
  if (problems.length) throw new Error(problems.join("; "))
  console.log("node-canary: the canary configs are private, unrouted and on node-staging")
} else if (mode === "setup") {
  await setup()
} else if (mode === "verify") {
  await verify(version)
} else {
  console.error("usage: node scripts/node-canary.mjs setup | verify <version> | --selftest")
  process.exit(1)
}
