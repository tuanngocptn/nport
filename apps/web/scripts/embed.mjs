/**
 * Builds the desktop app for the browser into `public/embed/`, which `<LiveDemo>` frames (ADR-0084).
 *
 *   pnpm --filter @nport/web embed      # `build` runs it first; run it once before `pnpm dev:web`
 *
 * The same `apps/desktop` binary, compiled to `wasm32` on the `Fake` backend, so what a visitor
 * clicks is the app at this commit. Nothing here is committed (`apps/web/CLAUDE.md`, Gotchas).
 *
 * **It fails rather than skips** when Rust is missing: a deploy without the demo would ship the
 * section as an empty rounded rectangle, which is how the Tauri version first broke.
 */
import { execFileSync } from "node:child_process"
import { mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs"
import { dirname, join } from "node:path"
import { fileURLToPath } from "node:url"

const ROOT = join(dirname(fileURLToPath(import.meta.url)), "..", "..", "..")
const OUT = join(ROOT, "apps", "web", "public", "embed")
const TARGET = "wasm32-unknown-unknown"

// `strip = "symbols"` (the release profile) drops the section wasm-bindgen reads the module's
// features from; `debuginfo` keeps it and still sheds the bulk.
const env = { ...process.env, CARGO_PROFILE_RELEASE_STRIP: "debuginfo" }
const run = (cmd, args) => execFileSync(cmd, args, { cwd: ROOT, env, stdio: "inherit" })
const output = (cmd, args) => {
  try {
    return execFileSync(cmd, args, { cwd: ROOT, encoding: "utf8" })
  } catch {
    return ""
  }
}

// The CLI must match the `wasm-bindgen` crate in Cargo.lock exactly, or its output does not load.
const lock = readFileSync(join(ROOT, "Cargo.lock"), "utf8")
const version = lock.match(/name = "wasm-bindgen"\nversion = "([^"]+)"/)?.[1]
if (!version) throw new Error("wasm-bindgen is not in Cargo.lock")

run("rustup", ["target", "add", TARGET])
if (!output("wasm-bindgen", ["--version"]).includes(version)) {
  run("cargo", ["install", "wasm-bindgen-cli", "--version", version, "--locked"])
}
run("cargo", ["build", "-p", "nport-desktop", "--release", "--target", TARGET])

rmSync(OUT, { recursive: true, force: true })
mkdirSync(OUT, { recursive: true })
run("wasm-bindgen", [
  join(ROOT, "target", TARGET, "release", "nport-desktop.wasm"),
  "--out-dir",
  OUT,
  "--out-name",
  "app",
  "--target",
  "web",
  "--no-typescript",
])

// The app paints every pixel itself; the page only gives it a canvas the size of the frame.
writeFileSync(
  join(OUT, "index.html"),
  `<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<meta name="robots" content="noindex">
<title>NPort desktop app demo</title>
<style>
html, body { margin: 0; height: 100%; overflow: hidden; background: #000; }
canvas { display: block; width: 100%; height: 100%; outline: none; }
</style>
</head>
<body>
<canvas id="nport"></canvas>
<script>
// eframe focuses the app on startup, which pulls focus off the page framing it: an open menu there
// closes and the page's keys go into the demo. So focus() does nothing until the visitor reaches in.
const focus = HTMLElement.prototype.focus
HTMLElement.prototype.focus = () => {}
const give = () => { HTMLElement.prototype.focus = focus }
addEventListener("pointerdown", give, { capture: true, once: true })
addEventListener("focusin", give, { capture: true, once: true })
</script>
<script type="module">import init from "/embed/app.js"; init()</script>
</body>
</html>
`,
)
