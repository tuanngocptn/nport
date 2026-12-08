#!/usr/bin/env node
/**
 * Computes the next version, and writes it into every place that carries one.
 *
 *   node scripts/next-version.mjs --mode next-build          # print it
 *   node scripts/next-version.mjs --mode minor --write       # print it and write it
 *   node scripts/next-version.mjs --selftest                 # assert the arithmetic, and the tree
 *
 * ## What carries the number
 *
 * The two lists below. `apps/cli` is the version users mean by "NPort version" — the npm
 * package, the crates.io crate, what `nport --version` prints. Every `package.json` in the workspace stays
 * `0.0.0`: private members, never published, so a number in them would be a number nobody reads and
 * everybody has to keep in step.
 *
 * ## The list has been the bug twice, and this docblock was wrong the second time
 *
 * **ADR-0060 counted two, and writing them at release time was not enough** (defect 156). The CLI
 * said `3.0.0-dev` while the (since removed) desktop app said `0.0.0`, and would have until somebody
 * pressed Release. A version written only on release is wrong for as long as no release happens, so
 * `--selftest` reads the tree on every CI run rather than trusting the first bump.
 *
 * **Then this said "three files" over five crates and three requirements** (defect 163), and the one
 * it omitted was the one that matters most: `crates/core`'s number is what `Api::new` puts in the
 * User-Agent, because `env!` is evaluated in the crate it is written in. A release would have shipped
 * a binary printing `3.0.0` and sending `3.0.0-dev`, under a production floor of `3.0.0`. The
 * carriers are data now, so the writer, the check and the count cannot disagree — and this paragraph
 * deliberately names none of them, because a prose list is the thing that keeps going stale.
 *
 * Deliberately not `cargo set-version` or `npm version`: the first needs a cargo toolchain the
 * self-hosted runner does not have, and the second would want to touch the `package.json` files this
 * repository keeps at `0.0.0` on purpose.
 */
import { readFileSync, writeFileSync } from "node:fs"
import { dirname, join } from "node:path"
import { fileURLToPath } from "node:url"

import { CASES, next, SEMVER_2_0_0 } from "./lib/version.mjs"

const ROOT = join(dirname(fileURLToPath(import.meta.url)), "..")
const CARGO = join(ROOT, "apps/cli/Cargo.toml")
const WORKSPACE = join(ROOT, "Cargo.toml")

/**
 * Every crate whose `[package] version` moves with a release.
 *
 * **`crates/core` is on this list because its number goes on the wire** (defect 163). `Api::new`
 * sets the User-Agent from `env!("CARGO_PKG_VERSION")`, which a macro evaluates in the crate it is
 * written in — so the version every server sees is `crates/core`'s, not the CLI's. It was not
 * written by anything, so a release would have shipped a binary that says `3.0.0` to the user and
 * `3.0.0-dev` on the wire, under a production floor of `3.0.0` that sorts pre-releases below it.
 *
 * `crates/xtask` is deliberately absent: a build tool, never published, never on a wire.
 */
// `crates/ui` and `apps/desktop` since the desktop updater: the app compares its own version with the
// published one, so a build that still says `-dev` would see every release as newer, forever.
const CRATES = [
  "apps/cli",
  "crates/cli",
  "crates/core",
  "crates/protocol",
  "crates/contract",
  "crates/ui",
  "apps/desktop",
]

/**
 * The internal path dependencies in `[workspace.dependencies]`.
 *
 * They pin `version` as well as `path` because `deny.toml` refuses a wildcard, so the requirement is
 * a fourth place the number lives — and one `cargo publish` checks against the package version when
 * PKG-3 flips these crates to publishable.
 */
const INTERNAL = ["nport-cli", "nport-contract", "nport-core", "nport-protocol", "nport-ui"]

