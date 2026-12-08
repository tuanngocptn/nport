# Releasing

Two artifacts, two tag namespaces, **one number**. That is not self-evident, so it is written down.

| Artifact | Version | Tag | Trigger |
| --- | --- | --- | --- |
| CLI (`nport`) | `3.x.y` from `apps/cli/Cargo.toml` | `cli-v3.x.y` | tag push |
| API | `3.x.y` from `apps/cli/Cargo.toml` | `v3.x.y` | the `Release` workflow |
| Desktop app | `3.x.y` from `apps/desktop/Cargo.toml` | `desktop-v3.x.y` | `pnpm desktop:release` on the release Mac |
| Operators' nodes | `NODE_VERSION` in `apps/node/wrangler.jsonc` | `node-v3.x.y` | `pnpm node:release` on the release Mac |

**Thirteen places carry that number and `scripts/next-version.mjs` writes all thirteen**: the `[package] version` of `apps/cli`, `crates/cli`, `crates/core`, `crates/protocol`, `crates/contract`, `crates/ui` and `apps/desktop`; the five internal requirements in the root `Cargo.toml`'s `[workspace.dependencies]`, which pin `version` as well as `path` because `deny.toml` refuses a wildcard; and `NODE_VERSION` in `apps/node/wrangler.jsonc`. `crates/xtask` stays `0.0.0` — a build tool, never published — and so does every `package.json`, all private members.

**The list has been wrong twice, and the second one mattered.** ADR-0060 named two; defect 156 found a third; defect 163 found that the set is really the whole workspace, and that the one nobody wrote — `crates/core` — is **the number that goes on the wire**. `Api::new` builds the User-Agent from `env!("CARGO_PKG_VERSION")`, and a macro is evaluated in the crate it is written in, so what every server sees is `crates/core`'s version rather than the CLI's. `--selftest` prints all thirteen and fails when they disagree; `crates/core`'s own tests assert the header carries its version and that the workspace requirements match it.

The CLI version is the one users mean by "NPort version". npm `nport`, the six `@nport/cli-*` packages, and the crates.io `nport` crate all carry the same number.

**The service is versioned too, and stopped being continuous on 2026-08-14** (ADR-0060). It shares the CLI's number and file, and its tag is the bare `v3.x.y` — distinct from the artifact namespace above, which are triggered by pushing a tag by hand. This one is the other way round: the `Release` workflow in the private repository computes the version, writes it, commits, tags, and dispatches the deploy. Nothing is deployed by pushing to `main`.

**Candidates are pre-releases.** `v3.0.0-rc.1`, `v3.0.0-rc.2`, and so on until the build is right, then the clean `v3.0.0`. Not `3.0.0+1`: semver ignores build metadata when comparing, so every candidate would tie with the release — including against `MIN_CLIENT_VERSION`, where a candidate is supposed to be refused and the release is supposed to pass.

`apps/gateway`, `apps/node` and `apps/registry` deploy on every merge to `main` that touches them. They have no version because there is only ever one live copy, and the API's compatibility surface is `/v1` (`docs/API.md`).

## CLI release

### Pre-flight

- [ ] `main` is green, including the nightly smoke run
- [ ] `protocol-canary.yml` green for the last 24 h *(Phase 3; the workflow does not exist yet)*
- [ ] `CHANGELOG.md` regenerated and read for accuracy
- [ ] `docs/PROTOCOL.md` "last verified" date refreshed if the protocol changed
- [ ] version written by the `Release` workflow, never by hand: `mode=next-build` gives `3.0.0-rc.N`,
      `mode=release` gives `3.0.0`. It writes all thirteen carriers and pushes the commit; push the
      `cli-v` tag on that commit. Editing `apps/cli/Cargo.toml` alone leaves `crates/core`, and so the
      User-Agent, on the old version
- [ ] `MIN_CLIENT_VERSION` considered — raising it breaks old clients deliberately, so it needs its own note

### Run

Push `cli-v3.x.y`, where `3.x.y` is what `apps/cli/Cargo.toml` already says. `release-cli.yml`
(ADR-0086) then:

1. Refuses a tag that disagrees with the manifest, or a `-dev` version.
2. Builds 6 targets on native runners: `aarch64-apple-darwin`, `x86_64-apple-darwin`,
   `x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu`, `x86_64-pc-windows-msvc`,
   `aarch64-pc-windows-msvc`. Linux builds in an Ubuntu 22.04 container on the newest runner, so the binary needs glibc 2.35 at most whatever `ubuntu-latest` is.
