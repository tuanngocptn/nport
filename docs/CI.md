---
applies_to:
  - .github/workflows/**
  - .github/actions/**
---

# CI

**CI runs in a different repository from the code.** That is the one thing to know before reading
anything else here, and it is the source of every asymmetry below.

`nport` is private, and private repositories meter GitHub Actions minutes.
`ppap` is public, and public repositories do not. So the jobs live in ppap and the code
does not: ppap holds workflow files and nothing else, checks this tree out with a read-only token, and
reports its verdict back as commit statuses. ADR-0057 has the reasoning and the alternatives that
were rejected; this document is the map.

## Why, in numbers

The block that forced this was not a runner-cost problem. Measured from the runs API on 2026-08-14:
**38 workflow runs on 08-12 and 199 on 08-13** — roughly a hundred pushes a day, from a
push-per-task working rhythm. At ~46 billed units per push that is 30–70× the Free plan's 2,000
minutes a month. Deleting every macOS and Windows job would still have left it ~20× over.

Two venues are unmetered, and the split uses both:

| Venue | Metered? | Constraint |
| --- | --- | --- |
| `ppap`, public | no — public repositories get unlimited GitHub-hosted minutes | **logs and artifacts are world-readable** |
| `panda-alpha`, `panda-beta`, self-hosted | no — self-hosted minutes are never billed | Linux X64 only, and persistent rather than ephemeral |

## What runs where

| Workflow | Repository | Runner | Trigger |
| --- | --- | --- | --- |
| `ppap/ci.yml` | **ppap** | GitHub-hosted; Rust on all three OSes | `repository_dispatch: nport-ci` |
| `ppap/nightly-tunnel.yml` | **ppap** | GitHub-hosted, 3-OS matrix | nightly 03:20 UTC |
| `ppap/deploy.yml` | **ppap** | GitHub-hosted | `repository_dispatch: nport-deploy`, from the `Release` workflow |
| `trigger-ci.yml` | this repo | **panda** | every push and pull request |

**One entry in this repository's Actions sidebar.** It was seven. `trigger-ci.yml` merged `sync-ppap.yml`
and `trigger-ppap.yml`, which always fired on the same event and were useless apart; `probe-panda.yml`
was a one-shot diagnostic, deleted once it had answered its question (§ Self-hosted notes keeps the
answer and the recipe); `smoke.yml` became a job inside `deploy.yml`; `deploy-staging.yml` merged
into `deploy.yml`, whose inputs default to staging so one file is both entry point and definition;
and then the deploy pipeline itself moved to ppap (ADR-0058).

So **the private repository now runs exactly one thing**: mirror the definitions out, and dispatch.
Everything else — tests, drift, smoke, deploys — happens in the public repository. Before adding a
second workflow here, check it cannot be a step in that one.

Three things decided that table, and they are the criteria for anything added later:

1. **Everything goes to ppap.** ADR-0057 kept anything holding a real credential here;
   **ADR-0058 overruled that** and moved the deploy pipeline too, `CLOUDFLARE_API_TOKEN`,
   `WORKER_CF_API_TOKEN` and `TF_API_TOKEN` with it. That saves nothing — the deploys were already
   unmetered on panda — and it is what the owner chose. § What is public says what it costs.
2. **What stays is what cannot move.** Only the dispatch: ppap has no way to know a commit landed
   here, so something in this repository has to tell it, and that something runs on panda.
3. **macOS and Windows were never optional.** panda is Linux; the macOS smoke leg alone billed 50
   units a night at the 10× multiplier, and `cargo-deny` is a Docker action panda cannot run.

## The staging directory

`.github/workflows/ppap/` is not executed here. **GitHub reads only the top level of
`.github/workflows/`** — a file in a subdirectory never runs, never appears in the Actions tab, and
never reports a syntax error. That is what lets the ppap workflows be authored, reviewed and linted
in this repository while running in another one.

`trigger-ci.yml` mirrors the directory with `rsync -a --delete`, stripping exactly one path segment:

```
.github/workflows/ppap/ci.yml      →   ppap's  .github/workflows/ci.yml
```

`--delete` is what makes it a mirror rather than an append: a file deleted here is deleted there.
The job commits only when `git diff --cached` is non-empty, so re-running it by hand is a no-op.

**`.github/actions/` is deliberately not mirrored.** ppap checks this tree out into
`$GITHUB_WORKSPACE`, so a workspace-relative `uses: ./.github/actions/install-capnp` resolves
against the commit under test. A synced second copy could disagree with the tree it is testing.

**Consequence worth knowing:** the mirror runs from `main` only. That costs nothing today — `main`
is the only long-lived branch — but a CI change made on a future branch would not take effect until
it merged, while the commits on that branch were already being judged by the definitions on `main`.
Keep ppap job bodies thin and put logic in `.github/actions/` composites, which *are* read at the
commit under test.

## The round trip

```
push to nport
  └─ ppap.yml  (panda)  mirror, then dispatch
       └─ POST /repos/<owner>/ppap/dispatches   event_type: nport-ci
            ├─ ppap ci.yml            → statuses  ppap / typescript, rust-cli, deny, drift,
            │                                     summary
            └─ ppap codegen-drift.yml → status    ppap / codegen-drift
```

`repository_dispatch` rather than the alternatives, for reasons that are not interchangeable:

- **Not `workflow_call`.** A reusable workflow's jobs are billed to the *calling* repository, so
  `uses: ppap/…` would spend this repository's blocked minutes and fail identically.
- **Not `workflow_dispatch`.** It would work, but `repository_dispatch` cannot be fired by a fork —
  it requires write access to ppap. That property is what keeps ppap's token out of reach of anyone
  who opens a pull request against a public repository.

**The verdict comes back as commit statuses, not checks.** `POST /check-runs` is restricted to
GitHub App installation tokens and answers a PAT with *"Only GitHub Apps may create check runs"*.
Statuses are enough: a status context can be marked required in branch protection, and
**`ppap / summary`** is the aggregate meant for that — one context rather than six to rename by hand
the day a job is renamed.

`ci.yml` seeds every context as `pending` in a job with no `needs:`, so a run that is cancelled or
never starts leaves a visible yellow. Its `report` job is `if: always()`, without which a failed run
would skip reporting and leave every status stuck on pending — which reads as *still running*, and
is worse than no status at all.

## The two tokens

Both are named `PAT_TOKEN`, and **they are different tokens with different permissions.**
That used to be forced: a fine-grained PAT is scoped to one resource owner, and the private
repository lived under a user account while ppap lived under an organisation,
so no single token could span them. **Since the transfer on 2026-08-14 both share one owner,
and one token now could.** It should still be two, for the reason the constraint used to enforce by
accident — see the asymmetry below. What changed is that this is a choice again, so it is written
down as one.

| Stored in | Scoped to | Permissions |
| --- | --- | --- |
| `nport` (private) | `ppap` | Metadata read · Contents **read/write** · Workflows **read/write** · Actions read/write |
| `ppap` (public) | `nport` | Metadata read · Contents **read** · Commit statuses **read/write** |

That asymmetry is the security story: the token that sits in a public repository is read-only on
code and write-only on statuses. **Never a classic PAT** — the private checkout needs full `repo`
scope, and that token in a public repository could push a workflow here that echoes every deploy
secret into a log.

`Workflows: read/write` is not optional on the first one. Pushing any path under
`.github/workflows/` without it fails at `git push` with a 403, *after* the commit is made, which
reads confusingly the first time.

`cargo xtask verify-docs` fails on any `secrets.*` under `.github/workflows/ppap/` that is not
`PAT_TOKEN`, because a secret named there is an instruction to store it in a public repository.

## What is public, and what that costs

Every ppap run's logs and artifacts are world-readable. Accepted deliberately (ADR-0057), and these
are the specific consequences rather than a general warning:

- A failing `clippy`, `tsc` or `vitest` run prints source spans from this tree into a public log.
- `codegen-drift`'s `git --no-pager diff` publishes a diff of the private tree on failure. That is
  the job's entire diagnostic value, so it was kept rather than reduced to `--stat`.
- `pnpm licence:check` failure output prints DEC-6's claim inventory.

**This is not an answer to DEC-6.** Relicensing is the owner's legal call and stays open; ADR-0055
says it cannot be inferred, and it cannot be inferred from a CI cost decision either.

**The Actions cache is the one channel open even when runs are green.** `Swatinem/rust-cache` stores
`target/`, which holds `.rmeta` with MIR for generic and `#[inline]` functions plus the
capnp-generated `OUT_DIR`. In a public repository a fork's pull request can read the default
branch's cache scope. The mitigation is structural rather than a setting to remember: **ppap has no
`pull_request` trigger at all**, and outside collaborators require approval, so no fork workflow
runs and the cache is never reachable. Do not add one.

## Self-hosted notes

A self-hosted runner is not the `ubuntu-latest` image, so check what is installed rather than
assuming. As of 2026-08-14 panda has git, node (nvm 22, though `.nvmrc` asks for 24 and `setup-node`
fetches it), pnpm, corepack, jq, rsync, gh and **passwordless sudo**, and has **no rustup, cargo,
capnp, Docker, terraform or pkg-config**. That is why `smoke.yml` installs rustup itself and
`install-capnp` short-circuits, and why `cargo-deny` — a Docker action — had to go to ppap.

**To re-establish this, or to tell a spending limit from a failed payment**, dispatch a throwaway
workflow with one job. There is no permanent probe: it answered its question on 2026-08-14 and was
deleted rather than left in the sidebar for a developer to wonder about.

```yaml
name: probe
on: { workflow_dispatch: }
permissions: {}
jobs:
  probe:
    runs-on: [self-hosted, panda]   # NOT the USE_SELF_HOSTED expression — see below
    steps:
      - run: |
          for t in git node pnpm corepack rustup cargo capnp jq rsync gh docker terraform; do
            command -v "$t" >/dev/null 2>&1 && echo "$t ok" || echo "$t MISSING"
          done
          sudo -n true 2>/dev/null && echo "sudo yes" || echo "sudo no"
```

If it **completes**, only GitHub-hosted runners are blocked and the private pipeline is fine. If it
**fails in 2–5 s with the billing annotation**, Actions is off account-wide, self-hosted included,
and nothing in this repository runs at all — including the mirror and the dispatch, so the trigger
would have to originate outside Actions (a repository webhook into a Worker, or a local pre-push
hook). Pin it to `[self-hosted, panda]` literally: its whole job is to answer *does a self-hosted job
start?*, and routing it through `vars.USE_SELF_HOSTED` would let it answer a different question
without saying so.

- **`vars.USE_SELF_HOSTED` is the switch.** Unset or `true` selects panda; set it to the string
  `false` in Settings → Secrets and variables → Actions → Variables and every private job returns to
  GitHub-hosted runners with no commit. It is a **variable, not an environment variable**: the `env`
  context is not available in `runs-on`, so an `env.` reference there expands to empty and every job
  silently takes the same branch.
- **Nothing on panda persists a credential between jobs.** `trigger-ci.yml` checks the public repository
  out with `persist-credentials: false` and supplies the token to the one `git push` through a
  credential helper reading an environment variable. Left at the default, `actions/checkout` stores
  that token in the workspace's git config where it outlives the job — and since it can see only
  ppap, the *next* job's checkout of this repository picks it up and fails with
  `remote: Repository not found`. That is a self-hosted-only failure: a GitHub-hosted runner is
  destroyed after each job and would never show it.
- **`CARGO_TARGET_DIR` points outside the workspace.** `actions/checkout` runs `git clean -ffdx`, so
  an in-workspace `target/` is deleted every job. It is keyed by `$RUNNER_NAME` because cargo takes
  an flock on the target directory — two runners sharing one would serialise. Set it in a step
  writing to `$GITHUB_ENV`, not in a job-level `env:`, which cannot see the `runner` context.
- **The pnpm cache is off on panda.** `cache: pnpm` round-trips a tarball to GitHub's cache service
  to reproduce a store already on local disk. It stays on for the GitHub-hosted fallback.
- **`install-capnp` short-circuits when capnp is already present.** On a persistent runner,
  re-running `apt-get` every job needs sudo and races the other runner on
  `/var/lib/dpkg/lock-frontend`.
- **`codegen-drift` asserts the tree is clean before generating.** On a reused workspace a leftover
  file would otherwise read as drift and send somebody looking for a generator bug that is not there.
- **Never register panda at organisation level.** A runner group defaulting to "all repositories"
  would expose it to ppap, and one fork pull request would then get code execution on hardware that
  holds prior checkouts of this tree, `~/.cargo`, `~/.ssh` and every later job's credentials.

## Enabling it from scratch

Four steps, all outside the tree, tracked as OPS-27 in `docs/TASKS.md`. Until they are done, **CI
runs nowhere** — which has been true since 2026-08-13 regardless.

1. ~~Give `ppap` an initial commit on `main`.~~ **Done 2026-08-14.** `actions/checkout` fails on an
   empty repository, and `repository_dispatch` only triggers workflows that exist on the default
   branch. A one-line `README.md` was what created it, and it is deliberately still one line: ppap is
   a place workflows run, not a project with a front page, and anything written there would be a
   second description of this document to keep in step.
2. Mint the two tokens above and add each as `PAT_TOKEN` to the right repository. Approve the
   one approved under the owning organisation → Settings → Personal access tokens.
   **This is the step that is actually blocking, and one token will not do.** Verified end to end on
   2026-08-14: a dispatch reached ppap and started both workflows, and every job then failed at the
   repository boundary in both directions — the sync could not push to ppap (*"Permission to
   ppap.git denied"*, while that account held admin), and ppap could not read this tree
   (*"Write access to repository not granted"*) or post a status (404). A fine-grained PAT is scoped
   to exactly one resource owner, so no single one of them can span a user account and an
   organisation.
3. Harden ppap: require approval for all outside collaborators, default `GITHUB_TOKEN` to
   read-only, disallow Actions creating pull requests, and disable Issues and Discussions — which
   removes the `issue_comment` trigger surface rather than relying on nobody adding one.
4. Dispatch `trigger-ci.yml`, then confirm ppap's Actions tab lists three workflows.

## Failure modes worth recognising

| Symptom | Cause |
| --- | --- |
| Every job fails in 2–5 s, no logs | Actions billing. Run the probe above: if it passes, only GitHub-hosted runners are blocked and the private pipeline is fine. **Confirmed still true on 2026-08-14** — `USE_SELF_HOSTED=false` was tested and refused, so that switch is not yet a working fallback |
| `remote: Permission to ppap.git denied to <user>` | **Not collaborator access — check the token's own grant first.** Both symptoms below were hit on the first real run while that account already had *admin* on ppap. A fine-grained PAT needs `Contents: read and write` plus `Workflows: read and write` on ppap **and** approval by the owning organisation; either missing gives this |
| A green `ppap` run that never pushed | **The mirror's no-op path and its success path both exit 0, which is correct and is also a trap.** A run whose log ends `ppap is already in sync — nothing to push` proves the *mirror* ran; it proves nothing about write access, because the push never executed. This cost a wrong conclusion on 2026-08-14: ppap had been seeded by hand with identical content, the diff was empty, the run went green, and the token was reported as fixed when it had never been exercised. **Read for `Pushed to ppap.` before believing a push works** |
| `gh: Resource not accessible by personal access token (HTTP 403)` on `/dispatches` | the same root cause, and the wording identifies the token type: that phrasing is specific to fine-grained PATs. `repository_dispatch` needs `Contents: read and write` on the target |
| `remote: Write access to repository not granted` on a **fetch** in ppap | ppap's token authenticates but has no `Contents: read` on `nport`. The message says *write* and the operation is a read — do not chase that; it is git's generic wording for a denied HTTPS operation |
| `gh: Not Found (HTTP 404)` posting a status to the private repo | the same token, same cause. GitHub answers 404 rather than 403 for a private repository a token cannot see, so that it does not confirm the repository exists — **a 404 here means "no access", not "wrong URL"** |
| `git push` rejected naming workflow files specifically | the ppap token has `Contents` but not `Workflows: read/write`. Note this fails *after* the commit is made, which reads confusingly |
| ppap checkout retries three times, then `The process '/usr/bin/git' failed` | ppap has no commit on `main`, so `refs/heads/main*` matches nothing (step 1 above) |
| A commit's statuses sit on `pending` forever | ppap's `report` job did not run — check it still carries `if: always()` |
| `Resource not accessible by personal access token` | the organisation-scoped token is unapproved |
| A ppap status appears on a merge commit nobody can see | something forwarded `github.sha` on a pull request instead of `head.sha` |
