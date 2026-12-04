#!/usr/bin/env node
/**
 * Publishes a desktop build that installed copies update to by themselves (ADR-0082).
 *
 *   node scripts/desktop-release.mjs --keygen     # once: make the update key, keep it in the Keychain
 *   node scripts/desktop-release.mjs              # publish the tagged version on the stable channel
 *   node scripts/desktop-release.mjs --staging    # …a staging build, on the staging channel
 *
 * Run it on the Mac that holds the signing identity, with `HEAD` on the `v<version>` tag the
 * `Release` workflow cut. It packages, signs and notarises the macOS app here for Apple silicon and
 * Intel (`scripts/desktop-package.mjs`), has `desktop-build.yml` build Windows and Linux, x86_64 and
 * ARM, at the same tag,
 * then signs every build with the update key and publishes:
 *
 *   desktop-v<version>   a release holding the builds
 *   desktop-<channel>    a release holding only latest.json, replaced on every publish — the fixed
 *                        URL every installed app reads
 *
 * **The update key never leaves the Keychain except into this process.** It goes in through
 * `security -i` on stdin, not argv (invariant 4), and nothing prints it. **Lose it and no installed
 * copy will accept another update**, so back it up: Keychain Access → `nport-desktop-update`.
 */

import { execFileSync } from "node:child_process"
import { createHash, createPrivateKey, generateKeyPairSync, sign } from "node:crypto"
import { mkdirSync, readdirSync, readFileSync, rmSync, writeFileSync } from "node:fs"
import { basename, dirname, join } from "node:path"
import { fileURLToPath } from "node:url"

const ROOT = join(dirname(fileURLToPath(import.meta.url)), "..")
const REPO = "tuanngocptn/nport"
const SERVICE = "nport-desktop-update"
const ACCOUNT = "nport"
const STAGING_BACKEND = "https://api.nport.online"
const args = process.argv.slice(2)
/** Every build a release must carry; `target()` in `crates/ui/src/update/manifest.rs` names the same. */
const TARGETS = [
  "macos-aarch64",
  "macos-x86_64",
  "windows-x86_64",
  "windows-aarch64",
  "linux-x86_64",
  "linux-aarch64",
]

const sh = (cmd, argv, options = {}) =>
  execFileSync(cmd, argv, { cwd: ROOT, encoding: "utf8", ...options })
const run = (cmd, argv) => execFileSync(cmd, argv, { cwd: ROOT, stdio: "inherit" })

/** Exactly what `crates/ui/src/update/manifest.rs` verifies. */
export const signedMessage = (version, target, sha256) =>
  `nport-desktop-update\n${version}\n${target}\n${sha256}\n`

function keygen() {
  const existing = readKey(false)
  if (existing) {
    console.error(`${SERVICE} is already in the Keychain. Delete it first to make a new one.`)
    process.exit(1)
  }
  const { privateKey, publicKey } = generateKeyPairSync("ed25519")
  const der = privateKey.export({ format: "der", type: "pkcs8" }).toString("base64")
  // Through stdin, so the private key is never in a process's argv.
  sh("security", ["-i"], {
    input: `add-generic-password -s ${SERVICE} -a ${ACCOUNT} -w ${der}\n`,
    stdio: ["pipe", "ignore", "inherit"],
  })
  const raw = Buffer.from(publicKey.export({ format: "jwk" }).x, "base64url").toString("base64")
  console.log(`Stored ${SERVICE} in the login Keychain. Back it up — it cannot be recovered.`)
  console.log(`\nPUBLIC_KEY for crates/ui/src/update/manifest.rs:\n${raw}`)
}

function readKey(required = true) {
  try {
    const der = sh("security", ["find-generic-password", "-s", SERVICE, "-a", ACCOUNT, "-w"], {
      stdio: ["ignore", "pipe", "ignore"],
    }).trim()
    return createPrivateKey({ key: Buffer.from(der, "base64"), format: "der", type: "pkcs8" })
  } catch {
    if (!required) return undefined
    console.error(`No ${SERVICE} in the Keychain. Run with --keygen once, on this Mac.`)
    process.exit(1)
  }
}

const cargoVersion = () =>
  /^version = "([^"]+)"/m.exec(readFileSync(join(ROOT, "apps/desktop/Cargo.toml"), "utf8"))?.[1]