3. Packages each with `scripts/release/package-cli.sh`: a `.tar.gz` (`.zip` on Windows) with the
   binary at its root, plus a `.deb` for each Linux architecture.
4. Creates the GitHub Release with the archives, `SHA256SUMS`, and build-provenance attestations.
5. Publishes the npm packages from those archives (ADR-0102): the six `@nport/cli-<os>-<cpu>`, then
   `nport`. A pre-release goes to the `next` tag and stops here; a release goes to `latest`. **Only
   when the repository variable `NPM_PUBLISH` is `true`**; otherwise the job fails on purpose and the
   other channels carry on. It is off until the launch (owner, 2026-12-08): every current user
   installed v2 from npm, so npm moves them all, while the other channels have no users and ship
   first to be tried.
6. In parallel with npm: writes the formula into `tuanngocptn/homebrew-tap`, opens a winget-pkgs pull
   request, and rebuilds and uploads the apt repository.

Then, on the Mac holding the update key, at any checkout: `pnpm cli:release` (ADR-0101). It downloads
the six archives from `cli-v3.x.y`, signs each, and replaces `latest.json` on `cli-stable`. **Until it
runs, no installed `nport` hears about the release**, and a downloaded copy's `nport --update` keeps
answering that it is up to date. Run it once the winget pull request is merged, if you want winget
users told only when `winget upgrade` can deliver.

Not built yet: the two musl targets (aws-lc-rs is where musl linking bites), and `cargo publish`
(PKG-3, blocked by the licence).

### CLI channels

What each channel needs before its job can pass. Every credential below is a sensitive variable in the HCP workspace `nport-production` (ADR-0091, `docs/DEPLOYMENT.md` §4), followed by a run of it. A missing secret fails that job with a message
naming this section; the GitHub Release is already out by then, so rerun only the failed job.

| Channel | Users run | One-time setup |
| --- | --- | --- |
| GitHub Release | download from the release page | none |
| Homebrew | `brew install tuanngocptn/tap/nport` | **done 2026-12-04**: the public repository `tuanngocptn/homebrew-tap`, a write deploy key on it titled `nport release-cli`, and its private half as `HOMEBREW_TAP_DEPLOY_KEY`. To rotate, replace both |
| winget | `winget install Tuanngocptn.NPort` | the fork `tuanngocptn/winget-pkgs` (**done 2026-12-04**); `FULL_PAT` (**done 2026-12-04**), a classic token; winget needs only `public_repo` of it. **Submit the first version by hand** with `komac new Tuanngocptn.NPort` after the first release, since the job can only update a package that exists |
| npm | `npm i -g nport` | see § npm: the first release, below. `NPM_TOKEN` |
| apt | see below | `terraform apply` for production, which creates the `nport-apt` bucket and `apt.nport.link`; an R2 API token with Object Read & Write on that bucket, stored as `APT_R2_ACCESS_KEY_ID` and `APT_R2_SECRET_ACCESS_KEY`, beside production's `CLOUDFLARE_ACCOUNT_ID`. The signing key is **done 2026-12-07**, below |

The apt signing key is `NPort apt <apt@nport.link>`, ed25519, no expiry, fingerprint
`30F4B95A905ACEAC7497227595B7F898B05F5588`. It was made on 2026-12-07, replacing the never-published
`C6B6…933B` in the credential roll, in the owner's local GPG keyring, which is its backup, and stored
as `APT_GPG_PRIVATE_KEY` in `nport-production`.
Its revocation certificate is in that keyring's `openpgp-revocs.d`. To replace it:

```bash
gpg --batch --passphrase '' --quick-gen-key "NPort apt <apt@nport.link>" ed25519 sign never
gpg --armor --export-secret-keys <fingerprint>   # paste as APT_GPG_PRIVATE_KEY in HCP, then start a run
```

Users who added the old key then need the new `nport.gpg`, so replace it only if it leaks.

Installing from it, which is what the site's install page will say once the first release is out:

```bash
sudo install -d /etc/apt/keyrings
curl -fsSL https://apt.nport.link/nport.gpg | sudo tee /etc/apt/keyrings/nport.gpg >/dev/null
echo "deb [signed-by=/etc/apt/keyrings/nport.gpg] https://apt.nport.link stable main" \
  | sudo tee /etc/apt/sources.list.d/nport.list
sudo apt update && sudo apt install nport
```

