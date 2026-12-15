---
applies_to:
  - .github/workflows/**
  - .github/actions/**
---

# CI

**Everything runs in this repository, on GitHub-hosted runners** (ADR-0080). It is public, so the
minutes are free on all three operating systems. Before ADR-0080, CI ran in a separate repository,
`ppap`, because the code was private; `docs/DECISIONS.md` ADR-0057 and ADR-0058 have that history.

## What runs

| Workflow | Trigger | Secrets | What it does |
| --- | --- | --- | --- |
| `ci.yml` | push to `main`, every pull request, by hand | **none** | Biome, `tsc`, Vitest, `deploy:check`, `licence:check`, the version selftest; `cargo fmt`/`clippy`/`test` on Linux, macOS and Windows; `cargo-deny`; codegen drift; `verify-docs`; the site built as a release builds it (desktop demo as wasm included) and Playwright against it |
| `release.yml` | by hand, with a mode | `GITHUB_TOKEN` (contents write) | computes the version, commits and tags it, then calls `deploy.yml` and `desktop-build.yml` with the tag |
| `deploy.yml` | called by `release.yml`, or by hand | `staging` Environment | gate → terraform → node ∥ registry ∥ web → gateway (after node and registry) → verify → `Prove a tunnel` |
| `deploy-production.yml` | by hand, with a tag that already ran on staging | `production` Environment | calls `deploy.yml` for `nport.link`; the site only when `site` is on, and no `Prove a tunnel` (`docs/DEPLOYMENT.md` § Adding production) |
| `verify-install.yml` | by hand, with a released version | none | installs the CLI through Homebrew, apt (x64, ARM), on Windows (the release zip, or winget once merged) and through npm from the release packed locally (Windows x64, ARM, Linux) on clean runners, checks `--version`, then one real tunnel through the installed binary (`docs/RELEASE.md` § Verify) |
| `nightly-tunnel.yml` | 03:20 UTC, or by hand | none | a real tunnel on each OS against the deployed staging control plane, then the same binary as `nport --mcp` (`scripts/smoke-mcp.mjs`) |
| `release-cli.yml` | push of a `cli-v*` tag | `HOMEBREW_TAP_DEPLOY_KEY`, `FULL_PAT`, from Infisical (ADR-0120) | builds the CLI for six targets, creates the GitHub Release, then updates the Homebrew tap, winget and, through `apt-repo.yml`, the apt repository (ADR-0086) |
| `apt-repo.yml` | called by `release-cli.yml`; by hand, from `pnpm desktop:release` | the apt keys, from Infisical | adds a release's `.deb`s to the bucket's pool, indexes the whole pool, signs and uploads it (ADR-0113) |
| `desktop-build.yml` | called by `release.yml`; by hand, from `pnpm desktop:release` | none | builds the desktop app at a tag and uploads the archives and installers as the run's artifacts: all six targets for staging, Windows and Linux for a production release (ADR-0082, ADR-0113). Then installs each one as a user would: Windows install, upgrade and uninstall; the `.deb` on Ubuntu 22.04 and latest and Debian stable, with its apt handling; the tarball on Fedora; the DMG's contents |

A push to `main` deploys nothing. Deploying is the `Release` button (ADR-0060); `docs/DEPLOYMENT.md`
§ Releasing has the modes.

## The rule that keeps the credentials

The repository holds no secret. Every credential is in Infisical, and a job reads the ones it needs
with `scripts/ci/secrets.sh`, signing in with its own GitHub OIDC token (ADR-0120;
`docs/DEPLOYMENT.md` § Secrets has the identities and the names). Together they are the Cloudflare
account and the Terraform state, reachable from a public repository, and `permissions: id-token:
write` is what reaches them. Three things keep a stranger away from them:

1. **No workflow that holds `id-token: write` runs on `pull_request`, and none runs on
   `pull_request_target`.** `cargo xtask verify-docs` fails on either, and on any `secrets.NAME` at
   all. Infisical backs this up: each identity accepts only named subjects, none of them a pull
   request.
2. **Outside collaborators need approval to run Actions** (repository settings → Actions → General).
   That covers a first-time contributor's pull request that edits a workflow.
3. **No self-hosted runner.** On a public repository one would run a fork's pull request on our
   hardware.

If any of these is ever relaxed, rotate every credential in Infisical rather than reasoning about
whether anyone used the window — `docs/OPERATIONS.md` § Secrets has the rotation.

## Logs are public

Every run's log and artifact is world-readable — any signed-in GitHub user can download an artifact
while it is retained. That costs nothing for the source, which is public anyway, and everything for a
credential. No job uploads one: each deploy job reads its own Worker's secrets from Infisical rather
than receiving them from another job (ADR-0120). Never upload anything secret, and never `echo` one;
`scripts/ci/secrets.sh` masks every value it reads.

## Setting up a fresh copy

1. Create the `staging` and `production` Environments, and the Infisical project and identities
   (`docs/DEPLOYMENT.md` § Secrets).
2. Actions → General: require approval for all outside collaborators; default `GITHUB_TOKEN` to read.
3. Push to `main` and watch `CI` go green, then press `Release` → `test` to prove the deploy path.

## Failure modes worth recognising

| Symptom | Cause |
| --- | --- |
| Every job fails in 2–5 s with no log, *"recent account payments have failed or your spending limit needs to be increased"* | Actions billing on the account (OPS-10 in `docs/TASKS.md`). Public repositories are free, but a blocked account can still refuse jobs |
| `deploy.yml` fails at its first credential | Infisical refused the job or lacks the name; the step's error says which, and `docs/DEPLOYMENT.md` § When it fails has both |
| `Release` tags but no deploy starts | the `deploy` job's `uses: ./.github/workflows/deploy.yml` needs `secrets: inherit`; check it is still there |
| `remote: Write access to repository not granted` in `Release` | `release.yml` lost `permissions: contents: write` (defect 178) |
