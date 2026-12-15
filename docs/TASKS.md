# Tasks

> Frontend tracks (UI, SITE, X) and frontend-only tasks were removed on 2026-12-03; their history is at nport-link `main` @ `ce13b61`.

The ordered work queue to finish v3 (ADR-0053, amending ADR-0016).

**This file says what to do and when it is done. It never says why** — that lives in
`docs/ROADMAP.md` (phases, gates, the defect log) and `docs/FEATURES.md` (the feature inventory),
and every task links to whichever one made the claim. Do not restate a reason here; documentation
rule 3.

## How to work this queue

1. Read `CLAUDE.md` first, then this file. Pick the **first unchecked task whose blockers are all
   checked**, working top to bottom.
2. Skip anything under **Blocked on the operator** — those cannot be finished by writing code, and an
   agent that tries burns an iteration discovering it again.
3. Do the whole task. Tick the box **in the same commit as the work**.
4. Every task inherits the definition of done in `CLAUDE.md`: `pnpm lint && pnpm typecheck &&
   pnpm test && cargo clippy && cargo test` pass, both codegen paths leave the tree clean,
   `cargo xtask verify-docs` passes, docs updated, an ADR for any architecture decision, conventional
   commit message. **`pnpm typecheck` was missing from both statements of this list** and is the only
   one of them that runs `tsc` — defect 140.
5. Run `pnpm smoke` after anything touching `apps/node`, `apps/gateway`, `crates/`, or
   `scripts/`. It is the only tier that executes `apps/node/src/cloudflare/dev-fake.ts`.
6. **Push to `origin` — `tuanngocptn/nport`, public, the only repository (ADR-0080).** A push to
   `main` runs `ci.yml` in this repository's Actions tab and deploys nothing; deploying is the
   `Release` button. **A red run is the next task**, ahead of anything else in this queue.
7. If a task turns out to be wrong, mis-scoped, or already done, **say so and fix this file** rather
   than doing something adjacent. A queue nobody corrects is the failure ADR-0016 predicted.

Prefix meanings: **OPS** needs a human · **DEC** needs a decision recorded as an ADR · **PKG**
release and distribution · **Z** sunset cleanup.

**Two short pages sit in front of this one, written for the owner rather than for whoever is working
the queue.** `docs/PENDING_TASKS.md` is the checklist of things only he can do — a dashboard check
and credentials sequenced last. `docs/OWNER-DECISIONS.md` is what is still
undecided, and as of 2026-08-17 that is one item. Neither restates the detail; both link here.

---

## Blocked on the operator — do not attempt

Each blocks real work. None can be unblocked by writing code.

- [x] **OPS-1 — Supply the new private remote.** Done 2026-08-12: `origin` already *is* the new
      private repository. Nothing accumulates behind it any more; rule 6 says push.
- [ ] **OPS-10 — GitHub Actions is refusing every GitHub-hosted job for billing.** **Probably moot
      since ADR-0080** — every job now runs on GitHub-hosted runners in a public repository, which
      bills nothing. Confirm on the first push there: if jobs are refused before starting with the
      payment annotation below, this is back and blocks all CI. **Skipped by the
      owner, 2026-08-17** — not fixed, not urgent. CI runs on the
      self-hosted `panda` runner today and is green, so the refusal costs nothing until somebody wants
      a GitHub-hosted job. `release.yml` and ppap both already select the runner through
      `vars.USE_SELF_HOSTED`, so the fallback exists and is simply not exercised. Raise it with OPS-7,
      when publishing needs runners this project does not own. Defect 79: run
      31672345528 on `0dff488`, all nine jobs across both workflows refused before starting —
      *"recent account payments have failed or your spending limit needs to be increased"*. Still
      exactly that message on run 31763143729, 2026-08-14. **Routed around rather than fixed**
      (ADR-0057): CI moved to the public `ppap`, which is unmetered, and everything
      holding a secret moved to the self-hosted `panda` runners, which are never billed. Clearing the
      billing is still worth doing — it is what would make a fallback to GitHub-hosted runners real for
      the one workflow left here, rather than a switch to runners that are also blocked.
      **Which of the two account states this is has been settled**: a one-job probe ran on panda on
      2026-08-14 and completed, so this is a spending limit and not a failed payment — Actions is not
      disabled account-wide and self-hosted jobs run. Re-tested the same day by setting
      `USE_SELF_HOSTED=false`: the job was refused in 5 s with the same annotation, so **the escape
      hatch back to GitHub-hosted runners does not work until this clears**. It matters less since
      ADR-0058 — only `trigger-ci.yml` runs here now. `docs/CI.md` §
      Self-hosted notes has the probe to re-run.
