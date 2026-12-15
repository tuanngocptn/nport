#!/usr/bin/env node
/**
 * Publishes a production desktop build that installed copies update to by themselves (ADR-0082).
 *
 *   node scripts/desktop-release.mjs --keygen     # once: make the update key, keep it in the Keychain
 *   node scripts/desktop-release.mjs              # publish the tagged version on the stable channel
 *
 * **Production only.** Staging builds are never published: every `Release` run attaches them to
 * itself as artifacts (`desktop-build.yml`), and they never update themselves.
 *
 * Run it on the Mac that holds the signing identity, with `HEAD` on the `v<version>` tag the
 * `Release` workflow cut. It packages, signs and notarises the macOS app here for Apple silicon and
 * Intel (`scripts/desktop-package.mjs`), has `desktop-build.yml` build Windows and Linux, x86_64 and
 * ARM, at the same tag,
 * then signs every build with the update key and publishes:
 *
 *   desktop-v<version>   a release holding the builds
 *   desktop-stable       a release holding only latest.json, replaced on every publish — the fixed
 *                        URL every installed app reads
 *
 * **The update key never leaves the Keychain except into this process.** It goes in through
 * `security -i` on stdin, not argv (invariant 4), and nothing prints it. **Lose it and no installed
 * copy will accept another update**, so back it up: Keychain Access → `nport-update-signing`.
 */

import { execFileSync } from "node:child_process"
import { createHash, generateKeyPairSync, sign } from "node:crypto"
import { mkdirSync, readdirSync, readFileSync, rmSync, writeFileSync } from "node:fs"
import { basename, dirname, join } from "node:path"
import { fileURLToPath } from "node:url"

import { ACCOUNT, readUpdateKey, SERVICE } from "./lib/update-key.mjs"

const ROOT = join(dirname(fileURLToPath(import.meta.url)), "..")
const REPO = "tuanngocptn/nport"
const args = process.argv.slice(2)
/** Every build a release must carry; `target()` in `crates/core/src/update/mod.rs` names the same. */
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

/** Exactly what `crates/core/src/update/mod.rs` verifies. */
export const signedMessage = (version, target, sha256) =>
  `nport-desktop-update\n${version}\n${target}\n${sha256}\n`

function keygen() {
  const existing = readUpdateKey(false)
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
  console.log(`\nPUBLIC_KEY for crates/core/src/update/mod.rs:\n${raw}`)
}

const cargoVersion = () =>
  /^version = "([^"]+)"/m.exec(readFileSync(join(ROOT, "apps/desktop/Cargo.toml"), "utf8"))?.[1]

function publish() {
  const channel = "stable"
  const version = cargoVersion()
  const tag = `v${version}`

  if (sh("git", ["status", "--porcelain"]).trim()) throw new Error("the tree is not clean")
  const at = sh("git", ["tag", "--points-at", "HEAD"]).split("\n")
  if (!at.includes(tag)) throw new Error(`HEAD is not on ${tag}; check the tag out first`)
  // A snapshot or a candidate is staging's; only a released x.y.z reaches installed apps.
  if (!/^\d+\.\d+\.\d+$/.test(version)) throw new Error(`${version} is not a production version`)

  const key = readUpdateKey()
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
  // What a person downloads first, per target: the DMG, the Windows setup, the .deb. The site sends
  // its download button there; installed apps never read it, so it is not signed (ADR-0113).
  const installers = {}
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
    ])
    const zip = `NPort-${version}-macos-${file}.zip`
    builds.push({ target: `macos-${arch}`, file: join(ROOT, "target/package", zip) })
    installers[`macos-${arch}`] = join(ROOT, "target/package", zip.replace(/\.zip$/, ".dmg"))
  }
  // `gh run watch` also exits non-zero when GitHub's API blips (a 502 mid-watch ended two 3.0.3
  // attempts), so the run itself says how it ended, asked again until it answers.
  const passed = () => {
    for (;;) {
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
        if (status === "completed") return conclusion === "success"
      } catch {}
      execFileSync("sleep", ["30"])
    }
  }
  if (!passed()) {
    // Once, for the failed jobs only. A Windows runner has stopped answering mid-step and timed out
    // with every check passing in the runs that kept a log; a real failure fails again and stops here.
    run("gh", ["run", "rerun", String(runId), "--repo", REPO, "--failed"])
    execFileSync("sleep", ["10"])
    if (!passed()) throw new Error(`desktop-build.yml run ${runId} failed twice`)
  }
  run("gh", ["run", "download", String(runId), "--repo", REPO, "--dir", join(out, "ci")])

  for (const dir of readdirSync(join(out, "ci"))) {
    for (const file of readdirSync(join(out, "ci", dir))) {
      const path = join(out, "ci", dir, file)
      const update = /-((?:windows|linux)-(?:x86_64|aarch64))\.(?:zip|tar\.gz)$/.exec(file)?.[1]
      const setup = /-Setup-.+-(windows-(?:x86_64|aarch64))\.exe$/.exec(file)?.[1]
      const deb = { amd64: "linux-x86_64", arm64: "linux-aarch64" }[
        /_(amd64|arm64)\.deb$/.exec(file)?.[1]
      ]
      if (update) builds.push({ target: update, file: path })
      else if (setup ?? deb) installers[setup ?? deb] = path
    }
  }
  for (const want of TARGETS) {
    if (!builds.some((b) => b.target === want)) throw new Error(`no ${want} build was made`)
    if (!installers[want]) throw new Error(`no ${want} installer was made`)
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
      installer: `https://github.com/${REPO}/releases/download/${release}/${basename(installers[target])}`,
    }
  }
  const manifest = join(out, "latest.json")
  writeFileSync(manifest, `${JSON.stringify({ version, page, platforms }, null, 2)}\n`)

  run("gh", [
    "release",
    "create",
    release,
    "--repo",
    REPO,
    "--title",
    `NPort desktop ${version}`,
    "--notes",
    `Desktop ${version} for macOS, Windows and Linux, on Intel/AMD and ARM. Installed copies update to it by themselves.`,
    "--target",
    head,
    "--latest=false",
    ...builds.map((b) => b.file),
    ...Object.values(installers),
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
  // The .debs into apt.nport.link, which only CI can sign and upload (the key is in Infisical).
  run("gh", [
    "workflow",
    "run",
    "apt-repo.yml",
    "--repo",
    REPO,
    "--ref",
    "main",
    "-f",
    `tag=${release}`,
  ])
  console.log(
    `\nPublished ${version} on ${channel}: ${page}\napt: apt-repo.yml started for ${release}`,
  )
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