### Verify

`verify-install.yml` does this on GitHub's runners: `gh workflow run verify-install.yml -f version=3.x.y`
(`-f winget=true` once the winget pull request is merged). By hand, on a clean machine per platform, install through each channel and run `nport --version`, then one
real tunnel: `brew install tuanngocptn/tap/nport` on macOS, `winget install Tuanngocptn.NPort` on
Windows once the pull request is merged, the apt lines above on Ubuntu or Debian.

npm, on each of macOS, Windows and Linux: `npm i -g nport@3.x.y`, and `npm i -g nport --ignore-scripts`,
which must work since that was v2's failure mode. `nport --update` must answer with
`npm install -g nport@latest`, not replace itself.

### First-release-only checks

The npm shim (`scripts/release/npm/nport.cjs`) is the highest-risk piece the first time. Verify: it
resolves the right platform package; `stdio: "inherit"` passes the TTY through so colours and the
spinner work; the exit code propagates; **one** Ctrl+C stops the tunnel cleanly (`nport: stopped`,
exit 0) — the shim deliberately does not forward SIGINT, because the terminal already sent it to
nport and a second one force-quits; `kill` on the shim's pid reaches nport; and with the platform
package missing it says which package and how to reinstall (ADR-0102: there is no download fallback).

All of that passed on macOS arm64 on 2026-12-07, through a local registry (verdaccio) and a real
tunnel on staging (`--backend https://gw.nport.online`, answered 200), plus `nport@2.2.0` from npm
upgraded in place to the v3 package. **Windows and Linux are not tried yet**; they are what the first
pre-release below is for.

### npm: the first release

Planned for the week of 2026-12-14, and it has to land before the v2 sunset on 2026-12-18 (§ v2
sunset). In order:

1. **Own the scope.** `@nport` already exists on npm (`registry.npmjs.org/-/org/nport/package`
   answers `{}`, an unknown scope answers 404). Log in as the account that owns `nport` and confirm
   `@nport` is that account's org. If it is someone else's, stop: the package names in
   `scripts/release/npm-packages.mjs` and the `Install::Npm` path in `crates/cli/src/update.rs` both
   change with it.
2. **A token.** A granular access token with read and write on `nport` and all of `@nport`, allowed
   to publish without 2FA, stored as `NPM_TOKEN` in `nport-production`, then start a run. npm caps
   such a token's life; note its expiry. Once all seven packages exist, trusted publishing (this
   repository, `release-cli.yml`) can replace it, configured per package on npmjs.com. v2's own
   `NPM_TOKEN` was deleted with `main-v2`'s other secrets on 2026-12-07, so this is a new one.
3. **A pre-release first:** `cli-v3.0.0-rc.1`. It would go to npm's `next` tag, so `latest` stays v2
   and nobody is moved, but nothing reaches npm before the launch while `NPM_PUBLISH` is off (owner,
   2026-12-08), so until then the shim is tried through a local registry, as on 2026-12-07. Then on a real Mac, Windows PC and Linux machine, each:
   `npm i -g nport@next`, `nport --version`, one real tunnel and a request through it, one Ctrl+C
   (`--backend https://gw.nport.online` until production answers on `gw.nport.link`),
   `nport --update`, and the same again with `--ignore-scripts`. Windows is the one that matters:
   nothing has tried the shim there.
4. **npm gets `3.0.0` on 2026-12-18, the launch, with production already up and the cut-over right
   after.** `cli-v3.0.0` went out on 2026-12-08 for the other channels, with the npm job failing
   by design. On the day: `gh variable set NPM_PUBLISH --body true`, then re-run that run's failed
   `npm` job, which goes to `latest`. The order and why: `docs/DEPLOYMENT.md` § The checklist, in order, steps 8–10. Check `npm view nport dist-tags`
   shows `latest: 3.0.0`, then `npm i -g nport@latest` over a v2 install on one machine.
5. **Production, then `pnpm cli:release`** on the release Mac, so installed copies hear about it.
6. **Then** Z-1: `npm deprecate nport@"<3" "v2 is retired. Update: npm install -g nport@latest"`.
7. **The words that still say npm means v2**, in one pull request once step 4 is done:
   - `README.md`: the "This branch is v3" section and its v2/v3 table say `npm i -g nport` installs
     v2 and point at `main-v2`; the closing paragraph says v2 is "the version on npm today"; and the
     channel list names Cargo and Scoop, neither of which ships (PKG-3, PKG-4).
   - Then check on nport.link that the download menu's npm choice and `/docs/install` both
     install v3: `npm view nport version` must say `3.0.0`. The site offers npm on all three platforms
     already (owner, 2026-12-07), so until step 4 those commands install v2.

