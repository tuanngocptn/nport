#!/usr/bin/env node
/**
 * Publishes a node release that every node operator's deployment installs by itself (ADR-0097).
 *
 *   node scripts/node-release.mjs              # publish the tagged version on the stable channel
 *   node scripts/node-release.mjs --selftest   # check the signed message matches the node's
 *
 * Run it on the Mac holding the update key, with `HEAD` on a `v<x.y.z>` tag that has **already run
 * on staging**. Each running node picks it up within one cron tick. A bad release therefore breaks
 * every node at once, and staging is the only place it gets caught first.
 *
 * It builds the gateway and the node with `wrangler deploy --dry-run`, the same bundles a deploy
 * would upload, puts both into one JSON file, signs that file's SHA-256 with the update key, and
 * publishes:
 *
 *   node-v<version>   a release holding the bundle
 *   node-stable       a release holding only latest.json, replaced on every publish. It is the
 *                     fixed URL every node polls (`UPDATE_MANIFEST_URL` in apps/node/src/update.ts)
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
import { loadWranglerConfig, ROOT } from "./lib/wrangler-config.mjs"

const REPO = "tuanngocptn/nport"
const CHANNEL = "node-stable"

/** Exactly what `signedMessage` in `apps/node/src/update.ts` verifies. */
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

  const head = sh("git", ["rev-parse", "HEAD"]).trim()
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

  // The pointer last, so no node is told about a bundle before it can be downloaded.
  try {
    execFileSync("gh", ["release", "view", CHANNEL, "--repo", REPO], { cwd: ROOT, stdio: "ignore" })
  } catch {
    run("gh", [
      "release",
      "create",
      CHANNEL,
      "--repo",
      REPO,
      "--title",
      "Node update channel: stable",
      "--notes",
      "Holds only latest.json, which running nodes read. Not a download.",
      "--target",
      head,
      "--prerelease",
      "--latest=false",
    ])
  }
  run("gh", ["release", "upload", CHANNEL, manifest, "--repo", REPO, "--clobber"])
  console.log(`\nPublished node ${version}. Nodes install it within five minutes.`)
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
