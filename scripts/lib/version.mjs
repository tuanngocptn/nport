/**
 * The release version arithmetic, as pure functions.
 *
 * Candidates are **pre-releases**, not build metadata — `3.0.0-rc.1`, not `3.0.0+1`. The difference is
 * not cosmetic: semver ignores everything after a `+` when comparing, so `3.0.0+1`, `3.0.0+2` and
 * `3.0.0` are one version to every tool that sorts them. This repository already depends on the
 * pre-release rule in the other direction — `MIN_CLIENT_VERSION` is `3.0.0` and `3.0.0-dev` is
 * deliberately below it, which is what keeps a dev client out of production
 * (`packages/worker-kit/src/version.ts`). Candidates inherit that for free: every `rc` is refused by a
 * floor the clean release passes.
 *
 * `+metadata` would also have been rejected by crates.io and mangled by npm, and Windows MSI
 * packaging needs a plain numeric triple — so the tag, `Cargo.toml` and any installer manifest can all
 * carry the same string only because that string is a pre-release.
 */

/**
 * **The official semver 2.0.0 regex, verbatim from semver.org.**
 *
 * `parse` below is deliberately looser — it accepts `[0-9A-Za-z.-]+` as a pre-release without
 * enforcing §9's rule that a *numeric* identifier carries no leading zero. That looseness is what let
 * `3.0.0-test.0123456` through: a valid-looking string that `semver.valid()`, crates.io and npm all
 * reject. Kept as a separate constant rather than folded into `parse`, because `parse` reads versions
 * this repository already wrote and this validates versions it is about to invent — the second is
 * where the standard has to be exact.
 */
export const SEMVER_2_0_0 =
  /^(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)(?:-((?:0|[1-9]\d*|\d*[a-zA-Z-][0-9a-zA-Z-]*)(?:\.(?:0|[1-9]\d*|\d*[a-zA-Z-][0-9a-zA-Z-]*))*))?(?:\+([0-9a-zA-Z-]+(?:\.[0-9a-zA-Z-]+)*))?$/

/** `3.0.0-rc.2` → `{ major: 3, minor: 0, patch: 0, pre: "rc.2" }`. */
export function parse(version) {
  const match = /^(\d+)\.(\d+)\.(\d+)(?:-([0-9A-Za-z.-]+))?$/.exec(version.trim())
  if (!match) throw new Error(`not a version this repository uses: ${version}`)
  const [, major, minor, patch, pre] = match
  return {
    major: Number(major),
    minor: Number(minor),
    patch: Number(patch),
    pre,
  }
}

export function format({ major, minor, patch, pre }) {
  return `${major}.${minor}.${patch}${pre ? `-${pre}` : ""}`
}

/**
 * Has anything ever been released?
 *
 * `-dev` is the workspace's standing pre-release, not a candidate: it means "3.0.0 has not happened
 * yet". While that is true every bump lands on `3.0.0-rc.1`, because the owner chose that the first
 * release of any kind is 3.0.0 rather than a version past it — pressing `major` on a tree that has
 * never shipped should not produce 4.0.0.
 */
function neverReleased(current) {
  return current.pre === "dev"
}

/** A staging snapshot, `test.<hash>` — a picture of one commit, never a step in a version line. */
function isSnapshot(current) {
  return /^test\./.test(current.pre ?? "")
}

/** The candidate number in `rc.N`, or 0 for anything that is not a candidate. */
function candidateNumber(current) {
  const match = /^rc\.(\d+)$/.exec(current.pre ?? "")
  return match ? Number(match[1]) : 0
}

/**
 * The next version, given what the tree says now and which button was pressed.
 *
 * `next-build` is the common case and the default: it advances the candidate on the line already in
 * progress. The three bumps start a new line at `rc.1`. `release` drops the candidate suffix, which
 * is the only way a clean version is ever produced.
 */