A broken publish cannot be unpublished after 72 h: the § Rollback line for npm is the plan.

### Rollback

npm packages cannot be unpublished after 72 h — plan on `npm deprecate` plus a fixed patch, not removal.

| Channel | Action |
| --- | --- |
| npm | `npm dist-tag add nport@<previous> latest`, then `npm deprecate nport@<bad> "<reason>, use X"` |
| crates.io | `cargo yank --version <bad>` (does not break existing lockfiles) |
| GitHub Release | mark as pre-release, edit the notes |
| Homebrew | revert the formula commit in `tuanngocptn/homebrew-tap` |
| winget | close the pull request if it is open; once merged, ship a fixed version, since winget-pkgs takes removals only through its own review |
| apt | delete the bad `.deb` from `s3://nport-apt/pool`, then run `apt-repo.yml` on any release with `.deb`s: the whole pool is indexed (ADR-0113), so apt then offers the newest version left |
| self-update | publish a higher version: `nport --update` never installs an older one. Until then, leave `cli-stable` alone |

Retagging `latest` on npm is the fastest and highest-impact step. Do it first.

## Desktop app

Installed copies update themselves (ADR-0082); publishing is what they update to. **Only production
is published.** Every `Release` run builds the staging app for all six targets and attaches the
archives to that run as artifacts — download them from the run's page; they are never a GitHub
Release, and they never update themselves.

To publish a production version, on the Mac that holds the Developer ID identity and the update key:

1. Once: `node scripts/desktop-release.mjs --keygen`, put the printed key in
   `crates/core/src/update/mod.rs`, and **back up** the Keychain item `nport-update-signing`.
2. After the `Release` workflow tagged a released `v3.x.y` (no pre-release suffix — the script refuses
   one): `git checkout v3.x.y`, then `pnpm desktop:release`.

It packages and notarises macOS here (Apple silicon and Intel), has `desktop-build.yml` build Windows
and Linux (x86_64 and ARM) at the tag, signs all six, creates `desktop-v3.x.y`, and replaces
`latest.json` on `desktop-stable` last. Installed copies pick it up within six hours, or at their next
launch.

Each target also gets an installer beside its archive (ADR-0113): a notarised DMG on macOS,
`NPort-Setup-3.x.y-<target>.exe` on Windows, `nport-desktop_3.x.y_<arch>.deb` on Linux. They are
uploaded to the same release, listed as `installer` in `latest.json` for the site's download button,
and the script then starts `apt-repo.yml` to publish the `.deb`s to `apt.nport.link`. **Not before
that repository serves** (`docs/DEPLOYMENT.md` § The checklist): the package adds it to every machine
it is installed on.

**Rollback** is publishing a higher version: the app never installs an older one.

## Operators' nodes

Every operator's node installs `node-stable` by itself within five minutes (ADR-0097), so a broken
release reaches every node at once. **`pnpm node:release` will not publish one that has not proved
itself on staging** (ADR-0098), and there is no flag to skip that:

1. **Staging runs it.** Release `v3.x.y` to staging with the `Release` workflow first. The script
   refuses unless staging's registry lists a node on exactly that version, `up`.
2. **The canary installs it.** The script publishes to `node-staging`, runs `node-canary.yml`, and
   waits until the staging canary's updater (`nport-updater-canary`) has installed the new code over
   `nport-node-canary` and `nport-gateway-canary`. Only then does it replace `latest.json` on `node-stable`. If the canary does not
   update within 15 minutes, `node-stable` is left alone and the script exits non-zero.

On the release Mac, with the update key in the Keychain from the desktop step: `git checkout v3.x.y`,
then `pnpm node:release`. NPort's own staging and production never deploy an updater (ADR-0100).

**The canary, once.** Create a token in the staging account with **Workers Scripts: Edit and nothing
else**, put it in HCP as `CANARY_CF_API_TOKEN` in `nport-staging`, start a run there, then run
`node-canary.yml` with `mode=setup`. Only the canary's updater gets that token.

