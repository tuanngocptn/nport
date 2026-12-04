# Releasing

Two artifacts, two tag namespaces, **one number**. That is not self-evident, so it is written down.

| Artifact | Version | Tag | Trigger |
| --- | --- | --- | --- |
| CLI (`nport`) | `3.x.y` from `crates/cli/Cargo.toml` | `cli-v3.x.y` | tag push |
| API | `3.x.y` from `crates/cli/Cargo.toml` | `v3.x.y` | the `Release` workflow |
| Desktop app | `3.x.y` from `apps/desktop/Cargo.toml` | `desktop-v3.x.y` | `pnpm desktop:release` on the release Mac |

**Eleven places carry that number and `scripts/next-version.mjs` writes all eleven**: the `[package] version` of `crates/cli`, `crates/core`, `crates/protocol`, `crates/contract`, `crates/ui` and `apps/desktop`; the four internal requirements in the root `Cargo.toml`'s `[workspace.dependencies]`, which pin `version` as well as `path` because `deny.toml` refuses a wildcard; and `NODE_VERSION` in `apps/node/wrangler.jsonc`. `crates/xtask` stays `0.0.0` — a build tool, never published — and so does every `package.json`, all private members.

**The list has been wrong twice, and the second one mattered.** ADR-0060 named two; defect 156 found a third; defect 163 found that the set is really the whole workspace, and that the one nobody wrote — `crates/core` — is **the number that goes on the wire**. `Api::new` builds the User-Agent from `env!("CARGO_PKG_VERSION")`, and a macro is evaluated in the crate it is written in, so what every server sees is `crates/core`'s version rather than the CLI's. `--selftest` prints all eleven and fails when they disagree; `crates/core`'s own tests assert the header carries its version and that the workspace requirements match it.

The CLI version is the one users mean by "NPort version". npm `nport`, the eight `@nport/cli-*` packages, and the crates.io `nport` crate all carry the same number.

**The service is versioned too, and stopped being continuous on 2026-08-14** (ADR-0060). It shares the CLI's number and file, and its tag is the bare `v3.x.y` — distinct from the artifact namespace above, which are triggered by pushing a tag by hand. This one is the other way round: the `Release` workflow in the private repository computes the version, writes it, commits, tags, and dispatches the deploy. Nothing is deployed by pushing to `main`.

**Candidates are pre-releases.** `v3.0.0-rc.1`, `v3.0.0-rc.2`, and so on until the build is right, then the clean `v3.0.0`. Not `3.0.0+1`: semver ignores build metadata when comparing, so every candidate would tie with the release — including against `MIN_CLIENT_VERSION`, where a candidate is supposed to be refused and the release is supposed to pass.

`apps/gateway`, `apps/node` and `apps/registry` deploy on every merge to `main` that touches them. They have no version because there is only ever one live copy, and the API's compatibility surface is `/v1` (`docs/API.md`).

## CLI release

### Pre-flight

- [ ] `main` is green, including the nightly smoke run
- [ ] `protocol-canary.yml` green for the last 24 h *(Phase 3; the workflow does not exist yet)*
- [ ] `CHANGELOG.md` regenerated and read for accuracy
- [ ] `docs/PROTOCOL.md` "last verified" date refreshed if the protocol changed
- [ ] version bumped in `crates/cli/Cargo.toml`, `Cargo.lock` updated
- [ ] `MIN_CLIENT_VERSION` considered — raising it breaks old clients deliberately, so it needs its own note

### Run

Push `cli-v3.x.y`. `release-cli.yml` (Phase 3, not yet written) then:

1. Builds 8 targets — `aarch64-apple-darwin`, `x86_64-apple-darwin`, `x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu`, `x86_64-unknown-linux-musl`, `aarch64-unknown-linux-musl`, `x86_64-pc-windows-msvc`, `aarch64-pc-windows-msvc`. Native runners throughout; `cross` only for the two musl targets, because cross-linking `ring`/`quinn` is where this breaks.
2. Generates SHA-256 checksums and `actions/attest-build-provenance` attestations.
3. Creates the GitHub Release with binaries, checksums, and attestations.
4. Generates the nine `package.json` files from the single Cargo version (a `cargo xtask npm-packages` command, written with this workflow).
5. **Publishes the 8 platform packages first, then `nport`.** Order is load-bearing: if the shim goes first, `npm i -g nport` resolves optional dependencies that do not exist yet and users get a broken install in that window.
6. `cargo publish` for `nport-protocol`, `nport-core`, `nport` in dependency order.
7. Bumps the Homebrew formula and the Scoop manifest.

