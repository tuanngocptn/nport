/**
 * Prints every no-network path `nport` can take, in every language it ships, so someone can read it.
 *
 *   pnpm cli:output
 *
 * ## Why this exists
 *
 * Both of the old UIs had a screenshot script and each found defects on its first run (defects 102,
 * 103, 117, 118, 128, 129 for the desktop app; 124–127 for the site). The CLI is the third user-facing surface and had nothing: **defect 130 was found by typing
 * `nport --lang vi` by hand**, and it was the most common thing anybody types — `nport` with no port,
 * printing English in all three languages.
 *
 * **`pnpm smoke` drives this binary and could not have caught it.** It asserts named strings on the
 * paths it exercises, so a sentence nobody thought to assert is invisible to it, and it never runs the
 * binary in Vietnamese or Spanish except for one config-error check. This does the opposite: it asserts
 * nothing and shows everything, which is the half a person has to do.
 *
 * ## What it does not do
 *
 * No network, so no tunnel is provisioned and none of `TunnelEvent`'s rendering appears — the
 * connection, retry and shutdown lines live behind a real edge. `pnpm smoke` is where those are
 * exercised, and `apps/cli`'s own `renders_something_for_every_variant` is what stops a variant from
 * rendering as nothing. What is here is every path a user reaches *before* anything is attempted.
 *
 * ## Reading it
 *
 * Look for a line that is identical in all three languages when it should not be. That is precisely
 * defect 130's shape, and the eye catches it in a three-column read in a way no assertion proposed in
 * advance would have.
 *
 * **`--help` and `--version` are English by construction and are shown anyway.** Clap owns that output
 * and renders it before `--lang` has been parsed at all — the same reason `nport 99999` answers in
 * English. Showing them keeps the boundary visible rather than leaving the next reader to rediscover
 * which strings this repo controls.
 */
import { spawnSync } from "node:child_process"
import { once } from "node:events"
import { mkdirSync, mkdtempSync, writeFileSync } from "node:fs"
import { createServer } from "node:net"
import { tmpdir } from "node:os"
import { dirname, join } from "node:path"
import { fileURLToPath } from "node:url"

const ROOT = join(dirname(fileURLToPath(import.meta.url)), "..")
const LANGS = ["en", "vi", "es", "vibe"]

/**
 * A home with a broken config in it, so the config-error path has something to fail on.
 *
 * **`<home>/.nport/config.toml`, not `<home>/config.toml`** — the first run of this script wrote the
 * latter, so the config was never read and the path printed `LOCAL_PORT_CLOSED` from a real connection
 * attempt instead. A harness that quietly exercises a different path than its label claims is worse
 * than no harness, and this one said "a typo in the config" while testing the port being closed.
 */
const BROKEN_HOME = mkdtempSync(join(tmpdir(), "nport-cli-output-"))
mkdirSync(join(BROKEN_HOME, ".nport"), { recursive: true })
writeFileSync(join(BROKEN_HOME, ".nport", "config.toml"), "porrt = 3000\n")

/**
 * An **empty** home, so "no port anywhere" really is nowhere.
 *
 * Without this the run picks up whatever `~/.nport/config.toml` the machine has, and on a developer's
 * laptop that is usually a working config — which turns the most interesting path in this list into no
 * output at all.
 */
const EMPTY_HOME = mkdtempSync(join(tmpdir(), "nport-cli-output-empty-"))

/**
 * A loopback listener, so the paths *after* the port probe can be reached.
 *
 * `probe_local_port` runs at the top of `Tunnel::start` and fails first when nothing is listening
 * (defect 135), so every case that wants a later error has to give it something to find. Localhost
 * only — this stays a no-network harness in the sense that matters, which is that it contacts no
 * NPort service and provisions nothing.
 */
const listener = createServer((socket) => socket.end()).listen(0)
await once(listener, "listening")
const OPEN_PORT = String(listener.address().port)

/**
 * **This list said "every no-network path" over five of them** (defect 161).
 *
 * Two were missing, and the second is why the claim mattered. `-s` with an invalid name is the most
 * likely thing a user gets wrong after the port, and it was already translated and coded — so it was
 * shown by nothing. `--backend` without a scheme was *not* right: it answered `PROVISION_FAILED`,
 * whose published action is "Retry", for a string that never left the machine. Reading the list is
 * how that was found, and the list not being complete is how it had survived.
 *
 * A path belongs here when it can be reached with no network and produces output. `nport 99999` and
 * an unknown flag are deliberately absent — both are clap's own English, which the note above
 * explains, and adding them would pad the read with output this repository does not own.
 */
const PATHS = [
  ["no port anywhere", [], EMPTY_HOME],
  ["port 0", ["0"], EMPTY_HOME],
  ["an invalid subdomain", [OPEN_PORT, "-s", "bad--"], EMPTY_HOME],
  ["a backend with no scheme", [OPEN_PORT, "--backend", "localhost:8787"], EMPTY_HOME],
  ["nothing listening", ["1", "--backend", "https://api.nport.link"], EMPTY_HOME],
  ["a typo in the config", ["3000"], BROKEN_HOME],
  ["--help", ["--help"], EMPTY_HOME],
  ["--version", ["--version"], EMPTY_HOME],
]

// Built once rather than per invocation: `cargo run` is a no-op when warm, but fifteen of them print
// fifteen compile lines the first time and bury what this is for.
const built = spawnSync("cargo", ["build", "-q", "-p", "nport"], { cwd: ROOT, stdio: "inherit" })
if (built.status !== 0) process.exit(built.status ?? 1)
const BIN = join(ROOT, "target", "debug", "nport")

for (const [label, args, home] of PATHS) {
  console.log(`\n[1m${label}[0m  ${["nport", ...args].join(" ")}`)
  for (const lang of LANGS) {
    const run = spawnSync(BIN, [...args, "--lang", lang], {
      cwd: ROOT,
      encoding: "utf8",
      env: { ...process.env, NPORT_HOME: home, NO_COLOR: "1" },
    })
    // stdout and stderr both, because which stream a line lands on is itself a contract: `--quiet`
    // exists so `URL=$(nport 3000)` works, and a usage error on stdout would break it silently.
    const out = `${run.stdout}${run.stderr}`.trimEnd()
    const shown = out === "" ? "(nothing)" : out.split("\n").join(`\n${" ".repeat(6)}`)
    console.log(`  ${lang}  ${shown}`)
  }
}

listener.close()
console.log("\ncli-output: every no-network path, in every language. Read it, do not trust it.")
