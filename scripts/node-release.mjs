#!/usr/bin/env node
/**
 * Publishes a node release that every node operator's deployment installs by itself (ADR-0097).
 *
 *   node scripts/node-release.mjs              # publish the tagged version on the stable channel
 *   node scripts/node-release.mjs --selftest   # check the signed message matches the node's
 *
 * Run it on the Mac holding the update key, with `HEAD` on a `v<x.y.z>` tag. Each running node picks
 * a release up within one cron tick, so a bad one breaks every node at once. **Two gates stand in
 * front of that, and neither can be skipped** (ADR-0098):
 *
 *   1. Staging's node must be running this version and listed `up`. Otherwise it refuses.
 *   2. The release goes to `node-staging` first, and `node-canary.yml` must see the staging canary
 *      install it by itself. Otherwise `node-stable` is never touched and the script fails.
 *
 * It builds the gateway and the node with `wrangler deploy --dry-run`, the same bundles a deploy
 * would upload, puts both into one JSON file, signs that file's SHA-256 with the update key, and
 * publishes:
 *
 *   node-v<version>   a release holding the bundle
 *   node-staging      latest.json for the canary, replaced on every publish
 *   node-stable       the same latest.json, once the canary passed: the fixed URL every operator's
 *                     updater polls (`manifestUrl` in apps/updater/src/update.ts)
 *
 * **What a node checks before installing is decided here.** `requires` is each Worker's `env.ts`
 * REQUIRED_* lists, and `migrationTag` is the node's last migration. A node whose deployment lacks
 * either one does not install the release and asks for a manual deploy instead.
 */

import { execFileSync } from "node:child_process"
import { createHash, sign } from "node:crypto"
import { mkdirSync, readdirSync, readFileSync, rmSync, writeFileSync } from "node:fs"
import { join } from "node:path"
import { pathToFileURL } from "node:url"

import { readUpdateKey } from "./lib/update-key.mjs"
import { loadWranglerConfig, ROOT, varsFor } from "./lib/wrangler-config.mjs"

const REPO = "tuanngocptn/nport"

/** Exactly what `signedMessage` in `apps/updater/src/update.ts` verifies. */
export const signedMessage = (version, sha256) => `nport-node-update\n${version}\n${sha256}\n`

const sh = (cmd, argv) => execFileSync(cmd, argv, { cwd: ROOT, encoding: "utf8" })
const run = (cmd, argv) => execFileSync(cmd, argv, { cwd: ROOT, stdio: "inherit" })

/** Every name in an app's `REQUIRED_SECRETS`, `REQUIRED_VARS` and `REQUIRED_BINDINGS`. */
export function requiredNames(app) {
  const source = readFileSync(join(ROOT, `apps/${app}/src/env.ts`), "utf8")
  const lists = [...source.matchAll(/const REQUIRED_(SECRETS|VARS|BINDINGS) = \[([^\]]*)\]/g)]
  if (lists.length !== 3) throw new Error(`apps/${app}/src/env.ts: expected three REQUIRED_* lists`)
  return lists.flatMap(([, , body]) => [...body.matchAll(/"([A-Z0-9_]+)"/g)].map((m) => m[1]))
}

export function build(app, version, out) {
  const dir = join(out, app)
  run("pnpm", [
    "--filter",
    `@nport/${app}`,
    "exec",
    "wrangler",
    "deploy",
    "--dry-run",
    "--outdir",
    dir,
    "--define",
    `NPORT_BUILD:${JSON.stringify(version)}`,
  ])
  // The node uploads exactly one module. A second one would be dropped silently.
  const modules = readdirSync(dir).filter((f) => !f.endsWith(".map") && f !== "README.md")
  if (modules.join() !== "index.js")
    throw new Error(`${app} built ${modules.join(", ")}, not one index.js`)
  const config = loadWranglerConfig(`apps/${app}/wrangler.jsonc`)
  return {
    compatibility_date: config.compatibility_date,
    compatibility_flags: config.compatibility_flags ?? [],
    requires: requiredNames(app),
    source: readFileSync(join(dir, "index.js"), "utf8"),
  }
}