### Verify

On a clean machine per platform: `npm i -g nport@3.x.y` then `nport --version`, and one real tunnel. Also `npm i -g nport --ignore-scripts` — it must work, since that was v2's failure mode.

Confirm the platform package count on npm is 8, and that `nport`'s `optionalDependencies` all resolve.

### First-release-only checks

The npm shim is the highest-risk piece the first time. Verify: it resolves the right platform package; `stdio: "inherit"` passes TTY through so colours and spinners work; the exit code propagates; SIGINT and SIGTERM forward to the child so Ctrl+C tears the tunnel down; and the no-platform-package fallback prints a clear message and downloads **on first invocation, not at install** (ADR-0012).

### Rollback

npm packages cannot be unpublished after 72 h — plan on `npm deprecate` plus a fixed patch, not removal.

| Channel | Action |
| --- | --- |
| npm | `npm dist-tag add nport@<previous> latest`, then `npm deprecate nport@<bad> "<reason>, use X"` |
| crates.io | `cargo yank --version <bad>` (does not break existing lockfiles) |
| GitHub Release | mark as pre-release, edit the notes |
| Homebrew / Scoop | revert the formula/manifest commit |

Retagging `latest` on npm is the fastest and highest-impact step. Do it first.

## Desktop app

Installed copies update themselves (ADR-0082); publishing is what they update to. **Only production
is published.** Every `Release` run builds the staging app for all six targets and attaches the
archives to that run as artifacts — download them from the run's page; they are never a GitHub
Release, and they never update themselves.

To publish a production version, on the Mac that holds the Developer ID identity and the update key:

1. Once: `node scripts/desktop-release.mjs --keygen`, put the printed key in
   `crates/ui/src/update/manifest.rs`, and **back up** the Keychain item `nport-desktop-update`.
2. After the `Release` workflow tagged a released `v3.x.y` (no pre-release suffix — the script refuses
   one): `git checkout v3.x.y`, then `pnpm desktop:release`.

It packages and notarises macOS here (Apple silicon and Intel), has `desktop-build.yml` build Windows
and Linux (x86_64 and ARM) at the tag, signs all six, creates `desktop-v3.x.y`, and replaces
`latest.json` on `desktop-stable` last. Installed copies pick it up within six hours, or at their next
launch.

**Rollback** is publishing a higher version: the app never installs an older one.

## API

Merging to `main` deploys. Verification is CI plus `GET /v1/health`.

To roll back: revert the commit and let CI deploy, or `wrangler rollback` for an immediate revert to the previous deployment.

**Rolling back one of three Workers needs the deploy order in reverse** (ADR-0049). A deploy goes node and registry first, then the gateway, because Cloudflare rejects a `services` binding naming a script that does not exist. A rollback that removes a binding's target while the gateway still names it leaves the gateway answering `INTERNAL` on every forwarded path while `/v1/health` stays green — so roll the **gateway back first**, then the services behind it. Rolling back only the gateway is always safe.

**Durable Object migrations do not roll back.** A `wrangler rollback` reverts code, not schema. Any migration must be forward-compatible with the previous code, deployed in two steps: first a release that tolerates both shapes, then the one that requires the new shape. Removing a DO class is effectively irreversible — think before adding a migration tag.

## Changelog

Generated by `git-cliff` from conventional commits into a single root `CHANGELOG.md`, sectioned by artifact using the commit scope (`cli`, `api`, `protocol`). v2 kept a root changelog and a second one in `server/` that drifted apart.

`protocol` scope entries deserve prose, not just a commit subject — they are the ones users need to understand.

## v2 sunset

> **FROZEN — do not act on this section.** The owner is re-planning the track (2026-08-14); `docs/TASKS.md` § Track Z carries the freeze and what it covers. The sequence below is the previous plan, kept for reference.

v2 clients hit the legacy shim (`docs/API.md`). Retiring it is a sequence, not an event:

1. **3.0.0 ships.** Shim stays. `npm deprecate nport@"<3"` pointing at a migration note.
2. **+1 month.** Site banner and README note the sunset date, at least 3 months out.
3. **Sunset date.** The shim returns `426 CLIENT_TOO_OLD` with an upgrade URL. v2 clients stop working, having been warned.
4. **+1 month.** Remove the shim.

Publish the date once and do not move it — a sunset date that slips teaches people to ignore the next one. Watch the client-version distribution (`docs/OPERATIONS.md`) to choose the date; if a large fraction is still on 2.x, extend *before* announcing, not after.
