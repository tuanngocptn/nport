#!/usr/bin/env node
/**
 * Copies this repository into `target/public/` and, with `--push`, publishes it as one commit on
 * `tuanngocptn/nport`'s `main` (ADR-0078).
 *
 *   node scripts/publish-public.mjs          # export and check, push nothing
 *   node scripts/publish-public.mjs --push   # …then commit and push the copy
 *
 * **Everything committed at `HEAD`, except `.github/workflows/`.** The workflows dispatch CI and
 * deploys with secrets only this repository holds; in the public copy they would run on every push
 * and fail. An uncommitted file never leaves.
 *
 * **No history goes out.** Public `main` is always one commit, force-pushed, so nothing ever committed
 * here — a file since deleted, an old config — can be read back from the public repository.
 */

import { execFileSync } from "node:child_process"
import { cpSync, mkdtempSync, readdirSync, readFileSync, rmSync } from "node:fs"
import { tmpdir } from "node:os"
import { dirname, join } from "node:path"
import { fileURLToPath } from "node:url"

const ROOT = join(dirname(fileURLToPath(import.meta.url)), "..")
const OUT = join(ROOT, "target/public")
const REMOTE = "git@github.com:tuanngocptn/nport.git"
const PRIVATE = /^\.github\/workflows\//
const SELF = "scripts/publish-public.mjs"
/** A hit on any of these in the copy stops the publish. This file is not scanned: it names them. */
const LEAKS = [/-----BEGIN [A-Z ]*PRIVATE KEY-----/, /namthuan/i, /\bit@[a-z0-9.-]+\.[a-z]+/i]

const git = (...args) => execFileSync("git", args, { cwd: ROOT, encoding: "utf8" })
const sha = git("rev-parse", "--short", "HEAD").trim()
const files = git("ls-files", "-z")
  .split("\0")
  .filter((file) => file && !PRIVATE.test(file))

rmSync(OUT, { recursive: true, force: true })
execFileSync("mkdir", ["-p", OUT])
// Through xargs, because a few hundred paths is more than one argv should carry.
execFileSync("sh", ["-c", `xargs -0 git archive --format=tar HEAD -- | tar -x -C "${OUT}"`], {
  cwd: ROOT,
  input: files.join("\0"),
})

const problems = []
const walk = (dir, rel = "") => {
  for (const entry of readdirSync(dir, { withFileTypes: true })) {
    const path = rel ? `${rel}/${entry.name}` : entry.name
    if (entry.isDirectory()) walk(join(dir, entry.name), path)
    else if (path !== SELF) {
      const body = readFileSync(join(dir, entry.name), "latin1")
      for (const leak of LEAKS) if (leak.test(body)) problems.push(`${path}: matches ${leak}`)
    }
  }
}
walk(OUT)
if (problems.length > 0) {
  console.error(
    `publish-public: refusing, ${problems.length} problem(s):\n  ${problems.join("\n  ")}`,
  )
  process.exit(1)
}
console.log(`publish-public: ${files.length} files from ${sha} in ${OUT}, no leaks found`)

if (process.argv.includes("--push")) {
  // A fresh repository, so public `main` is always exactly one commit; v2 lives on `main-v2`.
  const clone = mkdtempSync(join(tmpdir(), "nport-public-"))
  cpSync(OUT, clone, { recursive: true })
  const inClone = (...args) => execFileSync("git", args, { cwd: clone, stdio: "inherit" })
  inClone("init", "-q", "-b", "main")
  inClone("add", "-A")
  inClone("commit", "-qm", `Publish NPort (${sha})`)
  inClone("push", "-q", "--force", REMOTE, "HEAD:main")
  rmSync(clone, { recursive: true, force: true })
  console.log(`publish-public: pushed to ${REMOTE} main`)
}