export function next(currentVersion, mode, hash) {
  const current = parse(currentVersion)

  // **A staging snapshot of whatever is on `main` right now, named after the commit it came from.**
  //
  // The other five modes answer *"what is the next version in the line?"*. This one answers a
  // different question — *"what is on staging, exactly?"* — and the commit hash is the answer,
  // because a snapshot is not a step in any line and nothing is ever promoted from one.
  //
  // It takes the **core triple** and ignores any candidate suffix, so `3.0.0-dev` and `3.0.0-rc.3`
  // both snapshot as `3.0.0-test.<hash>`. Snapshotting an rc as `3.0.0-rc.3-test…` would read as a
  // candidate of a candidate, which is not a thing.
  //
  // **The `g` is `git describe`'s, and without it this is invalid semver about once in 270 commits.**
  //
  // A short hash is hex, so it is all digits 3.7% of the time — and semver §9 says a *numeric*
  // identifier "MUST NOT include leading zeroes". `3.0.0-test.0123456` is therefore not a version at
  // all: `semver.valid()` rejects it, and so would crates.io and npm. Measured at 0.372% of random
  // 7-char hashes, which is one in 269 — rare enough to survive review and common enough to fire.
  //
  // §11.4.3 is the other half: numeric identifiers sort *below* alphanumeric ones, so an all-digit
  // hash would also compare by a different rule than its neighbours. Prefixing with a letter makes
  // every snapshot alphanumeric, so one rule applies to all of them.
  //
  // `g` rather than any other letter because `git describe` already emits exactly this shape —
  // `v1.2.3-4-gabc1234` — so `gb3a660f` reads as "git commit b3a660f" to anyone who has seen a
  // describe string, which is everyone this output is for.
  //
  // **Ordering, now that it is one rule.** A pre-release sorts below its release, so a snapshot fails
  // a `MIN_CLIENT_VERSION` floor of `3.0.0` exactly as a candidate does — the property ADR-0060 chose
  // pre-releases over `+build` metadata to get. What is still true and still a wart: snapshots do not
  // order by *time*, and `test` sorts above `rc` because `r` < `t`. Neither matters for the floor,
  // which is what the ordering is load-bearing for.
  if (mode === "test") {
    if (!hash) throw new Error("a snapshot is named after a commit, so --hash is required")
    const short = String(hash).trim().toLowerCase()
    // Refuse anything that is not a hash rather than tagging something unusable.
    if (!/^[0-9a-f]{7,40}$/.test(short)) {
      throw new Error(`expected a git commit hash, got ${JSON.stringify(hash)}`)
    }
    return format({
      major: current.major,
      minor: current.minor,
      patch: current.patch,
      pre: `test.g${short.slice(0, 7)}`,
    })
  }

  if (mode === "release") {
    if (!current.pre) {
      throw new Error(`${currentVersion} is already a release; there is no candidate to promote`)
    }
    if (neverReleased(current) || isSnapshot(current)) {
      // `3.0.0-dev` straight to `3.0.0` would ship a version no candidate ever tested — and a
      // snapshot is the same hole wearing a hash: `3.0.0-test.abc1234` is a picture of one commit,
      // not a candidate anybody signed off. Defensive rather than reachable, because a snapshot
      // never lands on `main` — but `candidateNumber` reads `test.abc1234` as 0, so without this the
      // two silently differ in how they fail.
      throw new Error(
        `${currentVersion} has no candidate yet — run a staging build first, then release it`,
      )
    }
    return format({ ...current, pre: undefined })
  }

  if (mode === "next-build") {
    if (!current.pre) {
      // Refusing is the honest answer. Guessing `patch` here would silently start a new version line
      // from a button whose label says it does not.
      throw new Error(
        `${currentVersion} is a release, so there is no candidate to advance — choose patch, minor or major`,
      )
    }
    if (neverReleased(current)) return "3.0.0-rc.1"
    return format({ ...current, pre: `rc.${candidateNumber(current) + 1}` })
  }

  if (neverReleased(current)) return "3.0.0-rc.1"

  // A bump always starts at candidate 1, and always from the *core* triple — so bumping while
  // `3.1.0-rc.4` is in progress gives `3.1.1-rc.1`, not `3.1.2-rc.1`. The candidate is not a release,
  // so it does not consume the number it is a candidate for.
  const base = { major: current.major, minor: current.minor, patch: current.patch }
  if (mode === "patch") return format({ ...base, patch: base.patch + 1, pre: "rc.1" })
  if (mode === "minor") return format({ ...base, minor: base.minor + 1, patch: 0, pre: "rc.1" })
  if (mode === "major") {
    return format({ major: base.major + 1, minor: 0, patch: 0, pre: "rc.1" })
  }

  throw new Error(`unknown mode: ${mode}`)
}

