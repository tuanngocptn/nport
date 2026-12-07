#!/usr/bin/env node
/**
 * Signs a published CLI release so `nport` copies hear about it and downloaded ones can install it
 * (ADR-0101).
 *
 *   node scripts/cli-release.mjs              # sign cli-v<version> from apps/cli/Cargo.toml
 *   node scripts/cli-release.mjs --selftest   # check the signed message matches the CLI's
 *
 * Run it on the Mac holding the update key, **after** `release-cli.yml` has published
 * `cli-v<version>`. It builds nothing: it downloads that release's six archives, hashes and signs
 * each with the update key, and replaces latest.json on `cli-stable` — the fixed URL every
 * released `nport` reads. Until it runs, no installed copy knows the release exists.
 *
 * The key stays in the Keychain except inside this process (`scripts/lib/update-key.mjs`).
 */

import { execFileSync } from "node:child_process"
import { createHash, sign } from "node:crypto"
import { mkdirSync, readdirSync, readFileSync, rmSync, writeFileSync } from "node:fs"
import { join } from "node:path"

import { readUpdateKey } from "./lib/update-key.mjs"
import { ROOT } from "./lib/wrangler-config.mjs"

const REPO = "tuanngocptn/nport"

/** Rust target → the manifest's name for it, as `target()` in `crates/core/src/update/mod.rs`. */
const TARGETS = {
  "aarch64-apple-darwin": "macos-aarch64",
  "x86_64-apple-darwin": "macos-x86_64",
  "x86_64-pc-windows-msvc": "windows-x86_64",
  "aarch64-pc-windows-msvc": "windows-aarch64",
  "x86_64-unknown-linux-gnu": "linux-x86_64",
  "aarch64-unknown-linux-gnu": "linux-aarch64",
}

/** Exactly what `Product::Cli.signed_message` in `crates/core/src/update/mod.rs` verifies. */
export const signedMessage = (version, target, sha256) =>
  `nport-cli-update\n${version}\n${target}\n${sha256}\n`

const sh = (cmd, argv, options = {}) =>
  execFileSync(cmd, argv, { cwd: ROOT, encoding: "utf8", ...options })
const run = (cmd, argv) => execFileSync(cmd, argv, { cwd: ROOT, stdio: "inherit" })

function publish() {
  const version = /^version = "([^"]+)"/m.exec(
    readFileSync(join(ROOT, "apps/cli/Cargo.toml"), "utf8"),
  )?.[1]
  // A candidate stops at its GitHub Release in release-cli.yml too; only x.y.z reaches users.
  if (!/^\d+\.\d+\.\d+$/.test(version ?? "")) throw new Error(`${version} is not a release version`)
  const release = `cli-v${version}`
  const view = JSON.parse(
    sh("gh", ["release", "view", release, "--repo", REPO, "--json", "isPrerelease"]),
  )
  if (view.isPrerelease) throw new Error(`${release} is a pre-release`)

  const key = readUpdateKey()
  const out = join(ROOT, "target/cli-release")
  rmSync(out, { recursive: true, force: true })
  mkdirSync(out, { recursive: true })
  run("gh", [
    "release",
    "download",
    release,
    "--repo",
    REPO,
    "--dir",
    out,
    "--pattern",
    "nport-*.tar.gz",
    "--pattern",
    "nport-*.zip",
  ])

  const platforms = {}
  for (const file of readdirSync(out)) {
    const triple = file.slice(`nport-${version}-`.length).replace(/\.(tar\.gz|zip)$/, "")
    const target = TARGETS[triple]
    if (!target) continue
    const sha256 = createHash("sha256")
      .update(readFileSync(join(out, file)))
      .digest("hex")
    platforms[target] = {
      url: `https://github.com/${REPO}/releases/download/${release}/${file}`,
      sha256,
      signature: sign(null, Buffer.from(signedMessage(version, target, sha256)), key).toString(
        "base64",
      ),
    }
  }
  for (const target of Object.values(TARGETS)) {
    if (!platforms[target]) throw new Error(`${release} has no ${target} archive`)
  }

  const page = `https://github.com/${REPO}/releases/tag/${release}`
  const manifest = join(out, "latest.json")
  writeFileSync(manifest, `${JSON.stringify({ version, page, platforms }, null, 2)}\n`)

  const pointer = "cli-stable"
  try {
    sh("gh", ["release", "view", pointer, "--repo", REPO], { stdio: "ignore" })
  } catch {
    run("gh", [
      "release",
      "create",
      pointer,
      "--repo",
      REPO,
      "--title",
      "CLI update channel: stable",
      "--notes",
      "Holds only latest.json, which released nport binaries read. Not a download.",
      "--target",
      sh("git", ["rev-parse", `refs/tags/${release}^{commit}`]).trim(),
      "--prerelease",
      "--latest=false",
    ])
  }
  run("gh", ["release", "upload", pointer, manifest, "--repo", REPO, "--clobber"])
  console.log(`\nSigned ${version} on ${pointer}: ${page}`)
}

if (process.argv.includes("--selftest")) {
  const message = signedMessage("3.1.0", "linux-x86_64", "ab")
  if (message !== "nport-cli-update\n3.1.0\nlinux-x86_64\nab\n") throw new Error(message)
  console.log("cli-release: the signed message matches the CLI's")
} else {
  publish()
}