- [x] **OPS-27 — Enable the ppap CI split.** Done 2026-08-14; **retired by ADR-0080**, which brought
      CI back into this repository. `ppap` has its initial
      commit, `PAT_TOKEN` has the grants it needed, and a push to `main` now dispatches both
      `nport-ci` and `nport-deploy`. **Verified end to end rather than assumed**: run 31769536589 in
      ppap is green across TypeScript, Rust on all three platforms,
      cargo-deny, codegen drift and the status report. `docs/CI.md` is the map.

      Two things it took to get there, both recorded in `docs/CI.md` § Failure modes because both
      mislead. The push was refused as *"Permission to ppap.git denied"* while that
      account already held **admin** on ppap — it is the token's own grant, not collaborator access.
      And a green sync run proves nothing about write access when the mirror short-circuits on
      *"already in sync"*: the push never executes, which was read as success once.

      **The secrets are done, and this paragraph said otherwise for three days.** It read *"still
      owed by a human, and a deploy cannot run until it is"*; the `staging` Environment and all four
      of `CLOUDFLARE_API_TOKEN`, `CLOUDFLARE_ACCOUNT_ID`, `WORKER_CF_API_TOKEN` and `TF_API_TOKEN`
      have existed in **ppap** since 2026-08-14 (ADR-0058). Checked with `gh secret list --repo
      ppap --env staging` rather than believed — a sentence claiming a deploy is impossible
      is exactly the kind that stops anyone trying, so it costs a command to keep honest.

      **Still owed**: ppap hardening — approval for outside collaborators, `GITHUB_TOKEN` read-only,
      Issues and Discussions off — and marking `ppap / summary` a required status on `main`. None of
      those blocks a deploy; they are about what an outside contributor could do to one.
- [x] **OPS-2 — Workers Paid on the anchor Cloudflare account.** Done 2026-08-14. **Production is on
      Workers Paid; staging stays on the free plan and always will.** That split is the useful part,
      so it is recorded here rather than as a tick.

      **The reason was overstated when this was first written, and the owner corrected it on
      2026-08-17.** This said the free plan *"cannot carry a data plane"*, which reads as *paid is
      required before anything can work*. It is not: **the free plan does everything, and the paid
      plan is headroom for when a quota is actually reached** — *"paid account just for more quota in
      the future when we get limit"*. The 100k requests/day and 10 ms CPU are real ceilings, but
      meeting a ceiling is a thing that happens under load, not a precondition for building.
- [ ] **PUB-1 — A way to delist a node** (ADR-0076). Third parties may now list themselves; the owner
      has no tool to remove one that misbehaves beyond waiting for the sweep.
- [ ] **PUB-2 — Rewrite `docs/SELF_HOSTING.md` as an invitation** (ADR-0076): how to set `REGISTRY_URL`,
      publish the `_nport-node` TXT record and appear in `GET /v1/nodes`. **`pnpm operator` does all
      three from one `operator.toml`** (2026-12-07); still open: nobody outside has run it on a second
      account, and `registry` defaults to staging's directory until production is live.
- [x] **PUB-3 — Give `tuanngocptn/nport` what CI and deploys need** (ADR-0080). Done 2026-12-04:
      the `staging` Environment already held all four secrets and they work — `Release` → `test`
      deployed staging end to end, `Prove a tunnel` included. Outside collaborators need approval,
      `GITHUB_TOKEN` defaults to read, and `nport-server` and `nport-link/ppap` are archived.
      **Production:** the backend is live on `gw.nport.link` since 2026-12-08 as a rehearsal, through
      `deploy-production.yml` with a required reviewer; the site and the launch wait for 2026-12-18
      (`docs/DEPLOYMENT.md` § The checklist, in order).
- [ ] **OPS-3 — A second Cloudflare account** for node #2. Gate G5. **The code is not what holds
      this up**; the account and a domain on it are, and only the owner can supply them. A node
      provisions one `cfd_tunnel` and one proxied CNAME per tunnel in its own zone, and a CNAME routes
      only inside the account that owns the tunnel, so node #2 needs its own domain as well as its own
      account (ADR-0031, ADR-0052). The owner has the second account; as of 2026-08-17 he does not have
      a second domain. `docs/SELF_HOSTING.md` carries the runbook.