/**
 * **`NODE_VERSION` in `apps/node/wrangler.jsonc`, which is what a *deployed* node calls itself.**
 *
 * Added after the first `test` deploy, which proved the gap by contradicting itself: the tag said
 * `v3.0.0-test.gb75f5c1` and `GET /v1/nodes` said `"version":"3.0.0-dev"` (defect 180). A snapshot
 * exists so that the thing running on staging can be identified, and it could not identify itself.
 *
 * **Safe to write, and that was checked rather than assumed.** `register.ts` deliberately does *not*
 * use this field for the registry's client gate — it sends `MIN_CLIENT_VERSION` there, precisely
 * because `NODE_VERSION` is free text a human sets and an unparseable value would get the node
 * refused as an unrecognised client. So nothing parses it; it is display, and display is exactly what
 * wants to be true.
 *
 * **Both occurrences**, top-level and the staging override, deliberately becoming equal. They differed
 * — `3.0.0` and `3.0.0-dev` — and the top-level was aspirational rather than meaningful, naming a
 * version that has never been released. Under the release flow one artifact is deployed to staging and
 * then promoted, so one number is the honest answer for both.
 */
const NODE_WRANGLER = join(ROOT, "apps/node/wrangler.jsonc")
const NODE_VERSION_FIELD = /("NODE_VERSION"\s*:\s*)"[^"]+"/g

/** Every `NODE_VERSION` in the node's config, or a marker when they disagree. */
function nodeVersion() {
  const source = readFileSync(NODE_WRANGLER, "utf8")
  const found = [...source.matchAll(NODE_VERSION_FIELD)].map((m) =>
    m[0].slice(m[1].length).replace(/"/g, ""),
  )
  if (found.length === 0) throw new Error(`no NODE_VERSION in ${NODE_WRANGLER}`)
  const distinct = new Set(found)
  // Reported rather than thrown, so `checkTree` prints it beside the others instead of dying first.
  return distinct.size === 1 ? found[0] : `(${found.join(" and ")})`
}

/** Anchored to a line start so a dependency's `version = "…"` cannot match. */
const CARGO_VERSION = /^version\s*=\s*"([^"]+)"/m

function read(path, pattern) {
  const match = pattern.exec(readFileSync(path, "utf8"))
  if (!match) throw new Error(`no version in ${path}`)
  return match[1]
}

const cargoVersion = (dir) => read(join(ROOT, dir, "Cargo.toml"), CARGO_VERSION)
const LOCK = join(ROOT, "Cargo.lock")
/** A member's own entry in `Cargo.lock`: left behind, it fails `Codegen drift` on every pull request. */
const lockEntry = (dir) => {
  const name = read(join(ROOT, dir, "Cargo.toml"), /^name\s*=\s*"([^"]+)"/m)
  return new RegExp(`(\\[\\[package\\]\\]\\nname = "${name}"\\nversion = )"([^"]+)"`)
}
const lockVersion = (dir) => {
  const match = lockEntry(dir).exec(readFileSync(LOCK, "utf8"))
  if (!match) throw new Error(`no ${dir} entry in ${LOCK}`)
  return match[2]
}
const internalRequirement = (name) =>
  read(WORKSPACE, new RegExp(`${name}\\s*=\\s*\\{[^}]*version\\s*=\\s*"([^"]+)"`))

/** The version the tree is on now. `apps/cli/Cargo.toml` is the single source. */
function current() {
  return read(CARGO, CARGO_VERSION)
}

/** Every place the number lives, and how to read it back out again. */
const CARRIERS = [
  ...CRATES.map((dir) => [`${dir}/Cargo.toml`, () => cargoVersion(dir)]),
  ...CRATES.map((dir) => [`Cargo.lock ${dir}`, () => lockVersion(dir)]),
  ...INTERNAL.map((name) => [
    `Cargo.toml [workspace.dependencies] ${name}`,
    () => internalRequirement(name),
  ]),
  ["apps/node/wrangler.jsonc NODE_VERSION", nodeVersion],
]

function replace(path, pattern, replacement, reader, version) {
  const source = readFileSync(path, "utf8")
  const updated = source.replace(pattern, replacement)
  writeFileSync(path, updated)
  if (reader() !== version) throw new Error(`no version field replaced in ${path}`)
}

function write(version) {
  for (const dir of CRATES) {
    replace(
      join(ROOT, dir, "Cargo.toml"),
      CARGO_VERSION,
      `version = "${version}"`,
      () => cargoVersion(dir),
      version,
    )
  }

  for (const dir of CRATES) {
    replace(LOCK, lockEntry(dir), `$1"${version}"`, () => lockVersion(dir), version)
  }

  for (const name of INTERNAL) {
    replace(
      WORKSPACE,
      new RegExp(`(${name}\\s*=\\s*\\{[^}]*version\\s*=\\s*)"[^"]+"`),
      `$1"${version}"`,
      () => internalRequirement(name),
      version,
    )
  }

  // The regex is global, so the top-level var and the staging override both move. `wrangler.jsonc`
  // carries comments, so this is text too — parsing it would drop them.
  replace(NODE_WRANGLER, NODE_VERSION_FIELD, `$1"${version}"`, nodeVersion, version)
}

