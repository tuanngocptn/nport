#!/usr/bin/env node
/**
 * Packages the desktop app for this machine — macOS only for now (`docs/DESKTOP_PORT.md` phase 8).
 *
 *   node scripts/desktop-package.mjs                                   # production's control plane
 *   node scripts/desktop-package.mjs --backend https://api.nport.online   # a staging build
 *   … --channel stable                                                   # one that updates itself
 *   … --target x86_64-apple-darwin                                       # an Intel build on Apple silicon
 *
 * Builds `nport-desktop` in release, wraps it in `NPort.app` (or `NPort Staging.app`) with an
 * `Info.plist` and an `.icns` made from `apps/desktop/icon.png`, signs it, and zips it with
 * `ditto` so the bundle's metadata survives, then makes the disk image people download: the app, an
 * Applications link and an arrow (`apps/desktop/packaging/macos`). Output lands in `target/package/`.
 *
 * **`--backend` is compiled in, not configured**: it sets `NPORT_DESKTOP_BACKEND` for the build,
 * which `nport_ui::backend::DEFAULT_BACKEND` reads with `option_env!`. A `backend` in
 * `~/.nport/config.toml` still wins over it, exactly as it does for the CLI.
 *
 * **`--channel` makes a build that updates itself** from that channel (ADR-0082), through
 * `NPORT_DESKTOP_CHANNEL`. Without it the build never updates — right for a local test build, and
 * `scripts/desktop-release.mjs` always passes one.
 *
 * **Signing follows what this machine has.** A `Developer ID Application` identity in the keychain
 * signs with the hardened runtime; then, if the keychain also holds the `notarytool` profile `nport`
 * (made once with `xcrun notarytool store-credentials nport`), the zip is notarised, the ticket stapled and `spctl`
 * asked to accept it — a build another Mac opens without a warning. No identity means an ad-hoc
 * signature, which runs only where it was built or after the user clears quarantine. No secret is
 * read here: both credentials stay in the keychain.
 */

import { execFileSync } from "node:child_process"
import { cpSync, mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs"
import { dirname, join } from "node:path"
import { fileURLToPath } from "node:url"

const ROOT = join(dirname(fileURLToPath(import.meta.url)), "..")
const args = process.argv.slice(2)
const at = args.indexOf("--backend")
const backend = at === -1 ? undefined : args[at + 1]
const channelAt = args.indexOf("--channel")
const channel = channelAt === -1 ? undefined : args[channelAt + 1]
const targetAt = args.indexOf("--target")
const target = targetAt === -1 ? undefined : args[targetAt + 1]

if (process.platform !== "darwin") {
  console.error("desktop:package builds a macOS .app; other platforms are phase 8")
  process.exit(1)
}
if (at !== -1 && !/^https?:\/\/[^/\s]+$/.test(backend ?? "")) {
  console.error("--backend takes a bare origin, e.g. https://api.nport.online")
  process.exit(1)
}

if (channelAt !== -1 && !/^[a-z]+$/.test(channel ?? "")) {
  console.error("--channel takes a lowercase name, e.g. stable")
  process.exit(1)
}

if (targetAt !== -1 && !/^(aarch64|x86_64)-apple-darwin$/.test(target ?? "")) {
  console.error("--target takes aarch64-apple-darwin or x86_64-apple-darwin")
  process.exit(1)
}

const run = (cmd, argv, env) =>
  execFileSync(cmd, argv, { cwd: ROOT, stdio: "inherit", env: { ...process.env, ...env } })

const version = /^version = "([^"]+)"/m.exec(
  readFileSync(join(ROOT, "apps/desktop/Cargo.toml"), "utf8"),
)?.[1]
if (!version) throw new Error("no version in apps/desktop/Cargo.toml")

const staging = backend !== undefined && backend !== "https://api.nport.link"
const name = staging ? "NPort Staging" : "NPort"
const arch = (target ? target.startsWith("aarch64") : process.arch === "arm64") ? "arm64" : "x64"