- [x] **OPS-4 — Announce the v2 sunset date.** 2026-12-18, chosen by the owner on 2026-12-04 and
      announced by nport 2.2.0; `docs/RELEASE.md` § v2 sunset.
- [ ] **OPS-6 — Cloudflare dashboard check** for gate G1 criterion 1, `docs/ROADMAP.md` § Phase 1.

      **Exactly what to look at, written out because the owner asked and this entry never said**
      (2026-08-17). Criterion 1 is *"the tunnel reaches `healthy` in the Cloudflare dashboard, driven
      by the Rust client alone"* — it is the one G1 criterion that cannot be checked from a terminal,
      because it asks what **Cloudflare** thinks of our connector, not what our connector thinks of
      itself.

      1. Start a tunnel and leave it running: `cargo run -p nport -- 3000 -s dashcheck`.
      2. Cloudflare dashboard → **Zero Trust** → **Networks** → **Tunnels**.
      3. Find the tunnel named for that run and read its **status column**.

      **What is being asked is one word: does it say `Healthy`?** Also worth capturing while it is
      open, because it is the same screen: the **connector count** (expect **4** — `core::supervisor`
      holds a four-connection pool) and the **colo names** beside them (expect two distinct regions,
      because the pool rotates edge addresses per index).

      `Healthy` + 4 connectors closes the criterion. **`Degraded` with 4 connectors is also worth
      reporting rather than retrying** — it would mean the edge accepts our registrations but judges
      the connector unhealthy by some measure our own instrumentation does not see, which is precisely
      the gap this criterion exists to catch and is a protocol finding, not an ops failure.
