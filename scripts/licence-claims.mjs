#!/usr/bin/env node
/**
 * Proves the product makes **no** "MIT / open source" claim anywhere a user can read (ADR-0068).
 *
 * ## It changed direction when DEC-6 was answered
 *
 * This used to hold an *inventory* of the eight places NPort told a user it was MIT-licensed and open
 * source, so that whoever answered DEC-6 could work through them. The owner answered it on 2026-08-17:
 * NPort is not open source, `LICENSE` is all-rights-reserved, and every one of those claims is now
 * false. So the inventory is empty and the check is the simpler, stronger one — **no claim, anywhere**.
 *
 * The scanning half below is unchanged and is what carries the value now: everything a user can read
 * is walked, and any hit fails. Keeping the machinery rather than deleting it is the point — the risk
 * after a relicence is not the claims that were removed, it is the next one somebody writes by habit.
 *
 * ## Why this exists
 *
 * `docs/TASKS.md` DEC-6 is the owner's decision about relicensing, and it carries a table of every
 * place the product tells a user it is MIT-licensed and open source. That table is what somebody will
 * work through the day the decision lands — so a claim missing from it is a claim that keeps shipping
 * after the answer says it should not.
 *
 * The table was written from a docs sweep and undercounted (defect 81): it said "seven places",
 * listed six rows, and named one claim per file where two of those files carry two each. The two it
 * missed are the two with the longest reach — `SITE_DESCRIPTION`, which is the meta description on
 * every page *and* the OpenGraph card, and the "What is NPort?" FAQ answer, which is rendered as
 * prose *and* emitted as `FAQPage` JSON-LD. Editing only the named rows would have left the site
 * describing itself as open source to every crawler that reads it.
 *
 * ## What it checks, in both directions
 *
 * **Every claim below still exists where it says it does.** A claim that moved, was reworded, or was
 * removed makes the inventory wrong, and a wrong inventory is worse than none — it reads as a
 * completed sweep. This half is also the only one that can see a *translated* claim: an English
 * regex walks straight past `mã nguồn mở` and `código abierto`. Settings carried exactly that pair
 * until defect 82 replaced its invented title with the mockup's, which is why the list is shorter
 * than the one DEC-6's table was first corrected to — three claims left with one string.
 *
 * **No file outside the inventory makes one.** Everything a user can read is scanned; a hit in a file
 * this list does not know about fails, because that is exactly how the list went stale the first time.
 * It has now caught a *comment* quoting a claim twice — in the old site's i18n module explaining a
 * removal (defect 82) and its hero component explaining an unbuilt control (defect 90). Neither was a claim and both read as one, so
 * the rule that falls out is: **describe the copy, do not quote it.** Keeping comments in the scan is
 * deliberate — a claim that migrates into one is still shipped to anybody reading the source.
 *
 * It says nothing about whether the claims are *true* — `LICENSE` still says MIT and DEC-6 is
 * unanswered, so today they are. This guards the list, not the licence.
 *
 * ## Not covered here, deliberately
 *
 * The `license` field in every `package.json` and `Cargo.toml`. Those are the
 * `LICENSE` file restated in machine-readable form rather than prose written for a reader, they
 * change mechanically when it does, and `cargo deny` already reads them. DEC-6's table names them as
 * one row so the owner knows npm and crates.io publish them (PKG-2, PKG-3).
 *
 * Run by `pnpm licence:check`, and by `ci.yml`.
 */

import { execFileSync } from "node:child_process"
import { readdirSync, readFileSync, statSync } from "node:fs"
import { dirname, join, relative } from "node:path"
import { fileURLToPath } from "node:url"

const ROOT = join(dirname(fileURLToPath(import.meta.url)), "..")

/**
 * Every claim, verbatim, with what makes it reach a user. Keep it in sync with DEC-6's table — that
 * is the copy a human reads, this is the copy a machine checks, and documentation rule 3 is why the
 * reasons live there and the strings live here.
 */
/**
 * **Empty since ADR-0068, and deliberately kept rather than deleted.**
 *
 * Every entry that was here named a place the product claimed to be MIT-licensed or open source. All
 * eight are gone. The shape stays so that a *deliberate* future claim — a page explaining the licence,
 * say — has somewhere to be declared instead of being written into the scan's exemption list, which is
 * how an inventory rots.
 */
const CLAIMS = {}