// An unset variable must reach cargo as unset, not as "": `option_env!` would read "" as a URL.
const buildEnv = { ...process.env }
if (backend) buildEnv.NPORT_DESKTOP_BACKEND = backend
else delete buildEnv.NPORT_DESKTOP_BACKEND
if (channel) buildEnv.NPORT_DESKTOP_CHANNEL = channel
else delete buildEnv.NPORT_DESKTOP_CHANNEL
// Idempotent, and the only way the pinned toolchain gets the other Mac's standard library.
if (target) run("rustup", ["target", "add", target])
execFileSync(
  "cargo",
  ["build", "--release", "-p", "nport-desktop", ...(target ? ["--target", target] : [])],
  {
    cwd: ROOT,
    stdio: "inherit",
    env: buildEnv,
  },
)

const out = join(ROOT, "target/package")
const app = join(out, `${name}.app`)
rmSync(app, { recursive: true, force: true })
mkdirSync(join(app, "Contents/MacOS"), { recursive: true })
mkdirSync(join(app, "Contents/Resources"), { recursive: true })
cpSync(
  join(ROOT, "target", ...(target ? [target] : []), "release/nport-desktop"),
  join(app, "Contents/MacOS/nport-desktop"),
)

// iconutil wants every size in an .iconset; sips scales the one 512px source down (and 2x up to
// 1024, which is soft — a 1024 master is a design task, not this script's).
const iconset = join(out, "icon.iconset")
rmSync(iconset, { recursive: true, force: true })
mkdirSync(iconset)
for (const size of [16, 32, 128, 256, 512]) {
  for (const [scale, suffix] of [
    [1, ""],
    [2, "@2x"],
  ]) {
    const px = String(size * scale)
    execFileSync("sips", [
      "-z",
      px,
      px,
      join(ROOT, "apps/desktop/icon.png"),
      "--out",
      join(iconset, `icon_${size}x${size}${suffix}.png`),
    ])
  }
}
run("iconutil", ["-c", "icns", iconset, "-o", join(app, "Contents/Resources/icon.icns")])
rmSync(iconset, { recursive: true, force: true })

// Production's bundle id is the data dir's name (`APP_ID` in crates/ui); staging's differs only so
// macOS keeps the two apps apart. Both read the same data dir, so history and onboarding are shared.
writeFileSync(
  join(app, "Contents/Info.plist"),
  `<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleName</key><string>${name}</string>
  <key>CFBundleDisplayName</key><string>${name}</string>
  <key>CFBundleIdentifier</key><string>link.nport.desktop${staging ? ".staging" : ""}</string>
  <key>CFBundleExecutable</key><string>nport-desktop</string>
  <key>CFBundleIconFile</key><string>icon</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleShortVersionString</key><string>${version}</string>
  <key>CFBundleVersion</key><string>${version}</string>
  <key>LSMinimumSystemVersion</key><string>11.0</string>
  <key>NSHighResolutionCapable</key><true/>
  <key>LSApplicationCategoryType</key><string>public.app-category.developer-tools</string>
</dict>
</plist>
`,
)

const quiet = (cmd, argv) => {
  try {
    return execFileSync(cmd, argv, {
      cwd: ROOT,
      encoding: "utf8",
      stdio: ["ignore", "pipe", "pipe"],
    })
  } catch {
    return undefined
  }
}
const identity = /"(Developer ID Application: [^"]+)"/.exec(
  quiet("security", ["find-identity", "-v", "-p", "codesigning"]) ?? "",
)?.[1]
const profile = "nport"
const DMGBUILD = ["dmgbuild==1.6.7", "ds_store==1.3.4", "mac_alias==2.2.4"]

const zip = join(out, `${name.replace(" ", "-")}-${version}-macos-${arch}.zip`)
const pack = () => {
  rmSync(zip, { force: true })
  // No xattrs: they carry this machine's `com.apple.provenance` as `._` entries, and a Mac that
  // unpacks those refuses to open the app. The signature and stapled ticket live in files.
  run("ditto", ["-c", "-k", "--norsrc", "--noextattr", "--noacl", "--keepParent", app, zip])
}