- [ ] **OPS-7 — Publishing credentials**: the npm scope (`@tuanngocptn`; `@nport` is someone else's) and `NPM_TOKEN` (stored since 2026-12-09, in Infisical since ADR-0120), a Scoop bucket, and what ADR-0086 still needs:
      the R2 token. The tap, its deploy key, the winget-pkgs fork, its token (`FULL_PAT`) and the apt
      signing key exist since 2026-12-04. `docs/RELEASE.md` § CLI channels has each one.
      Blocks the PKG track.

      **Deliberately last** (owner, 2026-08-17): *"we will check this after we finish everything and
      ready for deploying and v2 sunset"*. So the PKG track is not waiting on somebody forgetting to
      buy something — it is sequenced behind feature work on purpose, and the right time to raise it
      is when the feature work is done, not before. Nothing in PKG should be treated as
      an oversight until then.
- [x] **OPS-8 — Code-signing identities**: Apple Developer ID + notarisation, a Windows certificate.
      **Answered 2026-08-17, and the answer is "not this version" — ADR-0064.** There is no Apple
      Developer ID and no Windows certificate, because there is no budget for either: *"we don't have
      money"*. The 3.0 CLI binaries therefore ship **unsigned** on macOS and Windows. Both are revisited
      before the v2 sunset, not before the feature work is done.
---

## Decisions owed before the code they gate

Each ends in an ADR appended to `docs/DECISIONS.md`. Answer them with evidence from the tree, not
from preference — **and say plainly, in the reply that closes the task, what was decided and what it
costs, so the owner can reverse it in one message.** A decision that only exists inside an ADR
nobody was told about is one nobody agreed to. Where a task is marked *owner's call*, gather the
evidence and the options and then **stop and ask**; do not write the ADR first.

- [x] **DEC-1 — Node trust: open anonymous enrolment, or authenticated?** Answered 2026-08-12:
      authenticated, per ADR-0054. `docs/FEATURES.md` § Open questions 6 is closed and §1's struck line
      is un-struck.
- [x] **DEC-2 — Does connecting your own Cloudflare account make you a node?** Answered 2026-08-12 by
      the owner, per ADR-0055: **nobody but the owner adds a node**, and the app connects no account.
      `docs/FEATURES.md` § Open questions 4 is closed.
- [x] **DEC-6 — Relicensing, and what closing the repository means for the published docs *and the
      product*.** **Closed 2026-08-17 by the owner — ADR-0068. The MIT licence is withdrawn.**
      `LICENSE` is an all-rights-reserved notice, every `package.json` says `UNLICENSED`, the two
      Cargo manifests say `LicenseRef-NPort-Proprietary`, and none of the eight shipped strings claims
      MIT or open source any more. Free is what a user gets; open source was a statement about our
      repository.

      **One real cost, stated rather than worked around: `cargo publish` to crates.io is no longer
      possible**, because crates.io requires an OSI-approved licence. PKG-3 is blocked on that and the
      alternatives both re-open this decision. npm, Homebrew, Scoop and GitHub Releases are unaffected
      — all four distribute binaries.

      `pnpm licence:check` changed direction with it: it held an inventory of the eight claims so
      somebody could work through them, and now asserts there are none anywhere.

---

## Track REL — withdrawn

The relay data plane (REL-1 to REL-10) was built, never carried traffic, and was removed by
ADR-0077; its open tasks went with it. REL-0, the zone-derived cap (ADR-0052), stays.

---

## Track PKG — release and distribution

`docs/ROADMAP.md` § Phase 3, `docs/RELEASE.md`. All blocked by OPS-7.

- [ ] **PKG-1 — Cross-compile matrix on native runners, and GitHub Releases with provenance
      attestation.** **Written, never run** (ADR-0086): `release-cli.yml` builds six targets and
      releases them. Ran for real on `cli-v3.0.0` (2026-12-08): six targets, the release and Homebrew
      green; apt needed `apt-utils` on the runner (#92). The two musl
      targets are still open.
- [ ] **PKG-2 — The npm packages** (ADR-0012, ADR-0102). **Written and tried on staging**
      (2026-12-07): `scripts/release/npm-packages.mjs`, the shim, the `npm` job in `release-cli.yml`.
      Waits on the scope and `NPM_TOKEN` (OPS-7), then the pre-release in `docs/RELEASE.md` § npm:
      the first release, which must finish before 2026-12-18.
- [ ] **PKG-3 — `cargo publish`.** **Stopped by the relicence rather than by a missing credential**
      (ADR-0068). crates.io requires an OSI-approved licence for a public crate, and NPort is now `LicenseRef-NPort-Proprietary`. This
      is a real loss of a channel rather than a missing credential, and the two ways around it —
      publishing under a permissive licence anyway, or shipping a source-available crate — both
      re-open DEC-6. **Every other channel is unaffected**: npm, Homebrew, Scoop and GitHub Releases
      all distribute binaries, and `UNLICENSED` is npm's own token for this case.
- [ ] **PKG-4 — Homebrew tap and Scoop manifest.** The tap is live (ADR-0086): `cli-v3.0.0` wrote
      `Formula/nport.rb` on 2026-12-08. Scoop is not started.
- [ ] **PKG-8 — winget**, unsigned, portable zip (ADR-0086). 3.0.0 submitted by hand on 2026-12-08
      (microsoft/winget-pkgs#499583); the job updates it from the next release on.
- [ ] **PKG-9 — apt repository on R2** at `apt.nport.link` (ADR-0086). Live since 2026-12-08: `nport` and
      `nport-desktop` 3.0.0 both index there. Left: an install page on the site.
- [ ] **PKG-10 — Desktop installers** (ADR-0113): a notarised DMG, an Inno Setup installer, a `.deb`
      in the apt repository, the app's move-to-Applications offer and apt-owned update notice. Built
      and installed on CI for every target. Open: a real translocated launch on a downloaded DMG,
      which needs the first production release, and `apt.nport.link` serving before that release.
- [ ] **PKG-7 — Gate G3**: seven consecutive green nightly smoke runs across six OS targets before
      `3.0.0` is tagged `latest`. Blocked by PKG-1.

---

## Track Z — v2 sunset

Re-planned 2026-12-04: v3 ships and v2 stops on 2026-12-18. Sequence and the two places the date
lives: `docs/RELEASE.md` § v2 sunset.

- [ ] **Z-1 — `npm deprecate nport@"<3"`** once 3.0.0 is `latest` on npm.
- [x] **Z-2 — Answer v2 with `426`.** The gateway answers `POST /` and `DELETE /` with an upgrade
      line the 2.x CLI prints, so v2 stops the day v3 serves `api.nport.link`.
- [ ] **Z-3 — Remove the legacy shim** — `apps/node/src/routes/legacy.ts` and the `legacy` lease
      column. Unreachable since Z-2; it is the cheapest path to a tunnel in the system and has no
      proof of work, so it should not be routed again.
- [ ] **Z-4 — Gate G6 / close the phase.** `docs/ROADMAP.md` § Phase 6.

---

## Deferred — not in this queue

`docs/ROADMAP.md` § Deferred. Each needs an ADR to promote.