/** English only, and the inventory above is what covers the other two languages. */
const CLAIM_PATTERN = /\bMIT\b|open[-\s]?source/i

/** Everything a user can read. Tests are excluded: asserting a claim is not making one. */
const SCANNED = [
  "apps/gateway/src",
  "apps/node/src",
  "apps/registry/src",
  "apps/updater/src",
  "apps/cli/src",
  "crates/core/src",
  "crates/protocol/src",
  "crates/contract/src",
  "packages/contract/src",
  "packages/worker-kit/src",
]
const EXTENSIONS = [".ts", ".tsx", ".rs", ".mdx"]

/**
 * The Markdown a reader takes as a statement of current fact.
 *
 * **`SCANNED` covers `src` trees and `.mdx`, so not one `.md` file was checked by anything.** That is
 * how `README.md`'s *"Free & open source ngrok alternative"* and `docs/CONTRIBUTING.md`'s *"NPort is
 * MIT-licensed"* both outlived ADR-0068's sweep: neither is a source file and neither is a manifest, so
 * both halves of this script reported success while missing the two most-read files in the repository.
 * The front page is a worse place to be wrong about a licence than any string this already guarded.
 *
 * **An exclusion list, not an inclusion list.** A doc written tomorrow is scanned without anyone
 * remembering to add it, which is the risk this file's header names — *"the next one somebody writes by
 * habit"*. An inclusion list would have to be maintained, and a list nobody maintains is how the
 * original inventory rotted (defect 81).
 */
const DOCS_EXEMPT = new Set([
  // Append-only records. ADR-0068 *is* the withdrawal, DEC-6 is the decision behind it, and the defect
  // log quotes the claims it removed — naming a licence you revoked is the point of all three, so a
  // scan here would demand they stop saying what happened.
  "docs/DECISIONS.md",
  "docs/ROADMAP.md",
  "docs/TASKS.md",
  "docs/PENDING_TASKS.md",
])

/** Two whole classes, for reasons that are about the file's job rather than its contents. */
function exemptDoc(file) {
  // Instructions to whoever is working the repo, not prose shipped to a user — and the root file
  // asserts the *negation*, "not open source (ADR-0068)", which is the sentence we want kept.
  if (file === "CLAUDE.md" || file.endsWith("/CLAUDE.md")) return true
  return DOCS_EXEMPT.has(file)
}

function* walk(directory) {
  for (const entry of readdirSync(directory)) {
    const path = join(directory, entry)
    if (statSync(path).isDirectory()) {
      yield* walk(path)
    } else if (EXTENSIONS.some((extension) => entry.endsWith(extension))) {
      if (!/\.(test|spec)\.[tj]sx?$/.test(entry)) yield path
    }
  }
}

let problems = 0

/**
 * The file with its comment lines dropped, because a claim is what the product *says*, not what a
 * comment says about it. Caught on its first real use: removing Settings' open-source line left a
 * comment behind explaining the removal and quoting the old string, and a plain `includes` read that
 * as the claim still being there (defect 82). A heuristic — `//`, `*`, `/*` at the start of a
 * trimmed line — which is enough for the six files listed above and wrong for a claim that shares a
 * line with a trailing comment. The scan half deliberately keeps comments, so a claim moved into one
 * still surfaces there.
 */
function withoutComments(contents) {
  return contents
    .split("\n")
    .filter((line) => !/^\s*(\/\/|\*|\/\*)/.test(line))
    .join("\n")
}

for (const [file, claims] of Object.entries(CLAIMS)) {
  const contents = withoutComments(readFileSync(join(ROOT, file), "utf8"))
  for (const [text, where] of claims) {
    if (!contents.includes(text)) {
      console.error(
        `  ${file}: DEC-6 lists a claim that is no longer there — ${where}\n` +
          `    expected: ${text}\n` +
          "    If it moved or was reworded, update this script and DEC-6's table together.",
      )
      problems += 1
    }
  }
}

for (const directory of SCANNED) {
  for (const path of walk(join(ROOT, directory))) {
    const file = relative(ROOT, path).replaceAll("\\", "/")
    if (file in CLAIMS) continue
    const lines = readFileSync(path, "utf8").split("\n")
    for (const [index, line] of lines.entries()) {
      if (CLAIM_PATTERN.test(line)) {
        console.error(
          `  ${file}:${index + 1} says NPort is MIT or open source, and ADR-0068 says it is` +
            ` neither:\n    ${line.trim()}\n` +
            "    Reword it. If this is a comment *about* the old claim rather than the claim itself," +
            " describe it instead of quoting it, because this" +
            " check cannot tell a quotation from an assertion.",
        )
        problems += 1
      }
    }
  }
}