let signed = "ad hoc (runs only where built, or after clearing quarantine)"
if (!identity) {
  run("codesign", ["--force", "--sign", "-", app])
  pack()
} else {
  // One binary, no frameworks, so no `--deep`. The hardened runtime is what notarisation requires.
  run("codesign", ["--force", "--options", "runtime", "--timestamp", "--sign", identity, app])
  pack()
  signed = `${identity}, not notarised (no keychain profile "${profile}")`
  if (quiet("xcrun", ["notarytool", "history", "--keychain-profile", profile]) !== undefined) {
    const result = JSON.parse(
      execFileSync(
        "xcrun",
        [
          "notarytool",
          "submit",
          zip,
          "--keychain-profile",
          profile,
          "--wait",
          "--output-format",
          "json",
        ],
        { cwd: ROOT, encoding: "utf8", stdio: ["ignore", "pipe", "inherit"] },
      ),
    )
    if (result.status !== "Accepted") {
      run("xcrun", ["notarytool", "log", result.id, "--keychain-profile", profile])
      throw new Error(`notarisation ${result.status ?? "failed"} (${result.id})`)
    }
    // The ticket goes on the app, so the zip is made again to carry it.
    run("xcrun", ["stapler", "staple", app])
    pack()
    run("spctl", ["--assess", "--type", "execute", "--verbose=2", app])
    signed = `${identity}, notarised and stapled`
  }
}

// The disk image people download (the zip stays: it is what installed copies update from). The app,
// an Applications link and a background with an arrow, laid out by dmgbuild, which writes Finder's
// .DS_Store itself instead of scripting Finder, so CI gets the same window as this Mac.
const dmg = zip.replace(/\.zip$/, ".dmg")
{
  const venv = join(out, ".dmgbuild")
  const python = join(venv, "bin", "python3")
  if (quiet(python, ["-c", "import dmgbuild"]) === undefined) {
    run("python3", ["-m", "venv", venv])
    // Pinned: dmgbuild writes a binary Finder format, and a change there moves icons, not builds.
    run(python, ["-m", "pip", "install", "-q", ...DMGBUILD])
  }
  const packaging = join(ROOT, "apps/desktop/packaging/macos")
  const art = join(out, ".dmg-background")
  mkdirSync(art, { recursive: true })
  run("swift", [join(packaging, "background.swift"), art])
  const background = join(art, "background.tiff")
  run("tiffutil", [
    "-cathidpicheck",
    join(art, "background.png"),
    join(art, "background@2x.png"),
    "-out",
    background,
  ])
  rmSync(dmg, { force: true })
  run(python, [
    "-m",
    "dmgbuild",
    "-s",
    join(packaging, "dmg-settings.py"),
    "-D",
    `app=${app}`,
    "-D",
    `background=${background}`,
    name,
    dmg,
  ])
  if (identity) {
    run("codesign", ["--force", "--timestamp", "--sign", identity, dmg])
    if (signed.includes("notarised and stapled")) {
      const result = JSON.parse(
        execFileSync(
          "xcrun",
          [
            "notarytool",
            "submit",
            dmg,
            "--keychain-profile",
            profile,
            "--wait",
            "--output-format",
            "json",
          ],
          { cwd: ROOT, encoding: "utf8", stdio: ["ignore", "pipe", "inherit"] },
        ),
      )
      if (result.status !== "Accepted") {
        run("xcrun", ["notarytool", "log", result.id, "--keychain-profile", profile])
        throw new Error(`notarising the disk image: ${result.status ?? "failed"} (${result.id})`)
      }
      run("xcrun", ["stapler", "staple", dmg])
      run("spctl", [
        "--assess",
        "--type",
        "open",
        "--context",
        "context:primary-signature",
        "--verbose=2",
        dmg,
      ])
    }
  }
}

console.log(
  `\n${app}\n${zip}\n${dmg}\ncontrol plane: ${backend ?? "production (api.nport.link)"}\nupdates: ${channel ? `channel ${channel}` : "off"}\nsigned: ${signed}`,
)