/**
 * The cases this has to get right, asserted by `next-version.mjs --selftest`.
 *
 * A table rather than a test file because `scripts/` is outside the pnpm workspace and therefore
 * outside `turbo run test` — a `*.test.mjs` here would run nowhere. The selftest runs in CI beside
 * `deploy:check` and `licence:check`, which is the same shape every other assertion in this directory
 * takes.
 */
export const CASES = [
  // Nothing released yet: every button lands on 3.0.0-rc.1.
  ["3.0.0-dev", "next-build", "3.0.0-rc.1"],
  ["3.0.0-dev", "patch", "3.0.0-rc.1"],
  ["3.0.0-dev", "minor", "3.0.0-rc.1"],
  ["3.0.0-dev", "major", "3.0.0-rc.1"],

  // Iterating on a candidate line.
  ["3.0.0-rc.1", "next-build", "3.0.0-rc.2"],
  ["3.0.0-rc.9", "next-build", "3.0.0-rc.10"],

  // Cutting the release, then starting the next line.
  ["3.0.0-rc.7", "release", "3.0.0"],
  ["3.0.0", "patch", "3.0.1-rc.1"],
  ["3.0.0", "minor", "3.1.0-rc.1"],
  ["3.0.0", "major", "4.0.0-rc.1"],

  // A bump mid-candidate takes the core triple, not the candidate's number.
  ["3.1.0-rc.4", "patch", "3.1.1-rc.1"],
  ["3.1.0-rc.4", "minor", "3.2.0-rc.1"],
  ["3.1.0-rc.4", "major", "4.0.0-rc.1"],

  // Staging snapshots. The core triple is kept and any candidate suffix dropped, so what is on
  // staging is named after the commit rather than after a line it is not part of. Fourth element is
  // the hash.
  ["3.0.0-dev", "test", "3.0.0-test.ga1b2c3d", "a1b2c3d"],
  ["3.0.0-rc.3", "test", "3.0.0-test.ga1b2c3d", "a1b2c3d"],
  ["3.0.0", "test", "3.0.0-test.ga1b2c3d", "a1b2c3d"],
  // A full-length hash is truncated to seven, so the tag matches what `git log --oneline` shows.
  ["3.0.0-dev", "test", "3.0.0-test.ga1b2c3d", "a1b2c3d4e5f6789012345678901234567890abcd"],

  // Refusals, each because guessing would be worse than stopping.
  ["3.0.0", "next-build", Error],
  ["3.0.0", "release", Error],
  ["3.0.0-dev", "release", Error],
  ["not.a.version", "patch", Error],
  // A snapshot has no name without a commit, and must not invent one.
  ["3.0.0-dev", "test", Error],
  ["3.0.0-dev", "test", Error, "nonsense"],
  // **A snapshot is not a candidate**, so it cannot be promoted to a release. Unreachable in
  // practice — a snapshot never lands on `main` — but the two failure paths differ without the
  // guard, since `candidateNumber` reads `test.a1b2c3d` as 0 and would yield a clean `3.0.0`.
  ["3.0.0-test.ga1b2c3d", "release", Error],
  // The two shapes that were invalid or oddly-ordered before the `g` prefix, pinned as the reason
  // it exists: an all-digit hash, and one with a leading zero.
  ["3.0.0-dev", "test", "3.0.0-test.g1234567", "1234567"],
  ["3.0.0-dev", "test", "3.0.0-test.g0123456", "0123456"],
]