function publish() {
  const staging = args.includes("--staging")
  const channel = staging ? "staging" : "stable"
  const version = cargoVersion()
  const tag = `v${version}`

  if (sh("git", ["status", "--porcelain"]).trim()) throw new Error("the tree is not clean")
  const at = sh("git", ["tag", "--points-at", "HEAD"]).split("\n")
  if (!at.includes(tag)) throw new Error(`HEAD is not on ${tag}; check the tag out first`)
  if (version.endsWith("-dev")) throw new Error("a -dev version is never published")
  if (!staging && version.includes("-test.")) throw new Error("a snapshot goes to --staging only")

  const key = readKey()
  const out = join(ROOT, "target/desktop-release")
  rmSync(out, { recursive: true, force: true })
  mkdirSync(join(out, "ci"), { recursive: true })

  // Windows and Linux first, on CI, so they build while this Mac packages and notarises.
  const head = sh("git", ["rev-parse", "HEAD"]).trim()
  const since = new Date().toISOString()
  run("gh", [
    "workflow",
    "run",
    "desktop-build.yml",
    "--repo",
    REPO,
    "--ref",
    tag,
    "-f",
    `channel=${channel}`,
    "-f",
    `backend=${staging ? STAGING_BACKEND : ""}`,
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
        "desktop-build.yml",
        "--json",
        "databaseId,headSha,createdAt",
      ]),
    ).find((r) => r.headSha === head && r.createdAt >= since)?.databaseId
  }
  if (!runId) throw new Error("desktop-build.yml did not start")

  const builds = []
  for (const [arch, file] of [
    ["aarch64", "arm64"],
    ["x86_64", "x64"],
  ]) {
    run("node", [
      "scripts/desktop-package.mjs",
      "--channel",
      channel,
      "--target",
      `${arch}-apple-darwin`,
      ...(staging ? ["--backend", STAGING_BACKEND] : []),
    ])
    const zip = `${staging ? "NPort-Staging" : "NPort"}-${version}-macos-${file}.zip`
    builds.push({ target: `macos-${arch}`, file: join(ROOT, "target/package", zip) })
  }
  run("gh", ["run", "watch", String(runId), "--repo", REPO, "--exit-status"])
  run("gh", ["run", "download", String(runId), "--repo", REPO, "--dir", join(out, "ci")])

  for (const dir of readdirSync(join(out, "ci"))) {
    for (const file of readdirSync(join(out, "ci", dir))) {
      const target = /-(windows|linux)-(x86_64|aarch64)\./.exec(file)?.[0].slice(1, -1)
      if (target) builds.push({ target, file: join(out, "ci", dir, file) })
    }
  }
  for (const want of TARGETS) {
    if (!builds.some((b) => b.target === want)) throw new Error(`no ${want} build was made`)
  }

  const release = `desktop-v${version}`
  const page = `https://github.com/${REPO}/releases/tag/${release}`
  const platforms = {}
  for (const { target, file } of builds) {
    const sha256 = createHash("sha256").update(readFileSync(file)).digest("hex")
    const signature = sign(null, Buffer.from(signedMessage(version, target, sha256)), key)
    platforms[target] = {
      url: `https://github.com/${REPO}/releases/download/${release}/${basename(file)}`,
      sha256,
      signature: signature.toString("base64"),
    }
  }
  const manifest = join(out, "latest.json")
  writeFileSync(manifest, `${JSON.stringify({ version, page, platforms }, null, 2)}\n`)

  const prerelease = staging || version.includes("-")
  run("gh", [
    "release",
    "create",
    release,
    "--repo",
    REPO,
    "--title",
    `NPort desktop ${version}${staging ? " (staging)" : ""}`,
    "--notes",
    `Desktop ${version} for macOS, Windows and Linux, on Intel/AMD and ARM. Installed copies on the ${channel} channel update to it by themselves.`,
    "--target",
    head,
    "--latest=false",
    ...(prerelease ? ["--prerelease"] : []),
    ...builds.map((b) => b.file),
  ])

  // The pointer last, so no installed app is told about a build before it can be downloaded.
  const pointer = `desktop-${channel}`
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
      `Desktop update channel: ${channel}`,
      "--notes",
      "Holds only latest.json, which installed desktop apps read. Not a download.",
      "--target",
      head,
      "--prerelease",
      "--latest=false",
    ])
  }
  run("gh", ["release", "upload", pointer, manifest, "--repo", REPO, "--clobber"])
  console.log(`\nPublished ${version} on ${channel}: ${page}`)
}

if (args.includes("--selftest")) {
  const message = signedMessage("3.1.0", "linux-x86_64", "ab")
  if (message !== "nport-desktop-update\n3.1.0\nlinux-x86_64\nab\n") throw new Error(message)
  console.log("desktop-release: the signed message matches the app's")
} else if (args.includes("--keygen")) {
  keygen()
} else {
  publish()
}