/**
 * Every carrier says the same thing.
 *
 * Runs beside the arithmetic rather than in `verify-docs` because the number is this script's
 * subject: the check and the writer share one list, so adding a carrier cannot add it to only one of
 * them. **The list itself was the bug twice** — defect 156 found two of three, and 163 found that
 * "three" was five plus the workspace requirements, with the missed one being the number on the wire.
 */
function checkTree() {
  const seen = CARRIERS.map(([name, read]) => [name, read()])
  const distinct = new Set(seen.map(([, version]) => version))
  if (distinct.size === 1) {
    console.log(`next-version: ${seen.length} version carriers all say ${seen[0][1]}`)
    return
  }
  console.error("\nnext-version: the files that carry the version disagree")
  for (const [name, version] of seen) console.error(`  ${version}  ${name}`)
  console.error("")
  process.exit(1)
}

function selftest() {
  let failures = 0
  for (const [from, mode, expected, hash] of CASES) {
    let actual
    try {
      actual = next(from, mode, hash)
    } catch (error) {
      actual = Error
      if (expected !== Error) actual = `threw: ${error.message}`
    }
    if (actual !== expected) {
      failures += 1
      const want = expected === Error ? "a refusal" : expected
      const got = actual === Error ? "a refusal" : actual
      console.error(
        `  ${from} + ${mode}${hash ? ` (${hash})` : ""}  ->  expected ${want}, got ${got}`,
      )
    }
  }
  if (failures > 0) {
    console.error(`\nnext-version: ${failures} of ${CASES.length} cases wrong\n`)
    process.exit(1)
  }
  console.log(`next-version: ${CASES.length} version cases hold`)

  /**
   * **Every snapshot this can produce is valid semver 2.0.0** — the assertion defect 179 was missing.
   *
   * Exhaustive over the leading hex character, which is the one that decides it: a hash is hex, so it
   * is all-digits about 3.7% of the time, and an all-digit identifier starting `0` violates §9's
   * no-leading-zeroes rule. `3.0.0-test.0123456` shipped as a version no parser accepts, once in
   * every 269 commits, and 24 passing arithmetic cases said nothing because they only ever asserted
   * what the *string* was, never that it was legal.
   *
   * Sixteen cases and not a sampled million, because the failure is decided by one character and a
   * random sweep that happens to miss it reads as proof.
   */
  let bad = 0
  for (const lead of "0123456789abcdef") {
    for (const rest of ["123456", "abcdef", "0000000".slice(1)]) {
      const version = next("3.0.0-dev", "test", `${lead}${rest}`)
      if (!SEMVER_2_0_0.test(version)) {
        console.error(`  ${version} is not valid semver 2.0.0`)
        bad += 1
      }
    }
  }
  if (bad > 0) {
    console.error(`\nnext-version: ${bad} snapshot versions are not valid semver\n`)
    process.exit(1)
  }
  console.log("next-version: every snapshot shape is valid semver 2.0.0")
  checkTree()
}

const args = process.argv.slice(2)
if (args.includes("--selftest")) {
  selftest()
} else {
  const mode = args[args.indexOf("--mode") + 1]
  if (!args.includes("--mode") || !mode) {
    console.error(
      "usage: next-version.mjs --mode <next-build|patch|minor|major|release|test> [--hash <sha>] [--write]",
    )
    process.exit(2)
  }
  let version
  try {
    version = next(
      current(),
      mode,
      args.includes("--hash") ? args[args.indexOf("--hash") + 1] : undefined,
    )
  } catch (error) {
    // A refusal is a designed outcome here, not a crash: `next-build` on a released version and
    // `release` with no candidate both stop on purpose. A stack trace would bury the sentence that
    // says which, and it is the sentence the operator needs.
    console.error(`next-version: ${error.message}`)
    process.exit(1)
  }
  if (args.includes("--write")) write(version)
  // Bare on stdout so a workflow can capture it without parsing prose.
  process.stdout.write(`${version}\n`)
}