function publish() {
  const version = loadWranglerConfig("apps/node/wrangler.jsonc").vars.NODE_VERSION
  const tag = `v${version}`
  if (sh("git", ["status", "--porcelain"]).trim()) throw new Error("the tree is not clean")
  if (!sh("git", ["tag", "--points-at", "HEAD"]).split("\n").includes(tag)) {
    throw new Error(`HEAD is not on ${tag}; check the tag out first`)
  }
  // The node refuses anything else too, but failing here is before anything is public.
  if (!/^\d+\.\d+\.\d+$/.test(version)) throw new Error(`${version} is not a production version`)

  // Gate 1: staging runs this version and its node is up — it registered, so its own front door
  // answered. That is a Release run that deployed this tag and came out serving.
  const registry = varsFor(loadWranglerConfig("apps/node/wrangler.jsonc"), "staging").REGISTRY_URL
  const listed = execFileSync(
    "curl",
    ["-fsS", "-H", `user-agent: nport/${version} (release; node)`, `${registry}/v1/nodes`],
    { encoding: "utf8" },
  )
  const nodes = JSON.parse(listed).nodes ?? []
  if (!nodes.some((n) => n.version === version && n.status === "up")) {
    throw new Error(
      `staging is not running ${version} (${registry}/v1/nodes lists ${nodes.map((n) => `${n.version}/${n.status}`).join(", ") || "nothing"}). Release ${tag} to staging first (docs/RELEASE.md)`,
    )
  }

  const key = readUpdateKey()
  const out = join(ROOT, "target/node-release")
  rmSync(out, { recursive: true, force: true })
  mkdirSync(out, { recursive: true })

  const migrations = loadWranglerConfig("apps/node/wrangler.jsonc").migrations ?? []
  const bundle = {
    version,
    migrationTag: migrations.at(-1)?.tag,
    node: build("node", version, out),
    gateway: build("gateway", version, out),
  }
  const file = join(out, `node-${version}.json`)
  writeFileSync(file, JSON.stringify(bundle))

  const sha256 = createHash("sha256").update(readFileSync(file)).digest("hex")
  const head = sh("git", ["rev-parse", "HEAD"]).trim()
  const release = `node-v${version}`
  const manifest = join(out, "latest.json")
  writeFileSync(
    manifest,
    `${JSON.stringify(
      {
        version,
        url: `https://github.com/${REPO}/releases/download/${release}/node-${version}.json`,
        sha256,
        signature: sign(null, Buffer.from(signedMessage(version, sha256)), key).toString("base64"),
      },
      null,
      2,
    )}\n`,
  )

  // A run cut short after this (a GitHub blip while watching the canary) is finished by running it
  // again, so an existing release gets the rebuilt bundle rather than stopping the rerun. Nothing
  // reads the bundle until the pointer below names its new hash.
  let exists = true
  try {
    sh("gh", ["release", "view", release, "--repo", REPO, "--json", "tagName"])
  } catch {
    exists = false
  }
  if (exists) run("gh", ["release", "upload", release, "--repo", REPO, "--clobber", file])
  else
    run("gh", [
      "release",
      "create",
      release,
      "--repo",
      REPO,
      "--title",
      `NPort node ${version}`,
      "--notes",
      `Gateway and node ${version}. Running nodes install it by themselves (ADR-0097).`,
      "--target",
      head,
      "--latest=false",
      file,
    ])

  // Pointers after the bundle, so no node is told about one before it can be downloaded.
  pointTo("node-staging", "staging", manifest, head)

  // Gate 2: the canary installs it by itself, or nobody else is offered it.
  const since = new Date().toISOString()
  run("gh", [
    "workflow",
    "run",
    "node-canary.yml",
    "--repo",
    REPO,
    "-f",
    "mode=verify",
    "-f",
    `version=${version}`,
  ])
  let runId
  for (let attempt = 0; attempt < 30 && !runId; attempt += 1) {
    execFileSync("sleep", ["4"])
    runId = JSON.parse(
      sh("gh", [
        "run",
        "list",
        "--repo",
        REPO,
        "--workflow",
        "node-canary.yml",
        "--json",
        "databaseId,createdAt",
      ]),
    ).find((r) => r.createdAt >= since)?.databaseId
  }
  if (!runId) throw new Error("node-canary.yml did not start; node-stable was not touched")
  // `gh run watch` also exits non-zero when GitHub's API blips (a 504 mid-watch ended the 3.0.5
  // release with a passed canary), so the run itself says how it ended, asked again until it answers.
  let passed
  while (passed === undefined) {
    try {
      run("gh", ["run", "watch", String(runId), "--repo", REPO])
      const view = sh("gh", [
        "run",
        "view",
        String(runId),
        "--repo",
        REPO,
        "--json",
        "status,conclusion",
      ])
      const { status, conclusion } = JSON.parse(view)
      if (status === "completed") passed = conclusion === "success"
    } catch {}
    if (passed === undefined) execFileSync("sleep", ["30"])
  }
  if (!passed) {
    console.error(`\nThe canary did not install ${version}. node-stable was not touched.`)
    console.error(`Its log: https://github.com/${REPO}/actions/runs/${runId}`)
    process.exit(1)
  }

  pointTo("node-stable", "stable", manifest, head)
  console.log(`\nPublished node ${version}. Operators' nodes install it within five minutes.`)
}

/** Replaces the manifest on a channel's fixed prerelease, creating the prerelease the first time. */
function pointTo(pointer, channel, manifest, head) {
  try {
    execFileSync("gh", ["release", "view", pointer, "--repo", REPO], { cwd: ROOT, stdio: "ignore" })
  } catch {
    run("gh", [
      "release",
      "create",
      pointer,
      "--repo",
      REPO,
      "--title",
      `Node update channel: ${channel}`,
      "--notes",
      "Holds only latest.json, which running nodes read. Not a download.",
      "--target",
      head,
      "--prerelease",
      "--latest=false",
    ])
  }
  run("gh", ["release", "upload", pointer, manifest, "--repo", REPO, "--clobber"])
}

// Imported, it only lends `build` and `requiredNames`: a staging test builds the same bundle.
const main = import.meta.url === pathToFileURL(process.argv[1] ?? "").href
if (main && process.argv.includes("--selftest")) {
  const message = signedMessage("3.1.0", "ab")
  if (message !== "nport-node-update\n3.1.0\nab\n") throw new Error(message)
  const node = requiredNames("node")
  const gateway = requiredNames("gateway")
  if (!node.includes("SUBDOMAIN_LEASE") || !gateway.includes("NODE")) {
    throw new Error(`requires lists look wrong: ${node} / ${gateway}`)
  }
  console.log("node-release: the signed message matches the node's, requires:", { node, gateway })
} else if (main) {
  publish()
}