const docs = execFileSync("git", ["ls-files", "*.md"], { cwd: ROOT, encoding: "utf8" })
  .split("\n")
  .filter(Boolean)
  .filter((file) => !exemptDoc(file))

for (const file of docs) {
  const lines = readFileSync(join(ROOT, file), "utf8").split("\n")
  for (const [index, line] of lines.entries()) {
    if (CLAIM_PATTERN.test(line)) {
      console.error(
        `  ${file}:${index + 1} says NPort is MIT or open source, and ADR-0068 says it is neither:\n` +
          `    ${line.trim()}\n` +
          "    Reword it. If the file's job is to record the withdrawal rather than to state current" +
          " fact, it belongs in DOCS_EXEMPT with a reason, not reworded.",
      )
      problems += 1
    }
  }
}

/**
 * DEC-6's sixth row: the manifests that publish `license: "MIT"` to npm and crates.io.
 *
 * **`SCANNED` covers `src` directories, so this row was checked by nothing** (defect 153) — while
 * the line printed on success said "all N ... are where DEC-6 says they are", which reads as the
 * whole table. It is the row with the widest reach: machine-readable metadata that PKG-2 and PKG-3
 * publish to two registries, where a human never re-reads it.
 *
 * The table also *names a number*, and a typed count is defect 38's shape — so the count is taken
 * from the tree and compared against the word in the row. A package added without touching that row
 * fails here rather than quietly making the row understate the work DEC-6 implies.
 */
function manifestClaims() {
  const files = execFileSync("git", ["ls-files", "*package.json", "*Cargo.toml", "Cargo.toml"], {
    cwd: ROOT,
    encoding: "utf8",
  })
    .split("\n")
    .filter(Boolean)

  // **Inheritance is resolved, not assumed** (ADR-0068). This counted `license.workspace = true` as
  // an MIT claim outright, which was true only while the workspace said MIT. It now says
  // `LicenseRef-Apache-2.0-with-Commons-Clause` (ADR-0078), so a member that inherits is inheriting
  // *that*.
  const workspaceClaimsMit = /^license\s*=\s*"MIT"/m.test(
    readFileSync(join(ROOT, "Cargo.toml"), "utf8"),
  )

  return files.filter((file) => {
    const body = readFileSync(join(ROOT, file), "utf8")
    return (
      /"license"\s*:\s*"MIT"/.test(body) ||
      /^license\s*=\s*"MIT"/m.test(body) ||
      (workspaceClaimsMit && /^license\.workspace\s*=\s*true/m.test(body))
    )
  })
}

const manifests = manifestClaims()

/**
 * **No manifest may declare MIT** (ADR-0068).
 *
 * This used to read a count out of DEC-6's table in `docs/TASKS.md` and hold the tree equal to it,
 * because the table was the worklist for a decision nobody had made yet. The decision is made: NPort
 * is not open source: `LICENSE` is Apache-2.0 with the Commons Clause (ADR-0078), every `package.json`
 * says `SEE LICENSE IN LICENSE` and the Cargo workspace `LicenseRef-Apache-2.0-with-Commons-Clause`. So the assertion is no longer a
 * count to keep in step — it is zero, and a number nobody has to maintain cannot go stale.
 */
if (manifests.length > 0) {
  console.error(
    `\nlicence-claims: ${manifests.length} manifest(s) still declare MIT, which ADR-0068 says none may:\n` +
      manifests.map((file) => `  ${file}`).join("\n") +
      "\n\nNPort is not open source. Use SEE LICENSE IN LICENSE in a package.json and" +
      " LicenseRef-Apache-2.0-with-Commons-Clause in a Cargo.toml.\n",
  )
  problems += 1
}

if (problems > 0) {
  console.error(
    `\nlicence-claims: ${problems} problem(s). NPort is not open source (ADR-0068), so a claim that` +
      " it is would be shipped to users as a false statement about their rights.\n",
  )
  process.exit(1)
}

const scanned = SCANNED.length
console.log(
  `licence-claims: no MIT or open-source claim in ${scanned} scanned source trees or ${docs.length}` +
    " Markdown files, and no manifest declares one (ADR-0068)\n",
)