A release that adds a binding, a secret, a var or a Durable Object migration fails the canary the way
it would fail every operator: nodes decline it and log `release needs a manual deploy`. Run
`node-canary.yml` with `mode=setup` to redeploy the canary from that tag, publish again, and tell
operators. **Rollback** is a higher version, as for the desktop.

## API

Merging to `main` deploys. Verification is CI plus `GET /v1/health`.

To roll back: revert the commit and let CI deploy, or `wrangler rollback` for an immediate revert to the previous deployment.

**Rolling back one of three Workers needs the deploy order in reverse** (ADR-0049). A deploy goes node and registry first, then the gateway, because Cloudflare rejects a `services` binding naming a script that does not exist. A rollback that removes a binding's target while the gateway still names it leaves the gateway answering `INTERNAL` on every forwarded path while `/v1/health` stays green — so roll the **gateway back first**, then the services behind it. Rolling back only the gateway is always safe.

**Durable Object migrations do not roll back.** A `wrangler rollback` reverts code, not schema. Any migration must be forward-compatible with the previous code, deployed in two steps: first a release that tolerates both shapes, then the one that requires the new shape. Removing a DO class is effectively irreversible — think before adding a migration tag.

## Changelog

Generated by `git-cliff` from conventional commits into a single root `CHANGELOG.md`, sectioned by artifact using the commit scope (`cli`, `api`, `protocol`). v2 kept a root changelog and a second one in `server/` that drifted apart.

`protocol` scope entries deserve prose, not just a commit subject — they are the ones users need to understand.

## v2 sunset

**Re-planned by the owner on 2026-12-04: v3 ships and v2 stops on the same day, 2026-12-18.** This
replaces the earlier ≥3-months sequence. v2 users cannot be messaged directly, so the warning rides
on a v2 release:

**Prerequisite: `nport@3` on npm as `latest` by that day (PKG-2).** Every message below tells users to
run `npm install -g nport@latest`; without PKG-2 that reinstalls v2, which no longer works.

1. **nport 2.2.0** (branch `main-v2`) announces the date on every start and in `nport -v`, and from
   that day says v2 is retired. 2.1.x users reach it through their existing "new version" prompt.
2. **The date is read at runtime** from `v2-notice.json` on `main-v2`
   (`{"sunsetDate": "YYYY-MM-DD", "message": null}`), so moving it needs a commit there, not a release.
   `message` is an optional extra line for anything else v2 users must hear. **Nothing is built into
   the client**: `"sunsetDate": null` drops the date line, and a file that cannot be fetched shows nothing.
3. **The server side is the cut-over.** v3 runs on `gw.nport.link` beside v2 until then (ADR-0108);
   v2 stops the day the gateway takes over `api.nport.link` too: the
   gateway answers `POST /` and `DELETE /` with `426` and an upgrade line that every 2.x client prints
   as `Backend Error: …`, including ones that never updated (`docs/API.md` § Legacy v2 compatibility).
   **So the JSON date and the cut-over must be the same day** — move the JSON if the
   deploy moves.
   **That day, delete v2's runtime token too** (`[PRO] Nport Link`, a user token), once the gateway
   serves `api.nport.link`: `docs/DEPLOYMENT.md` § Adding production, steps 2 and 10.
4. **When 3.0.0 is on npm as `latest`:** `npm deprecate nport@"<3" "v2 is retired. Update: npm install -g nport@latest"`,
   so anyone installing an old version is warned too.
5. **Then remove the node's unreachable shim** (Z-3).

**`main-v2` is frozen and has no credentials.** Its three repository secrets, `CLOUDFLARE_API_TOKEN`,
`CLOUDFLARE_ACCOUNT_ID` and `NPM_TOKEN`, were deleted on 2026-12-07 rather than moved to HCP, because
v2 will not be deployed or published again: the owner's call, during the credential roll. Its
`deploy-server`, `deploy-website` and `release-npm` workflows therefore fail if anyone runs them, and
that is intended. Step 2 still works, because `v2-notice.json` is read from the branch and needs only a
commit. Publishing `nport@3` (PKG-2) needs its own credential: an npm trusted publisher for v3's
workflow, or `NPM_TOKEN` in `nport-production` (`infra/terraform/credentials.tf`), never a GitHub
secret.

Watch the client-version distribution (`docs/OPERATIONS.md`) before the day. If v3 slips, move the JSON
date *before* the old one passes — a date that slips repeatedly teaches people to ignore the next one.
