# Roadmap

> **The frontend was removed from this tree on 2026-12-03** — apps/web, apps/desktop,
> packages/design-tokens and docs/mockup — and is being rebuilt from scratch. Entries about it describe
> the old frontend, recoverable from nport-link `main` @ `ce13b61`.

Phases and gates, the defect log, and why the order is the order. **Individual work items live in `docs/TASKS.md`** — the ordered queue, with blockers and done-when criteria (ADR-0053, amending ADR-0016's "GitHub Issues labelled `phase-N`", which assumed a public tracker this repository no longer has).

**Defects are numbered, scattered by phase, and not machine-readable.** The highest is **214**; the
next one takes 215. **This sentence went stale within a day of being written** — seven defects landed
between 79 and 85 and none of them updated it, which is what a hand-maintained number does. Trust the
log, not this line, and correct it when you add an entry. They live under whichever phase found them
rather than in one list, and they use
three markups that accumulated over time — `NN. **Title**` up to 36, `**Defect NN:**` for 37–40, and
`**NN. Title**` from 41 on. **Do not try to enumerate them with a pattern.** This file's phase
criteria and protocol milestones are numbered lists in the same markup, so any regex that finds
defects also finds those: an attempt on 2026-08-13 reported three missing numbers and sixty unresolved
citations, and every one of those was the scan's fault rather than the log's. Numbering 41–99 is
contiguous with no duplicates, and citations to older numbers do resolve — both checked by hand,
which is currently the only way.

A gate is a hard stop: every criterion must pass before the next phase starts. Gates exist because the alternative — discovering the data plane doesn't work after building three apps on top of it — is how rewrites die.

## Status at a glance

**✅ done · 🚧 in progress · 🟡 partly · ⬜ not started.** One row per phase and gate, so the state of
the project is readable without scrolling. 🚧 and 🟡 are not the same thing, and the table used both
before the legend named either: 🚧 is a phase somebody is building, 🟡 is a gate whose criteria are
partly met. Each row's detail is in its own section below; nothing here is a fact of its own, and a row
that disagrees with its section is a bug in this table.

| | Phase | Gate | Where it stands |
| --- | --- | --- | --- |
| ✅ | 0 · Docs and skeleton | **G0** ✅ | Lint, typecheck, tests, clippy, fmt and both codegen steps green locally and in CI |
| ✅ | 1 · Protocol spike | **G1** 🟡 | 3 of 5 criteria met outright. Criterion 1 wants a dashboard check, 5 wants five more golden fixtures — both need access, neither is a protocol risk |
| ✅ | 1.5 · Contract freeze | — | Written and tagged `contract-v1` |
| ✅ | 2a · `apps/node` | — | Feature-complete and **deployed to staging**, provisioning real tunnels |
| ✅ | 2b · `crates/core` + `apps/cli` | — | Code-complete and now live-verified end to end on three operating systems |
| 🚧 | 2c · `apps/web` | **G2c** ⬜ | **Code-complete**, visual baselines included. Error pages, marketing page, SEO surface, MDX docs, and a Playwright tier against the built Worker that now compares two Linux snapshots on every push. What is left is the deploy, which is an ops step |
| 🟡 | — | **G2** 🟡 | **Five of six met.** A real port is open, on macOS, Linux and Windows, with WebSocket and server-enforced expiry. The gap is graceful Ctrl+C on Windows, which is a limitation of the test harness rather than of the product |
| 🟡 | 3 · Release pipeline and beta | **G3** ⬜ | `smoke.yml` exists and runs nightly on three OSes. The nine npm packages, `cargo publish`, Homebrew, Scoop, provenance and `protocol-canary.yml` do not |
| 🚧 | 4 · `apps/desktop` | — | **Under way since 2026-08-08.** Linked to `crates/core`; the mockup's shell and **all six** screens — Tunnels, New tunnel, Inspector (`core::inspector` streaming live), History, Nodes, and Settings, which reads and writes the CLI's own `config.toml` (ADR-0051). Left: UI-5 (menu bar, tray, window lifecycle), UI-9's inspector states, which are design-blocked, and UI-1. **The real window is driven in CI on all three platforms** (ADR-0072) — this row said *"Nothing has been seen in a running window"*, which defect 206 retracted; what UI-1 still wants is a person's eyes on WebKitGTK and WebView2 |
| 🚧 | **5 · Federation — registry and nodes** | **G5** ⬜ | **Deployed to staging and proven once**: a real client discovered node #1 through `GET /v1/nodes` and tunnelled through it with no `--backend`. All four code steps are done — contract (ADR-0046), `apps/registry`, `apps/node`'s node fields, `crates/core::discovery`. What is left is the gate itself: a **second** node on a second account and domain, and a real failover |
| ⬜ | 6 · v2 sunset | — | Waits on 3.0 being `latest` |

**What to build next: Phase 4, which is under way.** It is still the only unblocked coding work —
G5 is an operations task needing a second Cloudflare account, G2c wants a deploy, G1 wants the
Cloudflare dashboard and a local `cloudflared`, and Phase 3 wants publishing credentials.

**The one thing Phase 4 needs that this machine cannot give it is a look.** Four screens have been
built without ever being run in a window: there is no browser tier for a Tauri WebView, CI cannot
open one, and `cargo test` and Vitest between them cover the state and none of the layout. That is
the largest unverified surface in the project, and it grows with every screen.

All four of Phase 5's code steps are written and tested — the contract, `apps/registry`,
`apps/node`'s node fields, and `crates/core::discovery` — in the order they had to be: the contract
froze first because it is the serializing dependency (the Phase 1.5 argument, applied again), the
registry came next because the node schema is what it is written against, `apps/node` third because a
directory with nothing in it is not testable, and discovery last because it consumes all three.

The whole chain is exercisable offline: a node registers with a fake registry in `apps/node`'s tests, the
registry ages a seeded listing in its own, a client fails over between two loopback nodes in
`crates/core`'s, and `pnpm smoke` boots gateway + node and provisions through the binding.

**What is not yet true.** All three Workers are deployed, a node has registered with a real registry,
and a client has discovered one and tunnelled through it — all of that happened on 2026-08-07. What has
never happened is **two** of anything. G5 wants two nodes on two Cloudflare accounts and two domains,
both listed, with a client failing over when the first is stopped mid-run — which means a second account
and a second domain. **It no longer means a second hostname for
the registry**: since ADR-0049 it answers `/v1/nodes*` behind the same gateway as node #1, so the thing
G5 waits on is one deploy of the existing three Workers plus one more account.
`docs/DEPLOYMENT.md` owns that.

**The zone-suffix gap is closed** (defect 36): the suffix is a parameter, a node passes its own
`CF_DOMAIN`, and the client defers a hostname it cannot normalize rather than refusing it. The decision
that had been blocking it turned out not to be needed — the client does not have to learn its node's
domain, it only has to stop pretending it already knows.

Why this rather than the site or the desktop app: v2 still serves `nport.link`, so nothing downstream
of v3 is urgent, and federation is what turns `apps/node` from "the control plane" into "a node" —
changing its configuration surface and adding a discovery step in front of the client's entry point.
Building two apps against a shape that is about to change is the cost being avoided (ADR-0044).

### Phase 7 — the relay data plane (withdrawn 2026-12-04)

Built to lift the per-zone and per-account ceilings (ADR-0052) by carrying tunnel traffic through a
Worker; it never carried traffic on staging and was removed by ADR-0077. The ceilings stand, and
capacity grows by adding nodes (Phase 5). Its defects stay in the log below as history.

## Current position

**Phase 1 done, Phase 1.5 closed and tagged, Phase 2a feature-complete, 2b code-complete, and staging is deployed.** The whole control plane — lease lifecycle, abuse controls, reconciliation, and the v2 compatibility shim — is implemented, tested in real `workerd`, and **running at `api.nport.online`**. Federation is deployed to staging and has carried a real client from directory to tunnel; 2c has no code left in it either: the site's pages, copy, SEO, OpenGraph card, MDX docs and e2e tier are built, and the visual baselines are armed. Only the deploy remains.

**A port has been opened to the internet** (2026-08-06). The first tunnel provisioned, opened four HA connections to Cloudflare's edge, served a byte-identical body over HTTP/2, and tore down leaving NXDOMAIN — see Gate G2 below for exactly which criteria that did and did not cover. Getting there found four defects nothing offline could have found: `fetch` called with the wrong receiver, so *every* Cloudflare call raised `Illegal invocation`; the site's build script invoking itself until the runner died; staging's client-version floor refusing the only build that would ever point at it; and a Workers account with no `workers.dev` subdomain, which blocks all script uploads.

G1 criteria 2, 3, and 4 met; 5 is partial; 1 is unverified for want of dashboard access. Gate G0 is closed: `pnpm lint`, `pnpm typecheck`, `pnpm test`, `cargo fmt --check`, `clippy -D warnings`, `cargo test`, and both codegen steps pass locally and in CI.

`crates/protocol` parses tokens, discovers the edge, completes a QUIC handshake, registers connections, **proxies HTTP end-to-end**, **carries WebSockets**, and **sustains a four-connection pool across forced disconnects**. **Four and a half of the six** open questions in `docs/PROTOCOL.md` §17 are answered, and risks P1, P2, and P3 are closed. Two more fell to source reading on 2026-08-05 rather than to the edge — one of them because the question had the wrong shape, not because it was hard.

| G1 criterion | State |
| --- | --- |
| 1 · `healthy` in the Cloudflare dashboard | **not directly verified** — no dashboard access from here. Four connections registering, reporting their colo, and serving 340 exchanges is strong indirect evidence, but it is not the same check |
| 2 · byte-identical body and headers | ✅ 2026-08-03, both directions including request bodies |
| 3 · WebSocket echo, 100 messages | ✅ 2026-08-03, plus a 64 KiB frame |
| 4 · 30 min across 4 connections and a forced disconnect | ✅ 2026-08-03, 99.6–99.8% per connection, and **338 of 339 requests during the window returned 200** — the pool's exchange count matches the client's success count, so every request that reached it was served |
| 5 · golden fixtures for every frame type | **partial** — 2 of 7, the edge→client ones. The rest need cloudflared (`docs/TESTING.md`) |

The two gaps are both "needs access I do not have" rather than "needs design": criterion 1 wants the Cloudflare dashboard, criterion 5 wants cloudflared installed. Neither blocks Phase 1.5, and neither is a protocol risk — the behaviour they would confirm is already exercised.

## The critical path — open a port to the internet ✅

**Walked, 2026-08-06.** All five steps below are done or answered; a port is open and a real tunnel
carries traffic on three operating systems. The section is kept rather than deleted because each step
records what it was there to find out, and two of those answers are load-bearing — see steps 2 and 5.

The paragraph that follows was written when none of it had happened.

**This is the only work that matters until Gate G2 closes.** `docs/FEATURES.md` describes a much larger product; almost none of it is on this path, and the mapping below says where each part goes instead. The ordering is deliberate: the one thing NPort must do is turn `nport 3000` into a URL that serves a local port, and that has never once happened with this code.

No new code is the blocker. **Deployment and live verification are.**

`pnpm dev` now brings the control plane, the site, and the desktop window up together, and with `FAKE_CLOUDFLARE=1` in `apps/node/.dev.vars` the CLI provisions against it for real: proof of work, claim, saga, `201 Created`, the URL banner, heartbeats, and a clean `DELETE` on exit. It then dials the **actual** Cloudflare edge over QUIC and is refused at registration, because the credential is a fake — so the retry ladder, the give-up, and the lease release are all exercised too.

That moves the boundary a long way: everything except a valid credential is now verifiable offline, including the `ConnectionsExhausted` path. What steps 1 and 2 below still own is the only thing left — whether the Cloudflare API calls that mint a *real* token are correct.

1. ~~**Deploy `apps/node`.**~~ **Done for staging, 2026-08-06.** Terraform owns the zone settings and the rate-limit ruleset, the deploy pipeline owns the Workers, and the runtime secrets are generated and synced by CI rather than typed (ADR-0040, ADR-0043 — the "never CI" rule this step originally carried was deliberately reversed). `docs/DEPLOYMENT.md` is the walkthrough. Production is the same pipeline with a second caller and a second account.
2. ~~**Confirm the Cloudflare API paths against the live API.**~~ **Answered 2026-08-06:** `POST /accounts/{id}/cfd_tunnel` is correct, and the create response carried **no** `token` field — so `GET .../cfd_tunnel/{id}/token` is the live path and ADR-0032's second branch is the one that runs. The original note follows.

   **Confirm the Cloudflare API paths against the live API.** 2a uses the current `cfd_tunnel` resource name where v2 used the legacy `/accounts/{id}/tunnels`. Every provisioning test to date has run against `test/fake-cloudflare.ts`, so the first real create is also the first check that the path is right. This was the single most likely thing to be wrong on first deploy, and **most of it has now been checked without deploying**: every path, parameter and response field was read out of Cloudflare's published OpenAPI schema and cross-checked against its generated Go SDK on 2026-08-05 (`docs/OPERATIONS.md` § Verifying the Cloudflare API surface). That found two real problems, one of which would have failed every single provision. What is still genuinely open is one field the schema and v2 disagree about, and the code now accepts both answers (ADR-0032) — so the first live create resolves it by observation rather than by breaking.
3. ~~**Run `nport 3000 -s test` against it.**~~ **Done 2026-08-06 on macOS**, HTTP only. Every step in the list below ran: proof of work, claim, provision, edge discovery, QUIC handshake, `registerConnection`, requests served from the origin, Ctrl+C, drain, delete.

   **Run `nport 3000 -s test` against it.** One command exercises the whole system in order: proof of work, claim, provision, edge discovery, QUIC handshake, `registerConnection`, an HTTP request served from the origin, the heartbeat, Ctrl+C, the drain, and the delete. Anything that breaks, breaks here.
4. ~~**Repeat on macOS, Linux, and Windows**, plus WebSocket and server-enforced expiry.~~ **Done 2026-08-06** via a real-tunnel smoke harness. It has since split (ADR-0057): the nightly three-OS matrix is `.github/workflows/ppap/smoke.yml`, and the per-deploy Linux run is a job in `deploy.yml`. Graceful Ctrl+C on Windows is the one thing still uncovered, and the reason is the harness: there is no `SIGINT` to send a child process there.
5. 🟡 **Close the two G1 leftovers while a live tunnel exists** — criterion 1 wants the dashboard to say `healthy`, criterion 5 wants the remaining five golden fixtures, and both need exactly the access that step 1 creates.

Not on this path, and not started until G2 closes: the website (2c), the desktop app (Phase 4), and everything in `docs/FEATURES.md` §§1, 3 and 5–14. Two client-side gaps in `docs/FEATURES.md` §4 are real but still not on it — **arbitrary forward targets** and **edge basic auth** — see the mapping below for why each waits.

## `docs/FEATURES.md` — where each area lands

`docs/FEATURES.md` is the backlog the mockup implies, written from the desktop design. It is a **feature inventory, not a plan**: per ADR-0016 the work items are GitHub Issues, and this table is the only thing that assigns them phases.

Renumbered when the design gained the federated architecture — it now has fourteen areas, and the two at the top are new.

| Area | Lands in | State |
| --- | --- | --- |
| 1 · Registry | **Phase 5** | new. ADR-0031 |
| 2 · Node | **2a** + Phase 5 | `apps/node` already *is* a node; it gains self-registration and a capacity field |
| 3 · Node selection in the client | **Phase 5** + Phase 4 | `core::discovery` is Phase 5 and done; the Nodes screen over it is Phase 4 and **not built** |
| 4 · Core tunnel engine | **2b** | built, bar host targeting and edge basic auth |
| 5 · Request inspector | Phase 4 | `core::inspector` built in 2b; **the UI over it landed 2026-08-08** |
| 6 · Tunnels screen | Phase 4 | — |
| 7 · New tunnel | Phase 4 | — |
| 8 · History & presets | Phase 4 | — |
| 9 · Menu bar & window lifecycle | Phase 4 | — |
| 10 · Settings | Phase 4 | the custom backend URL already exists — CLI `--backend` and `~/.nport/config.toml` |
| 11 · Supporter account & monetisation | **nowhere — blocked** | contradicts invariant 1 and ADR-0007 |
| 12 · Onboarding | Phase 4 | the own-Cloudflare path is `docs/SELF_HOSTING.md`, which exists; the *UI* for it is undesigned, and under ADR-0031 it doubles as "become a node" |
| 13 · Packaging & distribution | Phase 3 | — |
| 14 · Cross-platform design | Phase 4 | blocked on design work, not on code |

**§11 cannot be built as written.** Email entry, OTP verification, a persisted session, and a server-side supporter lookup are an account system: auth, a user database, and a login. Invariant 1 says "no accounts, no auth, no signup — **ever**", ADR-0007 rejected even *optional* accounts on the grounds that every optional auth system becomes load-bearing, and `docs/ARCHITECTURE.md` §9 lists accounts as out of scope. Its own note concedes the design authenticates nothing — possession of an address is not proof of donation. **Promoting it needs an ADR that supersedes ADR-0007**, and that is a product decision, not a roadmap entry. Until one exists, §11 is not scheduled and the sponsored-card slot it wraps is not either.

Two items in §4 are genuinely new client-side scope:

- **Arbitrary forward targets** (`127.0.0.1`, LAN IPs, container names) — **built 2026-12-04, ADR-0093**, as `--host`. Kept for the reasoning: they were cheaper than they looked. `core::exchange` already takes a `SocketAddr` and the local target **never appears in the API contract** — `createTunnelRequestSchema` carries a subdomain and nothing else — so this touches `TunnelConfig`, the CLI's flag surface, and the pre-flight probe, and reopens nothing frozen at 1.5. It waits only because it is not needed to open a port. **The design's assumed `-h` flag is unavailable**: `-h` is `--help`, guaranteed by a test, and taking it would break the rule that help answers immediately. Use `--host`, or fold it into the positional as `host:port`.
- **Edge basic auth** is `docs/ARCHITECTURE.md` §9's "tunnel password protection", explicitly out of scope for 3.0 and already in Deferred below. It needs an ADR like §11 does, though a far less contentious one.

Four things `docs/FEATURES.md` leaves open are already settled in code, and the answers belong here rather than being re-derived: the inspector ring is **1000 exchanges with a 32 KiB body preview** (`core::inspector`); the CLI config file is **`~/.nport/config.toml`**, not `.json`; the CLI ships **three** languages, `en`/`vi`/`es`, where the design shows two; and **SSE already passes through**, because `core::exchange` streams rather than buffering — the same property that makes gRPC and long downloads work.

## Phase 0 — Docs and skeleton ✅

Documentation set, directory skeleton, then workspace configs and green CI on an essentially empty tree.

- [x] `docs/` set, root and per-app `CLAUDE.md`, directory skeleton
- [x] `pnpm-workspace.yaml`, root `package.json`, `turbo.json`, `biome.jsonc`, `packages/tsconfig`
- [x] `Cargo.toml` workspace, `rust-toolchain.toml`, `rustfmt.toml`, `clippy.toml`, `deny.toml`
- [x] `wrangler.jsonc` for both Workers
- [x] `.gitignore`, `.editorconfig`, `.nvmrc`, `lefthook.yml`
- [x] `ci.yml`, `codegen-drift.yml`
- [x] `.github/` issue templates, PR template, CODEOWNERS

Five crate stubs exist so `cargo` has something to check: `nport` (bin), `nport-core`, `nport-protocol`, `nport-contract`, and `xtask`. `xtask`'s four subcommands are recognized no-ops, which is the honest answer for a tree with nothing generated in it — and it means `codegen-drift.yml` is wired and starts biting for real the moment codegen produces something. Pins and the reasoning behind them are in ADR-0022.

**Gate G0.** `pnpm install && pnpm lint && pnpm test && cargo clippy && cargo test` all pass on the skeleton, and CI is green. The TypeScript half passes locally; the Rust half is unverified until a toolchain runs it — first push, or `rustup` locally.

## Phase 1 — Protocol spike ✅ (blocked everything, now unblocked)

The highest-risk work, done first and alone. A throwaway `crates/protocol/examples/spike.rs` — no `TunnelManager`, no CLI, no abstraction. Just prove the protocol works from Rust.

**No backend work is needed.** Point the spike at the existing v2 `api.nport.link`, which already mints real tunnel tokens in exactly the format `docs/PROTOCOL.md` §3 describes. This is why Phase 1 can precede Phase 2.

Ordered sub-steps, each independently verifiable:

1. ~~Parse a tunnel token; assert the redaction and zeroize behaviour~~ — **done**, `crates/protocol/src/token.rs`
2. ~~Edge discovery — start with the direct A/AAAA shortcut (`docs/PROTOCOL.md` §4), add SRV after~~ — **done**, `crates/protocol/src/edge.rs`; both paths verified against the live edge on 2026-08-03. **The DoT fallback is now implemented too** and verified against `1.1.1.1:853` on 2026-08-05, so all three of §4's discovery paths exist rather than two of three (ADR-0035)
3. ~~QUIC handshake: ALPN `argotunnel`, SNI `quic.cftunnel.com`, keep-alive 1 s~~ — **done**, `crates/protocol/src/quic.rs`; verified live 2026-08-03. Two spec corrections came out of it: the edge presents a Cloudflare Origin CA certificate, and `MaxIncomingStreams` must not be copied literally into quinn (`docs/PROTOCOL.md` §5)
4. ~~Cap'n Proto `registerConnection` over the control stream — **no preamble** (§6, trap 1)~~ — **done**, `crates/protocol/src/rpc.rs`; registered against the live edge on 2026-08-03, colo `hkg09`. Risk P1 closed and the §8 interfaceId correction confirmed empirically
5. ~~`ConnectRequest` framing; answer one HTTP GET end-to-end~~ — **done**, `crates/protocol/src/connect.rs`; `curl https://spike.nport.link/health?q=1` returned the origin's 43-byte body **byte-identical** with `content-type` and a custom header preserved, 2026-08-03. **This is G1 criterion 2.**
6. ~~WebSocket upgrade and bidirectional pipe~~ — **done**, `crates/protocol/examples/spike.rs` plus `WEBSOCKET_ORIGIN_HEADERS` in `connect.rs`; 100 alternating text/binary round-trips and a 64 KiB frame came back byte-identical through colo `hkg09`, 2026-08-03. **This is G1 criterion 3.** Run it with `tests/live/tunnel.sh builtin <sub>` in one terminal and `--example ws_client` in another
7. ~~Four-connection pool with staggered start, per-index edge rotation, reconnect~~ — **done**, `crates/protocol/src/edge.rs` (`AddressPool`) plus `examples/pool.rs`. A 30-minute run on 2026-08-03 held four connections at **99.6–99.8% availability each** across five forced disconnects, 340 exchanges, and **zero** dial or registration failures; each loss rotated to the other region and re-registered. **This is G1 criterion 4.**

Step 6 was mostly wiring, because step 5's live run had already shown `type Websocket` arriving correctly and being refused — the dispatch was proven before the handler existed. What it did cost was the two forwarding directions: the upgrade headers the edge does not send, and the origin bytes already queued behind its response head (`docs/PROTOCOL.md` §11).

Step 4 was expected to be the time sink — capnp-RPC interop (P1) plus the no-preamble trap — and it registered first try, because both variables had been removed beforehand: the `interfaceId` from source (§8) and the interop by using `capnp-rpc`'s two-party vat rather than hand-encoding. No packet capture was needed.

**Gate G1 — go/no-go. All five required.**

1. The tunnel reaches `healthy` in the Cloudflare dashboard, driven by the Rust client alone
2. `curl https://spike.nport.link` returns the local server's body **byte-identical, including headers**
3. A WebSocket echo survives 100 messages in both directions
4. 30 minutes sustained across 4 connections, surviving a forced edge disconnect
5. Golden byte fixtures captured for every frame type (`docs/TESTING.md`)

Answer the six open questions in `docs/PROTOCOL.md` §17 as you go and record them there with dates — that is a deliverable of this phase, not a side effect.

**Four are answered, and only one of the four needed the edge.** Q1, Q4 and Q6 came from reading the pinned source; Q3 needed a live handshake. The lesson §17 records after Q1 held twice more: *"unresolvable" sometimes means "not yet read carefully enough"*. Q4 is the one worth knowing about — it asked for the full set of `ConnectionError.cause` strings, and the answer is that there is no such set to enumerate, because `shouldRetry :Bool` carries the decision and `cause` is prose. A question can be unanswerable because it is the wrong question.

The two left are deliberately unequal. **Q2's remaining half** — whether the edge rejects an unknown feature string — source cannot answer, because cloudflared only ever *sends* features; it needs one live registration carrying a bogus one, a minute's work the next time a live tunnel exists. **Q5** — per-account connection and rate limits — is left alone on purpose: answering it means driving someone's account into a Cloudflare limit, and the number would be one Cloudflare can change without telling us. `core::supervisor`'s four-connection bound and retry budget already turn such a limit into an ordinary retryable refusal.

**If G1 fails, take the ADR-0017 ladder** — HTTP/2 transport first, then the `CloudflaredConnector` shim. Do not extend the timebox by pressing on; the ladder exists precisely so that a failure here costs a transport, not the release.

## Phase 1.5 — Contract freeze ✅

Short, and the real serializing dependency. Until it exists, Phase 2's tracks cannot parallelize. After it, they barely interact.

- [x] `packages/contract`: 30 error codes, 6 routes, subdomain normalization and validation, shared `fixtures/subdomains.json` — the numbers as frozen at `contract-v1`; Phase 5 has since added 3 codes and a second route table, all additive
- [x] `docs/ERRORS.md` **generated** from the registry
- [x] `schema/nport-node.openapi.json` with named component schemas, and `schema/errors.json` for the metadata JSON Schema cannot express
- [x] `crates/contract` generated by `cargo xtask codegen` (ADR-0025 — not `typify`, and why)
- [x] tag `contract-v1` — annotated, pushed 2026-08-04

**Gate G1.5 — closed 2026-08-03, tagged 2026-08-04.** `pnpm codegen && cargo xtask codegen` leave the tree clean, `crates/contract` compiles, and every code round-trips: 78 TypeScript tests including a check that `docs/ERRORS.md` and the registry agree in both directions, plus 13 Rust tests including the documented error envelope.

The tag waited on two things, both now satisfied: a remote, and the contract having met **real** Durable Objects rather than only a type-checker. Phase 2a exercised all six routes and all thirty codes end to end before `contract-v1` was cut. Two additions landed in between, both purely additive — `validateSubdomainShape` and `checkSubdomainShape`, which let a path parameter refer to a generated `nport-` name that the claim validator must still reject.

## Phase 2 — Three parallel tracks 🟡

### 2a · `apps/node` ✅

**Feature-complete, undeployed.** Everything 2a set out to build exists and is tested in real `workerd` against a fake Cloudflare. What remains is not code: the Cloudflare API paths have never met the live API, and the zone-level rate limit is a dashboard setting.

- [x] Hono app, `ApiError` → envelope error handler, request-id from `cf-ray`
- [x] client gate with the minimum-version floor
- [x] stateless proof-of-work: HMAC-signed challenge, bit-level difficulty, `GET /v1/challenge`
- [x] `GET /v1/meta`, `GET /v1/health`, `GET /` redirect
- [x] `SubdomainLease` and `Registry` DOs; the journaled provisioning saga with compensations
- [x] `POST /v1/tunnels`, heartbeat, delete, status
- [x] alarm-driven expiry, including the heartbeat-timeout and abandoned-saga paths
- [x] rate limiting, per-source caps, and per-source PoW escalation (ADR-0028)
- [x] the reconciliation cron and the `Registry` sweep cursor it walks
- [x] the legacy v2 method-dispatch shim
- [x] 214 tests in real `workerd`

Closed here: **R3** (the saga journals every step before its side effect and compensates in reverse), **R4** (one DO per normalized name, and the read-check-journal sequence holds no `await`, so concurrent claims cannot both win), **R6** (`expires_at` is server-owned and a heartbeat does not extend it), **R7** (a lease cannot be taken while live, and no DNS record is deleted unless it is a `CNAME` whose content is exactly `<tunnel_id>.cfargotunnel.com`), and **R9** — all five layers: zone limiting is a dashboard setting, the Workers rate limiter is keyed on `HMAC(source, secret)` + ASN where a source is an IPv4 address or an IPv6 prefix (ADR-0033), `SourceQuota` bounds concurrent and hourly creates per source, proof of work escalates per source, and the global cap returns 503. Also **R5**, **R10**, and **R11**.

Three things worth knowing before this deploys:

- **The Cloudflare API paths are checked against the schema, not against the live API.** v2 used the legacy `/accounts/{id}/tunnels`; this uses the current `cfd_tunnel` name for the same resource. Every path and field now matches Cloudflare's published schema and its generated Go SDK, and the two places they diverge are documented in `docs/OPERATIONS.md` rather than assumed away. Nothing here has still ever run against the live API.
- **The global cap is soft.** `MAX_ACTIVE_TUNNELS` is checked before the claim, so a burst of simultaneous creates can overshoot by roughly its own concurrency. It is a capacity guard, not a security boundary — the per-source caps are what bound a single abuser, and those *are* hard: `SourceQuota.reserve` takes the slot and records the attempt in one synchronous, await-free step.
- **Zone-level rate limiting is a dashboard setting, not code.** `docs/ARCHITECTURE.md` §7's outermost layer lives in the Cloudflare dashboard for `api.nport.link` and has not been configured, because nothing is deployed. `docs/OPERATIONS.md` owns it.
- **A permanently failing teardown holds its name.** Deliberate — the alternative is issuing a URL that points at a tunnel we could not confirm is gone. The watchdog alarm retries, and the reconciliation cron now backs it up.
- **The v2 shim is the weakest path in the system, deliberately.** It gets the rate limiter, the per-source caps, and the global cap — but **no proof of work**, because a 2.x client cannot solve a challenge, and no `ownerToken`, because the concept did not exist when those clients shipped. Its delete is authorized by source hash against a lease explicitly flagged `legacy`, so it can never reach a `/v1` tunnel. Every day it stays open is a day the cheapest way to create a tunnel is the old one; `docs/RELEASE.md` owns the sunset.
- **The sweep will not delete a DNS record it cannot prove it owns, and therefore leaves some orphans behind.** An orphan has no lease to say what its record should point at, so the proof used instead is the orphan tunnel's own ID — which means the record is deleted *before* the tunnel, while the proof still exists. A record pointing anywhere else is logged and left for a human (`docs/OPERATIONS.md`). Closing that gap automatically would mean deleting records on weaker evidence than invariant 8 allows, which is v2's takeover defect.

**Every review pass of this track's concurrency and cleanup has found a reachable bug in code that had already passed the full gate.** Fifteen so far, all fixed and tested:

1. An absent-row window across an outbound RPC, letting a second claim start a saga on a name still being torn down.
2. A mid-saga lease reclaimed on a wall-clock check that never verified the saga was actually dead — which left a live tunnel with no lease, so nothing would reap it.
3. A shared placeholder that let simultaneous generated-name creates pass the per-source cap on one slot: five tunnels against a cap of three.
4. `reserve` overwriting a *confirmed* hold's expiry, and the failure path then deleting it — so a source at its cap could re-request a name it already held, take the correct `409`, and come away one slot lighter. Repeatable per lease, which defeated the concurrency cap entirely, bounded only by the hourly quota.
5. The sweep cursor advancing only after a clean run, so a single undeletable orphan would pin reconciliation to its page and starve every other page — R8 again, through a door nobody was watching.
6. **`core::tunnel` never watched the connection pool give up.** Its `select!` had two arms — the user stopping, and the lease expiring — and a pool that exhausts its retries announces `ShuttingDown` and then simply *stops*. The broadcast sender lives in the handle that function owns, so the stream never closes to say so. A tunnel whose four connections all died therefore sat with nothing to serve, sent no terminal event, and left the CLI hanging while it looked healthy — defect R1's exact shape, reintroduced one layer up from where it was fixed. Found by reading the `select!` and asking what was *not* in it.
7. The heartbeat re-announcing `Provisioned` on every beat, which reprints the CLI's whole URL banner twice a minute. A heartbeat does not extend a lease (defect R6), so the number is normally identical; it is now announced only when the server actually moves it.
8. **The reconciliation sweep never left page 1.** `listTunnels` decided whether another page existed from `result_info.total_pages` — a field the tunnels list does not send. The DNS list does, which is where the assumption came from. So `hasMore` was permanently `false`, the cursor reset to page 1 on every run, and nothing past the first ten tunnels in the account was ever examined: **R8 for the third time**, and this one was invisible because `test/fake-cloudflare.ts` invented the field. Found by reading Cloudflare's published schema rather than the code, which is the only place the mistake was visible. `hasMore` is now page fullness and depends on no metadata at all.
9. **Every per-source abuse control was free to bypass over IPv6.** Source identity is `HMAC(ip, secret)`, and the rate limiter, the concurrency cap and the hourly quota are all keyed on it. A client is allocated a 64-bit prefix at the smallest and chooses the rest of the address itself — so a different address per request meant a different identity, a different `SourceQuota` object, and a fresh cap, at no cost and with no botnet. Three of R9's five layers, gone for anyone on IPv6, which IPv4 never exposed because a client controls exactly one address there. Identity is now keyed on the prefix (ADR-0033). Found by following a comment that claimed the ASN in the key stopped a botnet spreading across one network — it cannot, since extra key material can only split an identity, never merge two — and asking what *actually* bounded a source.
10. **A quadratic normalizer, reachable unauthenticated on the path with no proof of work.** `normalizeSubdomain` stripped the zone suffix in a loop by re-slicing, copying the whole remaining string each pass — O(n·k), with k growing with n. `"a"` plus `".nport.link"` repeated measured 4 ms at 11 KiB, 87 ms at 54 KiB and **12.5 s at 645 KiB**. `/v1` was bounded by its schema; the v2 shim was not, because v2's request shape is not in the contract so the shim reads its own body, and it passed whatever arrived straight in. Its refusal also echoed the raw value back, making a megabyte in a megabyte out. Fixed at both layers (ADR-0034): the function is linear, and the bound lives at the contract's entry points where no caller can forget it. `challenge`, `nonce` and `ownerToken` were unbounded strings for the same reason and are now bounded too.
11. **Reconciliation could not reap an orphaned generated name — the commonest kind.** A generated name is `nport-<base32>`, so its tunnel is `nport-nport-<base32>` and the subdomain the sweep extracts starts with `nport-`: a reserved prefix, therefore skipped. Since a generated name is what every `nport 3000` without `-s` gets, the sweep was structurally unable to reap most orphans — **R8's family for the fourth time**. The deny list answers two questions and only one is the sweeper's, so `isProtectedFromCleanup` now refines `isReserved` by excluding the two prefixes only NPort creates (ADR-0036). Found by writing a smoke test, whose own `smoke-` names were refused `403` — which exposed a contradiction in `docs/TESTING.md`: it reserved `smoke-` "so reconciliation can identify them", when reserving a prefix is exactly what makes reconciliation leave it alone.
12. **`URL=$(nport 3000)` returned four lines.** The `Provisioned` banner was a single stdout string holding the URL *and* `forwarding to`, `expires`, and `press Ctrl+C` — while the doc comment on `Stream` promised "the URL goes to stdout and everything else to stderr". `--quiet` hid it by suppressing the extras, which made the flag the only way to script the CLI rather than the default, and the existing test cemented the behaviour by asserting the stdout line *contained* `localhost:3000`. `event` now returns lines with their own streams, so the URL stands alone on stdout and the banner goes to stderr where the rest of the chatter already was.
13. **The server could not shorten its own grace period.** `GET /v1/meta` publishes `heartbeatIntervalMs` as a quarter of the grace, for the reason `apps/node/CLAUDE.md` states — "so clients discover rather than hardcode it" — and `core::tunnel` hardcoded 30 s and never called `Api::meta()`, which was dead code in a client that had a method for it. Lower the grace to 60 s and a client still beating every 30 s has one miss of headroom instead of four; lower it to 30 s and every tunnel dies on schedule with nothing saying why. Invariant 3 makes the server authoritative for time limits, and a client picking its own beat rate is a client enforcing one. Now discovered and clamped (ADR-0037).
14. **A broken config file was always reported in English.** `main` printed `thiserror`'s Display for a config failure and returned, and it did so *before* resolving the language — because resolution consulted the config, which is the thing that had just failed. So `--lang es` and `NPORT_LANG=vi` were both ignored on the one path where a user is already puzzled. That is **defect R20's shape reappearing in `apps/cli` itself**: prose reaching a user outside the i18n path, which the layering rule exists to prevent. The ordering was not necessary — the flag and the environment are exactly the two sources still available when the file is unusable — so the language is now resolved without the config's contribution, and the line follows the shape the port probe already used: translated sentence, registry code, then the specific reason in parentheses. That reason stays English on purpose: "unknown field `porrt`, expected one of …" is what makes it actionable, and it is a technical detail rather than a sentence.
15. **An hourly-quota refusal sent no `Retry-After`, while carrying the exact instant it frees up in the body.** `docs/API.md` says "Every `429` and `503` carries `Retry-After`", and the handler derived it from `details.retryAfter` alone — so `RATE_LIMITED` and `CAPACITY_EXHAUSTED` got one and `CREATE_QUOTA_EXCEEDED`, which counts time as an absolute `resetAt`, got none. The header is the field standard tooling and our own retry ladder read, and the server knew the answer. It is now derived from whichever field a refusal carries, clamped to 1 s–1 h. `CONCURRENCY_LIMIT` still has none, and that stays deliberate: a source at its cap frees a slot by closing a tunnel, not by waiting, so a header there would invite the loop it should discourage — which is the distinction `docs/API.md` now draws instead of overclaiming.

    Two contract inaccuracies fell out of the same read. `CAPACITY_EXHAUSTED` has always sent `details.retryAfter` while the registry documented no details at all — and the registry is the authority a client reads, so it now says so. And `CREATE_QUOTA_EXCEEDED`'s action was "Wait; `details.resetAt`", which is a worse instruction than honouring the header it now gets.

16. **A local origin's malformed chunked framing could panic the connector, or exhaust its memory.** Two defects of one family, both in the response decoder, and both about a chunk-size line the code trusted further than it had checked.

    `proxy::decode_chunked` bounds-checked with `rest.len() < size + 2`, where `size` came from hex the origin sent. `ffffffffffffffff` is `usize::MAX`, so the add overflowed: a panic in debug, and in release a wrap to `1` that sailed past the check and panicked on the slice instead. Either way it is a panic, and `crates/CLAUDE.md` says why that matters more here than the arithmetic suggests — "`crates/core` is linked in-process by the desktop app, so a panic there kills the GUI. Return errors; do not panic." Now `checked_add`.

    Production's path is `exchange::dechunk`, which avoids that overflow by construction — it `take`s the declared size and compares what arrived — but read the size line with `read_until(b'\n', …)`, which has **no ceiling**. An origin that streams bytes and never sends a newline grows the buffer until the process dies. `MAX_RESPONSE_HEAD` exists for exactly this reason one layer up, and its docblock already states the general case: "A non-HTTP server listening on the port — or one that never terminates its head — must not make the connector buffer without bound." A chunk-size line is the same sentence; the bound was simply missing. `MAX_CHUNK_SIZE_LINE` is 1 KiB, checked *before* copying so the ceiling is the bound rather than the bound plus whatever the reader happened to hand over.

    Both are reachable by the operator's own origin rather than by a remote caller, so neither is a hole a stranger can use — but "the local server misbehaved" is not a reason for the tunnel to disappear without a message, and on desktop it is a window vanishing.

17. **A response header written without a space after the colon was silently dropped, and two of those headers decide how the body is framed.** `ResponseHead::parse` split header lines on `": "`. The space is optional — RFC 9110 §5.1 is `field-line = field-name ":" OWS field-value OWS`, and `OWS` is `*( SP / HTAB )`, so it may be empty or a tab. An origin writing `Location:/x` lost its redirect. An origin writing `Transfer-Encoding:chunked` lost the *dechunking*, and the chunk-size lines went to the browser as page content — `5`, `hello`, `6`, ` world`, `0` where the page should have been. That is the failure `proxy.rs`'s own module docblock says the module exists to prevent, reappearing through the header parser rather than the body one. Now split on the colon, with `OWS` trimmed from both sides.

    Two things made it findable. The docblock said "two headers are removed and neither is optional", which is a claim about *which* headers do not survive — and the split removed a third category it never mentioned. And the crate had two header parsers that disagreed: the test fake in `tunnel.rs` split on `':'` and this one on `": "`. **Two parsers for one format, differing, means at least one is wrong** — and it is worth checking which even when the strict one looks more careful, because a proxy's job is to relay what was actually said.

    The leniency is deliberately asymmetric with what RFC 9112 §5.1 says about whitespace *before* the colon, which a proxy should reject. It fails safe here for one specific reason, now written next to the code: this parser is the only one downstream, because `transfer-encoding` is hop-by-hop and `content-length` is stripped, so the framing is always re-derived and the origin's own framing headers are never relayed for a second parser to read differently. That reasoning does not travel — a parser that forwards those headers must not copy it.

18. **Edge metadata was written verbatim into the origin's request head, so a CRLF in it would have injected a header — or a second request.** `request_head` builds an HTTP/1.1 head with `writeln!(head, "{name}: {value}\r")`, where both come from Cap'n Proto `Text` the edge sent. A value of `a\r\nX-Injected: yes` produced two headers on the origin's socket; a longer payload produces a whole second request.

    **This one is different from the seventeen before it: there is no known way to reach it.** Cloudflare parses the client's request before we see it, and neither HTTP/1.1 (a bare CR ends the field) nor HTTP/2 (RFC 9113 §8.2.1 — a field value "MUST NOT contain" CR, LF or NUL, and a receiver must treat the message as malformed) can carry one through. Calling it a vulnerability would be overclaiming. What it is, precisely, is a **safety property held by a peer nobody here controls and nobody had written down** — and `crates/protocol/CLAUDE.md` opens by saying that peer's protocol is "undocumented, unversioned in practice, and owned by someone else" that "can change it without notice." An unstated dependency on such a peer is worth converting into an enforced check even when it is currently satisfied, because the cost is one pass over bytes already in cache and the failure mode is silent request splitting into the user's own server.

    Enforced twice, deliberately: `read_connect_request` rejects the whole request at the decode boundary, so nothing downstream — the inspector, the h2 fallback that is not written yet — has to repeat it; and `request_head` skips an offending header anyway, because it is `pub` and takes a struct any caller can build. `dest` is checked more strictly than the metadata, since the request line is space-delimited and a raw space reframes it too. `docs/PROTOCOL.md` §7 now records the rule *and* that it is ours rather than cloudflared's — upstream needs no such check, because the Go `http.Request` it builds never reconstitutes a raw head.

    The find came from asking the mirror-image question of the seventeenth. That one was a parser being too strict about bytes coming *from* the origin; this is a writer being too trusting about bytes going *to* it. **After fixing a bug in one direction of a proxy, check the other direction for its opposite** — the two halves are written by the same person on the same day, and a fault in one is evidence about the other, not merely a reason to feel finished.

19. **An origin that ends its header lines with a bare LF got no response at all.** `ResponseHead::read` scanned for `\r\n\r\n` and nothing else, so a head terminated `\n\n` was never found to end: the connector read on to `MAX_RESPONSE_HEAD` or to EOF and reported `LOCAL_REQUEST_FAILED`. RFC 9112 §2.2 says the terminator is CRLF but that "a recipient MAY recognize a single LF as a line terminator and ignore any preceding CR", and **curl and llhttp both do** — so the author of a hand-rolled server tested it with curl, with a browser, with `fetch`, and it worked every time. The tunnel was the only thing that failed, and it failed with an error blaming their server. That population — someone's fifty-line server written this afternoon — is precisely who NPort is for.

    The mixed case was worse than a rejection, because it succeeded. With a CRLF terminator and bare LFs *between* fields, `split("\r\n")` merged the fields into one header whose value carried a raw newline: `[("Content-Type", "text/plain\nX-Real: yes")]`. Every merged header silently vanished, and the survivor's value was a thing no HTTP value may contain. Now the terminator is any of the four combinations, longest match at a position winning so a real `\r\n\r\n` is never read as one of its own shorter prefixes, and lines split on the LF with a preceding CR dropped.

    That merged value also closed the loop on the eighteenth. A response header now cannot contain an LF, because the split consumes it — but a bare CR mid-value still survived, and these headers go back to the edge as metadata for it to write into a response head toward the browser. So the check written for metadata *arriving* from the edge now runs on headers *leaving* toward it, sharing one predicate rather than a second copy of the reasoning. The reachability caveat inverts along with the direction: the request-side check guards against a peer that cannot currently send the bytes, and the response-side one guards against the user's own origin, which can send anything it likes. Neither is a hole in NPort. Only one of them is triggerable.

20. **The nineteenth's fix was incomplete: the head accepted a bare LF, the chunk framing still did not.** Same origin, same afternoon, same `\n` — a server that writes bare LFs in its status line writes them after each chunk too, and only half of that was fixed. Both decoders had it. `proxy::decode_chunked` scanned for `\r\n` to find a size line and then skipped a fixed two bytes past the data; `exchange::dechunk`, the one production runs, did `read_exact` into a two-byte buffer and **checked neither byte**.

    The streaming failure is worth spelling out because of where it surfaced. With bare LFs the two-byte read consumed the terminator *and the first digit of the next size line*, so the body decoded fine for one chunk and then failed with `size "" is not hexadecimal` — an error naming the size line, two steps downstream of the terminator that had eaten it. A message that accurate about the wrong thing is how a ten-minute bug becomes an afternoon.

    Now both match a terminator rather than skipping bytes: CRLF or a bare LF, and anything else is a `MalformedChunk` that names the chunk it followed. That makes the decoders *stricter* in one direction while making them lenient in the other — the old code accepted any two bytes at all, so a genuinely corrupt stream was consumed silently and mis-blamed later.

    The lesson is not about line endings. **A leniency fix has a blast radius, and it is every place the same producer's bytes are parsed.** "The head accepts bare LF" was the fix I set out to make; "this origin uses bare LF everywhere" was the fact I had actually established, and those are not the same size. After changing what one parser tolerates, enumerate every other parser reading from the same source before calling it done — `grep` for the old assumption, and check the list is empty rather than assuming it is.

21. **A WebSocket greeting frame reached the edge but never reached the inspector's record.** On a `101`, bytes arriving in the same segment as the handshake come back in `ResponseHead::leftover`, and the WebSocket path wrote them straight to the edge — then the two copy tasks *assigned over* `downward`, so the record began after them. The frame was forwarded correctly; only the record was wrong. `response_body.bytes` was `[]` where it should have held the greeting, `total` undercounted by its length, and `truncated()` returned `false`, so a UI had no signal that it was showing a partial pipe. `BodyPreview::truncated`'s own docblock names that failure — "a UI showing a preview without saying so is lying quietly" — and this was the version with the lie one layer deeper, because the field built to report it said everything was fine.

    A server that pushes initial state on connect sends its greeting in the same write as the `101`. That is the common case for a chat app or a live dashboard, not an edge one, and the inspector is the desktop app's entire reason to exist (ADR-0015).

    **What made it invisible is that a test already covered these bytes.** `a_websocket_upgrade_pipes_bytes_both_ways_untouched` sends the handshake and the frame in one write, with a comment saying that is exactly what makes the `leftover` path matter — and it asserts the frame arrives at the edge, which it always did. One path through those bytes was proved and the other was not, and the passing assertion made the gap look covered. **A test that exercises a code path is not a test of everything that path does**: the wire and the record are two consumers of one buffer, and only one of them had an assertion.

22. **The drift checker skipped two of the five layout blocks it claims to cover, and eleven paths had rotted behind the gap.** Root `CLAUDE.md`'s anti-drift section promises "`cargo xtask verify-docs` checking that every path in a repo-map block exists", and `verify_docs.rs`'s own docblock repeats it — "a `CLAUDE.md` that names a file which was renamed". Its `LAYOUT_DOCS` list held five entries and omitted `apps/web/CLAUDE.md` and `apps/desktop/CLAUDE.md`. Adding them turned up six dead paths in one and five in the other, including a Layout block instructing an agent to edit `src-tauri/src/events.rs` in an app whose `src-tauri/src/` contains `main.rs` and `lib.rs`.

    The fix is the two list entries plus honest blocks: absent-but-intended paths are now parenthesised, which is the convention the checker already honours and which its own comment argues for — a planned path "must be visibly distinct from a file that is there, or the block lies". Two limitations stay, deliberately: only the first token on a line is checked, so a filename in the description column is not (that rule is what keeps the checker from crying wolf on `RequestTable, JsonTree`), and prose outside a fence is not checked at all.

    **The lesson is about the shape of the thing that failed.** This was not a wrong line of code; it was a *list* that a guarantee was written over. Every doc rule in this repository is enforced by one of these — `LAYOUT_DOCS`, `LINKED_DOCS`, `UNTRANSLATED`, `NPORT_OWNED_PREFIXES` — and a hand-maintained list is exactly as trustworthy as the last person who added a file. When a doc claims a check covers a category, count the category and count the list.

23. **`TunnelEvent` is `#[non_exhaustive]`, so the rule "handle it in all three or it goes nowhere" had nothing but prose behind it.** No variant is unhandled today — this is a guard, not a defect. But the failure it guards is silent by construction: a consumer in another crate must carry a wildcard, the CLI's is `_ => Vec::new()`, and adding a variant in `core` compiles everywhere while rendering as nothing. Demonstrated rather than argued: adding a probe variant left `cargo build -p nport` green.

    Inside the defining crate the attribute does not apply, so `crates/core/src/event.rs` now holds an exhaustive match whose only job is to stop compiling when the enum grows, and `apps/cli` holds the behavioural half that asserts each of the seven variants renders something and that the three `ShutdownReason`s render *differently* — an identical pair is how a `_` arm hides. Both were verified by breaking them. This is the mechanism `i18n.rs` already used for error codes; it simply had not been applied to the other enum crossing the same boundary.

24. **A one-second wall-clock assertion failed while the code was correct.** `building_a_client_config_is_fast` asserted config construction takes under a second. It takes ~0.3s warm and ~0.8s cold — `aws-lc-rs` initialisation — so the bound sat inside the normal range and went red whenever the full suite ran in parallel on a busy machine, which is how it surfaced here. Its own comment says what it is really for: catching work proportional to the `2^60` stream limit, which does not take 1.1 seconds, it never finishes. The bound is now ten seconds and the name says `does_not_wedge`.

    **A test that fails while the code is correct is the mirror of the one that passes while the code is broken, and it costs more.** A false pass hides one bug; a false failure teaches the reader to re-run the suite instead of reading it, which hides every bug after it. Both come from the same mistake — an assertion calibrated to something other than the property it is named for.

25. **The link checker read three files while claiming to read all of them — the same defect as the twenty-second, in the list beside it.** Root `CLAUDE.md` promises "every markdown link resolves"; `LINKED_DOCS` held `README.md`, `docs/CONTRIBUTING.md`, `docs/ROADMAP.md`. Thirty-five tracked markdown files exist. Found by running the twenty-second's own lesson — count the category, count the list — against the next const in the same file, which took about a minute.

    `LINKED_DOCS` is gone rather than extended. There is no per-file judgement to make about whether a relative link should resolve, so the set is derivable and a const was the wrong shape for it; layout blocks stay explicit because only some files have one. `SKIPPED_DIRS` excludes `docs/mockup` (reference-only by design) and `.claude/worktrees`, which holds live checkouts of *other* branches — reporting their problems here is the "fail on someone else's outage" failure this checker is otherwise careful about.

    Widening from three files to thirty-five immediately produced a **false** failure, which is the interesting half. `docs/ARCHITECTURE.md` documents subdomain validation as `` `^[a-z0-9]([a-z0-9-]{1,61}[a-z0-9])?$` `` — and `[a-z0-9](` is `](` exactly, so the scanner read a regex as a link. Fixed in the scanner, not in the prose that tripped it: fenced blocks and inline code spans are blanked before scanning, preserving byte positions so `` [`TunnelManager`](crates/core/src/tunnel.rs) `` still resolves. The checker's own docblock says "the failure mode to avoid is a checker nobody trusts because it cries wolf", and a broader check is exactly when that starts to bite.

    The scanner then found a bug in *itself*, on the commit that introduced it. My own roadmap entry for this fix used a double-backtick span — the idiomatic way to write code containing a backtick, and a form these docs use constantly — and the per-character toggle made the two-backtick opener cancel itself, so the span stayed visible and a placeholder inside it was reported as a broken link. CommonMark opens a span with a run of N backticks and closes it with a run of exactly N; that is what it does now. **The checker caught it by failing on the very change that added it**, which is the strongest argument available for widening a check: three files never exercised the parser hard enough to notice.

    **`verify_docs.rs` had no tests at all** — the file enforcing every documentation rule in the repository. It has six now, and writing them caught two mistakes of mine in a row. The first was in a test: asserting the walk skips `.git` by substring, which also condemns `.github/pull_request_template.md` — a boundary error of the same family as the `": "` header split, in the assertion rather than the code. The second is the sharper one: `markdown_discovery_finds_the_docs_and_skips_the_noise` passed with the call site reverted to the three-entry list, because it tested `markdown_files` in isolation and not that anything *called* it. That is the twenty-first's lesson recurring inside the fix for the twenty-second — testing the helper is not testing the wiring — and it took a second test driving `check_relative_links` against a temporary tree to close.

26. **The twenty-fifth's fix broke the Windows job, and only the matrix could see it.** `markdown_discovery_finds_the_docs_and_skips_the_noise` compared a `to_string_lossy` path against the literal `"docs/ROADMAP.md"`. On Windows that path renders `docs\ROADMAP.md`, so the assertion failed there while macOS and Linux passed — and the full local gate passes on one separator, so nothing short of CI could catch it. The checker itself was correct: `link_checking_covers_every_discovered_file` was green on Windows in the same run.

    Fixed with one `repo_relative` helper that both the problem messages and the tests use, rather than by patching the assertion — the asymmetry was that two places derived the same string independently, which is the shape that let them disagree. The new test builds its input with `join`, so the separator is whatever the platform uses, and asserts forward slashes, which is the form the docs are written in.

    **Two things worth keeping.** First, the revert-check habit has a blind spot: reverting this fix leaves every test green on this machine, because the defect is not expressible here. For anything touching paths, process spawning, or line endings, "I reverted it and the test failed" is not available and CI is the instrument — `docs/ROADMAP.md`'s own G2 criterion is macOS, Linux **and** Windows for exactly this reason. Second, this is the first defect on this branch that the local gate could not have found, after twenty-five that it could have and did not. That is not an argument for trusting the gate less; it is an argument for knowing which class of change escapes it.

27. **`pnpm smoke` reported a leaked port on every single run, and the leak was never real.** `cleanup()` sends `SIGKILL` to the detached process group, and the next statement asks whether the port is still held. The kernel does not reap the group and release the listening socket in that tick — measured, the port frees in about a tenth of a second — so the warning fired unconditionally. It now waits up to three seconds for the port to free and warns only if it does not.

    This one is worth recording because of what it cost rather than what it broke. Nothing in the product was wrong. But the warning appeared after all thirty-six checks passed, ten-plus times across this session, and each time I ran the `lsof … | xargs kill -9` it suggested — work that was never necessary, on a harness that was telling me the truth about nothing. **A check that fires when nothing is wrong cannot tell you when something is**: a genuine leaked `workerd` would have looked identical, and the guard exists precisely because a leaked one makes the *next* run measure the previous run's server, which is a defect that already happened once here.

    It is the twenty-fourth's lesson pointed at a warning rather than an assertion, and the two together cover the pair: a test that fails while the code is correct, and a warning that fires while nothing is wrong. Both teach the reader to ignore the instrument. Proved in both directions before committing — a free port returns in one millisecond, a genuinely held one is still reported.

28. **Four CI workflows were described in the present tense and none of them exist.** `docs/TESTING.md`'s tier table listed `smoke.yml` and `protocol-canary.yml` with cadences ("nightly, releases", "every 6 h") beside tiers that genuinely run, and `docs/RELEASE.md` instructed pushing a tag so `release-cli.yml` and `release-desktop.yml` would build. `.github/workflows/` holds `ci.yml` and `codegen-drift.yml`. All four are Phase 3/4 deliverables and all four need a deployed control plane, so none *could* exist before G2 — the docs simply never said so.

    Same shape as the twenty-second, one layer out: a doc asserting the existence of files, in prose rather than a layout block, where `verify-docs` cannot see it. Found by the same move — take the category the docs name, list what is on disk, diff.

    **It is deliberately not automated, and the reason is worth keeping.** A checker for this would have to recognise "not yet written", and `verify_docs.rs` argues against exactly that: "phrase-matching on 'not yet written' would be a checker that fails the moment someone words it differently." Layout blocks are checkable because they have a *syntax* for planned entries — the parenthesis convention — and prose does not. So this category stays a review item rather than a gate, which is a real limit and better stated than papered over with a fragile check.

29. **The list audit came back mostly clean, which is the result worth recording.** Applying the twenty-second's method to every remaining hand-maintained list behind a guarantee: `UNTRANSLATED` is correct and enforced in *both* directions — every code not listed must carry all three languages, and nothing listed may actually be translated — against `ErrorCode::ALL`, which is generated rather than typed. `HOP_BY_HOP_HEADERS` is the complete RFC 2616 §13.5.1 set plus the non-standard `proxy-connection`. Only `path_candidates`' extension list had a gap: five extensions, missing `.tsx`, `.mjs`, `.jsonc`, `.html` and `.capnp`, so a bare filename with one of those was skipped rather than checked. Enumerated what it was actually hiding — one entry, `index.html`, which exists — so this closed a latent gap and not a current lie. **A method that finds nothing is still worth running, and worth reporting as nothing.**

30. **`retry::backoff` panics on a NaN jitter fraction, and nothing can currently send one.** `clamp` returns NaN unchanged and `Duration::mul_f64` then panics — "cannot convert float seconds to Duration". `crates/CLAUDE.md` is explicit that a panic in `crates/core` kills the desktop app's window. Traced the single production caller to `manager::jitter_fraction`, which divides a bounded integer by a constant and so is always finite: **this is a guard on a `pub` function's documented precondition, not a live defect**, and belongs in the same category as the eighteenth rather than with the reachable ones.

    It is still worth the line, because the intent was already there and silently incomplete. The docblock says "a jitter fraction in `0.0..=1.0`", and a test named `a_jitter_fraction_outside_the_range_cannot_extend_the_wait` asserts exactly that defence — written with `clamp`, which handles both infinities and not the third non-finite value. **A defence that covers two of three cases reads as complete**; the way to check one is to enumerate what the guard's own function can receive rather than what the caller happens to send. NaN now falls back to the full window rather than zero, because the failure this function exists to prevent is a herd retrying too soon.

31. **The Cloudflare client ignored `Retry-After` and retried straight through a 429.** `isRetryableStatus` treats 429 as worth another attempt, and the ladder then slept its fixed 150 ms and 600 ms regardless of what the upstream said. A `Retry-After: 30` therefore cost three subrequests instead of one, spent within about a second and a half, with no realistic chance the third would land — and aimed at the one Cloudflare account this entire deployment runs on (ADR-0031). Hammering through a rate limit is how a short block becomes a long one.

    The fix is not "wait 30 seconds": a Worker request has a user at the end of it and cannot absorb that. It is to use the number in the direction it points — honour a delay under a second, and **stop immediately** when the delay is longer than the request could ever wait, because the remaining attempts are then being spent rather than saved. An unreadable header falls back to the ladder, which is deliberate: `Number("")` is `0` and an HTTP-date is not a number at all, so a mis-parse would read as "retry now" and be worse than what it replaced.

    Found by the mirror-image move again, and it is becoming the most reliable one here. The fifteenth was about our API *sending* `Retry-After` correctly; the unasked question was whether we *honour* one when someone sends it to us. **Every protocol courtesy has two directions, and implementing one is not evidence about the other** — `apps/node/CLAUDE.md` rule 10 spells out our obligation to send the header and says nothing about reading one.

    The two retry ladders in this repository still differ on jitter — `crates/core/src/retry.rs` uses full jitter and argues in its docblock that partial jitter "still leaves a peak", while the client uses `base + random×base`. That difference is defensible rather than a defect: the Rust ladder de-synchronises thousands of independent clients, where a near-zero draw is fine, and the client's floor guarantees a minimum spacing against an upstream that rate-limits per account. Left as it is, recorded here so the next reader does not have to re-derive whether it was an oversight.

32. **The generated contract derived `Debug` on the struct holding the connector credential.** `CreateTunnelResponse` carries both the `ownerToken` and the `tunnelToken`, and the generated field's own doc comment reads "Connector credential. Returned ONCE. Never logged, never in argv" — with `#[derive(Debug, …)]` on the line above it. `docs/conventions/rust.md` states the rule plainly: "Never `#[derive(Debug)]` on a struct holding a token or secret." `DeleteTunnelRequest` and `HeartbeatRequest` carried the same bearer proof.

    **Nothing formats one today** — no `{:?}` reaches a lease anywhere in the tree — so this closed the hole before it was a leak, and belongs with the eighteenth and thirtieth rather than the reachable defects. What makes it worth the work anyway is the size of the failure: one `tracing::debug!("{lease:?}")` added later puts a live connector credential in a log, and `crates/core` is a library the desktop app links. The revert-check shows exactly what that line would have printed.

    Fixed in the generator, not the generated file (invariant 6). Structs with a `*Token` field lose the derive and gain a redacting `Debug` — the credential prints as `<redacted>`, everything else prints normally, because a `Debug` that is simply *absent* pushes a consumer toward printing fields one at a time, which is how the secret reaches a log anyway. `crates/protocol`'s `TunnelToken` had already solved this for the parsed credential; the contract types were the copy that had not.

    **The rule is keyed on the field name, deliberately.** A list of secret-bearing struct names in `codegen.rs` would be the same hand-maintained-list-behind-a-guarantee that the twenty-second, twenty-fifth and twenty-ninth entries are all about. `*Token` is this contract's word for a credential, so a field added tomorrow is covered by construction rather than by memory.

33. **A pass that found nothing, and the reason is the most useful thing in this list.** Four targeted checks, each against an explicitly documented claim, all four correct:

    - The mirror of the thirty-second in TypeScript. Every `console.*` in `apps/node/src` passes named fields — `subdomain`, `code`, `status`, `operation`, `String(error)` — never a whole request or response object, so rule 12 holds. The mirror also does not really apply: TypeScript has no auto-derived debug printing, so there is no equivalent of the derive to get wrong.
    - `crates/cli/src/args.rs` against defect R15. Port accepted positionally and as `-p`, `--help`/`--version` answering before anything else happens, unknown flags refused, adjacent flags not consuming each other's values — seven tests including the exact v2 regression (`nport -s app 3000` silently tunnelling 8080).
    - The locale precedence in `crates/CLAUDE.md` rule 5. The signature is `Lang::detect(flag, configured, env)`, which *reads* as though the config file outranks `NPORT_LANG`; the body orders them the documented way. Checked precisely because the signature suggested otherwise.
    - The two gotchas `crates/protocol/CLAUDE.md` names with their failure modes: `retryAfter` is nanoseconds (`Duration::from_nanos`, tested at `2_000_000_000` → 2 s, with a second test for a negative value being dropped rather than wrapping into roughly 585 years), and registration errors classify on `shouldRetry` rather than on cause text.

    **Where the defects were is the point.** Almost none of the thirty-two were in code carrying an explicit written claim *and* a test enforcing it — that combination is what the four checks above found, and it held every time. They were in the gaps: a claim with nothing enforcing it (the twenty-third), a claim whose enforcement covered part of its scope (the twenty-second, twenty-fifth, thirtieth), a reason that was wrong (the ninth), or code nobody had written a claim about at all (the sixteenth through twenty-first, all in the data path). **Reviewing where the documentation is confident is the least productive use of a pass**; the yield is in the places where a rule is stated and its enforcement is assumed, and in the places where nothing is stated at all.

34. **The Rust subdomain mirror did not exist, and two files said it did.** `packages/contract/src/subdomain.ts` opened with "**Mirrored in Rust** so the CLI can reject a bad name instantly instead of spending a round trip on it, and both implementations run against `fixtures/subdomains.json` so they cannot drift". `fixtures/subdomains.json`'s own `$comment` said its cases were exercised "by `packages/contract/src/subdomain.test.ts` AND by `crates/contract`'s Rust mirror". `crates/contract/src/` held `generated.rs` and `lib.rs`; nothing in `crates/` normalized or validated a subdomain, and the CLI sent whatever `-s` it was given and waited for the server to say `INVALID_SUBDOMAIN`.

    So the fixture file — which exists for one purpose, cross-language agreement — had one consumer, and the round trip the docblock promised to avoid was being spent on every mistyped name. `nport -s my_app` now fails in about a millisecond with `invalid-characters`. **The prediction above was right about the thirty-fourth being where nothing is claimed, and wrong about where to look**: this was a claim stated twice, confidently, in the file that would have had to make it true. The sentence to distrust is not the one with no enforcement behind it but the one asserting that enforcement *elsewhere* exists — `verify-docs` can check that a path in a layout block resolves and cannot check that a paragraph's "mirrored in Rust" resolves to anything at all.

    Built as generated constants plus hand-written rules (ADR-0045), because writing it exposed the question the missing mirror had been hiding: `RESERVED_SUBDOMAINS` is 53 names, and a second hand-kept copy is defects 22, 25 and 29 again. `schema/subdomain.json` is a third generated artifact so a reserved name is added once; only NFKC, the suffix strip and label validation are reimplemented, pinned by the shared fixtures.

    **Three things came out of it that generalise.**

    First, **the revert-check has to run against the shared fixture, not just the new code.** The mirror passed all nine normalization cases with the trailing-dot strip hoisted out of the suffix loop — a real bug producing `myapp.` — because the input that distinguishes the two lived in `subdomain.test.ts` rather than in the fixture. A shared corpus is only as shared as its weakest case; the case is now in the fixture, where it fails both languages. That is defect 21's lesson ("a test that exercises a code path is not a test of everything that path does") with the missing assertion in a *data file* rather than in a test body.

    Second, **agreeing to refuse is not agreeing.** Every length check runs before the charset check, so the unit a language counts in decides which reason the user is told. `String.length` counts UTF-16 code units, so `wire_length` does too — `chars().count()` would call two emoji `too-short` where the server calls them `invalid-characters`. A mirror that disagrees about *why* is worse than no mirror, because two error messages for one input read as two different problems.

    Third, **writing the wiring test found a live interaction nobody had written down**: `-s -myapp` never reaches the validator, because clap refuses `-myapp` as an unknown flag first. That is CLI rule 3 working, not a gap — but it means a leading-hyphen name can only arrive through `--subdomain=`, and the test that asserts the reason has to use that form. Pinned in `apps/cli/tests/refuses_early.rs`, which drives the real binary for defect 25's reason: testing `check_subdomain` proves nothing about whether anything calls it, and for two phases nothing did.

    Two smaller inaccuracies fell out of the same read, both present-tense claims about generated code. `crates/contract/README.md` and `schema/README.md` said the Rust mirror is generated "via `typify`", which **ADR-0025 rejected** in favour of the purpose-built emitter; both also still said "**Not implemented.** Phase 1.5", a phase closed and tagged `contract-v1`. And `ErrorCode::ALL`'s generated doc comment said "in registry order" when `serde_json`'s `Value` is a `BTreeMap` and sorts the keys — harmless, since every caller iterates, and now it says alphabetically.

35. **Seven ADRs were missing from the decision index, in the file that states the rule.** `docs/DECISIONS.md` says "New entries: next number, status `Accepted`, and a one-line entry in the index." The body held 44 entries and the index held 37: ADR-0038 through ADR-0044 — the whole Terraform and secrets series, plus ADR-0044, which is the one saying what to build next.

    Not a code defect, and worse placed than one. The index is what a reader scans to learn whether a question is already settled, so a decision missing from it is a decision that gets re-litigated — precisely what the file's opening line ("these are settled, and re-litigating them wastes time") exists to prevent. Found by the twenty-second's method pointed at the one list in this repository that is maintained entirely by hand and had no checker at all.

    `verify-docs` now checks both directions, which is a fourth check in a module whose docblock said three. An index row with no ADR behind it matters as much as the reverse: it promises a decision nobody wrote.

36. **A node handed out URLs it then refused to accept back.** `apps/node` builds a tunnel's URL from `CF_DOMAIN` — that is how `https://myapp.nport.dev` gets returned — while `checkSubdomain` normalized against the hardcoded `ZONE_SUFFIX`, `.nport.link`. So on any deployment except the public one, pasting your own tunnel's hostname into `-s` came back `INVALID_SUBDOMAIN` with the reason `invalid-characters`. Pasting a hostname is the single case the suffix strip exists for, and it worked on exactly one zone.

    Latent for the whole of Phase 2 and reachable by every self-hoster, which is a population `docs/SELF_HOSTING.md` has documented since Phase 0. Federation is what made it urgent rather than what caused it: ADR-0031 gives every node its own domain, so "one zone" stopped being an approximation and became wrong.

    The zone is now a parameter, defaulting to `ZONE_SUFFIX`, and a node passes `.${CF_DOMAIN}` through one `zoneSuffix(env)` helper rather than at five call sites — a missing dot would silently strip `myappnport.link` and nothing else. The reconciliation sweeper deliberately keeps the default: its input is a bare name extracted from a Cloudflare tunnel name, never a hostname, so there is no suffix to strip and parameterizing it would have been motion without meaning.

    **Three things this turned up that the fix itself did not need.**

    First, **the client had the same bug and could not have the same fix.** The CLI's pre-check runs before discovery, so it does not know which node it will use — meaning it cannot know the zone. Refusing a hostname there was the client overruling a server it had not asked yet. It now *defers*: a name that looks like a hostname and does not normalize against the default zone is passed through for the server to judge, while every zone-independent mistake (`my_app`, `ab`, `api`) is still refused instantly. One validator plus one deferral rule, rather than a second lenient copy of the rules — this repository has been bitten by two parsers for one format before (the seventeenth).

    Second, **the bound above normalization had the bug too, with a different error code.** `requestedSubdomainSchema` is a static zod object shared by every node, so it cannot know a zone either — and it was sized for `.nport.link`. A self-hoster on a longer domain pasting a hostname twice would have been refused as `INVALID_REQUEST` one layer *up*, which looks nothing like the same defect. Two bounds now exist with deliberately different names: `MAX_INPUT_LENGTH` guards the request boundary and is generous because the zone is unknown there, and `maxNormalizableLength(zone)` is exact and runs where the zone is known. Two bounds called almost the same thing would have been the real trap.

    Third, **a swallowed error cost twenty minutes and is the reusable lesson.** `MAX_INPUT_LENGTH` referenced a constant declared below it — a temporal dead zone, so the module threw `ReferenceError` on import. `pnpm codegen` failed with exactly that message, and I had run it as `pnpm codegen >/dev/null 2>&1` and read the *unchanged* generated file as evidence the change had not taken effect. **Redirecting a generator's stderr turns a loud failure into a confusing one**; the tests that would have caught it reported "no tests" rather than a failure, which reads like a config problem rather than a broken import.

The shape is nearly the same each time: **a check separated from the state change it guards** — by an `await` in the first two, by a key two requests could share in the next two, by a failure path in the fifth, and in the sixth by a `select!` arm that was never written. In every case a comment nearby asserted the invariant the code failed to enforce, which is the most reliable place to look. The passing suite caught none of them; each was found by reading, then reproduced with a test written afterwards. Every prediction that one more existed has been correct — assume a thirty-seventh.

**Where to look has shifted, and the thirty-fourth is why.** "Look where nothing is claimed" found the data-path defects and then stopped paying: 34 and 35 were both in places where something *was* claimed, loudly, and the claim was about work done somewhere else — "mirrored in Rust", "a one-line entry in the index". A rule with no enforcement is visible to anyone who reads it. **A rule that delegates its enforcement is invisible, because the sentence looks complete.** So the question to carry into the next pass is not "what is unclaimed" but "which claims are about a file other than the one making them" — and for each, go and look at that other file rather than trusting the cross-reference. Both of the last two took under a minute to confirm once asked that way.

The eighth is the one that changes how to look, because reading the code could not have found it: the code was self-consistent and the test double agreed with it. **A fake that is more generous than the API it stands in for does not test the code, it agrees with it.** The only place the mistake existed was in the gap between the fake and Cloudflare's published schema, so the check that found it was reading the schema — which is now a standing step in `docs/OPERATIONS.md` rather than a thing that happened once.

The ninth came back to the older method and shows why it keeps working: the comment next to the key said the ASN was there to stop a botnet spreading across one network, which is not something extra key material can do. **A wrong reason in a comment is worth more than no comment, because it names the property nobody had checked** — and checking that one led straight to the address itself. Both halves of the eighth and ninth are the same instruction from different directions: verify the claim, not the code that rests on it.

The tenth is the same instruction a third time, and the cheapest of the three to repeat: `requestedSubdomainSchema`'s comment said its bound existed "to stop a megabyte of text reaching the normalizer", and three fields beside it had no bound while a fourth caller bypassed the schema entirely. **A stated reason is a claim about every place it applies, not only the line it sits on.** Reading one and asking "where else is this true?" found a quadratic function nobody had timed.

**The eleventh and twelfth came from a different method entirely, and it is the one to reach for next: run the thing.** Both live in code no tier executes — `pnpm test` drives real `workerd` but never starts `wrangler dev`, never runs the `nport` binary, and never loads `src/cloudflare/dev-fake.ts`. Writing `scripts/smoke.mjs` found both inside ten minutes, after eleven passes of reading had found neither. Reading catches a claim that contradicts its code; only running catches a claim that nothing executes. `pnpm smoke` is now a tier in `docs/TESTING.md` so this stops being a thing that happened once.

The eleventh also shows the eighth and ninth lessons compounding: `docs/TESTING.md` gave a *reason* ("so reconciliation can identify them") that was the exact inverse of what the mechanism did, and following that inversion is what surfaced a defect two layers away in the sweep.

The fifteenth is the same again in the other direction — a documented promise nothing kept — and it shows why the two halves are worth checking separately. "Every 429 carries `Retry-After`" was a claim about the *response*, and the only way to test it was to make each 429 happen and look at the headers. Reading the handler would have shown one field being consulted, which looks complete until you enumerate the refusals that reach it.

**The sixteenth came from picking the area no earlier pass had opened: the data path.** Fifteen reviews had circled the control plane, the lease, the CLI's surface — everything with a documented promise to check against. `crates/core/src/proxy.rs` and `exchange.rs` have almost none, because the thing they must not do (trust a length the peer sent) is not a project decision anyone wrote down. **When the reading methods stop yielding, change the territory rather than the technique** — and prefer the code that parses bytes somebody else chose, since that is where a missing bound is a crash rather than a wrong answer.

It also sharpened the revert-check into something more specific. Reverting the fix and re-running is what proves a test is worth its line — but the first version of the `dechunk` test **passed with the bug reintroduced**, because it matched only the error *variant*, and an unbounded read reaches the same `MalformedChunk` by a different route (read to EOF, then fail to parse the hex). The assertion has to name the reason, not the shape. **A test that fails for a different reason than the one you are fixing is a test that will go green on the bug's return** — the revert-check catches that only if you read *why* it failed, not just that it did.

The seventeenth confirms the territory was the right change and adds one cheap check to repeat: **when a repository parses one format in two places, diff the two parsers.** `tunnel.rs`'s test fake and `proxy.rs`'s production parser split header lines differently, and the disagreement was visible from a two-line grep — no reasoning about RFCs needed to *find* it, only to decide which one was right. Both of the last two bugs were in code that reads bytes chosen by something outside the repository, which is where a missing bound crashes and a too-strict parse corrupts. That is now the first place to look, not the last.

The eighteenth extends that from reading to **writing**, and adds the one distinction worth keeping straight: it is the first entry here that describes something no one can currently trigger. Recording it as a bug alongside seventeen reachable ones would be dishonest, and dropping it because it is unreachable would keep an unwritten assumption about someone else's service load-bearing. The useful form is the third one — fix it, enforce it at the boundary, and write down both the rule and the reason it was safe without it, so the next person to read `request_head` does not have to re-derive Cloudflare's parser behaviour to know why the check is there.

The nineteenth is the strongest argument yet for the direction the last three took, and it names the test the others were groping toward: **ask what a tool the user already trusts would accept.** curl accepts a bare-LF head. So the author of a small server has already proved to themselves that it works, and a connector stricter than curl does not look strict — it looks broken, and it looks broken in a way that blames them. Two of the last three bugs were the same mistake against the same yardstick: `": "` versus a colon, and `\r\n` versus a newline. Both times the standard permitted the lenient reading and every widely-used client took it. For anything the connector parses that a user's own server produces, the right question is not "what does the RFC require" but "what does curl already accept" — the RFC answers whether leniency is *allowed*, and curl answers whether strictness will be *blamed on us*.

The thirteenth is the ninth's lesson again, and the cheapest place to keep applying it: a published field with a documented purpose that nothing read. `apps/node/CLAUDE.md` says a limit goes in `/v1/meta` "so clients discover rather than hardcode it" — so the check is simply *does anything call `meta()`*, and the answer was no.

**Two lessons came out of the smoke work itself, and both are about instrumentation rather than product.** First: **an assertion that passes whether or not the bug is present is worse than no assertion.** The heartbeat check went green with the fix reverted, because it waited eleven seconds against a twenty-second grace — caught only by deliberately reverting and watching it pass. Reverting a fix to confirm the test fails is now the habit, not an optional flourish. Second: **a harness that shares state between runs is measuring the previous run.** The smoke test reused one source address, so the per-source hourly quota and the ADR-0028 difficulty dial accumulated across runs until a solve was slow enough to look like the server crashing — the abuse controls working correctly, on the wrong target. Each run now uses a fresh source, and the one control it cannot avoid (the CLI cannot set `cf-connecting-ip`) is lifted explicitly for the run rather than fought.

A third came out of the fourteenth, and it is a tooling trap rather than a lesson about tests: **`mv backup.rs src.rs` preserves the backup's mtime**, so cargo saw a file older than its own artifact, considered the crate fresh, and kept the *reverted* binary. Both directions of the revert-check then looked wrong at once, which is the confusing signature to remember. `touch` the file after restoring it, or the check is measuring the previous build.

**A pass that found nothing is worth recording too, so the next one does not repeat it.** Three claims were checked and hold: `GET /v1/tunnels/:subdomain` returns exactly `subdomain`, `active` and `expiresAt` — the contract's "carries nothing an attacker could use" is true of the hand-built response, not just of the schema; **no `access-control-*` header appears on any route** and `OPTIONS` gets a 400, so R9's browser layer is real rather than assumed; and all thirty `docsUrl` slugs agree between `apps/node` and `apps/cli`, which matters because three places derive them and a mismatch would print a 404 at a user.

What that pass did produce is a **budget test**. `apps/node/CLAUDE.md` and `docs/ARCHITECTURE.md` §6 both quoted a provisioning subrequest count and nothing asserted it, so the number had drifted to "~5" when a provision actually makes **three** Cloudflare calls and a teardown four. The free plan's ceiling of 50 is hard, and a Durable Object hop counts against it, so a saga that grows a step moves the whole request closer to failing outright. `test/tunnels.test.ts` now asserts both lists exactly — a new step shows up as a failing test rather than as a stale comment — and the four places quoting the old number are corrected.

One flaky test came out of the same work, worth recording for what it was asserting: the "refuses an unsolved challenge" case used a hardcoded `nonce: "0"`, which satisfies the 4-bit difficulty these tests run at one time in sixteen. A 6%-flaky test claiming proof of work is enforced is the worst possible thing to be flaky about. It now searches for a nonce verified *not* to satisfy the difficulty.

### 2b · `crates/core` + `apps/cli` ✅

**Code-complete, never run against a live edge or a live control plane.** Everything below is built and tested; what remains is step 3 of the critical path, which is not code.

- [x] the `Transport` trait in `crates/protocol/src/lib.rs`, implemented for QUIC
- [x] promote the spike's proxy loop — the half of it that is protocol
- [x] `core::proxy` — the origin-side response handling, with the chunked-encoding regression tests
- [x] `core::event` — the `TunnelEvent` stream, carrying codes and never prose
- [x] `core::retry` — classification, the consecutive-failure budget, and jittered backoff
- [x] `core::supervisor` — the pool's decisions: start order, reconnect, rotation, give-up
- [x] `core::local_runtime` — ADR-0024's `!Send` thread boundary, implemented
- [x] `TunnelManager` — the supervision tasks, event broadcast, and shutdown
- [x] **`LocalRuntime::host`** — a long-lived `!Send` object on the confined thread, with a `Send` handle
- [x] `rpc::read_connection_response` — the response reader, extracted and finally tested
- [x] **`rpc::Session`** — holds the control stream open and exposes `unregisterConnection` (§12)
- [x] **the QUIC `Connector`**: edge discovery, dial, register, serve — the manager wired to a real edge
- [x] `core::exchange` — one edge-initiated request, from the framing to the origin and back
- [x] `core::inspector` behind an optional sink — the record, the ring, and the wiring
- [x] **`core::tunnel`** — the lifecycle the other pieces were missing: provision, heartbeat, teardown
- [x] the API client over `crates/contract` — the five endpoints, the proof of work, and typed refusals
- [x] **the CLI** — `clap` parsing, terminal rendering, `~/.nport/config.toml`, i18n (en/vi/es, auto-detected), signal handling and graceful shutdown

2b consumes the API **only** through `crates/contract`, so it develops against `wrangler dev` or a mock and never blocks on 2a.

The trait covers **dialling and stream opening and nothing else** — registration and framing are shared above it, which is what makes ADR-0017's ladder a transport swap rather than a rewrite. Its two methods are deliberately asymmetric: the control stream is client-opened and the data streams are edge-opened (`docs/PROTOCOL.md` §6), and that asymmetry is exactly what lets HTTP/2 implement it, since under h2 the client runs a *server* and the edge sends it requests. A trait built around "the client opens streams" could not express that.

It is tested against a **second implementation over in-memory pipes**, not only against QUIC. A trait with one implementor tends to end up shaped like that implementor, and the fallback's whole value rests on the shape being general — so the loopback double is the assertion that it is. That double is also what `crates/core` will drive its proxy loop against without a network.

**The proxy loop split, rather than moving wholesale.** The layering in `crates/CLAUDE.md` is explicit that `crates/core` owns "provision → connect → proxy → teardown", and `crates/protocol` "speaks the wire and nothing else". So only the half that is wire went into `connect.rs`: `request_head`, which turns a decoded `ConnectRequest` into an HTTP/1.1 request head. That mapping is protocol-defined — `docs/PROTOCOL.md` §7 fixes the `HttpMethod`, `HttpHost`, and `HttpHeader:<Name>` keys — so it belongs beside the codec that decoded them. Dialling the origin, decoding chunked bodies, and piping WebSocket bytes stay in the example until `TunnelManager` claims them, because those are about the *local* origin and not about Cloudflare's wire.

That function had **no tests at all** while it lived in the example, despite owning both the hop-by-hop stripping and the content-length recomputation — the two rules behind the chunked-encoding bug that made a real app render as hex chunk sizes. It now has seven, including one asserting a repeated header is not collapsed and one asserting a bodyless request carries no `content-length`.

**`core::proxy` took the other half.** `ResponseHead::parse` and `decode_chunked` are what turn the local origin's HTTP/1.1 answer into something the edge can carry, and both are pure — so all sixteen tests run without a socket. They include the regression for the bug a user actually hit: a chunk-size line of `1c8d` read as decimal instead of hex is where that whole class starts.

**Events and reconnect policy came before the supervisor**, because neither the supervisor nor the CLI can be written without them. `core` is headless, so emitting a `TunnelEvent` *is* how it speaks — and every failure variant carries an `ErrorCode` rather than a message, because only `apps/cli` knows the user's language. v2 built chalk-coloured English inside `Error.message` in its transport layer, which bypassed i18n entirely (defect R20); a `message: String` on any variant here would do the same thing again.

`core::retry` is pure, so the whole of §12's classification is testable without a network: `EDUPCONN` rotates (retrying the same address loops forever, because the edge is saying *that* address already holds our index), `Unauthorized` retries the same address (a fresh tunnel is still propagating), and an uninterpretable response is fatal and maps to `EDGE_PROTOCOL_ERROR` — the one code whose documented action is "likely a Cloudflare protocol change", and the failure with the largest blast radius in the system.

**Backoff is fully jittered, which the spike deliberately was not.** `examples/pool.rs` says so in a comment: one process with four connections has nothing to de-synchronise against, but a released client does — an edge blip disconnects thousands at once, and without jitter every one retries on the same schedule and re-creates the outage. Full jitter rather than `scaled ± a bit`, because a partial-jitter peak still rebuilds the herd. The fraction is a parameter so the function stays pure and its tests stay deterministic.

**`core::supervisor` holds the pool's decisions and no sockets.** Start order, reconnect, rotation, the retry budget, and when to give up are all functions of stored state and one observation, so the whole policy is tested without a timer or an edge. The task that owns sockets asks it what to do; it never encodes a rule itself. That split is deliberate after 2a: a decision buried inside an I/O loop is one nobody can test in isolation, and every one of the five bugs above lived in exactly that kind of place.

Three rules in it are worth knowing because getting them backwards is silently expensive. Connection 0 registers before the others start (§4) — launching all four at once ends with three refusals and one survivor. A **loss** reconnects immediately, without rotating and without spending the retry budget: the address was working a moment ago, the pool is short a connection until it returns, and the edge recycles connections all day, so counting those would exhaust the budget of whichever connection works hardest. And a **`Malformed` response gives up at once** rather than retrying, because that is what a Cloudflare protocol change looks like from here, and spinning on it would bury the one signal worth paging about.

**ADR-0024 is implemented rather than pending.** `capnp-rpc` holds `Rc`, so registration futures are `!Send` and `tokio::spawn` refuses them. `core::local_runtime` gives that region a thread of its own: jobs arrive over a channel, results leave over one, and only `Send` data crosses. The closure is `Send` because it must cross the channel; the future it returns need not be, which is the whole mechanism — the `Rc`s are created on the far thread and never leave it. The test that matters holds an `Rc` across an await, which is exactly the shape `tokio::spawn` rejects.

The spike put all four supervisors on one shared `LocalSet`, which the ADR calls the wrong shape to ship: it pushes a dependency's implementation detail into every consumer and serialises unrelated per-connection work. Jobs here are `spawn_local`'d, so four registrations still run concurrently — there is a test for that too. Cost is one extra thread per process, not per connection, and one channel hop on a path that already spends hundreds of milliseconds on the network.

**The connector is the sequence, and nothing else.** Claim an address, dial it, open a control stream, register, serve. Every *decision* around it already belonged to something else — `core::supervisor` says who starts and when to give up, `core::retry` says whether to rotate, `edge::AddressPool` says where to — so this module holds none. What it does own is the thing none of them could: the order.

**`Connector::connect` returns an `RpcError` for failures that never reached an RPC**, and that is a deliberate mapping rather than a shortcut. `core::retry` classifies exactly one error type, and widening it would ripple through the supervisor, the manager, and every test that drives them. A dial that never completed did not open a control stream, so `OpenStream` is literally true — and both consequences are what §12 asks for anyway: rotate the address, report `EDGE_CONNECT_FAILED`. Two tests pin that mapping, including one asserting an exhausted address pool is *not* reported as `EDGE_PROTOCOL_ERROR`, which is the code that means "Cloudflare changed the protocol" and pages accordingly.

**One socket per connection index, held for its whole life.** Upstream binds a fixed local port per index (`portForConnIndex`) so a reconnect leaves from the same source port, which is what lets NAT and the edge recognise the returning connection — materially better behind carrier-grade NAT. `quinn` will not do it for you, and the natural place to keep an endpoint is beside the connection that is about to be dropped, which silently loses the property. They live in a map on the connector instead, and three tests assert what that buys: one index keeps its port across reconnects, two indices never share one, and a rotation that crosses address families rebinds rather than reusing a socket that cannot dial the new peer.

**`core::exchange` is where the codecs meet the origin, and it mentions QUIC nowhere.** It takes a send half and a receive half, which is all `Transport` promises, so the whole module is tested over `tokio::io::duplex` against a loopback origin — including the two **golden fixtures Cloudflare's edge actually sent**, replayed end to end into a real HTTP server. That is as close to an integration test as anything here gets without a network, and it is the first time those bytes have driven the proxy rather than only the decoder.

Three things in it are worth knowing because the obvious implementation of each is wrong.

**Whether a request has a body is read from metadata, never from the stream.** The body is delimited by end-of-stream (§11), so "is there one?" looks answerable by reading a byte and seeing whether it arrives. It is not: on a bodyless `GET` that means waiting for the edge's half-close before the origin is even contacted — a round trip added to every request — and an outright hang if the edge ever holds the stream open for the response. §11 records upstream's rule, which is metadata-only, and the first draft here got it wrong before the section was re-read.

**A declared length is relayed rather than re-framed.** Re-chunking every upload would have been one code path instead of two, and it breaks origins that reject chunked requests — still common in PHP and older WSGI stacks. Chunked framing is used only when the edge itself declared chunked, which is the one case where the length genuinely is not known until the body ends.

**Nothing is buffered end to end, which changes the `content-length` rule.** §11 said "re-derive, never copy", written when the only implementation buffered the whole body to measure it. That is precisely what breaks SSE and gRPC: the response cannot start until the origin has finished producing it, which for an event stream is never. Streaming means the length cannot be recomputed, so a transformed body goes out with *no* length and end-of-stream delimits it — and the header passes through only when the body was relayed untouched. §11 now states the invariant rather than one implementation's way of satisfying it: **a length must never disagree with the bytes actually sent.**

**`core::inspector` is a sink the connector holds as an `Option`, not a buffer it always fills.** The distinction is the whole design: the desktop app attaches one, the CLI attaches nothing, and with nothing attached there are no headers cloned, no body bytes kept, and a destructor that returns immediately. Body previews still count what passed, because a byte count is free and "why is this response 40 MB?" is a question the size alone answers.

**Recording happens in `Drop`.** An exchange ends four ways — cleanly, with an error, with the stream cut, and with the task aborted during the shutdown drain — and only the first two are `return` statements anyone would remember to instrument. A destructor covers all four, which turns "every exchange appears exactly once" into a property of the type rather than of the next person's care.

**One failure has no error code, deliberately.** A stream cut mid-exchange is not `TUNNEL_LOST` or `EDGE_CONNECT_FAILED` — both claim the connection is gone, and it usually is not — and it is not `LOCAL_REQUEST_FAILED`, which blames the user's server for something it did not do. The registry was frozen at `contract-v1` for good reasons, so rather than inventing a code for a line in a local inspector, `inspector::Failure` carries either a registry code or `CutShort`. The one place a code genuinely matters is the origin being unreachable, and that is `LOCAL_REQUEST_FAILED` exactly as `docs/ERRORS.md` describes it.

**The API client speaks HTTP itself rather than adding an HTTP stack** — ADR-0029. `reqwest` brings a TLS integration that has to be argued down to exactly one crypto provider on every dependency bump, because this workspace pins `rustls` to `aws-lc-rs` for `X25519MLKEM768`, and a second provider makes `rustls` refuse to pick one *at runtime* rather than at compile time. For five JSON endpoints on our own server, with `connection: close` delimiting every body, the client is about 300 lines built on what the binary already links — including `crate::proxy`'s response reader, written for the origin side of the tunnel and reused verbatim.

Two things in it are load-bearing rather than incidental. **`POST /v1/tunnels` is never retried**, at any level: it is the one endpoint in the API that is not idempotent, and a retry leaves a provisioned tunnel nobody holds the tokens for while still spending a slot against the caller's concurrency cap. A caller that wants to try again calls the method again, which takes a **fresh challenge** — the only correct way to redo it.

And **a refusal is read for its code even when the envelope is incomplete.** The full envelope requires `requestId` and `docsUrl`; the code is the only field anything branches on. Failing to recognise `SUBDOMAIN_IN_USE` because a proxy stripped a documentation link would be exactly the brittleness ADR-0018 exists to remove, so the code is parsed on its own before the body is given up on — and a body that is not JSON at all still becomes a refusal carrying its status, because reporting "malformed" would hide a real `503` behind a parse error.

The proof-of-work solver runs on a blocking thread. It is a hash loop with no I/O, a 20-bit solve is around 100 ms, and the runtime it would otherwise block is the one serving the tunnel. Difficulty is counted in **bits, not hex digits** — the server's own dial moves one bit at a time under load (ADR-0028), and a hex-digit check could only express multiples of four.

**`core::tunnel` was a gap nobody had listed.** `TunnelManager` supervises connections, the connector makes them real, and the API client claims leases — and until this, nothing joined them. The root `CLAUDE.md` had been pointing "tunnel lifecycle logic" at `crates/core/src/tunnel.rs` for a file that did not exist. Without it the CLI would have had to provision, heartbeat, and release for itself, which is lifecycle policy in the layer whose only job is rendering.

**Provisioning is a `Result`, not an event.** A caller that cannot claim a subdomain has nothing to render and should say so and exit; making it an event would force every consumer to implement "wait for either the URL or the failure". Everything after that *is* an event, because from then on a consumer can only display what happens.

**A heartbeat failure is not fatal; a missing lease is.** The interval comes from `GET /v1/meta`, which publishes it as a quarter of whatever grace the server is running — so a blip costs nothing, retrying on the normal schedule is the whole response, and an operator who shortens the grace gets a client that follows (ADR-0037). It was a hardcoded 30 s against a published value nobody read, which meant the grace could not be shortened at all. What ends the tunnel is the server saying the lease no longer exists — no number of retries brings it back, and a client still beating at a tunnel nobody can reach is R1's "looks healthy, serves nothing" state exactly.

**The teardown gets one attempt and no retry.** Releasing the lease is idempotent and skipping it is safe, because the lease expires on its own — so a shutdown path that waited on the network would hang precisely when the network is what failed, and a user pressing Ctrl+C is entitled to a prompt exit. The one place it *is* worth doing eagerly is a lease that was claimed and then could not be connected to: releasing it there returns the name immediately instead of holding a hand-picked subdomain for its full duration.

**The CLI is four of v2's defects, in the order `main` does things.** Parse first, so `--help` and `--version` answer before a config file is read or a socket opened — v2's `nport -v` hung on a fresh install behind a prompt. Probe the local port *before* provisioning, so a closed port is `LOCAL_PORT_CLOSED` rather than a URL that answers 502. Never prompt, and never detect a TTY (ADR-0019). And make shutdown structural: `Tunnel::shutdown` consumes the value, so the second Ctrl+C has no second shutdown to start — it exits with 130 and leaves the lease to expire, which `docs/API.md` guarantees is safe.

`nport -s app 3000` has a test of its own. v2 parsed the port positionally only, so that command tunnelled the default port while printing a URL that looked entirely correct.

**The URL goes to stdout and everything else to stderr**, so `URL=$(nport 3000)` works — without `--quiet`, which is now a way to suppress the banner rather than the only way to script the CLI. That was not true until the twelfth bug below: the banner was one stdout string carrying the URL and three lines of decoration. No colour, no spinner, no cursor movement anywhere: the output has to be identical in a terminal, in CI, in Docker, and through a pipe, and a line that redraws itself is unreadable in the last three.

**Not every error code is translated, and the gap is deliberate rather than unfinished — but it was six codes wider than intended.** The registry has thirty; the six in `i18n.rs`'s `UNTRANSLATED` list are server-side or would only reach a user through a bug in the client, and they render as the code plus its documentation URL: a worse line than a sentence, a much better one than a guess, and one that cannot go stale because the page behind it is generated from the same registry. Everything else is translated into all three languages, and **a test now enforces that in both directions**, so adding a code to the registry forces a decision instead of falling through. Six client-facing codes had been falling through, including `EDGE_REGISTRATION_REFUSED` — the ending of every `pnpm dev` run, and the likeliest real edge failure — which printed as a bare `0: [EDGE_REGISTRATION_REFUSED]` beside three sibling edge codes that all had prose. A missing *interface* string, by contrast, was always a compile error: that catalogue is a match over an enum, not a lookup that can return `None`.

**`TunnelManager` owns sockets and timers and no rules.** Every decision comes from `core::supervisor`; this layer only carries them out. It is generic over a `Connector`, so the whole supervision loop — backoff, rotation, giving up, the pool surviving one dead index — is tested against fakes with no edge at all. `TunnelHandle::shutdown` **consumes the handle**, so v2's double-Ctrl+C double-delete (defect R19) does not compile rather than being guarded at runtime.

**Shutdown drains rather than aborts**, which it did not at first. The manager stopped by calling `task.abort()` — cutting connections without `unregisterConnection`, which drops in-flight requests on the floor and leaves the edge routing to a connection that is gone. `Transport::close`'s own documentation says exactly that this must never happen (§12), so the code contradicted a comment three files away. It now signals, waits for each connection to unregister and drain, and only cuts if the grace period expires — reporting `Stopped { drained: false }` so the CLI can say `SHUTDOWN_TIMEOUT` instead of claiming a clean stop.

**The connector is blocked on something neither crate can do yet, found while starting it.** `Connection::serve`'s contract says an implementation must unregister and drain, not just close. It cannot: `crates/protocol` has no `unregister_connection` at all, and `register_connection` drops its `RpcSystem` when it returns, which resets the control stream. `docs/PROTOCOL.md` records that the edge *tolerates* this — connections served for 30 minutes with the stream closed — so Phase 1 was right not to care. §12's graceful shutdown is a different question, and it needs the stream held open for the connection's whole life.

That implied a second gap one layer down, now closed. `LocalRuntime::run` is run-to-completion: a closure goes over, a `Send` value comes back, and nothing can be held open. `LocalRuntime::host` builds a `!Send` object on the confined thread and returns a `Hosted<T>` handle; the object never moves, and callers send closures that borrow it.

The property that makes it useful is that **`Hosted<T>` is `Send` even when `T` is not** — it carries no `T`, only the ability to ask for work on one — so an ordinary `tokio::spawn`ed connection task can own a handle to a capnp session it could never hold directly. Calls are served one at a time, which is correctness rather than a limitation: an `RpcSystem` is not safe to drive concurrently, and a session interleaving `unregisterConnection` with something else would be a protocol bug.

Remaining order: `rpc::Session` → QUIC connector. Doing the connector first would still mean writing a shutdown path that silently cannot work.

**The session cannot replace `register_connection`, so the response reader was extracted instead.** `examples/spike.rs` calls `register_connection` *outside* a `LocalSet`, and a session has to `spawn_local` its `RpcSystem` driver — so the two need different drivers and both must exist. What must not differ is their reading of what the edge said, which is now one function used by both.

That function had never been tested. It is where both of registration's traps live: the response has **two hops with the same name** — the results struct's `result` pointer holds a `ConnectionResponse` whose own `result` is the union, and reading the outer one compiles — and `retryAfter` is **nanoseconds**, a Go `time.Duration`, where reading milliseconds gives a 1000x wrong backoff during an incident. Both now have hermetic tests built from in-memory capnp messages, plus one for a negative `retryAfter`: the field is signed, and casting blindly to `u64` turns `-1` into roughly 584 years, which every caller would read as a permanent failure.

**`rpc::Session` exists.** It opens the control stream, drives its `RpcSystem` on a `spawn_local`'d task, and exposes `register` and `unregister`. A spawned driver rather than `select!` because a session has to keep polling *between* calls — with `select!` the edge's messages would go unread and the stream would stall.

`Session::open` **panics outside a `LocalSet`**, deliberately: a session with nothing polling its system would silently never make progress, which is far worse to diagnose than a panic at construction.

**It is verifiable only against a live edge**, exactly like `register_connection` — there is no capnp peer to test against, which is why `docs/TESTING.md` puts registration in the live tier. Two pieces were pulled into the hermetic tier instead: the response reader above, and the death signal. That signal carries a trap already hit once in `core`'s shutdown — `watch::changed()` fires only on a *transition*, so a stream that died before a call would wait the full RPC timeout rather than failing at once, which on the shutdown path is the difference between a prompt exit and a five-second hang. Three tests cover it: already dead, still alive then dying, and a driver whose sender was dropped.

Worth noting what this does *not* block: the manager already treats a connection that returns from `serve` as safe to cut, so the only thing missing is the unregister call itself. The drain, the deadline, and the `Stopped { drained }` reporting are all in place and tested.

Fixing the abort exposed a second half: two of the waits inside a connection task ignored the signal — the poll for the lead to register, and the staggered start sleep, which is up to three seconds for the last index. Since the drain waits for *every* task, an index asleep waiting its turn would burn the whole grace period doing nothing. A test caught it as `drained: false` when it should have been `true`.

Writing its tests found a real design hole. `Supervisor::exhausted` only reported "every connection gave up" — but §4 gates indices 1..N-1 on connection 0 registering, so a lead that dies *before ever registering* leaves the rest in `Waiting` forever and that condition is never true. The tunnel would hang, healthy-looking, having never carried a byte. Worse than failing: a CLI would sit there instead of exiting non-zero. A lead that gives up having never registered is now terminal, and a lead that dies *after* registering still is not, because by then the others are serving.

The spike's copies are gone rather than left to drift, which needed `nport-core` as a **dev-dependency** of `crates/protocol`. That is a cycle, and it is deliberate: Cargo permits it, it stays out of `nport-protocol`'s library graph, and the alternative was two implementations of the dechunker with only one of them tested — while the untested one is what runs against the live edge. Outside `[dev-dependencies]` it would be the architectural regression `crates/CLAUDE.md` warns about.

**Gate G2 — a port is open on the internet. The project's first real milestone.**

`nport 3000 -s test` works end-to-end against the deployed API on macOS, Linux, and Windows, including WebSocket, graceful Ctrl+C, and server-enforced expiry. It needs 2a and 2b only; **2c is not part of it**, which is the whole reason the gate sits here rather than after the website.

**Five of six criteria met, 2026-08-06.** The count is the table below — six criteria, five met.
This line said *"four of five"* while the status table at the top of this file said *"five of
six"*, which is the shape of a number nobody re-derives.

The first tunnel served real traffic from a laptop: `nport 8099 --backend https://api.nport.online`
provisioned a lease, opened four HA connections to Cloudflare's Hong Kong edge (`hkg09`, `hkg10`,
`hkg01`, `hkg08`), and returned the origin's body **byte-identical** over HTTP/2 with a `cf-ray`
header. Ctrl+C drained and exited; teardown left the hostname at `NXDOMAIN`, so both the tunnel and
the DNS record were removed. The per-source hourly cap then refused a reclaim with
`CREATE_QUOTA_EXCEEDED`, which is `docs/ARCHITECTURE.md` §7 working rather than a fault.

A real-tunnel smoke harness then made that repeatable and cross-platform. Every staging deploy now
runs `scripts/smoke-live.mjs` on **ubuntu, macos and windows**, and each one provisions a real tunnel,
checks a byte-identical body, a 404 passed through as a 404, ten concurrent requests, and **twenty
WebSocket messages echoed in order**.

| G2 criterion | State |
| --- | --- |
| macOS | ✅ locally and on `macos-latest` |
| Linux | ✅ `ubuntu-latest` |
| Windows | ✅ `windows-latest` |
| WebSocket | ✅ 20 messages in order, on all three |
| Graceful Ctrl+C | ✅ on POSIX. **Windows is not covered**: there is no `SIGINT` to send a child process, so the drain path cannot be exercised the way a user would exercise it |
| Server-enforced expiry | ✅ an abandoned lease is reclaimed in ~120 s, matching `HEARTBEAT_GRACE_SECONDS` |

Expiry is checked by `--expiry`, which is the interesting half of v2's defect R6: the client is
`SIGKILL`ed so it never releases anything — the crash, the closed laptop, the severed network — and
the assertion is that the **DNS record disappears**, since that is the one thing only the server can
do. "The URL stops serving" would prove nothing: killing the connector does that instantly. The
record held for 106 s, flapped while the deletion propagated across resolver PoPs, and was gone by
137 s. It runs nightly rather than per deploy, because it costs an extra create and two and a half
minutes for a property that does not change between commits.

**Two things are left, and this paragraph named only the first.** Ctrl+C on Windows is a limitation
of the harness rather than of the product — there is no `SIGINT` to send a child process there, so the
drain path cannot be driven the way a user drives it. **The second is defect 205**, which says of
itself that it *"is the last thing standing between this and gate G2"*: an otherwise healthy tunnel
answers 522 to roughly one request in five, from inside the same colo that serves the other four. The
ticks below were all earned before that was known, and none of them is withdrawn — every one was
genuinely observed — but a gate whose sentence is *"works end-to-end"* is not closed while a fifth of
requests do not. Everything else on this gate has now run against the live API on three
operating systems: the connector, the provisioning saga, the compensations, the ownership-proof
teardown, the server-authoritative expiry, and the abuse controls.

Four defects surfaced getting here that nothing offline could have found — `fetch` called with the
wrong receiver so *every* Cloudflare call raised `Illegal invocation`; the site's build script
invoking itself until the runner died; staging's client-version floor refusing the only build that
would ever point at it; and a Workers account with no `workers.dev` subdomain, which blocks all
script uploads. Three more were in the harness rather than the product, and each looked like a
product fault: negative DNS caching, a mistyped WebSocket GUID, and a frame decoder that assumed one
TCP read is one frame.

### 2c · `apps/web` ⬜

**Starts after Phase 5**, not alongside 2a and 2b, and no longer merely "after G2" — that gate closed on 2026-08-06 and federation took the slot (ADR-0044). The tracks are still technically parallel — 2c consumes the contract and touches nothing the tunnel needs — but a site that markets a tunnel nobody has yet opened is the wrong thing to be building, and reviewing the design surfaced enough open questions in it to make the sequencing worth stating rather than assuming.

Next.js + OpenNext; v2 marketing parity (section order and copy per `apps/web/CLAUDE.md`); MDX user docs; `/errors/[code]` pages generated from the contract; SEO parity including the four JSON-LD blocks; one GA4 property.

**`/errors/[code]` is done, and it went first for a reason worth recording.** It was not really new work: every error envelope `apps/node` returns carries `docsUrl: https://nport.link/errors/<slug>`, `apps/cli` prints that URL as the *whole* remedy for the seven codes it does not translate, and `crates/cli/src/i18n.rs` justifies leaving those untranslated on the grounds that "the page behind that URL is always current in a way a hand-written translation is not". Thirty-three such URLs existed and none of them resolved. The same shape as defects 34 and 35 — a claim about work done somewhere else — and the cheapest slice of 2c to boot, since the content is generated from the registry rather than written.

Two things it settled. The **mockup does not design these pages** (it specifies the five marketing sections), so they follow `packages/design-tokens` and that is now written down rather than inferred. And `apps/web` has its **first test tier**: Vitest unit tests asserting one page per code and that every `docsUrl` round-trips. Playwright and its visual baselines (ADR-0023) are still ahead and are their own task — standing up browsers in CI is not something to bolt onto a page.

The approved design is `docs/mockup/NPort Site.dc.html` — read `docs/mockup/README.md` first.

**`#compare`'s placement is settled**: between `powered-by` and the CTA. That is where the mockup puts it relative to features and download, it leaves the v2 sequence intact, and it is the strongest position — a reader who has just seen what the product does is the one asking how it differs.

**The design's copy is not shippable as written, which is the more interesting finding.** It was drawn for the finished product, so its hero and four of its eight features advertise a desktop app (Phase 4), a live request inspector (Phase 4), and request **replay** — which is on the Deferred list at the bottom of this file. Two comparison-table rows have the same problem, and one of them claims an inspector *against a named competitor*.

Transcribing it would have put false claims on a public page. Rewriting it would have lost the design. So `apps/web/src/content/site.ts` keeps every claim with a `ships` tag and a reason, renders only what is true at 3.0, and `site.test.ts` fails if that ever stops being true — Phase 4 becomes a status flip rather than an archaeology exercise. The mockup's own README rule 4 is what licenses this: "the design is not the authority on behaviour... those win and the design is wrong."

The general lesson is worth more than the fix. **A design mockup is a claim about a finished product, and a site ships before the product is finished.** Anything transcribed from one needs a date attached, and the check has to be mechanical, because the copy reads as true right up until someone tries the feature.

**The SEO surface is done**: the four JSON-LD blocks, `sitemap.xml`, `robots.txt`, and a canonical per page. It is the same finding one layer down — structured data is copy nobody reads, so parity with v2 meant *not* copying most of it.

- v2's `SoftwareApplication` declared `softwareRequirements: "Node.js"`, false since ADR-0002 replaced the bundled binary with a native Rust connector, and `softwareVersion: "2.1.3"` with two hardcoded dates that had gone stale. All four fields are gone rather than corrected; `featureList` is now **derived from `src/content/site.ts`**, so the `ships` tags that keep the grid honest keep the markup honest too.
- v2 shipped a **`FAQPage` block whose five questions appeared nowhere on the page**, which is invalid by Google's own rule that the Q&A be visible on the source page. `#faq` exists because that block does — an eighth section, not in the mockup, appended after the CTA rather than inserted into the fixed sequence.
- v2's sitemap listed four `#fragment` URLs as separate documents. This one lists 35 real ones, and the 33 `/errors/<slug>` pages matter most: nothing on the site links to them, so a crawler that is not told about them never finds them at all.
- A canonical URL set once in `layout.tsx` would have been inherited by every route and asked Google to drop all 33 of those pages. Each page states its own through `pageMetadata()`, and a test asserts it, because nothing renders a canonical tag and the failure is therefore silent.

Also fixed while here: **four component comments cited the wrong `apps/web/CLAUDE.md` rule number** — off-by-ones from the previous commit. A cross-reference pointing at the wrong rule is worse than none, and unlike the checks above this one is not mechanisable, since every wrong number was still in range.

**The Playwright tier is up — 23 specs against the built Worker (ADR-0048) — and it immediately found defect 37, which is the most alarming one on this list.**

**Defect 37: all 33 `/errors/[code]` pages returned 404 from the deployed Worker.** Every layer said they were fine. `next build` prerendered 33 pages, `src/lib/error-codes.test.ts` asserted one page per code and passed, the sitemap listed all of them, and the two routes anyone checks by hand — `/` and `/errors` — worked, because they are fully static and get inlined into the Worker. The broken routes were precisely the set nothing on the site links to, and precisely the set the product deep-links users to from a failing terminal. The cause was `open-next.config.ts` configuring no incremental cache, on the reasoning that nothing revalidates: true, and irrelevant, because that cache is also where prerendered pages are *stored and read back from*. `staticAssetsIncrementalCache` fixes it with no new binding.

Three lessons, in order of how much they generalise:

1. **This is the third instance of the same shape** — defect 34 (two files claiming a Rust subdomain mirror that did not exist), defect 36 (a node normalizing against a hardcoded zone it did not serve), and now a page count asserted by a test that never fetched a page. Each was a claim about work done *somewhere else in the pipeline*, and each was invisible to the layer making the claim.
2. **A test tier is worth what its weakest realism assumption is worth.** Everything before this ran against `.next/` or a fake; the artifact that deploys had never been asked a question. `apps/web/CLAUDE.md` had even written down the failure mode — "deploys an empty site that returns 200" — which is a warning, not a check.
3. **The investigation itself had a false start worth recording**: probing with bare `wrangler dev` reproduces the same 404s against a perfectly good build, because `populateCache` only runs under `preview`. Half an hour went into a symptom that was partly the measurement. That is now a comment in `playwright.config.ts`, where the next person hits it.

Two of the new specs are there because a unit test cannot reach them: **every** URL in `sitemap.xml` is fetched, and every `FAQPage` question is asserted visible on the page. And one of the specs was itself rewritten twice — an early version compared the theme script's position to the first stylesheet's, which is not the guarantee (Next hoists stylesheets via `data-precedence`) and raced React's float management, so the same code passed and failed on consecutive runs. It now reads the served HTML. A flaky test in this tier is worse than no tier at all, which is ADR-0023's own argument turned back on itself.

**Visual baselines are wired and not armed.** ADR-0023 pins them to Linux; none has been recorded, because a macOS-recorded snapshot would fail every CI run, which is exactly the churn the original objection described. `apps/web/e2e/visual.spec.ts` is skipped behind `NPORT_VISUAL=1` and `docs/TESTING.md` carries the one command that records it. Same category as G5: the remaining step needs a machine this is not.

> **Armed, 2026-08-08.** The machine turned out to be reachable after all: the runner that compares the baselines can record them. `web-e2e` records and uploads on a `[record-baselines]` marker, the artifact was downloaded and **both images were looked at** — the doc's own rule, and the one step that a blank page or a broken build would otherwise pass — and `__screenshots__/linux/` is committed. The guard is now `process.platform === "linux"` rather than `NPORT_VISUAL=1`: dropping it outright would have made every local `pnpm test:e2e` fail on a missing `darwin/` snapshot, and recording one to satisfy that would have committed the drifting second baseline ADR-0023 exists to prevent.

**Defect 38: three files said the CLI flag reference was generated onto the site. Nothing generates it, and there is no page for it.** The root `CLAUDE.md` listed it among the things "generated because a human and a program must both agree on" them; `crates/CLAUDE.md` told anyone adding a flag to "run `pnpm codegen` to refresh the generated flag reference on the site"; `apps/web/CLAUDE.md` said "also generated". The word *flag* does not appear anywhere in either codegen script, `schema/` holds five artifacts and none is a flag reference, and `/docs` does not exist. The three claims are corrected to say so, using the same "not yet" convention the layout blocks use.

**This is the fourth instance of one shape**, after defects 34, 35 and 37: *a document asserting work that lives somewhere else in the pipeline*. The pattern is specific enough now to name — a cross-file claim is only as true as the last person who checked it, and none of the four was caught by a test, because in each case the thing asserted was the absence of code rather than the behaviour of code. `verify-docs` catches a path that does not exist; it cannot catch a *capability* that does not exist. That is the gap worth closing next, and it may not be closable mechanically.

**The generated half is done.** Option (a) of the three considered: `crates/cli` gained a `lib.rs` (since ADR-0087 the whole library crate `nport-cli`, with its binary in `apps/cli`), `crates/xtask` depends on it, and `cargo xtask codegen` walks `Args::command()` into `schema/cli.json` — nine flags, one positional, each with its short, long, value name, help text and whether it takes a value at all. Exact rather than parsed, so it cannot disagree with `--help`; the alternatives were a hand-kept table with a test comparing it to clap (a second place to edit, forever) and parsing `--help` output (ADR-0018's mistake one layer down). `xtask` sits outside the `protocol → core → {cli, desktop}` graph — a build tool reading the tree is not a consumer of it — and `docs/conventions/rust.md` now says so, because the edge looks wrong at a glance.

Two things only reading the built output caught, both now tests: clap has not injected `--help` and `--version` until `Command::build()` runs, so an unbuilt walk silently omits two flags the binary accepts; and before that same call `--quiet` reports itself as taking a value named `QUIET`, which would have published `--quiet QUIET`. Reading a builder mid-construction gives you the shape the author wrote rather than the shape the binary parses.

**And the page now renders it.** `/docs/cli` reads `schema/cli.json` through `src/lib/cli-reference.ts`, so a flag added to `args.rs` reaches the site with no edit to the page — verified by adding one, regenerating, and finding it in the built HTML. An e2e spec asserts the rendered table is exactly the binary's flag set, which is the assertion the three false claims were really about.

**The MDX docs are live**, which was the last substantial 2c item: `@next/mdx` under Turbopack, `/docs` as an optional catch-all where the index is the `""` slug, and `src/mdx-components.tsx` mapping every element to design tokens — Tailwind's preflight strips heading sizes and list markers, so that file is the docs' entire stylesheet and an unstyled page looks like a broken build. Two pages so far: getting started, and the generated CLI reference.

Three decisions in it worth keeping. **`export const meta` rather than front-matter**, because it is a native MDX export that is typed by `src/mdx.d.ts` and needs no remark plugin — `@types/mdx` was installed and removed, since it types the default export and says in its own comment that it cannot type the named ones, which is the half that matters. **A registry rather than a directory scan**, because `generateStaticParams` runs at build time and a Worker has no filesystem — with `docs.test.ts` reading the directory and failing if the two disagree, since a hand-kept list is the shape defects 34, 35, 37 and 38 all had. And **`Docs` in the navbar**, which the mockup does not draw because it was drawn before there were docs: a docs site with no entry point from the home page is the discoverability half of the bug that left 33 error pages unreachable.

**The OpenGraph card is done**, and it is a build-time PNG rather than a request-time one: the segment is static, so Next runs Satori during the build and the Worker serves 53 KB of bytes. Verified through the built Worker and by looking at the image, not by assuming — a 1200×630 PNG, with `og:image` injected into every page from the file convention alone.

Two things it changed elsewhere. `twitter.card` moves from `summary` to `summary_large_image`, which was only ever `summary` because promising a large image with no image renders worse than not promising one. And `HERO` moves into `src/content/site.ts`: the card and the page now render the same headline and the same install command, where before the command was typed into two components and the headline into one. A social card that disagrees with its page is read by more people than the page and checked by nobody.

**Satori has no CSS pipeline**, so the card cannot use Tailwind or a custom property, and rule 4's "no raw hex" cannot hold literally. It holds mechanically instead: `src/lib/og-colours.ts` copies three values and `og-colours.test.ts` parses `tokens.css` and fails if the copy drifts — the same arrangement `crates/contract/src/subdomain.rs` uses for the subdomain rules, and the reason `globals.css`'s two stray hex values were worth fixing rather than tolerating.

**2c is code-complete.** The last two user doc pages are written — configuration and troubleshooting — bringing `/docs` to four, and both were written from the code rather than from `docs/`, which is the direct lesson of defect 39.

Troubleshooting is organised by **symptom rather than by code**, and links nine error pages rather than restating them: the registry already generates cause and action for all 33, so a copy here would be a second source going stale (rule 3). The one genuinely additive thing it says is the `Host`-header case — a local server that rejects requests whose `Host` it does not recognise sees `myapp.nport.link`, not `localhost`, and that is the failure most likely to look like NPort's fault when it is not.

`docs-links.test.ts` checks every internal link in the MDX against the routes the app actually serves. Nine of them are error slugs, and a typo'd slug is a 404 handed to somebody already debugging — defect 37 with the arrow reversed. `verify-docs` checks relative links in `docs/`; it does not read MDX, so this is the same guarantee for the other half of the documentation.

**2c has no code left open.** The visual baselines are armed (above), which was the last item. G2c wants the site deployed, which is an ops step (`docs/DEPLOYMENT.md`).

**Defect 40: the PR template asked contributors to confirm a file compiles that has never existed.** `.github/pull_request_template.md`'s protocol section carried the checkbox "`src/h2.rs` still compiles (ADR-0017)", and `docs/CONTRIBUTING.md` and `crates/protocol/CLAUDE.md` rule 6 both stated it as a present obligation. `crates/protocol/CLAUDE.md`'s own layout block says `NOT YET WRITTEN` eight lines above the rule.

This is the purest instance of the shape yet: a **check that cannot be performed**, on the most-read document in the repository. Its only possible outcome is a contributor ticking a box without looking, which is worse than no box — it teaches that the list is decorative.

The fix is also the more useful rule. "Must keep compiling" is not something a human should verify: `cargo clippy --all-targets` compiles every module the crate declares, so the real obligation is **declaring `h2.rs` in `lib.rs`** when it is written. An undeclared module is invisible to the build, and that is the only way this fallback can actually rot. All three places now say that, and say it does not exist yet.

**Two sweeps behind it, both of which found nothing else and are worth recording as negative results.** Every `pnpm <script>` named in any document exists. Every backticked path resolves, once the 100-odd false positives are discounted — `docs/PROTOCOL.md` alone cites ~40 cloudflared Go paths deliberately (`connection/quic.go` and friends), and the rest are MIME types, GitHub slugs and branch-name examples. Combined with the `SCREAMING_SNAKE` sweep from defect 39, that is three attempts at a general "documented thing exists" check and three findings that it is not mechanisable at the repository level. What *is* checkable is a table or a list with a single authority behind it — which is what the two checks that did land verify.

**Defect 39: `docs/SELF_HOSTING.md` documented a configuration surface that did not exist.** Found while gathering facts to write a self-hosting doc page, which is a good argument for writing user docs from the code rather than from the contributor docs.

Of the eight vars in its tuning table, **five had never existed** — `TUNNEL_MAX_AGE_HOURS`, `HEARTBEAT_TIMEOUT_SECONDS`, `MAX_LEASES_PER_SOURCE`, `MAX_CREATES_PER_HOUR`, `RESERVED_EXTRA` — and the three real ones carried no real values ("tuned", "current"). It also documented `nport --set-backend` and `NPORT_BACKEND_URL`, neither of which the CLI has ever had, as two of the "three ways in precedence order" to point a client at your deployment.

Two of the errors were worse than wrong names:

- It recommended **`POW_DIFFICULTY_BITS = 0`** to disable proof of work on a private instance. `packages/worker-kit/src/pow.ts` sets `MIN_BITS = 1` and `issueChallenge` throws a `RangeError` outside `1..32`, so following that advice makes every provision fail. The Limits section then built a security note on the same false premise. PoW cannot be turned off; the honest framing is that it prices bulk abuse and never stops a single determined caller, so Cloudflare Access is the answer if the URL leaking matters.
- A bolded paragraph told operators to **add their zone's hostnames to `RESERVED_EXTRA`** before going live, warning that the reserved list "is the only thing standing between a user and your DNS". The warning is correct and there was no such var. The list is `RESERVED_SUBDOMAINS`/`RESERVED_PREFIXES` in `packages/contract/src/subdomain.ts` — a build-time constant shared with the Rust client (ADR-0045) — so reserving a name is a code change and a redeploy, which the page now says.

**`verify-docs` now pins that table to `apps/node/wrangler.jsonc`**, checking both that each var exists and that the documented default matches, and failing loudly if the `## Tuning` heading it keys on ever disappears.

The general version was **prototyped and rejected**, which is the more useful finding. "Every `SCREAMING_SNAKE` token in the docs must appear somewhere in the source" surfaced 12 tokens, of which 10 were legitimate: seven Phase 3 CI secrets for workflows that do not exist yet, an HTTP/2 frame name in `docs/PROTOCOL.md`, and this page's own new prose *saying* two vars do not exist. Ten exceptions is an allowlist, and an allowlist behind a guarantee is what `verify_docs.rs` already distrusts in two places. So the fifth instance of the "claimed elsewhere" shape is only partly mechanisable: a table with a single authority behind it can be pinned, and prose cannot.

**Gate G2c.** The site builds, deploys, and passes its own checks. It gates the 3.0 announcement, not the tunnel.

## Phase 3 — Release pipeline and beta 🟡

Cross-compile matrix on native runners (`cross` only for the two musl targets); the nine npm packages; `cargo publish`; Homebrew tap; Scoop manifest; GitHub Releases with provenance attestation; `smoke.yml`; **`protocol-canary.yml`**.

Publish `3.0.0-beta.N` and iterate on real user reports.

**Gate G3.** Seven consecutive green nightly smoke runs across six OS targets before `3.0.0` is tagged `latest` on npm.

## Phase 4 — `apps/desktop` 🚧

Deliberately last: it consumes a *stable* `crates/core`, and building it earlier would churn core's API for a GUI that no one is using yet. **Started 2026-08-08**, once that was true.

Tunnel list and one-click start; tray integration; the traffic inspector over `core::inspector`; settings; auto-update via the updater manifest; signing and notarization per platform.

**Done:** the `nport-core` edge and the event boundary; the mockup's shell — sidebar, toolbar, five
reachable destinations; Tunnels with the full card, lease bar, empty slot and a stat grid whose three
figures are all real; New tunnel with validation against `packages/contract` and the CLI mirror; the
**Inspector**, streaming `core::inspector` live with the mockup's filters and detail tabs; and
**Settings**, reading and writing the CLI's own `~/.nport/config.toml`.

**Left:** the menu bar and window lifecycle (§9), onboarding (§12), the Nodes screen (§3), and an
i18n framework for the window's own strings. **History (§8) landed 2026-08-12** and with it the last
placeholder screen: all five the mockup draws are now real, and `coming-soon.tsx` is deleted. `docs/FEATURES.md` is the
checklist and is ticked as these land. The request list's virtualization (rule 11) landed 2026-08-12.

**Started 2026-08-08 with the `nport-core` edge**, which is the dependency the whole phase ordering was
waiting for: `core` is stable, so consuming it no longer churns it. `apps/desktop/src-tauri` now depends
on `nport-core` and `nport-contract`, and `src-tauri/src/events.rs` is the boundary everything else in
the app reads from — `TunnelEvent` translated into a `UiEvent` the WebView can parse.

`state.rs` and `commands.rs` followed: a registry of running tunnels keyed by the **claimed**
subdomain, and `start_tunnel` / `stop_tunnel` / `list_tunnels` over it. The registry is generic over a
`Described` trait rather than holding `Tunnel` directly, which is what makes its bookkeeping testable —
`Tunnel` has no public constructor and starting one means provisioning against a real control plane, so
a registry that stored it concretely would be reachable only by a test CI cannot run. Six tests cover
the parts worth covering: duplicate names hand back what they displaced rather than leaking a live
tunnel, `list` is sorted so rendered rows do not jump, and `drain` empties.

`events.rs` is a **separate type rather than a `Serialize` on `TunnelEvent`**, for three reasons of which the
third decides it: `core` would be growing a wire format it exists to not have an opinion about;
`Duration` has no JSON representation; and `TunnelEvent` is `#[non_exhaustive]`, so the match needs a
wildcard arm and a variant added upstream forwards as **nothing** — the desktop's version of the CLI's
`_ => Vec::new()`. The separate type does not fix that; `every_variant_this_build_knows_translates`
does, and it also asserts no two variants share a payload, because a copy-pasted arm renders the wrong
thing rather than nothing and is harder to spot. The three places that said this file did not exist yet
now say it does.

**The Tunnels screen is the first of the five**, and building it found the gap the event boundary
had left: **only `Provisioned` carries a subdomain.** Every connection variant carries an index, which
is 0..3 for *every* tunnel — unambiguous for a CLI running one tunnel, useless for a list where
`ConnectionLost { index: 2 }` could belong to any row. Events now travel in a `TunnelMessage` envelope
that names the tunnel, rather than each variant growing a field it could forget to carry.

State lives in `src/lib/tunnel-state.ts` as a pure reducer, which is what let `apps/desktop` have a
test tier at all — 16 Vitest cases, no DOM. The ones worth having: `degraded` is a real state and not a
failure (the edge recycles connections, so a tunnel at three of four is still serving), `stopping` is
sticky so a draining tunnel does not walk backwards through `degraded` to `starting`, and a retry does
not double-count a loss. Verified by breaking each rule and watching the matching test fail.

**Two things the mockup draws are deliberately not rendered**: the request count and the Inspect
button. Both need `core::inspector`, which the app does not enable yet. The mockup is the authority on
what the finished app looks like, not a licence to draw a number the app cannot compute — "0 requests"
beside a tunnel serving traffic is worse than no mention of requests.

**New tunnel is the second screen**, and with two destinations the sidebar became worth building.
Form rules are pure and tested — a port that rejects `3000abc` (which `parseInt` would read as 3000
and tunnel to a port the field does not show), and a subdomain checked against `packages/contract`
rather than against a copy of its rules. That test asserted the coarser rejection reason and the
contract returned a more specific one, which is deferring working as intended.

> **Reversed, 2026-08-08, on the operator's instruction: "follow exact the mockup".** The judgement
> below was wrong in a specific way worth keeping. Missing *data* was treated as a reason to delete
> the *element* — the slots meter, the stat grid, two nav items, the option toggles and the lease bar
> all went, and with them the design. The mockup is the authority on **what is there**; a missing
> backend changes the **value**, not the layout. Every element is now drawn, with `—` where a number
> would be a false claim and an inert control where the feature is deferred. `docs/mockup/README.md`
> rule 4 remains the only exception, for a genuine conflict with an invariant. The reasoning below
> stands as an account of what each gap actually is.
>
> Two of the gaps closed rather than being drawn inert, because the data existed and was not being
> asked for: **the slots meter and the lease bar are the server's own numbers**, from
> `GET /v1/meta`'s `maxConcurrentPerSource` and `tunnelDurationMs` — a `server_limits` command now
> reads them. **Edge region is the colo** the connections landed on, which `ConnectionUp` has
> carried all along.

**Four things the mockup draws are not built, each for a different reason, and the reasons are the
useful part.** *Require basic auth* is in Deferred below — a toggle would promise what the server
cannot do. *Open inspector on start* would navigate nowhere. The **availability hint** cannot exist:
there is no endpoint for it, and adding one would be a free subdomain-enumeration oracle on an
account-free service — so the hint says whether a name is *valid*, and the server stays the only
thing that can say whether it is *free*. The sidebar's **slots meter** shows "2 of 3", and that cap
is the server's `maxConcurrentPerSource`; hardcoding 3 would be a client asserting a limit the server
owns, wrong the moment a self-hoster tunes it.

The mockup's static `.nport.link` suffix is off for the same family of reason: this app talks to
whichever backend it is pointed at, and a self-hoster's zone is not ours to print.

**The subpath import is worth remembering.** `@nport/contract` pulls zod in for its request schemas
— 82 kB of a desktop bundle that needed pure string rules. `@nport/contract/subdomain` imports
nothing, and the export exists for exactly this.

**The request inspector is built** — `docs/FEATURES.md` §5, and the largest single item in the phase.
`core::inspector` has recorded every exchange since 2b; what was missing was a consumer, and the app
is the only one that has anywhere to show it (the CLI deliberately does not enable it).

`Observer::record` runs **on the connection's task and must not block**, which decided the shape: the
sink converts and pushes into an unbounded channel and returns, and a separate task emits. Unbounded
rather than bounded because the alternatives are blocking the connection task or dropping exchanges
silently, and the ring in `core` already bounds memory.

One ordering had to be solved: `Tunnel::start` needs the sink, and the claimed subdomain is not known
until it returns. The forwarding task waits for the name before emitting, and the channel queues
anything captured in between — in practice nothing, since no request reaches the origin until the
tunnel serves.

With it, **the Tunnels screen's stat grid became real**: requests today and median latency from the
captures, edge region from the colo. Median rather than mean because one slow request skews a mean
and the stat describes the typical one; `—` rather than `0` for all three until something is
measured, since a zero claims no traffic arrived.

**Two things the design draws that the data cannot support, both recorded rather than faked.** Replay
is deferred and the button is drawn inert. And the Timing tab breaks the round trip into five hops —
edge → tunnel, tunnel → localhost, handler, response → edge — where `Exchange` measures **one**
duration; each hop needs its own instrument in `core`, and splitting one measurement across five rows
is the kind of chart that gets believed.

**The list is virtualized** (rule 11, ADR-0021), done 2026-08-12 against the objection this paragraph
used to make — that adding a virtualizer with no window to check the scroll in is how one ships subtly
wrong. It was, twice, and Chromium caught both: with the ring full at `KEEP`, a thousand rows render as
**28 DOM nodes**, and the reader's row holds its place to **0px** through a capture and through a burst
of five, where the first two attempts drifted 34px each time.

**Both drifts came from the same wrong model, and it is the part worth remembering.** Virtualizing
defeats the browser's own scroll anchoring, so the correction has to be made by hand — and the obvious
correction, "compensate by however much the list grew", is wrong at exactly the moment it matters.
Once `KEEP` rows are held the list *stops growing*: a capture prepends one row and drops one off the
end, so the track is the same height and every row has still moved down by one. What the offset has to
be measured against is where the row that used to be first sits now, which `anchoredScrollTop` and its
tests say in as many words.

**And something re-checks it now**, which the first version of this paragraph could not say:
`pnpm --filter @nport/desktop check:inspector` makes those same eight assertions and exits non-zero,
confirmed by breaking the anchoring and watching it fail. It shares its stub with the screenshot
harness and is emphatically not the browser tier `docs/TESTING.md` still owes.

**The scope is `docs/FEATURES.md` §§5–10, §12 and §14, plus the Nodes screen in §3** — the mapping table above — against the design in `docs/mockup/NPort Desktop.dc.html`. **Both of the questions that were to be settled before components are written are now settled.** The surface count was a documentation error, not a design disagreement: `docs/mockup/README.md` says five screens plus a first-run overlay and a menu-bar popover, and the layout block had `logs` for `history` and no *New tunnel* entry at all. The glass is **ADR-0050** — opaque by default, transparency opt-in per platform, Linux expected to stay flat. That one turned up a live defect on the way: the scaffold set `transparent: true` on all three platforms while `styles.css` painted `background: transparent`, so `--np-page` — the only opaque token in the sheet, and the surface every translucent layer composites over — was never applied anywhere. §8 is excluded, per the mapping table. §12 is design work that has not been done at all — the mockup is macOS Tahoe only.

## Phase 5 — Federation: a registry and many nodes 🚧 **← next**

**Unblocked, and now the active phase (ADR-0044).** G2 closed on 2026-08-06, and this runs ahead of
2c, 3 and 4 rather than merely being allowed to: v2 still serves users, so nothing downstream of v3
is urgent, and this is the change that turns `apps/node` into a node. Doing it while there is one
deployment and no users on it is as cheap as it will ever be. ADR-0031 owns the design. Today's control plane is one Worker on one account and one zone, and three ceilings bind at once — DNS records per zone, tunnels per account, and the per-account API rate limit. A zone cannot span accounts, so each shard needs its own domain as well as its own account.

`apps/node` becomes a **node**, essentially unchanged: it is already one deployment bound to one zone with its own credentials. `apps/registry` is new and small — a directory that accepts registrations and answers `GET /v1/nodes`. It holds no Cloudflare credentials and provisions nothing. `crates/core` gains a discovery step before the `Api` client it already has.

**Reshaped by ADR-0049, mid-phase.** The four code steps below all landed against a two-hostname design — a node on `api.nport.link`, a registry on `registry.nport.link` — and none of it had been deployed. Rather than deploy that and migrate later, the topology changed first: one hostname per deployment, a **gateway** Worker dispatching to internal services over service bindings, and liveness inverted from registry-pull to node-push. The steps below are marked done against what they set out to do; the work tracking that reshape is in **§ Backend first**, immediately after this list.

- [x] `packages/contract`: `nodeSchema`, the list and registration schemas, `activeTunnels` on `GET /v1/meta`, and three codes — `NO_NODE_AVAILABLE`, `NODE_UNREACHABLE`, `REGISTRATION_REFUSED`. **Done**, then **revised by ADR-0049** — the two claims this bullet used to make are both reversed. It said a second OpenAPI document *because the registry is a separate host*: both documents now carry the same `servers` entry and the split rests on disjoint path spaces instead. And it said capacity **probed rather than claimed**: the node claims it now, the registry fetches nothing. What survived unchanged: both `/v1/meta` capacity fields optional so an older node still parses, and the DNS TXT proof's record name and value derived from one function so the registry, the operator and the docs cannot spell them differently
- [x] `apps/registry`: the `Directory` DO, open registration behind proof of work and a DNS TXT domain proof, and a cron that probes and delists. **Deployed to staging 2026-08-07** — and **ADR-0049 took the probe back out**, so the cron is now a staleness sweep over `last_seen_at` and the three-state `PROBE_FAILURES_BEFORE_*` pair became two silence thresholds. What survived, and was the thing ADR-0031 did not anticipate: registration must refuse a URL that is not under the proved domain. That was written as an open-fetch-proxy guard and remains load-bearing for a different reason once nothing fetches — the TXT record proves `<domain>`, so a URL outside it is a URL the proof says nothing about. Shared Worker plumbing moved to `packages/worker-kit` first (ADR-0047), so the registry is a small app rather than a copy of `apps/node`'s abuse controls
- [x] `apps/node`: `NODE_ID`, `PUBLIC_URL`, `REGISTRY_URL`, self-registration on the existing `scheduled` export, and current usage on `/v1/meta`. **Done.** `REGISTRY_URL` is the switch — unset it and the node never registers, which is the private deployment `docs/SELF_HOSTING.md` describes, reached by setting nothing rather than by opting out. Registration is a **schedule rather than a boot-time task**: a Worker has no boot, and a node the registry delisted after an outage has to relist itself unattended
- [x] `crates/core::discovery`: fetch, cache to `~/.nport/nodes.json`, probe a few in parallel, pick the fastest with capacity, fail over — but **never after `POST /v1/tunnels` has been sent**, which is not idempotent. **Done.** Two rules came out of writing it that the bullet did not imply. Failover is allowed only when a node *answered* that it could not serve: a refusal about the **caller** (`CONCURRENCY_LIMIT`, `CREATE_QUOTA_EXCEEDED`) must not be shopped to another node, because per-source caps are enforced per node and trying elsewhere multiplies the cap by the size of the directory — `docs/ARCHITECTURE.md` §7's controls defeated by politely asking somebody else. And a network failure is never a reason to move, because "died mid-request" is indistinguishable from "never sent". `--backend` skips discovery entirely, which is what keeps every self-hosted deployment on the path it was already on

### Backend first — a listed node on staging (ADR-0049)

The goal is narrow and checkable: **node #1 appears in `GET /v1/nodes` on staging.** Everything else in
Phase 5 waits behind it, because a directory with nothing in it proves nothing.

Today staging runs node #1 at `api.nport.online`, healthy and serving. Its `REGISTRY_URL` pointed at
`registry.nport.online`, **which has no DNS**, so every five minutes it solved a proof of work, POSTed
into nothing, and swallowed the failure — by design, silently. That was the gap. It now points at
`api.nport.online`, the same hostname, where the gateway dispatches `/v1/nodes*` to the registry.

**Everything but the deploy is done.** What remains is one push and one cron period.

- [x] **Contract**: registry routes under `/v1/nodes`, `/v1/nodes/challenge`, capacity on the
      registration, `lastProbedAt` → `lastSeenAt`. Both documents share a `servers` entry
- [x] **Conformance**: each Worker asserts it serves every route in its contract table, read from
      Hono's own registration table. Nothing checked that before — the contract is the authority and
      the only thing verifying it was the generated OpenAPI, which describes the contract to itself.
      It failed on its first run, which is how the drift above was found rather than deployed
- [x] **`apps/gateway`**: the only public Worker. Middleware lifted out of `apps/node`, dispatch to
      `NODE`/`REGISTRY` bindings, `sourceHash` forwarded as a header. 18 tests, including one that
      forges `x-nport-source-hash` and asserts the gateway overwrites it — internal services trust
      that header because they are unreachable, so a pass-through would hand any caller any identity
      and defeat every per-source cap at once. Its conformance test asks what the other two cannot:
      not whether a Worker implements its table, but whether a request for that table can reach it
- [x] **The node behind the gateway**: no route, no `workers_dev`, no rate limiter, no
      `IP_HASH_SECRET`. Reads `sourceHash`/`requestId` from headers and **fails closed without them** —
      synthesising one would work quietly and give every direct caller a single shared identity. Nine
      tests relocated to the gateway, four deleted with a note saying why, one recorded as untestable
      until `/` is routed again. Self-checks its own `PUBLIC_URL/v1/health` before every heartbeat and
      sends its capacity
- [x] **`apps/registry`**: probe out, staleness sweep in. `Directory.sweepStale` is three SQL
      statements where the old sweep was a fetch per listed node, so the cron no longer grows with the
      directory. `PROBE_FAILURES_BEFORE_*` became `NODE_DOWN_AFTER_SECONDS`/`NODE_DELIST_AFTER_SECONDS`
      — a failure count only means something to whoever was counting, and nothing counts now
- [x] **Deploy**: node and registry in parallel, then the gateway — Cloudflare rejects a `services`
      binding naming a script that does not exist, so the gateway cannot go first. Terraform gained a
      second `random_password` so the registry's `POW_SECRET` differs from the node's, and emits
      secrets **per Worker** because one flat map cannot hold two different values under one name.
      `verify-deployment.mjs` now proves the Workers are *wired*: `/v1/health` is the gateway alone,
      `/v1/meta` is the first request that crosses a binding
- [x] **Deployed to staging**, 2026-08-07: ten jobs green, `api.nport.online` reassigned from the old
      `nport-api` script to `nport-gateway` without a custom-domain conflict, `/v1/meta` crossing the
      service binding, and real tunnels passing smoke on all three operating systems
- [x] **The path works, once.** `GET /v1/nodes` returned node #1 and a real
      `nport 3311 --registry https://api.nport.online` with **no `--backend`** discovered it, cached
      the list to `~/.nport/nodes.json`, provisioned through the gateway, brought up four QUIC
      connections (hkg01/08/09/12) and released its lease on Ctrl+C. **The first time any client has
      ever reached a node through the directory**
- [ ] **Steady state is still cron-bound for an idle node — defect 41 below.** The traffic-driven
      heartbeat fixed the case that matters: a node serving requests re-registers off the Durable
      Object hop `/v1/meta` already makes. A node with **no** traffic still depends on the `*/5` cron,
      and that cron is still missing ticks. **Measured 2026-08-08 over 21 minutes, touching only the
      registry so the traffic path stayed cold: 2 registrations where 4 were due**, gaps of 298 s and
      899 s. Longest silence 903 s against a 600 s `down` threshold — and the node was still listed
      `up`, so the registry's own sweep did not demote it either, though the window where it could
      have was only about four minutes and one missed tick is not proof of a pattern.

      **This no longer blocks G5.** Node #1 carries traffic during a failover test by definition, and
      a listed-then-idle node slipping out of a directory nobody is reading harms nobody. What it
      blocks is trusting `/v1/nodes` as a health display for a quiet node

**219. The two normalizers did not agree on what whitespace is.** TypeScript trims with JavaScript's
`trim()`, Rust with `char::is_whitespace`, and the sets differ in two characters: the BOM (U+FEFF) is
whitespace only to JavaScript, NEL (U+0085) only to Rust. `"\u{feff}myapp"` was `myapp` on the
server and kept its BOM in the CLI. Rust now trims with `is_js_space`, JavaScript's set, because the
TypeScript side is the authority; both characters are in `fixtures/subdomains.json`.

**218. Defect 149's fix moved the non-idempotence one character along.** That fix ended
normalization with one more `trim`, which removes whitespace — and can expose a dot behind it.
proptest drew `".\u{b}."` on PR #50's CI run, an unrelated change:

```
normalize(".\u{b}.")  →  "."   ← the dot loop ran before the vertical tab was trimmed
normalize(".")        →  ""
```

`"myapp.nport.link .nport.link"` is the same thing with a suffix, and gave `myapp.nport.link`, then
`myapp`. **Both languages had it identically again**, so the shared fixtures agreed with each other
and only the property could see it. Any fixed sequence of single passes over whitespace, dots and
suffixes leaves one of them hidden behind another, so both implementations now repeat all three until
a turn removes nothing, and trim the start once at the end. Still linear. Both inputs are in
`fixtures/subdomains.json`; on the old code they fail in Rust and TypeScript.

The lesson is defect 149's own, one level down: a fix checked against the case that found the bug,
rather than against the property, can be exactly one case wide.

**217. A test passed only because the harness was slow, and PR #20's speedup exposed it.**

`e2e/staging.e2e.ts`'s `open()` clicked a nav row and read the body text in the same breath. The Nodes
screen fetches its directory asynchronously, so that read raced the fetch — and won, for weeks, because
`@wdio/tauri-service` was charging five seconds per element command (defect 214). The fetch resolved
inside the accidental slack.

With the service fixed the whole suite runs in under a second, the read lands while the screen is still
`loading`, and the assertion fails against *"Asking the control plane…"* — which reads exactly like a
registry outage rather than a race. **A speedup turning a green test red means the test was wrong all
along**, so the fix is to wait for a terminal state, not to restore the delay.

`views/nodes.tsx` now carries `data-directory-state`, and `open()` waits for it to leave `loading`.
The attribute rather than the sentence because the sentence is translated three ways, and a screen
without the attribute falls straight through. A directory that genuinely never answers now fails with
*"still asking the control plane after Nms"*, which names the finding instead of colliding with a
loading placeholder.

Worth reading beside defect 210: both are a harness reporting on itself, and this one had been
reporting *green* on itself.

**216. The whole tree cited a design file that was deleted three days earlier — 118 times, in 55 files.**

`.claude/DESIGN.md` opened with *"Source of truth: `NPort Desktop.dc.html`, `NPort Site.dc.html`"*.
`apps/desktop/CLAUDE.md` said *"the approved design is `docs/mockup/NPort Desktop.dc.html`"* and sent
readers to `docs/mockup/handoff/desktop/index.html` for the flattened copy. Neither path exists.
Commit `6d24477` — *"the re-exported mockup"* — **deleted** both `.dc.html` files and
`handoff/desktop/index.html`, moved `handoff/shared/tokens.css` to `shared/tokens.css`, and added
`desktop/` and `site/` as a single export. The citations were not updated.

**The design system had two artifacts and now has one.** The old distinction was load-bearing: the
handoff was one export behind and flattened, the `.dc.html` was the authority, and transcribing from
the wrong one cost defects 82 and 147. After the re-export there is nothing to be behind —
`shared/tokens.css` and `desktop/index.html` came out of the same change — so every sentence drawing
that distinction was describing a repository that no longer existed, including
`tokens.test.ts`'s *"it pins against an artifact one export behind the design"*.

**`verify-docs` was enforcing it.** `check_mockup_source` required any file citing
`docs/mockup/handoff/` to also cite the `.dc.html` — a rule that, after `6d24477`, demanded a
reference to a deleted file. It passed only because nothing tripped its condition.

**This is why the mockup comparison went unrun for weeks.** Anyone following the docs to settle a
design question arrived at a missing path, and the instruction to *"read the mockup rather than this
paragraph"* — which `.claude/DESIGN.md` gives four times — could not be followed. Defect 215 is
downstream of the same thing.

**The check now verifies existence rather than precedence**, which is the version that would have
caught this: every `docs/mockup/` path cited outside the two history files must resolve.
`docs/ROADMAP.md` and `docs/TASKS.md` are exempt on purpose — *"found by reading the `.dc.html`"* is a
true sentence about 2026-08-14 and rewriting it would falsify the record. Mutation-tested: putting one
deleted path back into `apps/desktop/CLAUDE.md` fails the check with two problems and nothing else
changes. Encoding *which file wins* is what went stale, so that judgement stays in
`docs/mockup/README.md` and out of the checker.

`docs/mockup/README.md` still calls the package `handoff/` in its own tree diagram. That file is the
export and is never edited (`apps/desktop/CLAUDE.md`), so the word survives there as the vendor's
name for what was unpacked into `docs/mockup/`.

**The tree-wide sweep rewrote two files inside `docs/mockup/` before anything stopped it** —
`DESIGN.md` and `FEATURES.md`, whose opening lines name the design source. Reverted, and the checker
now skips that directory for the same reason the linters already do: its prose is the export's, not
ours to correct. A sweep that fixes citations everywhere is exactly the shape of change that walks
into a never-edit rule, and the guard against it belongs in the tool rather than in whoever is
running it.

**215. Two of the design's three nav counts were never built, and the comparison that would have shown it did not exist.**

`docs/mockup/desktop/index.html` puts `nav__count` on three rows — Tunnels (`tunnelCount`), Inspector
(`reqCount`) and Nodes (`nodeCount`) — and on neither History nor Settings. `.claude/DESIGN.md` §6
describes the count as part of a nav item. The app rendered one of the three.

**Why nothing caught it.** The condition was `item.id === "tunnels"` written inline in the JSX, which
is the shape that hides an omission: it does not look like it is answering a question the design
already answered, so nobody re-asks. And every tier that could have compared was looking at the app
alone. `scripts/screens.mjs` has said since it was written that its screenshots exist *"so the design
can be compared against `docs/mockup`"* — and **nothing rendered `docs/mockup`**. The comparison was
a person holding a PNG against an HTML file, which is why UI-1's last line stayed *"somebody still has
to open them"* while the app's half was automated twice over.

`scripts/mockup-screens.mjs` now renders the mockup's six screens in both themes at the same
viewport, scale and names, into `screens/mockup/`. First use, first pass over one screen, three
candidates: the missing traffic lights (**not a defect** — `sidebar.tsx` documents them as the
design working, since a design export has no window chrome and the app sets `titleBarStyle:
"Overlay"`), the missing sponsored card (**not a defect** — unbuilt behind DEC-4, because §11's
supporter verification is an account system invariant 1 forbids), and this.

**The fix carries the design's answer as data**, `count: "tunnels" | "exchanges" | "nodes" | null` on
each nav row, so the three-and-not-five is stated where the rows are declared rather than as a
condition in the markup. `nodesOnline` is null when the registry cannot say, and renders `—` rather
than `0`: an em dash says nobody is counting, a zero claims the network is empty.

`smoke.e2e.ts` guards it on all three engines, asserting the set both ways — the rows that must carry
a count and the rows that must not, because checking only the first passes if every row grows one.
Mutation-tested: restoring `count: null` on those two rows fails exactly that test out of 11.

**Building it broke two harnesses, and I only fixed one before pushing.** Adding a count changes a
nav row's accessible name — `Inspector` becomes `Inspector 4` — and five places across three scripts
navigated by that name. `screens.mjs` failed locally and was fixed; `check-tokens.mjs` and
`inspector-scroll.mjs` were not checked, and `Desktop e2e` went red on the next run. All five now use
`data-screen`, which `sidebar.tsx` has documented as the handle for these harnesses since UI-8
repointed two of them by position. The lesson is the sweep, not the selector: a change to a
component's rendered text has a blast radius across every harness that addresses it by text, and
grepping one script is not grepping them.

**It is not a pixel diff and must not become one.** The app carries real data where the mockup carries
fixtures, six adjudicated deviations, and `docs/mockup/README.md` rule 4 on top; an automatic
comparison would fail on all of them and teach everyone to ignore it. What the tool removes is the
fetching of the reference, not the judgement about it.
**214. The desktop window tier spent thirteen of its thirteen minutes waiting for a reference the service never sets.**

`@wdio/tauri-service` 1.3.0 runs an `ensureActiveWindowFocus` hook before `$`, `$$`, `getTitle`, `findElement`, `findElements` and `elementClick`. The hook asks the page for window states through a script that waits up to **5 s** for `window.__wdio_original_core__.invoke`, then gives up with *"Tauri core.invoke not available after 5s timeout"*. That variable appears four times in the service's bundle and **all four are reads** — nothing ever assigns it, so the wait could not succeed and every one of those commands cost a flat five seconds.

**It logs at WARN, so the suite passed and nobody costed it.** On `ubuntu-latest` the two specs logged **156** of these and ran in **13m07s**. 156 × 5 s is 13m00s: the timeouts were not part of the runtime, they were all of it, on three platforms, on every commit. The same log also carries `tauri-driver not found` at ERROR and four `Missing:` package warnings, none of which mean anything here — the config uses `driverProvider: "embedded"` precisely because `tauri-driver` has no macOS support — and a real problem sitting in that much benign noise is a problem nobody reads. It is also why these jobs carry `timeout-minutes: 45`: defect 209 raised the limits without asking what was filling them.

**Two changes, and neither disables the check.** `window.__TAURI__.core` is exactly the shape the hook wants, so `wdio.conf.ts` assigns it once per session in a `before` hook and the focus check starts working. That reference exists only because `build:e2e` now merges `src-tauri/tauri.e2e.conf.json`, which turns on `withGlobalTauri` for the **test** binary alone — the shipped app leaves it off, so the split is the one ADR-0072 already makes for the WebDriver server: compiled for tests, never released. Turning it on globally would put the whole Tauri API on `window` in the app users run.

Measured on one machine, before and after: smoke went from **59 warnings and 4m58s** to **0 and 1s**, and shots from 7m35s in CI to **2.9s**. All 22 assertions still pass on real WebKitGTK, including the one that crosses IPC into Rust, so the speed is dead time removed rather than work skipped.

**`withGlobalTauri` alone was not the fix, and stopping there would have looked like one.** It cut the count from 78 per spec to 59 — enough to seem like progress while the timeouts still accounted for the entire runtime. The hook is what closes it.

**This lands after the screenshot camera was taken out of CI as "not worth the minutes"** (`bdae973`). The minutes were these: that tier's cost was 5 s per element command, not the photography, and it is 2.9 s here with the hook in place. Whether the camera comes back is a separate call — it also has to be worth the *maintenance*, and it has now produced one retracted defect — but the cost argument for removing it no longer holds, and it should not be the reason. The same 5 s applied to `smoke.e2e.ts`, which never left CI: that spec was 10 passing in 5m32s on `ubuntu-latest` and is 1s here.

**213. Eighteen of the Chromium harness's twenty-four screenshots were the light palette, including every one named as dark.**

`pnpm --filter @nport/desktop screens` shoots six screens in dark and light, each in three languages. Only the six `-light` shots were the theme their filename claimed.

**UI-11 moved the ground and the harness kept standing where it was.** Before ADR-0061 the app had no theme logic, `:root` was dark, and a bare page load gave you dark. ADR-0061 made the theme follow the OS, so `followSystemTheme` in `main.tsx` writes `data-theme` from `prefers-color-scheme` at startup — and headless Chromium's default is **light**. The dark pass sets no theme at all, relying on a default that had moved. Both language passes, the onboarding shot and the focus ring do a fresh `goto` and inherit the same thing.

**The `-light` pass kept working, which is what hid it.** It writes the attribute explicitly, so it was right; and the file's comment had already considered the app fighting it and concluded *"Safe against the app: `followSystemTheme` writes the attribute once at startup and then only on a `change` event, which nothing here fires."* That is sound for the light pass and is precisely the mechanism that breaks the dark one — the startup write is the problem, not the `change` event.

**On disk the pairs were 0.03% apart** — 19 to 83 bytes in 200 kB — and a reviewer opening `tunnels.png` beside `tunnels-light.png` saw one window twice with no reason to doubt it. After the fix they differ by 0.9% to 12.3%. The dark theme is the design's primary palette and `.claude/DESIGN.md` §2 lists it first; it had no screenshot coverage from UI-11 until now.

**Read this next to defect 210, which is the same mistake in the other harness — and which was retracted for it.** 210 filed WKWebView as mispainting the light theme; the retraction found the instrument at fault, because the tier photographed six screens and switched theme *afterwards*, so it captured something the app never draws. The fix there was one theme per session. This is the same fault in Chromium: a pass that never set the theme at all, capturing light and filing it as dark. Two harnesses, two ways of photographing a palette the app was not currently in, found four hours apart — which says the failure mode is the *ordering* of theme against capture, and that any new shot tier should set the theme first and prove it did.

The fix emulates the media query rather than writing the attribute: `colorScheme: "dark"` on the Playwright page. Writing `data-theme="dark"` would also work and would prove less, because emulating drives ADR-0061's real path, so this harness now also checks that `followSystemTheme` resolves dark.

**212. `pnpm smoke` and `pnpm dev:cli` were both broken by ADR-0071, because the dev fake never learned the call it added.**

ADR-0071 gave provisioning a `configure-tunnel` step — `PUT /accounts/{id}/cfd_tunnel/{id}/configurations` — so a remotely-managed tunnel stops answering 522 (defect 199). `apps/node/src/cloudflare/dev-fake.ts` was not taught the endpoint. Its tunnel route matched only `/connections` and `/token`, so the call fell through to the file's own `fail(501, 1000, "not implemented in the dev fake")` and every local connector provision died with `UPSTREAM_CLOUDFLARE_ERROR` — before the URL was printed, before the QUIC dial, nowhere near the `EDGE_REGISTRATION_REFUSED` that `docs/CONTRIBUTING.md` documents as the expected ending.

Eleven `pnpm smoke` checks failed. The relay's fourteen passed throughout, because REL-5 made a relay claim cost zero Cloudflare calls — so the half of the product that does not touch this code path was green and the half that does was not.

**Both files had predicted this and pointed the wrong way.** `apps/node/CLAUDE.md` and `docs/TESTING.md` both warn that a change to the dev fake can break `pnpm dev` with the whole gate green, because `pnpm test` never loads it. The change was to `client.ts` instead, and the asymmetry is the whole finding: `apps/node`'s own tests stub the client, so the only tier that executes the fake is the one that has to be run by hand.

**The fake now rejects an ingress list with no catch-all terminator** rather than storing whatever it is given. Cloudflare rejects one, `client.ts` has a comment saying so, and a fake that shrugged would let the terminator be dropped, pass locally, and 522 in production — the exact defect the call was added to fix. `apps/node/test/tunnels.test.ts` already guards the client's side of that; this guards the fake's.

No test is owed beyond the one that caught it: `apps/node/CLAUDE.md` states that `dev-fake.ts` "has no unit tests and never will — `pnpm smoke` is its coverage", which the testing policy's "deliberately untested" exception covers.

**211. The New Tunnel button's plus is a tofu box on WebKitGTK, and it is the app's primary call to action.**

The second thing the camera found (UI-1, 2026-08-19), and the first from a platform nobody here owns.
The Linux artefact from run 32226517804 — back when the camera still ran in CI — showed the sidebar's
New Tunnel button rendering **▯ New Tunnel**. Windows and macOS both drew it correctly.

The glyph is `＋` — **U+FF0B FULLWIDTH PLUS SIGN**, not ASCII `+`. `src/components/sidebar.tsx:59`
matches `docs/mockup/desktop/index.html` character for character, so nothing here deviated from the
design: the runner's font stack simply has nothing covering U+FF0B, and WebKitGTK draws the
replacement box. Everything else on that screen is right — switches, fields, chips, the radio rows,
and the bundled Cookie face on the coffee card all render as designed, which is what makes the one
missing glyph legible as a font-coverage problem rather than a styling one.

**It is not only a CI artefact.** A desktop with Noto CJK installed covers U+FF0B and a minimal one
does not, so what a Linux user sees depends on their font set. The affected element is the primary
action in the window.

**Fixed as an inline SVG**, adjudicated by the owner 2026-08-19. It renders identically on all three
engines, needs no font, inherits `currentColor` so the filled button's white ink still owns it, and
is sized to the mockup's own `.btn__glyph` rule (15px box, `margin-top:-1px`). `.claude/DESIGN.md`
§10 already resolves the GitHub, npm and Cloudflare marks this way; those are brand marks rather than
typography, which is why this was asked rather than assumed.

`smoke.e2e.ts` guards it, and the guard is mutation-tested: reverting the character fails exactly
that test and nothing else, on a run of 10. It asserts on the markup rather than on pixels, because
a character put back into that button is the regression and is visible without comparing images. It
runs on all three engines — which matters, because every tier that could have caught this originally
was on an engine that had the glyph and therefore could not fail.

**210. RETRACTED — the light theme is fine. Taking six screenshots and *then* switching theme photographs something the app never draws.**

Filed the same day it was retracted, and wrong in the same shape as defect 206: an instrument
reported on itself and the finding was published before the instrument was checked. The original
claim was that WKWebView paints the light theme wrong while every computed token is correct.

**What is true:** with the theme set before any screenshot, the light theme renders correctly —
light sidebar, light page, green selected row, legible muted text, matching Chromium's shot of the
same screen. Measured by launching the app, setting `data-theme="light"`, and taking exactly **one**
screenshot.

**What produced the "defect":** the camera photographed the dark theme first — seven shots — then
switched to light in the same session and carried on. Reproduced deliberately, one variable, two
launches:

| prior screenshots in the session | result |
|---|---|
| 0, theme set first | correct |
| 6, theme switched after | dark sidebar, washed content column, **the previous screen's nav row still highlighted** |
| 6, theme set first | correct |

That last row is the fix and the proof together: six screenshots do no harm, and switching theme
after them does. The stale nav highlight is the tell — it is not a theme value at all, and no theory
about `--np-page` explains it.

**Why the earlier attempts thrashed.** A repaint nudge appeared to fix it once and then changed
nothing twice, which read as an intermittent engine bug. It was not intermittent: the sessions
differed in how many screenshots preceded the measurement, and the screenshot *is* the measurement.
Every probe that took a "before" and an "after" had already contaminated both. Reverting that
unproven fix rather than shipping it is the one part of this that went right.

**The fix is in the camera:** `e2e/shots-dark.e2e.ts` and `e2e/shots-light.e2e.ts`, two spec files
because WebdriverIO gives each spec its own session, so each theme is set on a fresh window before
anything is photographed. `e2e/shots.shared.ts` carries the reason and says not to merge them. A
500ms settle before each shutter was added in the same change, for the nav highlight.

**No change to `apps/desktop/src` was needed and none was made.**

**209. Nothing in CI had a time limit, so a hung install ran for 45 minutes and the run was killed by concurrency rather than by a check.**

`Codegen drift` failed at **44m58s** on 2026-08-19, and `Prove a tunnel` sat at the same step for 28 minutes in a run before it. Neither failed: they stopped. What finally ended the first was *"Canceling since a higher priority waiting request for ci-main exists"* — a later push, not a verdict about the commit.

**Both hung in `.github/actions/install-capnp`**, and that action had already predicted the cause a few lines above where it happens: two runners on one machine contend for `/var/lib/dpkg/lock-frontend`, and apt's default is to wait for that lock **forever**. The comment worried about needing `sudo`; it did not follow the thought to the wait.

**Its three-attempt retry loop could not help.** Retries only cover a command that returns. A hang has no attempt to be the second of.

Two fixes, at different levels, because one hang is not the class:

- **Bound each attempt.** `-o DPkg::Lock::Timeout=120` for the specific cause, and a `timeout 300` wrapper for the general one — a slow mirror, a hung `brew`, a package feed that accepts a connection and never answers. A bounded attempt fails, and a failed attempt is what the existing retry loop is for. `timeout` is absent on a bare macOS runner, so the wrapper degrades to running the command directly rather than failing on a missing tool.
- **Bound every job.** No workflow in this repository set `timeout-minutes`, and GitHub's default is **six hours**. Each job now carries roughly twice its slowest observed run — a backstop against a hang, not a performance target, because a limit that trips on a slow-but-working job teaches the next person to re-run rather than to read.

**What it cost.** `install-capnp` is used by the two jobs that build Rust, so this took out codegen-drift checking and the only tier that proves a tunnel serves. Both were red for reasons that had nothing to do with the commit, on a day spent measuring a real defect in the same area — and a red check nobody trusts is the same as no check.

**The bound worked, and then showed what it was bounding** (run 32224853056, 2026-08-19).
`apt-get update` hung on `file:/etc/apt/apt-mirrors.txt Mirrorlist` on all three attempts, spent the
whole budget each time, and failed the job in 16 minutes instead of hanging for 45 — which is what
the wrapper is for. But `install` never ran, so `Rust CLI (ubuntu-latest)` and
`Desktop app (ubuntu-latest)` both went red over a mirror outage while macOS and Windows passed.

The ordering was wrong: refreshing the index was a precondition when it should have been a fallback.
The runner image ships package lists and `capnproto`, WebKitGTK and the GTK headers all install
straight from them, so all three sites — the action and both Linux dependency steps in `ci.yml` —
now try `install` first and refresh only if that fails. A mirror outage no longer decides whether
this repository can build, and the case that genuinely needs a fresh index still gets one.

**And a third site, found by the same bound** (run 32230426598). `Web e2e` was cancelled at exactly
30 minutes, twice, inside one step: `playwright install --with-deps chromium`. `--with-deps` shells
out to `apt-get`, so it inherits the identical mirrorlist hang — while the same command in
`desktop-e2e` succeeded, which is what made it look like flakiness rather than a cause.

The download and the system libraries are now two steps. The download is unbounded because it works;
the apt half is `timeout-minutes: 5` and `continue-on-error`, because the runner image already
carries most of what headless chromium needs, and a genuinely missing library then fails the test run
in seconds with a browser-launch error. Thirty minutes of silence is the worst available failure and
was the only one on offer.

**208. Node #1 is not in its own directory, and the registration that should put it there fails silently — the registry is fine.**

**Root-caused 2026-12-03 with `wrangler tail` on staging's `nport-node`: two faults, and either alone keeps the node out.**

| path | what the tail showed |
|---|---|
| cron `*/5` | outcome **`exceededCpu`**, cpu 10 ms — the reconciliation line, then nothing. The proof-of-work solve (~65k SHA-256 at 16 bits) does not fit the free plan's **10 ms per invocation**, and a killed invocation logs nothing, which is why this stayed silent. A lucky early nonce is what put the node in the directory now and then (and is defect 41's "2 of 4") |
| `/v1/meta` → `waitUntil` | `node self-check refused; not registering`, **`status: 522`** in 50 ms. The suspect below, confirmed: a Worker's fetch to its own zone goes to the origin, and a Custom Domain has none. `REGISTRY_URL` is the same hostname, so the registry calls would 522 too |

**Fixed, deployed to staging and verified the same day** (`nport-node` version `9685e66c`): `/v1/meta` → `solve` on the DO at 338 ms CPU while the Worker used 7, then `node registered`; the next cron tick `ok` at 4 ms CPU and `node registered`; `GET /v1/nodes` lists `nport-online-1` **up**. The solve moved into a Durable Object (`Registry.solve`, on its own `pow-solver` instance so it never holds the global index — DOs get 30 s of CPU), and `apps/node` gained `global_fetch_strictly_public`, which sends a fetch to its own zone through the front door. `test/register.test.ts` guards both; the flag guard was mutation-tested.

`GET /v1/nodes` on staging answers `{"nodes":[],"network":{"nodesOnline":0,...}}`. That is the goal § Backend first names — *"node #1 appears in `GET /v1/nodes` on staging"* — and everything else in Phase 5 waits behind it.

**Proven, by registering node #1 by hand from this machine:** solve the challenge, POST `/v1/nodes` with the node's own identity, and the registry answers **`201`** with `"status":"up"`. It is listed now. So the registry, the gateway's `/v1/nodes*` dispatch, the proof-of-work gate and the DNS TXT domain proof all work. **Nothing on the receiving side is broken.**

**What is broken is the node's own call**, and every precondition it depends on checks out from outside:

| step | result |
|---|---|
| `REGISTRY_URL`, `PUBLIC_URL`, `NODE_ID` for staging | correct in `wrangler.jsonc`; cron `*/5` |
| `_nport-node.nport.online` TXT | `nport-node=nport-online-1` — matches |
| `GET /v1/nodes/challenge` | `200`, difficulty 16 |
| `GET /v1/health` (what `selfCheck` fetches, no NPort headers) | `200` |
| `GET /v1/meta` ×3 — the traffic-driven heartbeat | node still absent |

That last row is the sharp one. `routes/meta.ts` calls `registerWithRegistry` through `waitUntil` on every `/v1/meta`, so three requests should have produced three registrations. None appeared.

**Why nobody noticed: it swallows everything by design.** `registerWithRegistry` catches every failure so a cron tick cannot fail an invocation, and the `/v1/meta` path is `waitUntil`, which discards its own outcome. The node has been failing to register for an unknown length of time and no surface anywhere says so — the same shape as defect 199's ingress config, where a silent step made a working-looking system.

**The prime suspect, not yet confirmed:** `selfCheck` fetches `<PUBLIC_URL>/v1/health` — the node Worker asking for a hostname routed to the **gateway** Worker on the same zone. Cloudflare does not re-enter a Worker for a same-zone subrequest, so that fetch does not reach the gateway's handler at all. `selfCheck` returns `"refused"` on a non-ok response and **stops the registration**; it returns `"unknown"` on a throw and registers anyway, which is the branch that would have saved this. Which one fires decides whether this is a one-line fix or a design question, and it is the one thing not observable from outside.

**The screen no longer hides it.** `views/nodes.tsx` caught the failed call and set `{ nodes: [] }`, so an unreachable directory rendered the same sentence as an empty one — which is why this went unseen. That branch moved to `lib/nodes-state.ts`, checks `unreachable` before emptiness, and the panel now says *"The node directory did not answer"*. It does not fix the registration; it makes the next occurrence visible on the screen that is about it (UI-9, 2026-08-19).

**The next step is `wrangler tail` on `nport-node` across a cron tick**, because both branches already log — `"node self-check refused; not registering"` and `"node self-check unanswered; registering anyway"`. Whichever line appears names the fault. That needs the staging credentials, which live in ppap.

**The hand registration is a patch, not a fix.** It ages out on the silence thresholds like any other listing, so the directory will empty again unless the node's own path starts working. It is worth having only because it proves where the fault is not.

**Defect 41 is related and not the same.** That one is the `*/5` cron missing ticks, measured over 21 minutes: 2 registrations where 4 were due. This is registrations not landing *at all*, including on the traffic path defect 41's note says covers the case that matters.

**207. Settings moved the backend and nothing else, and three of the four network commands ignored the config file entirely.**

Found by opening the app against staging (2026-08-18) — the first time anything drove the real window at a deployed control plane. **Fixed the same day.**

**What was reported first was the smaller half.** Settings had no `registry` field, so an app pointed at another backend still asked `DEFAULT_REGISTRY` for its node list — and that hostname redirects to the marketing site (defect 201), so `GET /v1/nodes` answered `200` with `<!doctype html>`, the parse failed, and the Nodes screen rendered *"No nodes are listed right now"* with every stat an em dash.

**The larger half was underneath it.** `effective_backend` and `effective_registry` existed, were correct, and had passing tests — and **only `start_tunnel` called them**. `server_limits`, `list_nodes` and `network_capacity` each built their client from the raw argument with a built-in fallback, and `App.tsx` calls all three with **no argument at all**. So the window started tunnels on the configured deployment while stating another one's limits, listing another one's nodes, and metering another one's capacity. Three of four commands, silently.

**This is defect 202 twice.** 202 was the same shape — a setting written, read back, and not used — and its fix added the resolver plus four tests. None of them could fail here, because a pure test of a resolver passes whether or not anything calls it. Fixing and testing 202 did nothing to prevent 207 three screens over, and that is the part worth keeping.

**So the guard is a source assertion**, `every_api_client_is_built_through_a_config_resolver`: every line in `commands.rs` that constructs an `Api` must mention one of the resolvers. Blunt, and the right shape — what went wrong was not a wrong value but an *unreached function*, and "is this function reached" is a question about the text of the file. Mutation-tested by restoring `list_nodes` to its shipped form: the test fails and prints the offending line. It also flagged its own detector on the first run, so the needle is assembled with `concat!` rather than written out.

**The field.** `registry`, its own group, same validator as the backend — deliberately, because `list_nodes` builds its client with `Api::new`, which is the `Backend::parse` that `checkBackend` mirrors; a looser rule here would write a file the CLI's `--registry` then refused. Labels in all three languages. It is the **sixth** adjudicated deviation in `settings.tsx` and the only one that *adds* a control rather than correcting one, which `docs/mockup/README.md` rule 4 covers: a screen that cannot express a value the app acts on is an incomplete design.

**What is deliberately not done.** A registry that defaults to the *backend* would have prevented this outright — ADR-0049 put the directory behind the same gateway, so in a real deployment they are one host. That is a behaviour change nobody asked for, so it is a pinned assertion instead: `a_saved_backend_alone_does_not_move_the_directory` fails if somebody couples them, so the coupling becomes a decision rather than a discovery.

**Verified end to end.** `e2e/staging.e2e.ts` went from 2 passing and 1 failing on this to **3 passing**: the field exists, reflects the file, and the window agrees with the directory it was pointed at. `cargo test -p nport-desktop` is 37.

**206. RETRACTED — the app was never blank. The harness built a binary with no frontend in it, and the finding was published before the instrument was checked.**

**What this entry said, and what was wrong with it.** It asserted that `apps/desktop` renders nothing in a real window, on the evidence of eight WebdriverIO selector timeouts and a white window in a screenshot. It named UI-1's *"none of it yet seen in a running window"* as finally answered, and answered it wrongly. **The app renders correctly in real WKWebView.** All six screens paint and a real IPC command answers — `8 passing` against the same suite, once the binary was built properly.

**The actual fault, which was mine.** `build:e2e` ran `cargo build`. That produces a Tauri binary with **no frontend embedded**: the window opens, WebKit attaches, and `tauri://localhost` answers `asset not found: index.html`. In debug it is worse — the binary carries `build.devUrl` (`http://localhost:1420`), so with no `vite` running the WebView sits on `about:blank`. Only `tauri build` runs `beforeBuildCommand` and embeds `build.frontendDist`. The recipe now uses the Tauri CLI.

**Why it read as an app defect.** Three failure modes produce the identical symptom — a white window and no selectors:

| cause | what the driver reports |
|---|---|
| app's UI threw on mount | `tauri://localhost`, `#root` empty |
| binary built by `cargo` | `tauri://localhost`, `asset not found: index.html` |
| debug binary, no dev server | **`about:blank`** |

The third was the real one, and it is the one furthest from an app bug. **One question separated them and it was not asked: what URL is the driver on?** The first diagnostic run printed `"url": "about:blank"` in its own output — the answer was on screen before the entry was written, in a report I had asked for and then read past.

**This is defect 203's shape, two entries later.** 203 was about a decision put on an unverified premise; the lesson recorded there was *"checking 'is this claim true' is cheaper than checking 'is this the right question'"*. Here the unverified premise was that the instrument was pointed at the thing being measured. A new harness's first red run is evidence about the harness at least as much as about the code, and the order to check them in is harness first, because it is the part that has never worked before.

**It also published a false claim about somebody else's work.** The entry said six screens built by earlier tasks were broken. They were not. A defect log that accuses working code is worse than a gap in the log, and the correction costs more than the caution would have.

**What survives.** The tier is real, it works, and it closes UI-1 — see ADR-0072. Two genuine config faults were found on the way and are commented where they bite: `browserName` must be `tauri`, and `wdio:tauriServiceOptions` must be in **capabilities** or the provider goes unselected and the session lands on a blank page. The diagnostic spec that settled this was deleted rather than kept: it asserts nothing, and a spec that cannot fail reads as coverage.

**205. The edge answers 522 in 70 ms without ever reaching for the connector — reproduced, and the timing is the whole finding.**

Filed as *"`Prove a tunnel` answers 522 on a GitHub runner and 200 from a laptop"*. Nothing in that survived, and neither did the seven readings after it. `scripts/probe-tunnel.mjs` holds a failing tunnel open and asks it the same question repeatedly, which is what finally produced a pattern rather than a rate:

```
  #  status  ms     colo
   1  522     330    SIN     ← the 330 is the TLS handshake
   2  522     79     SIN
   3  522     70     SIN
   …  24 consecutive, all 522, 70–110 ms

connection up 0 (hkg01)  1 (hkg13)  2 (hkg09)  3 (hkg10)
```

**70 ms is not a timeout — it is the round trip to the nearest edge and back.** An edge that tried to reach a connector and failed would take seconds; this one answers immediately. So the edge serving the request **has no route to try**, while the connector holds four healthy QUIC connections and reports them.

That moves the fault out of this repository's code and into the routing between the edge that answers a request and the colos where the connector registered — Cloudflare's side of the tunnel. It also explains every earlier observation at once: the intermittency (which edge answers, and whether it knows), the "first request works then the next fails" that CI caught (different edges), and why it is never slow, only refused.

**Two modes, and the deploy of 2026-08-19 shows the second one clearly.** The probe above caught a
tunnel that was uniformly dead. `Prove a tunnel` on run 32220432700 caught the opposite — a tunnel
that mostly works and drops a fraction:

```
✓ the body arrives byte-identical
✗ a 404 from the origin arrives as a 404      got 522
✗ ten concurrent requests all succeed          200,200,200,522,200,200,200,200,200,200
✓ a websocket carries 20 messages in order
✓ Ctrl+C drains and exits within 45s
✓ the public URL stops serving after teardown
```

A tunnel that carries a websocket for 20 messages and answers nine of ten concurrent requests
**has** a route. So "the edge holds no route" describes the uniformly-dead mode and does not describe
this one, and the two must not be collapsed — collapsing them is how this defect collected its first
seven wrong readings.

**The colo is the same on both, which settles which hypothesis survives.** The smoke now records the
answering `cf-ray` beside each status, and the first run carrying it produced this against staging:

```
a 404 from the origin arrives as a 404   got 522@HKG
ten concurrent requests all succeed      200@HKG ×6, 522@HKG, 200@HKG, 522@HKG, 200@HKG
```

Served and refused requests, milliseconds apart, against one hostname, **answered by the same colo**.
So it is not *which* edge answers — the explanation offered for the earlier "first works, then fails"
shape, and it is wrong. The route is inconsistent *within* a single colo: some machines in HKG hold
the ingress rule for this tunnel and some do not. The uniformly-dead mode is then the same fault with
no machine in the colo holding it, and the 70 ms refusal is a machine answering from an empty routing
table rather than trying and failing.

That is one fault with two severities, and every part of it is on Cloudflare's side of the tunnel.
**What it costs today is roughly one request in five**, on a tunnel that is otherwise healthy enough
to carry a websocket — so this is a live product defect, not only a red CI job.

**Two more candidates, both plausible enough to be worth naming as dead.** *Stream exhaustion* — an
edge refuses fast when the connector cannot accept a stream, which fits "same colo, some served, some
refused" exactly. It is not this: `MAX_INCOMING_STREAMS` is 4096 per connection and the burst opens
ten. *Load of any kind* is out for a simpler reason — the single sequential 404 request, with nothing
else in flight, is one of the two failing checks.

**It is not the CLI's path** (2026-08-19). `test:e2e:tunnels` starts three tunnels from the desktop
window against staging and checks each carries traffic to its own origin. Provisioning is clean —
the cap is read from the deployment, all three start, all three are held at once — and the traffic
check is the only failure, with the body coming back `null`. So the fault reaches a tunnel the GUI
provisioned exactly as it reaches one the CLI provisioned, through `crates/core` either way. That
removes the last place a client-side difference could have hidden.

**The one thing that still implicated our code is now ruled out, by reading rather than by guessing.**
All four connections landed in one metro — `hkg01, hkg13, hkg09, hkg10` — which looked like a
connector that fails to spread itself. It is not. `region1.v2.argotunnel.com` and
`region2.v2.argotunnel.com` are two *anycast* prefixes, `198.41.192.0/24` and `198.41.200.0/24`;
both route to the caller's nearest colo, so a client in Asia gets HKG addresses from both. The two
"regions" are independent address pools for failure isolation, not geography — which is what
cloudflared means by them too. `AddressPool::take` balances fewest-connections-first with the
just-failed region last, `spreads_four_connections_evenly_across_both_regions` asserts the split,
and it passes. Four connections into one metro is the correct outcome of correct balancing.

So nothing in this repository is implicated any more.

**Nine candidates eliminated before this, each by a test rather than by argument:** a runner/laptop difference; `apps/edge` intercepting (`"routes": []`); dropping a fraction under concurrency; the CLI invocation; the origin's shape; the request headers; a port mismatch; the colo correlation (`hkg01` matched four failures and was refuted by the next two); and a post-deploy window (3 of 4 inside one, with a wider gap). Two more went by reading the code: the accept loop loops correctly, and the connections do not churn — four `connection up` lines, unchanged, in failing runs and healthy ones alike.

**Two of the wrong readings were about my own instruments**, which is the part worth keeping: `measure-tunnel.mjs` first sampled at t+8 s and called propagation death, and the ingress diagnostic first ran after teardown and then tried to read a proxied CNAME, which by definition hides its target. An instrument built to stop wrong readings produced two of its own.

**Still open, and it is now a question with an owner.** Why some machines within one Cloudflare colo hold a tunnel's ingress rule and others do not, minutes after it was written and acknowledged. Every candidate inside this repository has been eliminated, the evidence that decides it is captured by the smoke on every run, and the next move is a Cloudflare support case carrying a tunnel id, a hostname, and a burst showing `200@HKG` and `522@HKG` side by side. **That case is Nick's to open** — it needs the account holder. It is the last thing standing between this and gate G2.

**Root-caused and fixed 2026-12-03 — it was ours after all, and the paragraph below was wrong.** The variable is *when the first request arrives*. A CLI binary run by hand served 0 `522`s in 200; the same core in a test process drew ~35%. Inspector, origin, build profile, feature set, colo and who sent the request were each A/B'd and each changed nothing. What differed was that the hand runs waited for `connection up 3` before the first request, and every harness — this repo's tests, the desktop staging test, the smoke, and the `cloudflared` control below — polled from the moment the lease existed. Alternating in one process: polled from the start, **16–26 in 60**; first request after one connection, 2–25; after all four, **0 in 180**. A request that beats the registrations leaves edge machines refusing the hostname for minutes, which is the "some machines in HKG hold it and some do not" above — we were writing that state ourselves. `docs/PROTOCOL.md` § Readiness lags registration had said in August that core must not report the URL early; it did. `Tunnel::start` now returns once every connection is up (15 s bound), so no client can show, copy or poll a URL sooner; the desktop staging test is strict (3 × 20, every one a 200) and passes. No Cloudflare case is needed.

**Real `cloudflared` gets the same 522s (2026-12-03), which closes the last door on this side.** One
hypothesis had not been tested: the edge opens an RPC stream to call `ConfigurationManager.updateConfiguration`,
and `crates/core` leaves it unanswered (`an_rpc_stream_is_left_alone`) where `cloudflared` replies —
so machines that never saw an acknowledgement might decline to route. A tunnel provisioned by the
staging node and run by Homebrew's `cloudflared` with the same token answered three bursts of 20
concurrent `curl`s with **502** (the edge reached `cloudflared`, which found nothing on the nominal
`localhost:80`) and **522 ×0, ×3, ×2**. The connector is not the variable. Two further corrections from
the same session: a burst of *separate* `curl` processes shows the 522s on the CLI too (2/20), where
`measure-tunnel.mjs`'s `fetch` burst, which reuses connections, showed 40/40 — so the tool understates
this mode; and the "desktop-only 522" once noted against the Tauri app is this defect, not a desktop one
(`crates/ui/tests/staging.rs` measures it with the inspector attached).

**204. The page drew the request-path diagram twice, and the two copies disagreed about the data plane.**

`#how` renders a four-hop chain — Internet → Cloudflare Edge → **Relay node** → Your machine — which the 2026-08-18 re-export moved up into it. `sections/powered-by.tsx` rendered the same diagram, from the previous mockup, four sections further down, with hop three reading **Cloudflare Tunnel** and hop four *Your localhost*.

So the marketing page told a visitor its traffic goes over a relay node, and then, one scroll later, over a Cloudflare Tunnel. **Both were once true.** REL-3 replaced the data plane and SITE-1 corrected the claims that named it — but SITE-1 corrected the copy that existed *then*, and the second chain arrived afterwards as a transcription of the new design. Neither task was wrong on its own; the overlap between them had no owner.

**Nothing was watching for a duplicate.** `home.spec.ts` scoped straight to the hops inside a list it found by name, so it asserted the four labels of whichever copy it matched first and was structurally incapable of noticing a second. The assertion now counts the *lists* before it reads the hops, which is the check that fails — mutation-tested by rendering `<Chain />` twice: `expected 1, received 2`.

**What made it invisible to a reader, too.** The two sections are far enough apart that nobody sees them together; you have to scroll past `#features` and `#compare` between them. `screens.mjs` renders the full page and would have shown both, and the visual baseline contains both, and neither is a thing anybody diffs for *repetition* — a baseline is only ever compared against its own previous self, and this shipped in the recording.

**The fix is SITE-8's own instruction, carried out.** The re-export splits `powered-by` in two: the sentence becomes one line in the footer, the diagram moves into `#how`. Both halves had already landed. Only the deletion was outstanding, and a task list that says *"powered-by is one line in the footer"* reads as done when you look at the footer and see the line.

`#how`'s chain also picks up the accessible list semantics the deleted section had reasoned out — an `<ol>` with a name, where the mockup draws a `<div>` of `<div>`s — because the order is the content, and four tinted words in a row are a diagram to a sighted reader and nothing to anyone else. Its sibling, the steps grid, is named too: `#how` holds two lists now, `layout.spec.ts` was locating one of them as `#how ol`, and that selector had silently become ambiguous.


**203. A section was deleted on a false premise, and the framing that made it false was the reason for keeping it.**

SITE-8's decision table asked the owner whether `#faq` survives the mockup re-export, and framed it as *"the re-export drops the FAQ section"* — as though the new design had removed something that used to be there.

**No mockup ever had a FAQ.** `#faq` is ours. It exists because `FAQPage` JSON-LD is only valid when its questions are visible on the page carrying the block, and v2 shipped five that were nowhere on it; the section was built to make our own structured data honest. The re-export could not have dropped it, and the row belonged under *"ours, not the design's — keep or drop on its own merits"* rather than under a diff.

That much was caught before the owner answered, re-put correctly, answered *"drop it"*, and built. **Then it was reversed the same day, for the SEO** — which is the thing `#faq` was always for, and the thing neither framing put in front of the decision. So the premise was corrected and the question was still wrong: it asked whether a *section* survives a *design*, when what was actually on the table was whether a rich result on the site's only funnel page is worth one `<details>` list at the bottom of it. Put that way it answers itself.

**The correction did not go deep enough, and stopping at the first error is the lesson.** Re-putting the question fixed the sentence and kept the shape: still a row in a mockup-diff table, still adjudicated as a design question. A claim about provenance was replaced with an accurate claim about provenance, and provenance was never the axis the decision turned on. Checking *"is this claim true"* is cheaper than checking *"is this the right question"*, and it is the second one that decides whether the answer is worth anything.

**The check that would have caught the first half is one command**: `grep -ri faq docs/mockup/`, which returns nothing, and returns nothing at every revision of that directory — verified across all six. Nothing catches the second half automatically. What catches it is asking what a thing is *for* before asking whether to keep it, and `#faq`'s docblock and `apps/web/CLAUDE.md` rule 3 both answer that in one sentence.

**What changed.** The section, its block, its tests and its four e2e assertions were removed and are restored — the removal reverted cleanly, which is the one thing that went right. SITE-8's table marks the row as ours rather than as a transcription, records both decisions and the reason for the second, and the shape is defect 122's and defect 52's before it: a rule applied to a case it was not about.

**202. The desktop app's control-plane setting was written, read back, and never used.**

Defect 201 said the app was falling through to `DEFAULT_BACKEND` because nothing had set a control plane. The owner had set one — *"I changed the link in the setting but that not working"* — and was right.

`views/new-tunnel.tsx` calls `startTunnel({ localPort, subdomain })`. It has never sent `backend`, and `start_tunnel` in `src-tauri` did `backend.unwrap_or(DEFAULT_BACKEND)`. So every tunnel went to `api.nport.link` no matter what Settings said.

**What made it invisible is that the setting worked in every respect except the one that matters.** `write_settings` saved it to `~/.nport/config.toml`, `read_settings` read it straight back to fill the field, and the field showed the value on every visit. The only thing that ever read that file was the screen that wrote it. A round trip through disk that no consumer joins looks exactly like a working setting.

Fixed in Rust rather than by passing it from the frontend, and the reason is ADR-0051's: that file is *the* place, the CLI already reads it, and a control plane set in the app is supposed to be the one `nport` uses in a terminal. A frontend that has to remember is a frontend that can forget again. An explicit argument still wins, so a per-tunnel override stays possible.

The precedence is a pure function so it can be tested without arranging an environment — the same split `crates/core`'s `rank` makes for the same reason. Five tests; mutation-tested by restoring `arg.unwrap_or(DEFAULT)`, which fails `the_saved_backend_is_used_when_the_caller_sends_none` and nothing else.

**Two defects, one symptom, and 201 is still true**: `api.nport.link` really does 301 to the marketing site, so a first run with no config still fails — just no longer for this reason as well.

**201. The default control plane is a redirect to the marketing site, and every client says `PROVISION_FAILED`.**

The owner ran `pnpm dev:desktop`, pressed **Start tunnel**, and got `PROVISION_FAILED`. It reproduces in one line, and the pair is the whole diagnosis:

```
nport 3011 --backend https://api.nport.online  →  tunnel live, connections up
nport 3011 --backend https://api.nport.link    →  PROVISION_FAILED
```

`crates/core/src/api.rs`'s `DEFAULT_BACKEND` is `https://api.nport.link`, which **301s to `https://nport.link/`** — the apex is still served by the old Cloudflare Pages site (`docs/OPERATIONS.md`: going live is a DNS cutover), and it catches `api.` too. Production has never been deployed (OPS-5), so the default every client ships with points at a redirect to HTML.

The staging node was healthy the entire time: a hand-rolled `POST /v1/tunnels` with real proof-of-work returned **201** in the same minute.

**What makes this worth a number rather than a support answer is the error.** `PROVISION_FAILED` is what a user sees when the control plane they are pointed at is not a control plane — and it is indistinguishable from a node that is full, broken, or out of quota. The one thing it does not say is the one thing that was wrong. A first run on a machine with no `config.toml` hits exactly this path, so this is not an operator-only footgun: it is the default experience until OPS-5 lands.

Two things follow, neither done here:

- **The client could tell the difference.** A control plane that answers a redirect, or HTML, or anything without the error envelope, is not a provisioning failure — it is a wrong address, and `docs/ERRORS.md` has room to say so.
- **`DEFAULT_BACKEND` names a host that does not serve the API yet.** That is honest about intent and wrong about fact for as long as OPS-5 is open.

**200. An audit for dead scripts and docs found none, and one stale worklist.**

Asked to delete what is no longer needed, so every script and doc was checked against everything that could reference it: `package.json`, both workflow directories, the other scripts, the crates, and the docs themselves.

**Nothing is unused.** All 20 scripts are wired — the two with a single reference each (`check-bundle.mjs`, `dev-preflight.mjs`) are wired through `package.json`, which is the only reference a script needs. All 20 docs are linked from somewhere. A sweep of every tracked non-source file turned up exactly one apparent orphan, `.claude/agents/test-writer.md`, and it is not one: agent definitions are loaded from that directory by convention and `testing-policy`'s SKILL.md names the agent rather than the file.

**`scripts/reconcile-routes.mjs` was the specific candidate and it stays.** Its one-off job — deleting the wildcard that took `api.nport.online` down — is done. Its standing job is not: it is what makes `"routes": []` mean no routes, and defect 197 leaves the wildcard question open with three live options, so the edge's routes *will* change again. Without it the next revert is dashboard-only, which is the loop it was written to end.

**What the audit did find was `docs/OWNER-DECISIONS.md` claiming "The one still open" with three.** Defect 199's fix and SITE-8's `#faq` question had both arrived and neither was on the page whose whole job is to list them. That is this repository's most familiar drift — a number nothing verifies — and it is worse here than in a comment, because the page exists so the owner can see the queue without reading a transcript. The heading no longer counts.

**199. `Prove a tunnel` ran for the first time and the tunnel answered 522.**

**Confirmed working on 2026-08-18**, by hand against deployed staging: a tunnel served `HTTP/2 200` with the origin's own bytes, on both an explicit and a generated subdomain. **`Prove a tunnel` still fails, and that is defect 205** — a separate fault, on GitHub-hosted runners only, which the nightly job survived for three nights before today.

Defects 196 and 197 cleared, `Verify` went green, and the deploy reached its smoke job — **which had never executed before.** There are five `Deploy staging` runs in existence, all from 2026-08-18: the first three died at the gateway (196), the next two at `Verify` (197). So this is the first observation of the thing the job is named after.

It got further than anything before it and still failed:

```
tunnel at https://nport-ml2yrngszpfdq.nport.online
resolves to 172.67.137.9, 104.21.38.169
  …still waiting: HTTP 522   (×8, ~2 minutes)
Error: never served after 40 attempts: HTTP 522

--- CLI output ---
https://nport-ml2yrngszpfdq.nport.online
connection up 0 (sjc01)   connection up 1 (sjc11)
connection up 2 (sjc06)   connection up 3 (sjc07)
```

Read carefully, that is a lot working. Provisioning succeeded, the DNS record resolved, and **all four QUIC connections registered with named colos** — the connector reached Cloudflare's edge and was accepted. 522 is Cloudflare failing to reach the origin *behind* a hostname it did route, so what is unproven is the last hop: edge → connector → local port.

**The claim this invalidates.** The root `CLAUDE.md` says real tunnels serve traffic, "verified per deploy by `deploy.yml`'s smoke job and nightly by `nightly-tunnel.yml`". Neither has ever passed. The nightly has exactly one run, at 04:01 the same morning, and it failed with `the CLI exited early (1)` — inside the window when 197 had the API returning 502, so it proves nothing either way. The sentence describes an intended arrangement as though it were a result.

**Diagnosed, and it is the first candidate.** `apps/node/src/cloudflare/client.ts` creates every tunnel with `config_src: "cloudflare"` — *remotely managed* — and nothing anywhere pushes an ingress configuration: `PUT /accounts/{id}/cfd_tunnel/{id}/configurations` appears nowhere in the tree. For a remotely-managed tunnel that config is how the edge knows the hostname is servable. The CNAME gets the request to the tunnel; with no ingress rule matching, there is no origin, and the edge answers 522.

The assumption is written down beside the call, which is the third time in three defects (196, 197, this) that a confident comment turned out to be the bug:

> `config_src: "cloudflare"` makes the tunnel remotely managed, which is what makes a token sufficient — no `cert.pem`, no local config file. NPort writes no ingress rules: the connector forwards every request to the single local port it was told about, and **the edge routes by the DNS CNAME**.

`docs/ARCHITECTURE.md` §3b draws the same path and stops one step short of the question — `CNAME → <uuid>.cfargotunnel.com` then straight to "edge opens a QUIC stream to the connector", with nothing about what makes the edge willing to.

Two ways out, and they are not equivalent:

1. **Push an ingress config** as part of provisioning. The `service` value is nominal for us — our connector forwards to the port it was given and ignores it — but the rule has to exist for the edge to route. One extra API call in the saga, and one more thing to compensate on failure.
2. **Make the tunnel locally managed** (`config_src: "local"`), so the connector is the config source, which is architecturally what it already is. The comment above is the objection: remote management is what lets a bare token be enough, with no `cert.pem`. Whether our own connector needs that credential is a protocol question, not a provisioning one.

**Chosen by the owner on 2026-08-18: (1), and shipped as ADR-0071.** The saga gains a
`configure-tunnel` step between `create-tunnel` and `create-dns` — the record makes a hostname resolve,
the rule makes it servable, and doing the rule first means the resolvable window is never the broken
one. No compensation of its own: the configuration belongs to the tunnel, so `create-tunnel`'s teardown
already takes it.

Provisioning is four Cloudflare calls now rather than three, which the budget test asserts as a list
rather than a count — so the next step added is a decision instead of a drift. `apps/node/CLAUDE.md`
rule 15 and `docs/ARCHITECTURE.md` §6 both carried the old number and are corrected; §3b gained the
step it had been stopping one line short of.

Mutation-tested: deleting the call fails both `tells the edge which hostname the tunnel serves` and the
budget list, and nothing else — which is the shape a guard should have. **Not yet proven end to end**,
because that needs a deploy and a `Prove a tunnel` run.

(2) — locally-managed tunnels — is rejected on cost rather than principle and the door stays open;
ADR-0071 says why.

**198. The demo's History screen was blank, and the fixtures were never type-checked.**

Reported by the owner from the deployed site: clicking **History** in the embedded preview showed nothing at all.

`src/embed/demo.ts` answered `list_history` with `{ subdomain, localPort, requests, startedAt }`. `Session` in `src/ipc/history.ts` is `{ url, subdomain, localPort, requests, at }` — so `HistoryView`'s first row ran `session.url.replace(/^https?:\/\//, "")` against `undefined`, React unwound the tree, and the frame went empty.

**Nothing checked the shape, and that is the actual defect.** The fake backend returns object literals through a hand-rolled `invoke`, so every fixture was `any` on the way out. Typing them against `src/ipc/` found two more the same afternoon: `TunnelSummary` has neither `connections` nor `colo` — the colo belongs to the `connectionUp` *event* — and both were sitting in the tunnel fixtures being silently ignored.

This is the cost ADR-0056 named out loud when it chose hand-typed IPC over `tauri-specta`: *"shapes are not checked, which is the accepted cost."* The accepted cost is between `src/ipc/` and Rust. It was never meant to extend to a fixture file that could simply import the interface it is imitating.

**Every check passed while it was broken.** The bundle built, `/embed/` returned 200, the Tunnels screen rendered its fixtures, `check:bundle` resolved every asset, and the one e2e that navigated went to Settings and only Settings. A spec that visits one screen proves one screen.

`live-demo.spec.ts` now walks all six and asserts each paints, with a `pageerror` listener across the lot. Mutation-tested by putting the exact reported bug back: *"the history screen rendered nothing"*.

**197. Deploying the edge for the first time took staging's API down.**

Defect 196's fix worked — all five Workers deployed, the gateway succeeded — and then `Verify` failed. `https://api.nport.online/v1/health` answered **502, `no client is connected to this tunnel`**. That is the *edge's* body, on the *gateway's* hostname.

`apps/edge` carries `*.nport.online/*`, which is REL-7's entire point: one wildcard instead of a DNS record per tunnel, which is what lifts the ~190-per-zone ceiling. It also matches `api.nport.online`, and a Worker route that matches wins the request outright — the gateway never sees it. `subdomainOf("api.nport.online", "nport.online")` returns `"api"`, so the edge looked for a tunnel called `api`, found no socket, and said so.

**The assumption was written down and never tested.** `apps/edge/src/index.ts`:

> The apex is not ours: `nport.link` is the site and `api.nport.link` is the gateway, both of which have their own routes. Only a subdomain that is neither reaches here.

Cloudflare documents Custom Domains as taking precedence over Routes, and the gateway's `api.` *is* a custom domain — so the paragraph was reasonable. It is not what this account does. Measured three times, ten seconds apart, five minutes after the gateway deployed successfully: 502 every time.

**Code cannot fix it, which is the part worth keeping.** Once the wildcard matches, the request belongs to that Worker; refusing `api` inside the handler returns a 404 instead of handing it back. A reserved-label check in the edge is worth having anyway as defence in depth, but it does not restore the gateway.

**Automated on 2026-08-18, because the manual step was the defect.** `scripts/reconcile-routes.mjs` runs in the edge's deploy job and makes the zone's routes match the file: it lists the zone, keeps what the config declares, and deletes the rest. `"routes": []` now means no routes, so a revert is a revert.

Two limits, both deliberate. It touches **only pattern routes** — `custom_domain` entries are a different API and are what every other Worker here uses (`api.`, the apex, `www.`) — and **only routes whose `script` is already this Worker**, which is `docs/ARCHITECTURE.md` §7's rule one layer up: never delete a record you cannot prove you own, and the proof is the field the API returns. With no zone derivable it exits 0 rather than guessing; `--dry-run` needs no credentials, and across all five configs only `nport-edge` is in scope.

It needs nothing new: `CLOUDFLARE_API_TOKEN` already writes routes, because creating them is what `wrangler deploy` does with it.

Reverted rather than redesigned: the edge deploys with **no route**, which is the state staging was in before — the gateway's Durable Object binding needs the *script* to exist, not a route on it. So 196's fix stands and the relay's data plane is dark, exactly as it was.

`deploy-check.mjs` classified a routeless Worker as unreachable and was right to. It now knows that a script whose class another Worker binds via `script_name` is reached through that binding — the same relationship `apps/node` has through a service binding, one layer down. Derived from the configs, not a hand-kept list.

**Three ways forward, and the choice is the owner's:**

1. **An explicit `api.nport.online/*` route on the gateway.** More specific routes beat wildcards, so this should win — but "should" is what the docblock above said, and this needs proving on staging rather than reasoning about.
2. **Move the relay to its own zone** — `*.tunnel.nport.link`. No overlap by construction; costs a zone and a line in every URL the product prints.
3. **Keep DNS-record-per-tunnel** and drop the wildcard, accepting the ceiling REL-7 exists to lift.

Blocked on that decision, not on code.

**Closed by ADR-0077**: the relay and its wildcard were removed, which is option 3.

**196. `apps/edge` was never deployed, so every staging deploy died at the gateway.**

The first deploy after SITE-7 merged failed, and not on anything SITE-7 touched. Node, registry and site went green; `Deploy gateway` failed; `Verify` and `Prove a tunnel` reported *skipped*.

```
Cannot create binding for class in script 'nport-edge' that does not exist. [code: 10061]
```

`apps/gateway/wrangler.jsonc` binds `TunnelSocket` with `"script_name": "nport-edge"`. `apps/edge` had a complete config — route, Durable Object, migration, both environments — and **`deploy.yml` mentioned it zero times**. REL-2 added the Worker and REL-4 added the gateway's binding to it; neither added a deploy job, and nothing noticed because nobody had run a deploy since.

The pipeline now has an `edge` job, and `gateway` waits on it.

**The existing check could not have caught this, and the distinction is the lesson.** `deploy-check.mjs` already verifies that a service binding names a Worker some `wrangler.jsonc` in the repo declares — and one did. The question that mattered was whether the *pipeline* deploys it, which lives in a different file. A config is not a deploy.

Two checks were added rather than one, because the second is what breaks next: every `apps/*/wrangler.jsonc` must be deployed by `deploy.yml`, and a Durable Object binding carrying `script_name` must name a Worker whose job is in the binder's `needs:`. Deploying both in the wrong order fails identically and would read as a race. Both mutation-tested — removing the job reports the first, dropping `edge` from `needs:` reports the second, twice, once per environment block.

Worth noting how it presented: **a half-green deploy reads as a flake and this was total.** Three Workers deployed, the fourth could not, and the two jobs that would have said so were skipped rather than failed.

**195. Every job re-downloads `actions/checkout` from codeload, and a GitHub incident 429s it.**

Third time this session that CI red did not mean the code was broken, and the first with a mechanism defect 192's retry does not cover. During a *"Partially Degraded Service"* incident on 2026-08-17, `Set up job` failed on two PRs before a single step of ours ran:

```
Failed to download action 'https://codeload.github.com/actions/checkout/tar.gz/3d3c…'.
Error: Response status code does not indicate success: 429 (Too Many Requests).
Failed to download archive … after 3 attempts.
```

The runner already retried three times with backoff. There is nothing to add there — the retry exists, it ran, and it lost.

**What is actually wrong is that the download happens at all.** GitHub-hosted runners ship a tool cache with the common actions pre-seeded; the runners here are self-hosted (`panda-beta`), so every job on every workflow fetches `actions/checkout` fresh over the network, and each one is a chance to fail on something that has nothing to do with this repository. A pinned SHA — correct, and not the problem — means the fetch cannot even be served from a tag cache.

The fix is to seed the self-hosted runners' `ACTIONS_RUNNER_ACTION_ARCHIVE_CACHE`, or vendor the two or three actions used into the `ppap` repository. Neither is done; **it is work in the CI repository** (`docs/CI.md`, ADR-0057) rather than here, and it is recorded here so the next person reading a red `Set up job` recognises it in a minute rather than bisecting a green tree.

The diagnostic that made this quick, again: the per-job step conclusions, then the job log. `Set up job: failure` with every later step skipped is never our code — our code has not run yet.

**194. A sandbox flag that CORS-blocked the frame's own same-origin assets.**

With defect 193 fixed the paths were right and the demo was still a blank rectangle. `sandbox="allow-scripts"` — chosen because nothing in a demo needs a camera or the top-level document — gives a frame an **opaque** origin, and from an opaque origin `/embed/assets/*.js` on the *same host, scheme and port* is a cross-origin fetch that needs CORS headers a static asset does not send. The console said `from origin 'null' has been blocked by CORS policy` and nothing else was wrong.

The fix is `allow-scripts allow-same-origin`. The standard objection — a frame with both can remove its own sandbox — is about *untrusted* content, and this bundle is built from `apps/desktop` in the same commit; what the attribute still buys is no top-level navigation, no popups, no form submission, no downloads.

Both defects are the same failure of method rather than two coincidences: **a build that succeeds, an artifact that deploys, a page that returns 200, and nothing on it.** `pnpm build` was happy through both. The e2e spec therefore asserts *into* the frame — that `northloop` from the demo fixtures is visible — because a test checking the `<iframe>` element exists passes in exactly the state this shipped in, twice.

**193. The embedded bundle asked the marketing site for `/assets/`, and got the site's 404.**

Vite's `base` defaults to `/`, so the embed build emitted `<script src="/assets/embed-*.js">`. That is correct for `apps/desktop`, where Tauri serves `dist/` as the document root, and wrong for a bundle copied to `apps/web/public/embed/`, where the same path resolves against the *site's* root.

`base: "/embed/"` under the `NPORT_EMBED` branch, so the two builds differ in the one place they must. Caught by opening the page; `next build` and the OpenNext build both reported success, which is what makes an asset-path bug a deploy-time bug rather than a build-time one — the same shape as ADR-0048's incremental cache, where local was fine and only the Worker was broken. Here it pointed the other way: **the Worker resolved `/embed/` to its index and answered 200; `next dev` and `next start` 404'd it**, because Cloudflare's asset handler does directory-index resolution and Next's does not. `next.config.ts` carries a rewrite for the dev loop, verified against both rather than assumed for either.

**192. A green run marked red by a GitHub outage, and a re-run that hit the same window.**

Every job on the X-2 commit passed — TypeScript, codegen drift, cargo-deny, Rust on three OSes, both
e2e suites. The run failed anyway, because the one step that talks to GitHub's commit-statuses API got
`503 No server is currently available`. A re-run failed identically, and a direct probe from this
machine confirmed it: **reads worked, writes 503'd**, for several minutes.

So the reporting step is a single point of failure for the verdict on every commit. It is not that it
is *unreliable* — it is that it is the only thing standing between "everything passed" and what a
reader sees, and it retried nothing.

It now retries four times over 30 seconds, which covers the shape these outages take. **The last
attempt is deliberately not swallowed**: a reporting step that hides its own failure is worse than one
that is occasionally flaky, because it posts nothing and the commit simply looks unfinished. And the
final error text is what tells the next reader whether the API was down or the token lost its scope —
two failures that look identical from the outside and need opposite responses.

The distinction that made this diagnosable in a minute rather than an hour: `gh run view --json jobs`
shows every job's own conclusion, so "nine successes and one failed reporter" is visible without
reading a single log.

**191. Adding a nav item silently repointed two harnesses and one conformance check.**

The Nodes screen (UI-8) put a fifth entry in the sidebar, between Inspector and History. Three things
had quietly depended on the nav's *shape* rather than its contents.

**`screens.mjs` and `check-tokens.mjs` clicked by index.** History moved from 2 to 3, so one would
have screenshotted the Nodes screen under the filename `history-vi` — a translation bug, in a file
nobody had touched — and the other timed out hunting for Settings at position 3. Both now use a
`data-screen` attribute. **A label will not do**: these run in English, Vietnamese and Spanish, which
is exactly why they reached for position in the first place.

**And `design.test.ts` could not tell `Relay node` from `Relay nodes`.** Its check is a substring
match against the app's source, and the new screen's eyebrow reads "Relay nodes" — so New Tunnel's
deliberately-absent relay-node radio group registered as *already on screen*. The table that exists to
list what the app still owes had started reporting an omission as done, which is the only failure mode
that file really has. The matcher now requires the next character not to be a letter.

A fourth followed from the same change and was caught by `verify-docs` rather than by any of these: two
`CLAUDE.md` files and the repo root said **five screens**, and there were six.

The common shape is that none of them broke. They kept passing, pointed at the wrong thing.

**190. A one-day-old bug found by reading the mockup rather than by any test.**

REL-10's network summary counted only nodes reporting `up`. `docs/mockup`'s own capacity meter filters
`status !== 'down'` — and the mockup is right: `degraded` means *overdue for a refresh*, not gone. Its
tunnels are still live and its ceiling is still real.

Counting only `up` would have shrunk the network on paper the moment a node reported late and grown it
back when it caught up — **a meter that moves for reasons a user cannot see**, which is worse than one
that is merely wrong, because it looks like something happening.

Nothing caught it. The registry's own tests asserted the behaviour I had written, the contract described
it, and both were internally consistent. What found it was building the consumer and reading the design
the consumer is meant to match, three lines of JavaScript in a file that is reference-only and never
imported. **The mockup is a specification, and specifications catch things tests cannot** — a test can
only check the rule you already believed.

The field is `nodesOnline` now rather than `nodesUp`, named for what it counts, so the three numbers it
sits beside cannot silently disagree with it.

**189. A 1-in-4,096 test that reads as a security regression when it fires, three tests above the
comment explaining that exact hazard.**

`packages/worker-kit`'s *"rejects a wrong nonce as insufficient work"* issued a 12-bit challenge and
verified the fixed string `"definitely-not-solved"` against it. A challenge carries a random 12-byte
salt, so that nonce satisfies a 12-bit difficulty about once in 4,096 runs — measured at 1 in 4,167
over 200,000 trials, which is the arithmetic behaving exactly as arithmetic does.

It fired on a merge commit, in a file that commit did not touch, and the failure line reads
**`expected { ok: true, bits: 12 } to deeply equal { ok: false, reason: "insufficient-work" }`** —
which says *proof of work accepted invalid work*. Read cold, that is a security regression rather than
a coin landing badly.

**The same bug had already been found and fixed in the same file, three tests below.** At 8 bits, 1 in
256, with a comment that says it "lost on the run that pushed it" and explains why a rare flake is
worse than a frequent one: it survives review, passes locally for weeks, and teaches whoever finally
sees it red that the suite is flaky rather than that the code is wrong. That fix searched for a nonce
that provably fails. Its neighbour, four lines up, kept the fixed string.

So the lesson was learned, written down at length, and applied to one test. **A hazard comment
protects the test it sits in and nothing else** — the only durable fix is the construction, and both
tests now use it.

**188. A byte counter that only ever counted one direction, and two more found while fixing it.**

REL-8's job was to build enforcement on `TunnelSocket`'s existing counters. The counters turned out not
to work.

**`bytesOut` was declared, initialised, flushed on the alarm, reset — and incremented by nothing.**
Five `client.send(encode(...))` sites each independently forgot. So the meter recorded every download
at full size and every upload at zero, and nothing about it looked broken: the field existed, the flush
ran, the number moved. **A counter that is only ever read is worse than no counter**, because a capacity
plan built on it is wrong in one direction only, which is the hardest kind of wrong to notice. The fix
is not a sixth increment but one method that sends and counts in the same call.

**Then `flushCounters` erased `requests` on every flush.** It wrote a literal `{ in, out }`, which was
complete when the byte counters were the only fields and silently partial the moment a third arrived.
A write that loses a sibling field looks exactly like a counter that never incremented — the same
symptom as the bug above, from the opposite cause.

**And `maxBytesPerLease` was added to `/v1/meta` as required**, which breaks parsing for any client
meeting a node deployed before it. `crates/contract`'s `meta_parses_with_and_without_the_capacity_fields`
is named for exactly this hazard and caught it on the first run. Federation is what makes it routine
rather than theoretical: nodes deploy at different times, so *every* field added after a client shipped
is a field that client will meet the absence of.

The common thread is that all three are invisible to a test that asks "does this work" and visible to
one that asks "what number came out". Two of the three were caught by tests written in the same change;
the first had been live since REL-3.

**187. The relay served every route its index, and three more found the same way.**

REL-9 asked for four cases that "unit tests pass and production fails": a stream held past ten
seconds, a large upload, a large download, and a visitor WebSocket. Running them found four defects in
one go, and the first explains three of them.

**`apps/edge` destroyed the visitor's path.** The Durable Object has two entry points — a client
opening the socket, a visitor asking for a page — and the wildcard route told them apart by
overwriting `url.pathname` with `/__relay/visitor`. `serveVisitor` then read the path off that same
rewritten URL, so **the client was told every visitor had asked for `/__relay/visitor`**. A site with
one route cannot show it, `GET /` cannot show it, and neither can 34 hermetic client tests that drive a
frame decoder rather than a Worker. The moment the smoke origin grew a second route it was obvious:
`/sse` and `/download` both returned the 19-byte body of `/`. The role is a header now (`RELAY_ROLE`),
so the URL keeps meaning what the visitor asked for.

**Visitor WebSockets were not implemented at all.** REL-3 built the HTTP path; `serveVisitor` had no
upgrade branch, so `WsOpen` was a frame the client knew how to answer and the edge never sent. Nothing
failed — the feature was simply absent, which is the failure mode a test suite organised around
"does this code work" never reports.

**The relay socket carried no `user-agent`.** `apps/gateway`'s client gate parses one and answers
`400 INVALID_REQUEST` to anything it cannot, so every upgrade was refused before reaching the route.
A test edge accepts any handshake; the real gateway does not. One `nport --relay` against a running
stack found it in a single try.

**`ConnectionUp` was emitted from the session's return value**, so a user saw `connection up` and
`connection lost` back to back *after* the socket had gone. A liveness signal that can only arrive too
late is worse than none, because a UI would show it as healthy.

**And a fifth, in the scaffolding, which is the part worth repeating.** The smoke origin's hand-rolled
WebSocket server used RFC 6455's GUID typed from memory with its last group transposed, so the
handshake failed with "Incorrect hash received" — a message that reads like a defect in the thing under
test. The RFC publishes a worked example for exactly this reason; `websocketAccept` now checks itself
against it at startup and throws if it disagrees. **Scaffolding that is quietly wrong makes every case
it supports look like a product failure**, and the time lost is spent in the wrong file.

The lesson is the one REL-9 was written to state and this is the receipt: hermetic tests prove the
protocol, and only running the thing proves the product. `pnpm smoke` now covers all four cases.

**186. The relay's own wrangler config would have deployed to nowhere, under the wrong name.**
`apps/edge` shipped with four config faults and every local gate passed — lint, typecheck, fifteen
tests in real `workerd`, `verify-docs`. `pnpm deploy:check` caught all four in CI:

- **No `routes` at all**, top level or staging. The Worker would have deployed successfully and been
  reachable at no hostname — the exact failure `apps/web/CLAUDE.md` records for OpenNext, where a
  wrong output path "deploys an empty site that returns 200".
- **`env.staging` had no `durable_objects`.** Wrangler's `env` blocks do not inherit, so an omitted
  binding is not "same as production" — it is *no binding*, and the Worker would have thrown on its
  first request.
- **`env.staging` had no `name`**, so wrangler would have suffixed it and deployed `nport-edge-staging`
  — leaving the real Worker untouched while reporting success. That is the worst of the four, because
  it is the one that looks like a working deploy.

None of this is testable locally in any tier that exists: the tests exercise the Worker's code, not
its deployment shape. `deploy:check` exists for precisely this gap and earned its place again — its
own summary line is *"Wrangler will not warn about any of these."*

**185. Two Durable Object runtime traps, found by building the relay rather than by reading about it.**
REL-3's edge Worker deadlocked on its first run and five of its tests timed out. Both causes are
runtime behaviour that no amount of reading the design would have surfaced, and both are the argument
for `docs/TESTING.md`'s rule that `apps/node` and now `apps/edge` test in real `workerd`.

**The output gate holds a WebSocket `send` until preceding storage writes are confirmed.** The visitor
handler wrote a stream counter, sent the request frames, then awaited the client's reply to those
frames — and the sends sat in the gate waiting for a write to commit while the handler waited for an
answer to a message that had not been delivered. It presents exactly as a slow origin. `allowUnconfirmed`
is the documented escape and is the right trade here: the value at risk is a stream counter, losing it
means reusing an id after a crash, and `Reset` already exists to resolve that. Nothing about money,
ownership or a lease is written on that path.

**A Worker WebSocket delivers `event.data` as a `Blob`, not an `ArrayBuffer`.** The tests decoded it
as the latter; the constructor threw *inside an event listener*, where a throw is swallowed; and five
tests timed out looking precisely as though no frame had ever been sent. The Durable Object had been
correct the whole time. Two diagnostics were themselves wrong before the third was right — the first
awaited a request nobody was answering, which hangs correctly. **A probe that reports "nothing
arrived" is a claim about the probe until proven otherwise**, and the fix was `binaryType =
"arraybuffer"`, one line, after an hour of looking in the wrong place.

**184. The visual baselines were stale, and that is the system working.**
Both Linux baselines failed after the copy change and the scroll fix — `home.png` because the download
CTA's third beat changed, `error-page.png` because the page is 1157px now rather than 1180 (defect
182's clip moved off `body`, so the backdrop no longer pads a short page).

**Neither is a regression and both had to be re-recorded**, which is a deliberate cost: `docs/TESTING.md`
says a changed baseline is reviewed like a changed golden fixture — decide whether the intent changed,
the browser changed, or the site broke. Here the intent changed twice, in two commits that each said so.

Re-recorded through the documented path rather than around it: a `[record-baselines]` marker in a
commit message, the `web-e2e` job uploading `visual-baselines-linux`, the images **looked at**, then
committed. The job uploads and never writes to the tree, because a workflow that committed its own
screenshots could rewrite what it is judged against — and a blank page and a broken build both produce
a perfectly stable snapshot, which is why looking is the step that cannot be skipped.

**183. The relicence broke three checks that only CI could see.**
ADR-0068 withdrew the MIT licence and every local gate passed — lint, typecheck, both test suites,
`verify-docs`, `licence:check`. CI then failed three ways, and each is a different kind of blindness
worth naming.

**`cargo deny` rejected our own crates.** `LicenseRef-NPort-Proprietary` is deliberately not an SPDX
identifier — there is no SPDX id for "all rights reserved, ours" — so every workspace member read as
an unapproved licence. The fix is `private = { ignore = true }`, which keys on `publish = false` and
is exactly what that switch is for; it narrows nothing about third parties, since it only skips crates
in this workspace. It was not caught locally because `cargo deny` is CI-only, which
`crates/CLAUDE.md` already warns about for a different reason.

**`check:tokens` still required Settings to say "MIT licensed".** A presence check written for defect
71, asserting a claim the product had just stopped making — the check was right to fail and the list
simply had not moved with the decision.

**And the new download-CTA copy collided with copy already on the page.** Replacing the design's
middle beat with *"No paid tier."* put that phrase twice in one card, because the supporter block
nested inside it is already headed *"No paid tier. Coffees cover the server bill."* `home.spec.ts`
caught it as a strict-mode violation — two elements for one heading — which is a better failure than
the one it prevented: saying the same thing twice in one card is worse copy even where nothing breaks.
The beat is now *"One command."*, which is true of `nport 3000 -s myapp` and duplicates nothing.

**182. The website could not be scrolled, in production, by anybody.**
Reported by the owner in one line — *"the website can't scroll"* — and true on every page.
`globals.css` carried `body { overflow: clip }`, and CSS propagates `body`'s overflow to the
**viewport** when `html` is `visible`. A viewport that clips has no user scrolling mechanism: neither
the wheel nor `PageDown` moved the page. Measured against the deployed site before touching anything,
so the report was confirmed rather than assumed.

**Nothing here caught it, and the reason generalises.** Every check drives the page programmatically —
`fullPage` screenshots render the whole document without scrolling it, the visual baselines compare
those screenshots, and `window.scrollTo()` *still moves the offset* when the viewport clips, which is
what made the first measurement look fine. Nine spec files, visual baselines on Linux, and not one
assertion scrolled the page the way a reader does.

**And it never fixed what it was added for.** Defect 125 added it so `/errors/<slug>` would stop
measuring 1180px against ~712px of content. It still measured 1180: an absolutely positioned box
contributes to its *containing block's* scrollable overflow, and clipping `body` does not change what
the initial containing block was asked to hold. So the rule cost the whole site's scrolling and bought
nothing.

The fix is the design's own structure, which was missing. `NPort Site.dc.html` opens with
`position:relative;min-height:100vh` around everything and puts the backdrop absolute *inside* it;
`apps/web` had no such wrapper, so the clip had nowhere to live except `body`. `.np-page` now exists,
the clip is on it, and the backdrop is clipped against the page instead of the viewport. `clip` rather
than `hidden` for §7's reason — `hidden` would make the wrapper a scroll container and break the
sticky nav (defect 95). Verified all four ways: wheel scrolls, `PageDown` scrolls, the nav still
sticks at `top: 0`, and `/errors/subdomain-in-use` now ends at 1157px with its content instead of
1180. Three specs added and mutation-tested by restoring the old rule, which fails two of them.

**181. Every release tagged eight of its ten version carriers at the old number.**
`release.yml` staged its commit with `git add apps/cli/Cargo.toml apps/desktop/src-tauri/tauri.conf.json`
— two paths, named when there were two carriers. Defects 156 and 163 grew the writer to nine and
defect 180 to ten, and **that line never moved**. So on every run the writer correctly updated ten
files and the commit captured two; the other eight were written in the runner and discarded.

**A release would have shipped a workspace that cannot resolve itself.** `apps/cli` at `3.0.0` with
`crates/core`, `crates/protocol`, `crates/contract` and `apps/desktop/src-tauri` still at `3.0.0-dev`,
against `[workspace.dependencies]` requirements also left at `3.0.0-dev` — a `cargo publish` that fails
on its own tree, which is PKG-3. Verified by reading the tag rather than the workflow:
`git show v3.0.0-test.g7f6e838:crates/core/Cargo.toml` said `3.0.0-dev` while the same tag's
`apps/cli` said `3.0.0-test.g7f6e838`.

Two fixes, because the list is the wrong shape and the absence of a check is why nobody noticed.
`git add -u` cannot drift — the runner checks out a clean tree and runs exactly one writer, so every
modified tracked file is a carrier by construction. And `--selftest` now runs **after** the write as a
post-condition: before it, it asserts the arithmetic and that the tree is self-consistent; after it,
that every carrier says the *new* version. A carrier the writer misses is a failed release rather than
a tag nobody inspects.

**This is defect 156's own lesson recurring one file away.** That defect was "the list of carriers was
incomplete"; the fix made the writer data-driven so the list could not be partial — and left a second,
hand-maintained copy of the same list in a workflow, where it went stale exactly as the first had.
Found only because defect 180 added a tenth carrier and the deployment still reported the old version.

**180. The tag said one version and the running node said another.**
The first `test` deploy landed and immediately contradicted itself: the tag read
`v3.0.0-test.gb75f5c1`, and `GET https://api.nport.online/v1/nodes` read
`"version":"3.0.0-dev"`. A snapshot exists so the thing on staging can be identified, and it could not
identify itself — which is most of the feature missing, wearing a green deploy.

The cause is that `next-version.mjs` owned nine carriers and `NODE_VERSION` in
`apps/node/wrangler.jsonc` was not among them. It is what a *deployed* node calls itself to the
directory, and it was hand-set. Safe to write, and that was checked rather than assumed:
`register.ts` deliberately sends `MIN_CLIENT_VERSION` to the registry's client gate instead, precisely
because `NODE_VERSION` is free text and an unparseable value there would get the node refused as an
unrecognised client. Nothing parses it; it is display, and display is exactly what wants to be true.

**Adding it as a carrier immediately caught a second thing**, which is the argument for carriers over
comments: the two occurrences disagreed. The top-level said `3.0.0` and the staging override said
`3.0.0-dev`, and the top-level was aspirational — it named a version that has never been released.
Under the release flow one artifact is deployed to staging and then promoted, so one number is the
honest answer for both. Ten carriers now, and `--selftest` prints the disagreement rather than a count
somebody typed.

**Found by curling the deployment, not by reading the diff.** The deploy was green, every job passed,
and `Prove a tunnel` had genuinely proved a tunnel — none of which says the artifact knows its own
name. `docs/DEPLOYMENT.md` had already been written claiming a staging endpoint would show the
snapshot version; it would not have, and the claim was written before anything was deployed to check
it against.

**179. The staging snapshot was invalid semver once in every 269 commits.**
`test` mode named a build after its commit — `3.0.0-test.b3a660f` — and the owner's first reaction on
seeing one was that it did not look like a legal version. It mostly was. **A short git hash is hex, so
it is all digits about 3.7% of the time**, and semver §9 says a *numeric* identifier "MUST NOT include
leading zeroes". So `3.0.0-test.0123456` is not a version at all: `semver.valid()` rejects it, and so
would crates.io and npm. Measured over two million random 7-character hashes: **0.372%, one in 269**.

§11.4.3 is the quieter half — numeric identifiers sort *below* alphanumeric ones, so an all-digit hash
would also have compared by a different rule than its neighbours, for no reason anyone could see.

Fixed with `git describe`'s own convention: `3.0.0-test.gb3a660f`. The `g` makes every identifier
alphanumeric, so it is always legal and always ordered by one rule, and `v1.2.3-4-gabc1234` is a shape
this audience has already read a thousand times.

**The 24 arithmetic cases said nothing, because they only ever asserted what the string was.** None
asked whether it was legal. The selftest now carries semver 2.0.0's official regex and walks all
sixteen leading hex characters — sixteen and not a sampled million, because the failure is decided by
one character and a random sweep that happens to miss it reads as proof. Mutation-tested by removing
the `g`, which took two attempts: the first also broke the arithmetic table, so the run exited before
reaching the new assertion and proved nothing about it. The same trap as defect 168, one file over.

**178. The Release workflow could never have released, and two runs said so unread.**
`release.yml` is the only thing in the repository that deploys, and it held `permissions: contents:
read` while its job's entire purpose is to push a commit and a tag. Every run got as far as computing
the version, writing it into the tree and committing, then died on `remote: Write access to repository
not granted` — a 403 on the push.

**It had never once completed**, and three things hid that. It is `workflow_dispatch`-only, so no push
ever exercised it. Its two runs were both failures, and the first — 2026-08-14, three days before this
— was read as the deploy being blocked on missing ppap secrets, which was the story `docs/TASKS.md`
was telling at the time. And that story was itself stale: the secrets had been added the same day, so
the *reason* recorded for a real failure pointed at something already fixed. A wrong explanation for a
true symptom is worse than no explanation, because it retires the question.

Found by pressing the button rather than by reading the file — the new `test` mode's first run failed
in exactly the same place, which is the only reason anyone looked. `contents: write` is the narrowest
grant that works: it covers the branch push and the tag push, and the ppap dispatch uses `PAT_TOKEN`
rather than this token, so nothing here needs `actions:` or `packages:`.

**177. Seven tasks stated a dependency in prose, so the queue looked more actionable than it was.**
Defect 174 established that `check_task_blockers` reads the blockers a task *names* and cannot see a
task that names none, and that "is anything pickable?" therefore has to be answered by listing open
tasks with no `Blocked by`. Doing that produced **30 of 48**, which is obviously wrong, and the reason
is that the file uses more than one word for the same relationship:

- `UI-5` said *"Gated by UI-1"* — a dependency, in a synonym nothing parsed;
- `UI-18` said *"so it still waits on the relay"*, naming REL-10 elsewhere in its own prose;
- `X-1` said *"Still needs UI-1's Windows machine to see"*;
- `SITE-1` said *"Ship with REL-3, not after it"*;
- `PKG-1` through `PKG-4` said nothing at all, while `OPS-7` said *"Blocks the PKG track"* — the edge
  was recorded once, on the wrong end, where no member of the track would carry it.

All seven now name the id. `blockers()` also reads `Gated by`, so the two words cannot drift apart
again silently. **Prose like "waits on the relay" is deliberately still not matched**: it names no
task, and the fix for that shape is to write the id rather than to teach a parser English.

What this does not do is make the count trustworthy on its own. The remaining no-blocker tasks are
genuinely owner-blocked — credentials, machines, a DNS cutover, legal — and several state that in
prose because there is no task to point at. **A dependency on a person is not expressible in a field
whose values are task ids**, which is the real limit here and is why the honest answer to "what is
pickable" still needs a sentence rather than a number.

**176. Four of the seven surfaces the design fades between themes jumped instead.**
The mockup puts `transition:background .35s ease` on exactly seven elements — the window, the sidebar,
the sidebar's capacity card (which adds `border-color`), the content column, the toolbar, the New
tunnel aside and the inspector's detail pane. Three had it; four did not. Invisible in a screenshot by
construction: a still frame of a finished swap is identical whether it animated or snapped, so
`screens.mjs` could never have shown it and did not. It only became visible once UI-11 gave the app a
way to change theme at all — until then nothing swapped, so nothing could fail to fade.

`check:tokens` now reads `transition-duration` on five of them and fails when one is reverted, which
is the only tier that can see this: it is a computed value, not a rendered pixel.

**The same pass nearly added a second bug on top.** A `prefers-reduced-motion` block was written for
`apps/desktop/src/styles.css` on the belief that §5 and §11's rule was honoured nowhere — and it has
been honoured all along in `packages/design-tokens/tokens.css`, for **both** surfaces, with
`!important` and per-line Biome suppressions. The duplicate was caught by its own measurement: it
reported `1e-05s` where the token sheet's rule reports `1e-06s`, and two different answers to one
question meant two rules. Reverted. **A claim that a whole class of thing is missing is a claim about
every file, and the shared token sheet is the one it is easiest not to read.** The assertion survived,
because nothing had checked that the shared rule reaches this app.

**175. The star count shipped blocked by the app's own CSP, and three harnesses said it was fine.**
ADR-0062's `fetch` to `api.github.com` went in, passed `pnpm test`, `screens` and `check:tokens`, and
was pushed. All three run in a plain Chromium under `vite dev`, which applies **no CSP at all**.
`apps/desktop/src-tauri/tauri.conf.json` sets `connect-src 'self' ipc: http://ipc.localhost`, and
`fetch` is governed by `connect-src` — so in every build a user would ever run, the request was
refused and both pills sat at `—`, looking exactly like the inert state they had just stopped being.

Caught one commit later while reading the same file for UI-11's anti-FOUC question, not by anything
that ran. **This is ADR-0048's shape on the other surface**: all 33 error pages 404'd from the Worker
while `next build` and every unit test passed, because the tier that proves the deployed artifact was
not the tier being run. The desktop app has the same gap and `apps/desktop/CLAUDE.md` already names
it — `screens` "runs `vite dev`, so it proves nothing about the bundle either" (defect 154) — and the
gap is wider than the bundle: it covers every security policy the WebView applies and the harness
does not.

The origin is now in `connect-src`, and `stars.test.ts` reads the CSP out of `tauri.conf.json` and
asserts the URL's origin appears in that directive. Mutation-tested by removing it, which fails the
guard. That is a cheap check for one request; what it does not do is cover the next feature that
reaches for a network, a font or a worker. **A CSP is a list of what the app may do, and nothing
diffs it against what the app actually does.**

**174. "Every open task is blocked" was false, and the check written to prove it could not see why.**
Two separate errors, one conclusion. `OPS-2` said *"Blocks REL-3 onward"* and gave a throughput reason
— 100k requests/day, 10 ms CPU — that only a data plane reaches. `REL-1`, two tasks earlier, ended
`Blocked by OPS-2`, and REL-1 is a one-day timeboxed spike that makes a handful of requests, ships
nothing, and measures Durable Object hibernation, which is runtime behaviour identical on either plan.
Both statements could not be true. Nothing compared them, so the contradiction survived from the day
both were written.

The second error is the one that mattered more. `REL-2` — a new Rust crate, a matching TypeScript
package, two codecs and a shared fixture corpus, fully specified — **has no `Blocked by` clause at
all** and never did. `check_task_blockers` (defect 172) iterates the blockers a task *names*, so a task
naming none passes through it silently; the hand audit behind that check was then summarised as
*"every open task in `docs/TASKS.md` is blocked on something only Nick can supply"*, which was never
true. A check that answers "are the named blockers valid?" cannot answer "is anything pickable?", and
reading the first as the second stopped actionable work from starting for two days.

`check_blocker_scope` is the nineteenth check and covers the first error: a blocker that states its
own scope as `Blocks <ID> onward` is believed, and any task in that track numbered below `<ID>` that
claims to be blocked by it is a contradiction. Deliberately narrow — it fires only when a blocker
states a scope, and only inside the named track, because `Blocks REL-3 onward` says nothing about
`SITE-3`.

**It has no live input as of this commit, and saying so is the point.** Ticking OPS-2 removed the
only `Blocks … onward` sentence in the file, so the check reads zero scope claims and passes
vacuously — the same shape as a design token with no consumer. It was therefore mutation-tested
against a *reconstructed* contradiction: OPS-2 temporarily unticked and its scope sentence restored,
with `REL-2` pointed at it, which reports *"REL-2 comes before that, so one of the two is wrong"*.
That is one mutation, not two, and the check is kept for the next scoped blocker rather than for
anything it guards today. A check whose claim is wider than its evidence is defect 152's lesson, and
the honest version of this paragraph is the one that admits the gap.

The second error gets no check, on purpose: a task with no blocker is what *actionable* looks like, so
reporting it as a problem would make the normal case fail. What it gets instead is the correction, in
this log and in `check_task_blockers`'s own docblock — a clean run there means the named blockers
hold, not that the queue is empty.

**Resolved by the owner the same day**: production is on Workers Paid and staging stays free
permanently, so OPS-2 is ticked and the reason it was ever a gate — the *production* data plane —
is recorded in its entry rather than lost with the tick.

**173. Two documented commands wanted the same port, and the collision was silent.**
`apps/web/scripts/screens.mjs` defaulted to **8788**. `apps/node`'s dev script is
`wrangler dev --port 8788`. So `pnpm dev` and `pnpm --filter @nport/web screens` — both commands this
repository tells people to run — could not coexist.

**A bind error would have been the good outcome.** `screens.mjs` reuses whatever is already
listening, deliberately, so that running the e2e suite first makes it fast. With `pnpm dev` up it
would have found the **node Worker** answering on 8788, screenshotted that, and written the files as
though they were the site: a directory of pictures of a JSON API, named `home-dark.png`. Nothing
fails, and the harness's whole job is to be looked at.

`playwright.config.ts` had already moved to 3100 for this reason. `screens.mjs` is 3101 now, its
neighbour, so the web tooling band is clear of the 87xx Workers range.

**Found by running `pnpm dev` for the first time this session** — the one thing the goal's *"make sure
everything working fine"* covered that nothing had exercised. It comes up clean: gateway, node,
registry, web and the desktop dev server, five surfaces, no errors, `/v1/health` and `/` both 200.

**Two false alarms on the way there, both mine, and the second is the one worth recording.** A
`workerd` from an earlier `apps/web` preview had been holding 8788 **and** 9229 for four and a half
hours; it made `pnpm dev` look broken twice, and an earlier `kill` on it had not taken. The same
zombie had already made `/errors/backend-invalid` look like a 404 regression during defect 162. **A
long-lived stray from your own tooling reads exactly like a product defect**, and the tell both times
was the process age — check `ps -o etime` before believing the tree is broken.

The port collision underneath was real, and it is the reason the stray could masquerade at all.

**172. The queue's blockers decide what to work on, and nothing checked them.**
`docs/TASKS.md` rule 1 is *"pick the first unchecked task whose blockers are all checked"*. That makes
the `Blocked by X` phrases load-bearing, and they were prose nothing read.

Two ways they rot, and the second is the expensive one:

- a blocker naming a task that does not exist makes an item **unpickable forever**;
- a blocker that has since been **ticked** leaves an item that is actually ready still looking
  blocked — work that could have started sits still, and the only way to notice is for somebody to
  rebuild the dependency graph by hand.

**All 52 open items were audited by hand to write this, and every blocker held.** That is a fact with
a shelf life of one commit unless something keeps checking it, which is the whole argument for the
check: `check_task_blockers` is the eighteenth, and the day OPS-2 is ticked it tells whoever is next
that REL-1 is ready rather than waiting for them to work it out.

**That audit was summarised as "every open task is blocked", and that was never true** — see defect
174. Every blocker *named* held; the check reads named blockers, and neither it nor the audit asked
which tasks named none.

**It reads only what the file already writes** — `- [ ] **ID — …**` and the phrase `Blocked by X, Y`.
No new syntax to maintain, and the clause stops at the first full stop, because *"Blocked by OPS-4.
REL-12 does X"* would otherwise read REL-12 as a second blocker.

Mutation-tested both ways: ticking OPS-2 reports that REL-1 is ready or its blocker is stale, and
pointing a task at `REL-99` reports a blocker that is not a task. **The first attempt at the second
mutation edited a string that does not appear in the file** and quietly changed nothing — the same
trap as defect 168's, one file over, and the reason the count is printed beside the result.

**171. History's rows were two different heights, in one language.**
The design gives the count cell `width:92px`, which fits *1,204 reqs* and not *1204 peticiones*. So in
Spanish the label wrapped onto a second line and two of six rows stood visibly taller than their
neighbours — **word-by-word squeezing, which §7 names as the failure to avoid**, in the one language
whose label is long enough to cause it. English and Vietnamese were fine, which is why nobody saw it:
*yêu cầu* fits.

**Fixed without answering the copy question.** The 92px is a minimum rather than a fixed width, so the
cell grows to whatever the language needs and the row's `flex-1` URL column absorbs it — every other
column stays where the design puts it. UI-49 asked for a shorter Spanish word; the layout no longer
depends on getting one.

**The fixture is the part that took thought.** The check asserts History's rows are one height, per
language — and a stub whose counts were all short would have run it against rows that could never
wrap: green, and blind to the case it exists for. So the harness now serves a **four-digit** session.
Mutation-testing by restoring `w-[92px]` fails **only in Spanish**, with English and Vietnamese still
passing, which is exactly the shape of the bug.

**It also sharpened what is left of UI-49.** The design's own English abbreviates — *reqs*, not
*requests* — so the open question is not "pick a shorter Spanish word" but "does Spanish get an
abbreviation too". That is still a speaker's call, and still not mine.

**170. The sidebar meter drew a row of segments where the design draws one bar, and the two green
gradients are not the same green.**
§6's meter is a single 5px track at radius 3 — `glass.chip` under
`linear-gradient(90deg, rgba(48,209,88,.5), #30D158)`, sized by percentage. The app drew **N discrete
4px pills**, a shape the mockup has nowhere. Found in defect 103's sweep and left deliberately: UI-18
argued that redrawing a bar which counts the wrong thing is half a change.

**That reasoning is overturned, and the other half is still open.** The geometry is now the design's,
so it is no longer *inventing* a shape; the quantity is untouched, so nothing was quietly relabelled.
What remains is UI-18's real subject — the meter fills by the caller's own slot cap where the design
fills by the network's capacity, which needs a node list nothing fetches and which REL-10 reshapes.

**The gradient needed its own token, which is the part worth recording.** The design draws two
horizontal green gradients and they differ in the stop nobody would check:

```text
sidebar meter      rgba(48,209,88,.5) → #30D158    5px track, radius 3, width .4s ease-np
tunnel card rail   rgba(48,209,88,.4) → #30D158    3px track, no radius, width 1s linear
```

Reusing `--np-rail-fill` for both would have shipped the card's 40% on the meter and looked right.
Same shape as §4's green elevation being three values where the doc printed one (defect 113), and as
§5's hovers being ten where the prose named eight (defect 83) — **a value that appears once in a
document and twice in the design**.

Four assertions in `check:tokens` pin the shape rather than the number: 5px, radius 3, exactly one
child, and a gradient from the green accent. They deliberately say nothing about what the bar
measures, because that is still wrong and still UI-18's.

**169. Every screen was read in Vietnamese and nothing was wrong — so the reading became a check.**
**No defect.** All five screens, in the language nobody had rendered and looked at: numbers use the
`.` thousands separator Vietnamese wants (`1.204 yêu cầu`), dates are `3 thg 8` and `Hôm qua`, the
segmented controls fit, no row is taller than its neighbours, and semantic colour survives selection
in the Inspector. The one thing that looked wrong — an attribution row still in English — is
`settings.tsx`'s recorded decision, and a good one: *"MIT licensed"* is one of DEC-6's eight shipped
claims, and translating it would turn one claim into three, in the product rather than in a document.

**Reading fifteen renders is not repeatable, so `check:tokens` grew the horizontal twin of defect
129's check** — five screens × three languages, asserting the window never scrolls sideways. 71 checks
became 86.

**Its first docblock claimed more than it does, and mutation testing is what said so.** It opened by
quoting §7's first rule — *"every flex child that holds text needs `min-width:0`"* — as the thing
being enforced. Removing `min-w-0` from the toolbar subtitle, the exact failure that rule describes,
**changes nothing**: the toolbar clips its own overflow and the document never learns. What the check
does catch is a box escaping its scroller — parking the sidebar nav at `fixed left-[1300px]` takes the
document from 1200 to 1421 and fails all fifteen.

So the comment now names the escape case and says plainly that §7's flex rules are *not* covered. **A
check that names a rule it cannot enforce is worse than one that names less**, because the rule then
looks covered — which is defect 152's lesson arriving from a new direction, and the reason both
mutations are recorded rather than only the one that worked.

**168. The non-idempotency rule holds through a body the client cannot read — and nothing said so.**
**No defect. A review that came back clean, and the assertion it was missing.** `discovery.rs` calls
one rule non-negotiable: never fail over after `POST /v1/tunnels`, because per-source caps are
enforced *per node* and shopping around multiplies them by the size of the directory.

Two careful halves meet at a seam nothing tested. `api::refusal` **guesses** a code when the response
is not the documented envelope — a Cloudflare error page, a WAF block — and
`may_try_another_node` then decides from that guess. Its fallback is `_ => PROVISION_FAILED`, which is
in the failover allowlist. So the question is whether an unreadable refusal can carry a caller's cap.

**It cannot, and the reason is a property of the status table rather than of either function.** Both
caller caps — `CONCURRENCY_LIMIT` and `CREATE_QUOTA_EXCEEDED` — are `429`, and `429` is the one status
the fallback does not fall through on: it becomes `RATE_LIMITED`, which failover refuses. Everything
that *does* fall through — a WAF `403`, a `502`, a `503` — is a refusal about the node, where trying
another one is the right move.

That property was load-bearing and implicit. It is asserted now, in `api.rs` where the guess is made:
an unreadable `429` must not become a code failover accepts, **and both caps must still be on 429**.
Giving either a different status in `packages/contract` would open the hole silently, from a file
nobody would think to check against `crates/core`.

**The mutation test passed the first time, which was my mistake, not the guard's.** Moving
`CONCURRENCY_LIMIT` to `409` and running only `pnpm codegen` left `crates/contract/src/generated.rs`
untouched — the Rust half is `cargo xtask codegen`, exactly as the definition of done says in the same
breath. Running both, the guard fails and names the code that moved. **A mutation test that passes is
evidence about the mutation before it is evidence about the test.**

**167. The design defines §5's hover tokens twice, and the copy that does not render disagrees.**
**No product defect — this is a trap, recorded before somebody falls into it.** `NPort Desktop.dc.html`
sets those ten values in two places, and they part company on exactly one:

```text
CSS   --np-hover-strong  light  rgba(120,120,128,.32)   ← what renders
JS    glass.hoverStrong  light  rgba(120,120,128,.3)    ← dead
```

The CSS wins, and not by judgement: every element binds `var(--np-hover-strong)`, and
`{{ glass.hover* }}` appears **zero** times in the file. Those ten assignments are written once and
read never. Our `.32` is right, and defect 166's new test reads the block that renders.

**The trap is that reading the design's JavaScript is a reasonable thing to do.** The `titles` and
`subs` maps live there and *are* the authority for the toolbar — that is how defect 157 was found. So
a later reader can arrive at `glass.hoverStrong` by exactly the method that worked last time, compare
it against `tokens.css`, and "correct" a value that was already correct. Checking all twenty took one
script; knowing which of the two to trust took reading how the file consumes them.

Found by asking the question defect 166 raised — *what else is hand-copied?* — and following it into
the design rather than out of it. The nineteen that agree are the reassuring half; the one that does
not is the reason this is written down instead of remembered.

**166. Twenty token values were a hand-copy of a document that had been wrong about them twice.**
`tokens.test.ts` diffs 92 tokens against `handoff/shared/tokens.css` — and §5's ten hover tokens are
in **no handoff at all**. They are declared in `NPort Desktop.dc.html`'s own `:root` and
`[data-theme="light"]` blocks, so the test's `HOVER` table was transcribed from `.claude/DESIGN.md`
§5 instead, and nothing compared it to anything.

**That is the worst possible source for these ten.** §5 omitted two of them entirely — the dashed
slot's `--np-hover-dash` and `--np-hover-dash-fill` (defect 83) — and printed only the dark column,
which is how both surfaces ended up drawing a grey selected chip (defect 102). A hand-copy is only as
good as the document copied from, and this document's own text now says *"read the design's own
`:root` block, not this table"*.

**All twenty were correct.** Nothing held them there. They are read from the design now, so the chain
is design → `HOVER` → `tokens.css`, with a test on each link.

**The audit that found it produced ten false failures first, and the guard against that is in the
test.** A scraper whose light-block pattern misses does not error — it silently returns the dark
block, and then every light token compares unequal. That is precisely what happened, and for a minute
it looked like ten shipped bugs rather than one broken regex. So the first assertion is that the two
extracted blocks *differ*, pinned on `--np-hover-row-spec`, whose light value is `none` and whose dark
value is a shadow. Mutating the scraper to return dark for light fails that one assertion instead of
ten value assertions.

**A second false failure came from the comparator**, and is worth the same treatment. Normalising
`inset 0 0.5px 0 rgba(…)` by stripping whitespace *before* dropping a leading zero produces
`inset00.5px0…`, which contains a `0.5` nobody wrote — so the two shadow tokens compared unequal
against a design they match. Collapse space first, and only drop a zero not preceded by a digit.

**165. 668 defect citations across 116 files, and nothing resolved one of them.**
This log is the repository's institutional memory. A comment saying *"defect 59 fixed the Rust; this
moved with it"* is how the next reader learns why a mirror exists, and `CLAUDE.md`, six app guides and
most of `crates/` cite it by number. **A number pointing at nothing is worse than no citation** — it
reads as a reference, so it costs a search before it reads as a typo.

`check_defect_citations` is the seventeenth check, and it exists because of what auditing by hand
looked like:

| pass | dangling numbers reported | actually dangling |
| --- | --- | --- |
| 1 | 16 | 0 |
| 2 | 4 | 0 |
| 3 | 0 | 0 |

**The log is written three ways** — `**164. Title**` (124 entries), `22. **Title**` (35), and
`**Defect 37: …**` (4, as prose headers inside a phase section). Each pass was a pattern that matched
two of the three. All three are accepted rather than normalised: rewriting thirty-nine historical
entries to satisfy a parser is churn against a file whose whole value is that it was written when the
thing happened.

**A fourth format needs no handling and is caught anyway.** An entry nothing can parse defines no
number, so the first citation of it dangles and the check fires — which is the direction a check
should be wrong in, and the opposite of defect 164's dead globs.

Two things it caught immediately, and the second is the more useful. It named its own citation of this
entry before the entry existed, which is the check working. And it read `(defect 162, 2026-08-14)` in
`docs/TASKS.md` as a citation of *defect 2026*, because a comma-separated list of numbers is exactly
what `defect 34, 35 and 37` looks like. **The prose was reworded rather than the parser widened** —
the ambiguity was real, and a sentence that a reader could also misparse is worth fixing on its own.

**164. Two `applies_to` globs matched nothing, and the note saying nobody checks them was already
written.**
Every `docs/*.md` carries frontmatter listing the code it covers, and the definition of done in both
`CLAUDE.md` and `docs/CONTRIBUTING.md` is *"docs updated if you touched anything a doc's `applies_to`
globs cover"*. Two of them covered nothing:

```
docs/ERRORS.md     crates/cli/src/i18n/**        the file is i18n.rs
docs/PROTOCOL.md   crates/core/src/connector/**  the file is connector.rs
```

A `/**` glob over a plain *file* matches no path, silently. So the two documents that describe the
CLI's translations and the connector wire protocol — among the most sensitive files here — never
asked to be updated when either changed.

**`docs/DECISIONS.md` had already found one and drawn the right conclusion.** After `docs/ERRORS.md`'s
frontmatter named a file that had moved, it recorded: *"frontmatter is a path claim `verify-docs` does
not check, because it only reads fenced layout blocks."* The observation was correct, no check
followed, and the same frontmatter broke again in the very next line of the same block.

`check_applies_to` is that check, sixteenth in the list. `crates/cli/src/i18n.rs` is fixed **in the
generator**, since `docs/ERRORS.md` is generated (invariant 6) — the second time that file's
frontmatter has been fixed there.

**Found by being asked to look, not by the loop.** The prompt was that something had been missed, and
it had: seven consecutive commits touched files under `docs/TESTING.md`'s `**/*.test.ts` and
`**/tests/**` globs — two new test tiers and a shared corpus — and none of them updated it. That
document now has the design-diff tier described, the three shared corpora as a table rather than one
named in prose, and both new rows in the tier table. The dead globs turned up while auditing for that.

**The matcher's first draft reported two live globs as dead**, because it did not understand a leading
`**/`. Worth recording rather than quietly fixing: a check that is wrong in the direction of *false
alarms* trains people to ignore it, and one wrong in the direction of *false silence* is what this
defect is. It now handles exactly the shapes these documents use and nothing else.

**163. The version on the wire is `crates/core`'s, and nothing wrote it — so the first release would
have been refused by production for being too old.**
`Api::new` builds `user-agent: nport/{version}` from `env!("CARGO_PKG_VERSION")`. A macro is evaluated
**in the crate it is written in**, so that number is `crates/core`'s, not the CLI's. `next-version.mjs`
wrote `apps/cli`, `apps/desktop/src-tauri` and `tauri.conf.json`. It did not write `crates/core`.

**Demonstrated rather than argued.** Bumping only what the release script writes, then watching the
bytes against a local listener:

```
$ nport --version          nport 3.0.0
UA on the wire:            nport/3.0.0-dev
```

`apps/node/wrangler.jsonc` sets `MIN_CLIENT_VERSION` to **`3.0.0`** at the top level and `0.0.0` only
in the staging override, and `compareVersions` sorts any pre-release below its release — deliberately,
so a beta cannot satisfy a release floor. So the first production request from a released client is
refused as too old, while the binary tells its user it is 3.0.0 and every release note agrees with the
binary. It has not bitten because production is not deployed (OPS-5); it would have bitten on request
one.

**Defect 156 enumerated the carriers and I got the count wrong.** It said three. Counting properly:
five crates carry a `[package] version`, the root manifest pins three of them again in
`[workspace.dependencies]` — `version` as well as `path`, because `deny.toml` refuses a wildcard, and
`cargo publish` checks the pair once PKG-3 makes these crates publishable — and `tauri.conf.json` is
the ninth. The writer is a list now rather than a sequence of regexes, so the count and the writing
cannot disagree.

**Two assertions, from the two directions a partial bump can come from.** `crates/core` asserts the
User-Agent carries *its own* version, which is the property the release process kept breaking; and
that the workspace requirements name that same version, which is the direction `next-version.mjs`
cannot see because a hand-edit does not run it. Mutation-tested by bumping `crates/core` alone: the
Rust test names the requirement that no longer matches, and `--selftest` prints every carrier with
the odd one out.

**162. Settings validated one string and saved a different one, so the GUI wrote a config the CLI
refuses — which is the exact thing UI-12 was built to prevent.**
`checkBackend` trims before parsing. `Backend::parse` does not trim at all. And `settings.tsx` saved
the field's **raw** text on blur, not the text that had just been validated. So pasting
`" https://api.nport.link "` — a URL copied with a space, which is how URLs get copied — was accepted
by the field, written to `~/.nport/config.toml`, and refused by `nport` reading that same file.
Reproduced end to end: the CLI answers `BACKEND_INVALID`.

**UI-12's own words are the specification it broke.** It exists so *"the GUI cannot write a config the
CLI refuses"*, and its docblock says the mirror *"must not drift from it in either direction"*. Both
sides had tests. Neither had a test of the string that actually reaches the file.

**The two suites shared no cases, which is how a case only one of them tested became a case neither
compared.** `crates/core/tests/fixtures/backends.json` is now the corpus both read — hand-authored,
beside the parser that is the authority, and never generated from either implementation, because a
corpus produced by one of them agrees with it by construction (trap 1). UI-23 did this for
`Lang::parse` after the same near-miss; `subdomains.json` is the third instance of the pattern.

**The fix is not "trim in both places".** Trimming twice is two rules that can drift again. `ok` now
carries the value it validated, and the save path stores *that* — one place decides what the value
is. Whitespace is normalised rather than refused, because a pasted URL with a space is a paste, not a
mistake; the fixture's `saves` field records where the two sides are allowed to differ and pins what
must come out.

The assertion that was missing is now stated directly: **anything `checkBackend` hands the save path
must appear in the corpus as a string the parser accepts.** Mutation-tested by storing the raw value
again — it names both the string that would be stored and the parser that would refuse it.

**161. A URL the user mistyped was reported as a failed provision, and the type already knew better.**
`nport 3000 --backend localhost:8787` — a missing scheme, the likeliest way to get that flag wrong —
answers *"the tunnel could not be created [PROVISION_FAILED]"*. So does `ftp://x`, `https://`, and
`http://[bad`. `--registry` behaves the same way.

**Every clause of what that code publishes is false here.** `docs/ERRORS.md` gives `PROVISION_FAILED`
the cause *"the saga could not complete and was compensated"* and the action *"Retry. Quote
`requestId`"*. No saga ran; the string never left the machine. There is no `requestId`, because there
was no request. And retrying an unparseable URL fails identically forever.

**`ApiError` already contained the contradiction.** `code()` folded three arms together —

    Self::Backend | Self::Unreachable(_) | Self::Malformed(_) => ErrorCode::ProvisionFailed

— on the reasoning that *"everything else is 'we could not talk to the control plane'"*, which is true
of the other two and false of `Backend`, a parse failure with no request behind it. Twelve lines
below, `retryable()` returns **`false`** for that same arm. The type said "do not retry" while the
code it reported said "Retry".

`BACKEND_INVALID` is added to `packages/contract` and mapped to that arm alone, following the
three-step recipe `docs/ERRORS.md` ends with; the other two keep the code they had. Translated in all
three languages, and asserted with its `retryable()` so the pair cannot drift apart again.

**It is the same asymmetry as defects 57 and 158, a third time.** UI-12 made `apps/desktop` validate
this exact input before saving, *"so the GUI cannot write a config the CLI refuses"* — and the CLI
did not refuse it, it mislabelled it. The surface that got the fix was not the surface with the bug.

**Found by reading `pnpm cli:output`, and by not believing its last line.** The harness prints
*"every no-network path"* and printed five. Two were missing: an invalid `-s`, which is the most
likely thing a user gets wrong after the port and was already translated and coded, and this one. The
harness's own docblock says a harness whose label differs from what it exercises is worse than none —
and adding the backend case proved it again, because `probe_local_port` runs first (defect 135) and
the new row showed `LOCAL_PORT_CLOSED` under a label about a backend. It now opens a loopback listener
so the paths behind the probe are reachable, and carries a `nothing listening` row so the probe itself
is still shown.

**Adding the 34th code moved a number five documents restated.** `crates/contract`'s bare-count test
caught it immediately, which is the only reason that hand-maintained number earns its keep. The rest
were prose: `apps/web/CLAUDE.md`'s status line says *"33 generated pages"* — in the same sentence that
explains it once carried a stale count and that **"a number no check verifies drifts the moment anyone
adds a test"**. Four historical references stay, because "33 error pages were unreachable" is a fact
about ADR-0048 and remains true; the present-tense ones lost the number instead of gaining a new one.

**160. The check written yesterday would have reported a sentence that is on the page as missing, and
the site is where it showed.**
Defect 159's `design.test.ts` searches the app's source for each string the design draws. It strips
comments first, for a stated reason. It did not flatten whitespace, and **nothing failed** — every
string this app renders is a single-line value in `i18n.ts`, so the haystack happened to be shaped
the way the search assumed.

**Running the same comparison against `apps/web` is what showed it.** Five sentences came back
absent; two of them are on the page. The site's copy lives in JSX, the formatter wraps a long
sentence across lines, and a substring search sees two fragments — including *"Point NPort at your own
Cloudflare Worker…"*, the sentence defect 158 had just corrected.

**The failure mode is worse than a false alarm.** The obvious response to "this string is missing" is
to add it to the table of things not built, with a task beside it — which converts a formatting
artefact into a standing claim that a finished screen is unfinished, and the second assertion, whose
whole job is to catch a stale entry, would have agreed with it. A check that is wrong in the
direction of *adding exemptions* rots the thing it is supposed to protect.

Both checks now flatten, and both assert the property rather than an example: the haystack contains no
newline. Pinning a wrapped sentence in the desktop app would have meant inventing one, since it has
none — the site has two, and its version pins them.

The same pass gave the site the direction it was missing. `site-design.test.ts` checked **our** copy
against the design, which is how the changed word was caught; it did not check that the design's own
strings are on the page. It does now, and that audit is clean too: three absences, all accounted —
the embedded app to SITE-7, and two headlines that promise the desktop app to Phase 4.

**159. Nothing checked the desktop window against the design's strings, and the audit that proved it
was clean had to be done by hand.**
Defect 157 was found by reading `NPort Desktop.dc.html`'s state block beside `i18n.ts`, and 158 the
same way on the site. That method works and does not scale: it is one person comparing two files,
once, and the mockup is re-exported (`docs/mockup/README.md` rule 1).

**The audit itself came back clean**, which is worth recording as the result rather than as an
absence: all 89 strings the design draws are either on screen or owed to a named task — the Nodes
screen to UI-8 behind REL-10, the tray and close sheet to UI-5 behind UI-1, the supporter flow to
DEC-3, the sponsored card to DEC-4, onboarding to UI-7, the sidebar meter to UI-18, and New Tunnel's
relay-node picker to the thing REL-10 deletes. Nothing was missing that nobody had decided about.

`src/lib/design.test.ts` is that audit, as a check, in the shape `tokens.test.ts` and
`site-design.test.ts` already use: **on screen, or in a group naming the task that owes it.** It
asserts both directions — a string that goes missing fails, and a group left behind after its screen
ships fails too, so the table cannot rot into a list of things that used to be absent. The table is
therefore also the design→backlog map, checked.

**Stripping comments before the search is the load-bearing part, not a detail.** A docblock
explaining why a string is absent *contains that string*, so a naive search reports the element as
built. Three read as present for exactly that reason, *Up to date* among them — `sidebar.tsx` renders
`—` and says in a comment what the mockup reads. There is a test whose only job is to pin that,
because if it regresses those three start passing silently. Defect 82 hit the same edge from the
other side, and `site-design.test.ts` guards it there.

It also turned up the small thing it was written beside. `i18n.ts` opened by saying it held *"the
shell and the Tunnels screen so far"*, with the other four screens still inline — which UI-16 had
finished two days earlier. Same staleness as defect 151's screen count in the root `CLAUDE.md`: a
docblock describing a migration is wrong the moment the migration lands.

**158. The site told readers to point NPort at a Cloudflare account, which is the one thing DEC-2
answered you cannot do.**
The design writes one sentence twice — *"Point NPort at your own Cloudflare **Worker**"*, in the
features grid and again in the download CTA. Both had become *"…your own Cloudflare **account**"*,
and the FAQ and `docs/index.mdx` had followed: four places, on the two surfaces a new user reads
first.

**It is the same substitution as defect 57**, which found *"Running on your own Cloudflare account."*
in the desktop sidebar and called it false twice over. The site was not swept when the desktop was —
the one-surface habit defects 64 and 66 named, now on its third instance.

**The distinction is not pedantry.** `--backend` takes a URL, and the only thing that answers one is
a Worker somebody deployed. DEC-2 asked whether connecting your own Cloudflare account makes you a
node and ADR-0055 answered **no** — the app connects no account and there is no flow anywhere that
takes one. The outcome the sentence gestures at is real: deploy the backend into your account and
your tunnels run on your zone, with your logs. The *step* it described does not exist. `index.mdx`
made it visible: the heading said account while the code block under it showed
`--backend https://your-worker.example.com`.

**Nothing compared this page to the design.** `site.test.ts` checks no untrue *shipping status*
renders, `visual.spec.ts` compares against a baseline recorded from the same wrong words, and the
nine e2e specs assert structure. So `src/content/site-design.test.ts` now reads
`NPort Site.dc.html` — the thing `packages/design-tokens/tokens.test.ts` has done with the token
sheet since defect 74 — and holds each sentence to **the design's words, or a named reason it is
ours**. Deviating stays allowed, because the page ships before the desktop app and half the design's
claims would be false today; deviating silently does not.

Its first run found a second thing. `site.ts` said *"the design's eight features plus **two** of our
own"* over **three**: *Replay any request* is a card the design does not draw, split out of its
inspector sentence so the deferred half can be marked deferred without deferring the card that ships.
That count had already been wrong once and corrected once (defect 139), both times by typing a
number rather than counting one — which is why the check now counts it against the design itself.

**The guard greps the component, so a comment quoting the old sentence would fail it.** That is the
right way round, and it is why `download.tsx` describes the previous wording instead of quoting it —
defect 82 hit the same edge from the other side in `i18n.ts`.

**The home-page baseline was re-recorded for it**, which is the intended reason to: the words on the
page changed, 1,617 pixels with them, and `docs/TESTING.md` says to decide *which* of the three
causes it is before re-recording. It is the first cause. The compare also showed the height still
flipping between 3,991 and 3,992 px across retries before settling — `settled()` absorbs it rather
than removing it, so it stays a latent flake rather than a fixed one.

**157. Three of the five toolbar subtitles were not the design's, and the comment defending one of
them quoted the stale handoff.**
`components/toolbar.tsx` opened with *"The mockup's subtitle for Tunnels is «Up to three at once ·
auto-cleanup after 4 hours»"* and then dropped the first clause, on the stated grounds that **both
numbers are the server's**. The reasoning is sound and the premise is not: that string is in
`handoff/desktop/index.html` and **nowhere in `NPort Desktop.dc.html`**, which says *"Pooled across
relay nodes · auto-cleanup after 4 hours"*. The handoff is one export behind (defect 75) and loses
where the two disagree — the same wrong source behind defects 82 and 147, now three times.

**The misquote is what did the damage.** "Up to three at once" is a count, so the rule about
server-owned numbers applied to it and the clause went; "pooled across relay nodes" is not a count,
carries §8's required vocabulary, and there was never a reason not to print it. The screen said only
*Auto-cleanup after 4 hours* for as long as the comment stood.

**Two more had no source at all.** *"Live traffic through your tunnels"* and *"Control plane,
preferences and language"* appear in neither the design nor the handoff — both invented. The design
fills that slot with a **technical value**, which is why §6 sets it in mono: `~/.nport/config.json`
for Settings, and `northloop.nport.link → localhost:3000` for the Inspector. Ours rendered prose in
the monospace face, which is what the Settings screenshot had been showing all along.

Settings now names the file, with the `.json` → `.toml` correction that
`docs/FEATURES.md` §10 and `views/settings.tsx` had already adjudicated for the hint below the field
— the same deviation, one element up, and it was not carried across. **The Inspector's stays
invented, deliberately**: the design's string names `tunnels[0]`, which is a claim that the screen is
scoped to one tunnel, and `.claude/DESIGN.md` §12 lists that scope as undesigned. Deciding it in a
subtitle would be a design decision wearing a transcription's clothes, so the test asserts the
deviation and says who owns it (UI-9).

**Nothing read a subtitle before this.** `screens` compares layout, `check:tokens` compares colour
and weight, and the string itself was checked by no tier — so `src/lib/toolbar-state.ts` now holds
the pure half, with nine assertions naming the design's own clauses. Mutation-tested by dropping the
first clause again: four of them fail.

**156. The sidebar rendered *Version 0.0.0*, and the fix that was supposed to prevent that only runs
at release time.**
ADR-0060 built `scripts/next-version.mjs` and recorded, as a consequence, that
`apps/cli/Cargo.toml` and `apps/desktop/src-tauri/tauri.conf.json` *"disagreed until now — one
computation writes both"*. Both statements were true about the script and false about the tree: the
script writes them, and nothing had run it, so the CLI still said `3.0.0-dev` and Tauri still said
`0.0.0` a day later.

**The symptom is on screen, in the element the mockup draws a real number in.** `NPort Desktop.dc.html`
line 135 reads *Version 3.0.2*; `sidebar.tsx` renders `__APP_VERSION__`, which `vite.config.ts` reads
out of `tauri.conf.json` — so the window said **Version 0.0.0**. Every check the app has passed while
it did: `screens` compares layout, `check:tokens` compares colour and weight, and neither reads a
number that comes from a config file.

**There were three carriers, not two.** `apps/desktop/src-tauri/Cargo.toml` was also `0.0.0`, is what
`env!("CARGO_PKG_VERSION")` compiles into the `health` command, and was written by nothing at all —
so the first release would have fixed two of the three and left a third answer behind. It is now
written with them.

**A version written only on release is wrong for exactly as long as no release happens**, which is
the general shape and the reason the fix is not just "set the number". `--selftest` reads all three
files and fails when they disagree, and the writer and the checker share one list, so a fourth
carrier cannot be added to only one of them. Mutation-tested by setting one carrier to `9.9.9`: it
names the three files and their three values and exits 1.

It also settled a contradiction the change surfaced rather than caused. `docs/RELEASE.md` opened with
*"Three independently versioned artifacts on three different clocks"* and repeated it at line 17,
while ADR-0060 had made the desktop app share the service's number the day before. **Independent
shipping and an independent number are different claims** — the tags stay separate and gated on
manual per-platform verification; the number does not.

**155. A comment in a test file was compiled into a broken CSS rule, and warned on every build.**
Defect 154's sharpest line was *"Vite warned and nobody was listening"*, so the next thing to do was
read what the production builds actually print. The desktop one had been saying **`Found 1 warning
while optimizing generated CSS`** on every run:

```
.bg-\[image\:var\(…\)\] { background-image: var(…); }
                                            ^-- Unexpected token Ident("…")
```

**Tailwind v4 scans source files for class candidates and does not care that a string is prose.**
`tokens.test.ts`'s exemption table described `--np-rail-fill` as *"used via `bg-[image:var(…)]`"* —
an elided utility, written to be read — and Tailwind compiled it.

**Nothing invalid shipped**: Lightning CSS reports the declaration and drops it, and the bundle is
clean. What shipped was a build that always warns, which is the condition that hid 154 — and
`docs/mockup/README.md` already says a check that always fails is one everybody learns to ignore.

**The string is contagious, because explaining it means writing it.** The first fix removed the
occurrence and introduced another in the sentence explaining the removal; the build still warned.
Two more were in `check-tokens.mjs` and this file. So the rule is now explicit where it matters:
**prose names the real utility, `bg-[image:var(--np-rail-fill)]`, or none at all** — spelled in full
it generates the rule the lease bar already uses, elided it generates a broken one.

The occurrence left in this document is deliberate and harmless: the warning is gone with it still
here, which is how we know `docs/` is not scanned and `packages/` and `apps/` are.

**154. The bundled font 404'd in the desktop production build, and the guard pinned the bug.**
UI-17 shipped `Cookie` the day before, verified by rendering both apps and looking. The desktop
render came from `pnpm --filter @nport/desktop screens`, which runs the **dev** server — and a dev
server resolves `url("./fonts/cookie-400-latin.woff2")` through `node_modules`. A production
`vite build` does not.

`Tailwind v4 inlines the `@import` from `tokens.css` before Vite's asset pass sees it, so a path
relative to `fonts.css` survived verbatim into `dist/assets/index-*.css`, pointing at
`dist/assets/fonts/…` — which is not written. **The bundle shipped the rule and no font.** Next
rewrote the same path correctly, so the site was fine and the two surfaces disagreed silently.

Fixed by naming the package: `url("@nport/design-tokens/fonts/cookie-400-latin.woff2")`, which both
bundlers resolve and emit — verified in each, `/assets/cookie-400-latin-BXN9wYqB.woff2` in the
desktop bundle and `../media/cookie-400-latin.2c-….woff2` in the site's.

**The guard I wrote with UI-17 asserted the broken form.** It required `url("./fonts/…`, so it
pinned the very path that shipped no font — it would have failed the fix and passed the bug. Third
flawed guard of this session, and the worst of the three: 151's could not catch its own case and the
focus check merely covered less than claimed, but this one actively defended the defect.

**And the tiers are asymmetric, which is the finding worth keeping.** `apps/web` has a check that
would have caught it, now written: `test:e2e` follows the served stylesheet's `src` to the hashed
file and asserts a 200 — the tier ADR-0048 exists for. `apps/desktop` has none, because its only
harness runs a dev server. `fonts/README.md` says so and says what to run instead.

**153. DEC-6's widest-reaching row was checked by nothing, and its count was typed.**
`pnpm licence:check` exists so the DEC-6 inventory and the tree cannot disagree "in either
direction" (defect 81), and it printed *"all 8 shipped MIT/open-source claims are where DEC-6 says
they are"*. The table has **six** rows. It checked five.

The sixth is *"seventeen `package.json` and `Cargo.toml` files — `license: "MIT"`, published to npm
and crates.io by PKG-2 and PKG-3"*, and it is the one with the widest reach: machine-readable
metadata pushed to two registries, which no human re-reads. `SCANNED` lists `src` directories, so no
manifest was ever opened.

**And the row names a number nothing verified** — defect 38's shape, in the entry the owner reads to
answer DEC-6. Seventeen happens to be right today: 10 `package.json` and 7 `Cargo.toml`, counting a
Cargo member's `license.workspace = true` as the claim it inherits.

Both halves are closed. The manifests are counted from `git ls-files`, the count is compared against
the word in the row, and the summary now reports both numbers. Verified twice: editing the row to
*sixteen* fails, and adding a package fails with *"the tree has 18"*.

Third instance this session of the class 152 named — a success line claiming more than the check —
and the first where the gap was coverage rather than wording. The other two were `check:tokens` and
`verify-docs`.

**152. Two harnesses printed a claim wider than the check.**
`check:tokens` ended with *"§2's accents, §3's weights, §5's hovers and §6's geometry **all hold**"*.
`cargo xtask verify-docs` ended with *"**documentation matches the repository**"*. Both read as total
claims. Both run a fixed list.

**This session is the evidence, on both.** Defect 147 found four wrong values in the Inspector's
detail header — a grey box where the design draws a green capsule among them — and `check:tokens`
printed "all hold" on that tree. And eight documentation defects landed while `verify-docs` printed
its line on every one: a false `next/font` claim (141), a test tier that existed nowhere (142), a
conformance sentence wrong in three clauses (143), an `unsafe` mechanism no crate used (144), a
screen count two days stale (151).

Neither harness is *wrong* — a targeted check is the right kind of check, and both have caught real
defects. What was wrong is the sentence each printed on success, which is the only thing most readers
ever see of them.

Both now report the size of their own list: `71 checks` and `14 checks`, each **derived from the run
rather than typed**, because a typed count is defect 38's shape. `verify-docs`'s checks became an
array to make that possible, which costs nothing — they already share a signature.

**The route here was a wrong hypothesis, and it is worth recording.** Changing `--np-green` to
magenta made only 2 of `check:tokens`' assertions fail, which looked like mass vacuity. It is not:
one thing in the token sheet derives from `--np-green`, the design's other greens are separate
literals, and a harness that asserts specific properties will not notice a colour it never asserts.
Measuring that before writing it up is the difference between this entry and defect 145.

**151. The root `CLAUDE.md` said the desktop app had four of its five screens. It has had five since
2026-08-12.** UI-4 finished History and deleted `coming-soon.tsx` with the last placeholder;
`apps/desktop/CLAUDE.md` says so in two places. The root — the file every contributor reads first,
and the one that decides where they look next — said the app was less finished than it is, for two
days.

Third defect of this shape: the CLI flag reference claimed to be generated for weeks before it was
(38), §3's type weights were specified and unbuilt (67), and this. All three are prose restating a
count that lives somewhere countable, which documentation rule 3 exists to prevent and a status line
cannot always avoid.

**The guard's first version could not catch the defect that prompted it**, which is worth recording
on its own. It matched `<word> screens` immediately adjacent — and *"four of its five screens"*
contains `five screens`, which is correct, with the wrong number three words earlier. The mutation
passed and the guard looked fine. It now scans a 24-character window after each spelled-out number
for the noun, which catches the real sentence; verified by putting it back.

A check that cannot fail on its own motivating case is worse than no check, because it is the reason
nobody looks again.

**150. Two of the site footer's four columns were empty on every page.**
The grid was right and had nothing to do with it. `grid-template-columns` resolved to
`297.5px 198.328px 198.328px 257.828px` on every page — measured — and the grid had **two children**:
the brand block, and a `<nav className="flex flex-wrap gap-10">` holding all three link groups.

So the brand took column 1, *Product*, *Open source* and *Support* stacked inside column 2 at 198px
wide, and columns 3 and 4 rendered empty. Roughly a third of the footer's width, blank, on the
marketing page, all four doc pages, the errors index and all 33 error pages.

**Every check that existed said it was fine**, and each was right about what it asked:
`layout.spec.ts` asserted `grid-template-columns`, which was correct; SITE-18 built the four
fractional columns, which are there; and SITE-24 measured `footerCols` at 559/759/761 and got the
design's three answers, because the *template* changes at those widths whatever occupies it. The
question none of them asked was where the boxes land.

`display: contents` on the nav promotes the three groups to grid items while keeping the landmark and
its label. It also gives the design's other two widths for free — measured after the fix at 442/680/918
on one row at 1280, two-by-two at 700, and stacked at 390, which is `1.5fr 1fr 1fr 1.3fr` /
`repeat(2,1fr)` / `1fr` exactly.

**The assertion is on position, not on CSS**, because CSS was the thing that lied. Verified by putting
`flex flex-wrap` back: one failure, the new test.

**Found by looking at an error page** — the surface every error message in the product links to, and
one I had never opened. Two defects had already landed on it (125, 126) and neither was this.

**149. Subdomain normalization was not idempotent, and the property that says it must be had never
been written.** Defect 142 marked four property tests ⬜ in `docs/TESTING.md`. Two of them are about
this module, both were unblocked, and writing the first one failed on its fourth case.

`normalize_subdomain` trims whitespace **once, at the top, over the raw input** — and then strips
trailing dots and zone suffixes in a loop. Anything hidden *behind* a dot or a suffix is therefore
never trimmed:

```
normalize("myapp .nport.link")  →  "myapp "      ← a trailing space, in a lease key
normalize("myapp ")             →  "myapp"       ← a different answer, from its own output
```

proptest shrank it to `"¡\u{b}."` — a vertical tab behind a dot — which is the same shape with a
character no reviewer would have thought to write down.

**Both implementations had it, identically**, so the two agreed with each other and neither agreed
with the documented property. That is precisely the failure a cross-language corpus cannot catch: it
pins the two against *each other*, and a property pins them against what is supposed to be true.

Fixed in `packages/contract` first as the authority (invariant 7), mirrored in `crates/contract`, and
the three cases are in `packages/contract/fixtures/subdomains.json` so both sides stay pinned to the
answer rather than to one another.

**It widens what the server accepts**, and that is the change worth naming: `"myapp .nport.link"` used
to normalize to `"myapp "` and be rejected as invalid characters. It now normalizes to `"myapp"` and
is claimable. Every input affected is one that was previously rejected, so nothing that worked stops
working — but a name that used to fail now succeeds, which is a server behaviour change and not only
a tidy-up.

**The DNS property passes and its first generator did not.** `[a-zA-Z0-9-]{0,70}` filtered through
the real validator gave 4 successes in 1028 tries and proptest aborted — a generator reporting that
it is testing almost nothing. It now biases on charset and length only, leaving the hyphen-placement,
`xx--` and reserved rules to `prop_assume!` so they stay unencoded and a change to any of them still
reaches the property.

**148. New Tunnel's target chips were four invented ports where the design draws four targets.**
Defect 147 established what the handoff loses — every capsule — so the next sweep was mechanical:
count the design's `border-radius:999px` (29) against the app's `rounded-pill` (27) and read the
built ones. The chips under *Forward to* were a capsule already, and wrong in everything else.

| | design | shipped |
| --- | --- | --- |
| the list | `localhost:3000`, `localhost:5173`, `127.0.0.1:8080`, `192.168.1.42:80` | `3000`, `5173`, `8080`, **`4000`** — invented |
| the label | the full `host:port` | `:3000` |
| what a pick does | sets host **and** port | port only |
| selected | green text on a green 50% border, matched on host *and* port | nothing; all four identical |
| `title` | *This machine* · *Loopback* · *Another machine on your LAN* | none |

**They are targets, not port shortcuts.** Rendering them as `:3000` made a row of four machines look
like a row of four numbers, which is why the fourth could be swapped for `4000` without anyone
noticing.

Two of the design's four name a host this build cannot forward to. The *Forward to* field above is
already drawn and inert for exactly that reason (defect 72), so those two are drawn and inert with
the same reason on them rather than dropped — and they can never light up, because the selected state
matches on a host that is fixed at localhost.

**`targetLoopback` is exempted from the same-as-English check**, per language and with the reason: it
is the networking term itself, and both catalogues use the English word. UI-49's rule — a register
judgement is not the tree's to settle — is why it is exempted rather than guessed at.

**The design also draws a *Relay node* radio group this screen does not build.** That is decided
work, not a miss: `docs/TASKS.md` § What the relay deletes lists node re-selection as something
REL-10 removes. The decision existed and the file did not mention it; it does now, because this file
is where somebody comparing screen to mockup will look.

**147. The Inspector was transcribed from the stale handoff, and it shows.**
`inspector.tsx`'s docblock named `docs/mockup/handoff/desktop/index.html` as its source. That export
is **one behind** the design (defect 75) and it is *flattened*: it contains **no `border-radius:999px`
at all**. Defect 82 fixed this exact wrong-source line on `settings.tsx` and found the Support card
had come out flat and two controls short. This file kept the line, and the same thing happened.

| | design | shipped |
| --- | --- | --- |
| Replay | capsule, `.5px` green at 45%, green at 14% behind, green text, `6px 13px`, `510 11.5px` | a radius-11 **grey box** — a capsule the flatten had lost |
| method, detail | a `glass.chip` box at radius 7, `600 11px` | bare text |
| method, list row | 48px column, `600 10.5px`, no tracking | 44px, `400 10px`, plus a `tracking-wide` the design never sets |
| header block | `16px 20px 0`, gap 13, **no bottom border** | `p-4`, gap 8, and a hairline the design does not draw |

**One component drew both methods.** The design draws them differently — a bare column in a row, a
chip in the header — and rendering them the same made every value wrong in a way that still looked
deliberate. `MethodTag` now takes the shape as an argument.

**Replay is drawn as designed and inert, rather than restyled into something quieter.**
`apps/desktop/CLAUDE.md` says a control whose data does not exist is rendered as designed and what a
missing backend changes is the *value*. A grey box is a different control, not an inert one; the
capsule at 45% opacity with the reason on its `title` is the rule as written.

**The lesson is about the source, not the styling.** Two files have now been built from the handoff
and both were wrong in the same direction — it is a lossy export, so anything it drops reads as a
simpler design rather than a missing one. `apps/desktop/CLAUDE.md` already says the `.dc.html` wins;
what neither defect 75 nor 82 did was check which *other* files still name the handoff.

**Six more did**, and were corrected here: `App.tsx`, `sidebar.tsx`, `toolbar.tsx`,
`tunnel-card.tsx`, `tunnels.tsx`, `new-tunnel.tsx`. Their *content* had been swept against the
`.dc.html` by defects 112–118, so nothing was visually wrong — but every one of them told the next
reader to open the lossy file, which is how this defect happened twice. `verify-docs` now fails on a
source file that cites `mockup/handoff/` and never the `.dc.html`; naming both is fine, and is what
the two files that explain the distinction do.

**The `git checkout` slip happened again**, restoring one of those six to `HEAD` mid-mutation-test
and silently undoing the fix. Third occurrence, caught this time by the new check failing after the
restore rather than by reading the diff.

**146. New Tunnel's whole right-hand panel was a card where the design draws a column.**
Defect 116 closed the element-by-element sweep with *"every surface of both apps has now been read
against its own line in the mockup"*. This panel was not read. It was found by looking at the
rendered screen rather than by searching for it, which is the third time that has been the difference.

| | design | shipped |
| --- | --- | --- |
| container | `flex:0 1 326px`, `glass.sidebar`, one **left hairline**, `26px 22px`, `gap:16` | `w-72` card: full border, `bg-card`, card shadow, `p-4`, ad-hoc margins |
| command | radius 11, `glass.field`, hairline, `13px 15px`, mono `400 12.5/1.7`, inset shadow, `break-all` | radius 8, no border, no inset, `p-3`, `11px`, a scroll container |
| the `$` | **green** | muted |
| step marker | 17px ring, 1px border, a `✓` when done, green at 30% when active | a 6px dot |
| step label | `400 12/1.35`, `overflow-wrap:anywhere` | `11.5px`, no wrap rule |

**The green `$` is the one that should have been caught.** Defect 90 gives the reason on the site —
the prompt is not part of the command — and the same element on the desktop was muted. A rule applied
once and not swept is a rule that holds in one place.

**The step marker is drawn as designed and can only say what the app knows.** The design has three
states; `start_tunnel` is a single IPC call and nothing reports which of claim/create/publish is
running, so `done` is unreachable and only the first step can go active. The shape is the design's,
the state is the truth, and the comment says which is which — `apps/desktop/CLAUDE.md`'s rule for a
control whose data does not exist yet.

**It also corrects defect 139.** That entry's `because` for the *"The CLI, still there"* feature card
said the desktop drew the equivalent command *"only as text on a preset row"*. It draws it in a
dedicated panel, on a screen that has shipped since Phase 4 began — the claim was guessed from the
mockup's preset data rather than checked against the app. The card stays `phase-4`, for the reason
the other three desktop cards give: the app itself does not ship yet.

**145. Defect 144 asserted something false about the repository, and three files repeated it.**
144 said *"not one crate in this repository has `#![forbid(unsafe_code)]`"*. **Five of six crate roots
had it.** Only `apps/desktop/src-tauri` did not — and it was covered by the workspace lint anyway, so
`unsafe` has never been permitted anywhere.

The false sentence went into `crates/CLAUDE.md`, `docs/conventions/rust.md` and the defect log, in an
entry whose whole subject was the cost of claims nobody checks.

**The check was broken, not the reading.** It was a shell loop that built a file list and grepped it,
and it answered *"NO forbid(unsafe_code)"* for every crate including ones that plainly have it on line
13. A check that returns the same answer for every input is reporting its own failure, and the
uniformity should have been the tell — a repository where *nothing* has a convention its docs state
twice is far less likely than a one-liner that does not work.

It was caught by opening `crates/core/src/lib.rs` for an unrelated reason: to see whether invariant 5
was enforced. **It is** — line 14 is
`#![deny(clippy::print_stdout, clippy::print_stderr, clippy::exit)]`, with a docblock explaining that
a stray `println!` corrupts the desktop app's IPC channel. Line 13 was the attribute 144 said did not
exist.

Three fixes:

- `apps/desktop/src-tauri` gains the attribute in both its crate roots, so *"in every crate"* is now
  simply true rather than nearly true.
- Both documents state what is actually there: two mechanisms, of which the inherited lint table is
  the one that covers a crate that forgets the other.
- `verify-docs` checks **both** halves. Neither is ever again established by hand — which is the only
  fix here that would have prevented this entry.

**144. Two documents describe the `unsafe` ban as an attribute no crate has.**
Continuing 143's lesson — check the whole of a claim, and its neighbours — every universal statement
in the docs that names a countable set was swept. The safety rule was the sharpest:

> `#![forbid(unsafe_code)]` — In every crate.

**That claim was false, and defect 145 is the correction** — five of six crate roots had the
attribute. What was true is the part below: the attribute is not the mechanism that enforces the ban,
and the mechanism that does was undocumented and unguarded.

**The rule itself is real and better than described**: `[workspace.lints.rust] unsafe_code = "forbid"`
is declared once in the root manifest, and all six members carry `[lints] workspace = true`. Verified
member by member — the ban holds everywhere it is claimed to.

So this is not a hole in the tree; it is a doc that named only the weaker of two mechanisms. The
cost is concrete: someone adding a crate from these docs writes the attribute and omits
`[lints] workspace = true`, which forbids `unsafe` in that one crate and **silently drops every other
workspace lint**.

That second half is the only one a human can get wrong, so `verify-docs` now checks it: the root must
still declare the forbid, and every listed member's manifest must opt in. Verified against both kinds
of member — a `crates/*` entry and the explicit `apps/desktop/src-tauri`.

**The same sweep found a stale line in `apps/desktop/CLAUDE.md`**: the screens harness was described
as `every screen × {dark, light} × {en, vi}`, and it has shot Spanish since defect 128 — 21 renders,
not a clean cross product. Corrected to what it does.

**143. The same sentence was wrong a third time, in the clause defect 142 left standing.**
`docs/PROTOCOL.md` § Conformance opened with *"every frame type has a golden fixture asserted
byte-identical"*. **Two of six frame types have one, and nothing compares bytes.**

Both halves were false, and 142 corrected the two clauses *after* this one in the same sentence
without checking it — a correction pass that read past the first claim to fix the second and third.
That is the finding as much as the count is.

| The claim | The tree |
| --- | --- |
| every frame type | `connect_request_http.bin` and `connect_request_websocket.bin`. The other four — both `ConnectResponse`s, `register_connection`'s call and return — are ⬜ |
| asserted byte-identical | `tests/golden_fixtures.rs` **decodes** them with the real reader and asserts fields, extent, the edge's own stamped headers, and that no client IP survived redaction. No test compares bytes |

**The second half is not a gap to close.** The four missing fixtures are frames the *client* emits,
so capturing them from our own client would prove only self-consistency — the fixtures' README says
exactly that. And byte-identity is not definable for a `ConnectRequest` at all: the shipped code has
no encoder for one, only a test double.

**Two documents were already exact.** `crates/protocol/tests/fixtures/README.md` names every file,
its colo and its capture date, and explains the redaction that keeps every segment offset intact;
`docs/TESTING.md` § Golden byte fixtures ticks the two that exist and lists the four that do not. The
false claim was the *summary* — the one place that restated a count instead of pointing at them.
Documentation rule 3, failing in the direction it exists to prevent.

So the summary now points, and `cargo xtask verify-docs` pins what it points at: every ✅ file must
exist and every ⬜ file must not. Capturing a fixture without ticking its box fails, and a tick with
no file behind it fails — that second direction being the one that produced this defect. Verified
both ways.

**142. `proptest` was a dependency with no call site, and five documents said the tier ran.**
Following defect 141's method — verify a claim about a mechanism rather than believe it — every
library the docs name was checked against what is declared, and then what is declared against what is
used. `proptest` is in the workspace `Cargo.toml` and appears in **zero Rust files**.

What said otherwise:

| | |
| --- | --- |
| `docs/TESTING.md` tier table | *Property (Rust) · `proptest` · **every commit*** — a whole tier, claimed to run on every commit, that had never run |
| `docs/TESTING.md` § Property tests | four bullets, phrased as description, that were a plan |
| `docs/conventions/rust.md` | *"`proptest` for codec roundtrips"* |
| `crates/protocol/CLAUDE.md` | the recipe for a new frame type instructs a `proptest` roundtrip |
| `docs/PROTOCOL.md` § Conformance | **the definition of conformant** includes *"`proptest` roundtrips every codec"* |

The last one is why this outranks 141: the standard the wire protocol is judged against named a tier
with no tests in it.

**Written, not withdrawn.** Two properties now cover what those documents describe — the
`ConnectRequest` codec roundtripping arbitrary `dest` and metadata including repeated keys, and the
invariant that a `dest` carrying a reframing byte is refused **wherever in the string it sits**, which
is the half the fixed-position unit cases cannot reach. Both drive the reader through the existing
test double, whose docblock is already honest that this proves the reader and the schema agree and is
not a golden fixture (testing-policy trap 1). Verified by deleting the space/tab clause from
`splits_a_request_line`: *"accepted a dest containing ' '"*.

**`insta` was overstated too, in the same two documents.** *"Snapshots cover every encoder"* — the
crate has three and two were snapshotted. The missing one was `request_head`, which is the encoder
that matters most: the other two write bytes to the edge, that one writes bytes to **the user's own
server**, built from metadata the edge controls. It has a reviewed snapshot now, and the recorded
output pins the whole filtering rule — hop-by-hop dropped, the edge's `content-length` dropped, the
caller's used.

Three doc claims corrected rather than left: the tier table's scope and its wrong snapshot path
(`tests/`, when they are inline in `src/`), the property list marked ✅/⬜ so it reads as the plan it
is, and the conformance sentence naming the one codec with both halves instead of "every".

**141. `fonts.css` said the site self-hosts Geist. Nothing loads a webfont anywhere.**
The file opens with a rule — *"No `@font-face`, no `@import`, no `<link>` to a font CDN"* — and then
justifies it: *"`apps/web` loads Geist through `next/font`, which self-hosts and subsets it."*

There is no `next/font` import in `apps/web/src`, no `geist` dependency in its `package.json`, and a
full production build emits **no `@font-face` at all**. Geist is named in three stacks and fetched by
nothing. What every visitor renders is the next entry — `-apple-system`, which on macOS *is* the
design, and elsewhere is `system-ui`, so Windows and Linux get Segoe UI and Cantarell rather than the
drawn face.

**The false sentence was one step from producing a wrong decision, and the step was taken.** Working
UI-17 — bundle `Cookie`, or decide not to — the argument went: *the site half is unblocked, because
`next/font` is already an established mechanism here, so adding Cookie needs no new asset class.*
That reasoning is entirely built on the sentence, and the sentence is false. It survived a check of
the real build output; it would not have survived being believed.

**The guard pins the rule, not the prose.** `tokens.test.ts` now fails on any `@font-face`, any
`fonts.googleapis`/`gstatic` reference, or any `next/font` import across `apps/web/src`,
`apps/desktop/src` and the token package — with block comments stripped first, because the file that
*states* the rule was otherwise the only file reported for breaking it. A failure is not necessarily
a bug: if UI-17 decides to bundle Cookie, this is what forces `fonts.css`'s opening line to be
rewritten in the same change, which is the conversation that task exists to have. Verified by adding
an `@font-face` to `globals.css`.

**140. `pnpm typecheck` was missing from the definition of done, and the tree had been red in it.**
`CLAUDE.md` says a change is done when `pnpm lint && pnpm test && cargo clippy && cargo test` pass.
**None of those runs `tsc.`** Biome does not type-check by design, and vitest transpiles without
checking — so the whole TypeScript half of the repo had no type gate in the list anybody follows.

`turbo run typecheck` exists, every package has the script, and `.github/workflows/ci.yml` runs it.
CI has refused every job since defect 79 (OPS-10), so for as long as that has been true the check has
been running nowhere at all. `apps/node`'s `test/routes.test.ts` was red in it: `body.domain` is
`string | undefined` under `noUncheckedIndexedAccess`, landed with defect 120's `/v1/meta` domain
field, green in `pnpm test` the whole time.

**It cost a second one the same day.** Defect 139's guard shipped the identical mistake — a capture
group is also `string | undefined` — and surfaced as `pnpm test:e2e` reporting *"Process from
config.webServer was not able to start"*, a message that names neither TypeScript nor the file.

Three fixes, and the first is the only one that generalises:

- **`pnpm typecheck` is in the definition of done**, in `CLAUDE.md` and in `docs/TASKS.md` rule 4,
  which restates it. It is the only entry in either list that runs `tsc`.
- The assertion is narrowed with `?.` rather than a cast. `String(body.domain).startsWith(".")` would
  have satisfied the compiler by making the check pass on a *missing* field — `"undefined"` does not
  start with a dot either. `undefined?.startsWith(".")` is `undefined`, which is not `false`, so an
  absent domain still fails. Verified both ways.
- **`packages/design-tokens` had no `tsconfig.json` and no `typecheck` at all**, so `turbo` skipped
  it and `tokens.test.ts` — the guard the entire design-token system rests on, and the file four
  defects were closed with — was never type-checked. Eight packages check now, not seven. Verified by
  putting a type error in it.

**139. The site dropped one of the design's eight feature cards and added two of its own, and the
file's own docblock said "eight" over an array of ten.** `site.ts`'s `FEATURES` is the mechanism
`apps/web/CLAUDE.md` rule 2 rests on: every claim the design makes is kept with a `ships` tag and a
`because`, and the page renders only what is true. That works precisely as far as the transcription
goes.

| | |
| --- | --- |
| In the design, missing from `FEATURES` | **The CLI, still there** — *"Every control mirrors a flag. Copy the equivalent command straight out of the app."* |
| In `FEATURES`, not in the design | *No account, ever* · *Runs anywhere you do* · *Replay any request* |

**The dropped card is the only one of the eight whose subject ships today.** The CLI is the whole of
3.0; the marketing page never mentioned that the desktop app mirrors it, while two cards nobody drew
took its place and the docblock's "eight" made the list read as a transcription.

It goes back verbatim, at `ships: "phase-4"`: the first sentence is true now — `schema/cli.json` is
generated from the parser and `/docs/cli` renders it — and the second names a copy-the-command
control the design draws only as text on a preset row, which is a surface deliberately left empty
until pinning exists (UI-4). A card that cannot render as written is exactly what `because` is for.

**The guard reads the design.** `site.test.ts` parses the mockup's own `features:` array and fails on
a title `FEATURES` does not carry — `packages/design-tokens/tokens.test.ts`'s move, and the only kind
of check that cannot agree with itself. It asserts *presence*, never that a card renders: the design
is the authority on what is there, `ships` on what is shown. Verified by deleting the card again.

**A `git checkout` during that mutation discarded the fix along with the mutation** — the same slip as
the one recorded against `errors.ts`. Restoring one file with a version-control command restores all
of it.

**And the guard itself shipped a type error `pnpm test` cannot see.** A capture group is
`string | undefined` under `noUncheckedIndexedAccess`, `vitest` does not type-check, and only
`next build` does — so 67 green tests sat on top of a tree that would not build, and `pnpm test:e2e`
failed with *"Process from config.webServer was not able to start"* rather than a type error.
`docs/TASKS.md` rule 5 already says to run that tier after touching `apps/web/src/`; this is a second
reason, and the message it fails with names none of it.

**138. A label the design does not use was still in the catalogue, in three languages.**
Defect 72 renamed New Tunnel's port field from *Local port* to the design's **Forward to**, and
rebuilt it as §6's combined `host : port` row. The component changed; `localPort: "Local port"` —
plus *Cổng nội bộ* and *Puerto local* — stayed in `i18n.ts`, referenced by nothing.

**A dead translation key is worse than dead CSS.** Dead CSS is inert. This is the *wrong label*,
already translated, sitting one autocomplete away from the next person wiring a port field, under
exactly the name they would reach for. The mechanism that made defect 72 stick was changing the
component; nothing stopped the old wording being picked up again.

Found by diffing the catalogue's English against the mockup's own strings — the same read that found
137, run in the other direction. 146 keys, 66 with no verbatim match in the design, and all but this
one are things a static demo has no reason to contain: validation messages, empty states, and the
inert reasons `apps/desktop/CLAUDE.md` requires on a control whose data does not exist yet.

**The guard is `tokens.test.ts`'s, applied to copy.** `KEYS` is checked against every `.ts`/`.tsx`
under `src/`, and a key no call site names fails. Plural sub-keys are excluded by construction —
`one` and `other` are reached through their parent, never by name — which is why the check counts 146
keys and not 148. Verified by putting `localPort` back.

**137. Settings' control-plane hint was rewritten rather than adjudicated, and it said the opposite
of what the design says.** `settings.tsx`'s docblock lists four disagreements between the design and
the product and decides each one in the doc's favour, which is the right shape. The hint's prose was
a fifth, and it was not on the list.

The design writes:

> The control plane keeps the relay-node registry and their quotas — **it never carries your
> traffic**. Point it at your own instance, or register a private node so only you can route through
> it. Saved to `~/.nport/config.json`.

The app shipped:

> Point this at your own Cloudflare Worker **to run every tunnel on infrastructure you control**.
> Saved to `~/.nport/config.toml`, the same file the `nport` command reads.

**The design's sentence exists to stop a reader believing their traffic goes through that address,
and the replacement tells them it does.** Today it does not: `docs/ARCHITECTURE.md` §1 and §3b say no
byte transits a Worker, and this field is `backend` — provisioning only. So the app was contradicting
both the design and the architecture in one line, in three languages.

Two of the four differences were real and stay: `config.json` is `config.toml` (already on the list),
and *"register a private node"* is withdrawn by ADR-0055. The rest is restored.

**`docs/TASKS.md` SITE-1 now owns it.** "It never carries your traffic" is exactly the class of claim
REL-3 falsifies, and SITE-1's instruction is to withdraw such claims rather than soften them — so the
sentence is listed there beside `README.md`'s and §3b's, instead of being left for whoever greps.

**A test froze the old copy and failed for a reason it did not name.** `i18n.test.ts` spelled the
English hint out in full to check `parts` interleaves its two code nodes. It now asserts the shape —
the nodes come back once each, in placeholder order, with the surrounding prose equal to the template
minus the placeholders — which is what `parts` actually owes and survives the next copy fix.

**136. The ADR cross-reference check knew three verbs, and the file's most-used one was not among
them.** `check_adr_supersessions` in `crates/xtask/src/verify_docs.rs` exists for exactly one job: an
ADR that amends an older one must be named by that older one, so a reader who lands on the superseded
decision is told it moved. It walked `["Supersedes", "Refines"]`.

Every cross-reference written since ADR-0052 says **`Amends`** — seven of them, the most-used
relationship verb in `docs/DECISIONS.md`, and the check skipped all seven in silence. Seven references
were one-way:

| Reader lands on | Never told about | What they take away |
| --- | --- | --- |
| ADR-0031 | ADR-0054, ADR-0055 | that enrolment is open and anonymous, and that anyone may run a node |
| ADR-0009 | ADR-0025, ADR-0056 | that the IPC boundary has generated bindings |
| ADR-0049 | ADR-0052 | the old node-capacity ceiling |
| ADR-0016 | ADR-0053 | the superseded phase ordering |
| ADR-0027 | ADR-0028 | — |

The first row is the one that costs something. Root `CLAUDE.md` sends a reader to ADR-0031 for
federation *and* for running a node, and ADR-0031's header said `Accepted · Refined by ADR-0049` —
correct as far as it went, and silent about the two ADRs that replaced its trust model and its
audience.

**The fix is not "add `Amends` to the list", because that is the same bug waiting on a new word.**
A verb the check does not recognise is now a *failure* rather than a skip: `bolded_before_adr` reads
every `**Verb** ADR-NNNN` in a header block, and one classified in neither direction fails
`verify-docs` naming itself. Verified by mutation both ways — removing a back-pointer, and renaming
`Amends` to `Reverses`.

Same class as 131–135 — something the tree says that is not so — with the twist that here the *check*
was the thing making a false claim, by passing.

**135. The pre-flight port check was the CLI's, and the contract sold it as the product's.**
`LOCAL_PORT_CLOSED`'s action reads *"Start the local server first. Checked **before** provisioning, so
no tunnel is wasted."* That sentence is in `packages/contract`, which is the shared authority for
every client, and it renders on the public `/errors/local-port-closed` page. The probe implementing
it was a private `async fn probe` in `apps/cli/src/main.rs`.

`apps/desktop`'s `start_tunnel` called `Tunnel::start` with no probe at all. So starting a tunnel
from the GUI to a port with nothing behind it did exactly what the text promises cannot happen: it
claimed a lease, spent one of the user's three slots and a DNS record for the lease duration, and
handed back a URL that answers 502 until it expires — with a published error page saying the check
that would have stopped it had already run.

**The fix moved the probe rather than softening the sentence.** `nport_core::tunnel::probe_local_port`
is now the one implementation, called first by `Tunnel::start`, above discovery as well as above the
claim; the CLI still calls it itself before discovery, because that is the only place that can put
the underlying I/O error in the message. One function, two call sites, and the published promise is
true of both clients instead of one.

**Three of the tests it broke were the finding restated.** `config()` in `crates/core`'s tunnel tests
hardcoded `local_port: 3000` — the tests needed a number and used one that was a claim about the
machine running them. They now bind a real loopback listener, and `Tunnel::start` is asserted to
refuse a closed port *against an unreachable backend*, which is what pins the ordering the sentence
sells.

Same class as 131–134 — a user-facing string the tree contradicts — but the first where the tree was
wrong and the string was right.

**134. The two edge errors had their ports crossed.**
`EDGE_DISCOVERY_FAILED`'s action read *"Check DNS and outbound UDP/TCP on 7844"*. Discovery is a DNS
SRV lookup for `_v2-origintunneld._tcp.argotunnel.com.`, with a DNS-over-TLS fallback to
`1.1.1.1:853` when the system resolver is broken. **7844 is read *out of* the SRV record** — it is
`EDGE_PORT`, the port of the connection that comes *next*, and nothing dials it until discovery has
already succeeded.

So the sentence sent someone whose resolver works and whose network blocks TCP 853 — the exact
population this fallback exists for — to inspect a port that had not been touched. Meanwhile
`EDGE_CONNECT_FAILED`, the error that *does* dial 7844, named it correctly. Between them the two
actions described one failure with the other's port.

Third in a row of the same class, all found in one read of the registry: **132 named a flag that does
not exist, 133 described a rule that is not true, and this named the wrong port.** None was caught by
a test, because every check in the tree compared these strings with other strings.

**The guard pins both sides.** Asserting only that discovery omits 7844 would pass if the number
vanished from both, leaving the connect error — the more useful of the two sentences — with no port
at all. Checking where the number lives is the assertion; checking whether it appears is not.

**133. The advice for a rejected name described a set that includes rejected names.**
`INVALID_SUBDOMAIN`'s action read *"Choose a name of 3–63 characters using `a-z`, `0-9`, and `-`"*.
`my-app-` is exactly that, and `validateSubdomainShape` refuses it. So the sentence shown at the
moment a name is rejected describes, literally, a name that would be rejected again — and a user
reading it has no way to see what they did wrong.

**The validator knew.** It splits `leading-or-trailing-hyphen` into its own reason rather than
letting the pattern report "invalid characters", and its comment says why: *"so the reason is
specific"*. It also has `double-hyphen-prefix` for the `xx--` IDN A-label shape. Both are computed,
both travel in `details.reason`, and the user-facing sentence mentioned neither — so the specific
reason the code worked to produce was thrown away before it reached anybody.

The action now names the boundary rule and points at `details.reason` for the rules a sentence cannot
fit. Same class as defect 132 — advice that does not match the product — found in the same read of all
33 codes, but the opposite failure: 132 named something that does not exist, this described something
that is not true.

**The guard runs the validator rather than matching prose.** Every example it feeds in is a name the
old description permitted; if the validator ever starts accepting them, it fails and the copy is
re-examined rather than quietly becoming too strict. Its second half — that the action still names the
rule — is a word check, and the docblock says so.

**The other four `details.*` citations were checked and are sound**: `REGISTRATION_REFUSED`,
`SUBDOMAIN_IN_USE`, `CLIENT_TOO_OLD` and `CREATE_QUOTA_EXCEEDED` each cite a key their own `details`
declares.

**132. The error registry told users to pass a flag that has never existed.**
`EDGE_CONNECT_FAILED`'s action read *"Often a firewall blocking UDP 7844. Suggest `--transport
http2`"*. There is no `--transport` flag: the h2 fallback is unwritten —
`crates/protocol/src/connect.rs` says so in as many words, *"the h2 fallback that is not written
yet"* — and the binary answers `error: unexpected argument '--transport' found`.

**It is published in three places.** `/errors/edge-connect-failed` on nport.link, `docs/ERRORS.md`,
and the URL the CLI prints when the code fires. A firewall blocking UDP 7844 is the *likeliest* way
to reach this error at all, so the one person most certain to read this sentence is the one it cannot
help. The action now says what is true: allow outbound UDP to 7844, and there is no client-side
workaround yet.

**Found by reading all 33 codes as a set**, which nothing had done — the individual pages had been
looked at, and a table of every message and action beside each other is a different act. Two more
things surfaced in that read and were **checked and left**: `REGISTRATION_REFUSED` cites
`docs/ARCHITECTURE.md` and `DNS_CONFLICT` cites `docs/OPERATIONS.md`, both contributor-only files
named on public pages. Neither is *false*, REL-11 rewrites the enrolment copy that carries the first,
and the second's user-actionable half — "choose another name" — already leads. Editing them would be
the shape of defect 52.

The guard compares each action's `--flags` against **`schema/cli.json`**, which `cargo xtask codegen`
writes from the binary's own parser. Prose checked against prose agrees with itself; this is checked
against the thing that actually parses arguments. Verified by restoring the old sentence: it fails,
naming the code and the flag.

**131. A monorepo task was published on the public site, from a doc comment.**
`--backend`'s help read *"The control plane to use. For self-hosting and for `pnpm dev:node`"*. A doc
comment on a clap field is user-facing text **twice over**: `--help` prints it, and
`cargo xtask codegen` copies it into `schema/cli.json`, which `apps/web` renders at `/docs/cli`. So
nport.link told people who installed a binary from npm to run a `pnpm` task in a repository they do
not have.

**The generated path is what makes it worse than a typo.** Documentation rule 5 says anything a human
and a program must both agree on is generated, and this flag reference is — which is exactly why a
sentence written for a contributor travelled all the way to the site without anyone re-reading it
there. The contributor half now lives in a `//` comment beside the field, where `Args::command()`
cannot reach it.

**Found by reading `pnpm cli:output`'s `--help` section**, one tick after building it, and it is the
kind of thing that harness exists for: nobody re-reads `--help` because nothing renders it. The guard
is `no_flag_help_names_a_contributor_command`, which checks `Args::command()` rather than the source
— that is the object both consumers read, and a `//` comment is invisible to it by construction.
Verified by reintroducing the old sentence: it fails, naming the flag and the tool.

**"Free, no account needed" in the same help line was checked and left.** §8 forbids "free" as a
*pricing* claim, and defect 52 is what happens when that rule is applied to a sentence already
satisfying its reason. The CLI's one-line description is the product's voice, matching the site's
hero and the desktop's coffee card; the cap-is-not-a-paywall rule is about the 3-tunnel limit and
this sentence does not mention it.

**130. The first thing a new user types printed English in every language.**
`nport` with no port anywhere — no argument, no config — printed *"a port is required — try `nport
3000`, or `nport --help`"* as an English literal in an `eprintln!`, identically in all three
languages. It is the most common thing anybody types, and the only string in the binary's error
surface that never went through `Message`.

**The comment above it argued the wrong half.** *"Usage rather than a code: nothing has been
attempted yet"* — which is sound, and is about whether it carries an `ErrorCode`. Carrying no code
and carrying no translation are two different decisions, and only the first was ever made. It is now
`Message::PortRequired`, translated in all three.

**Found by running the binary rather than reading it**, in the same pass that read the Spanish
screens: `nport --lang vi`, `nport --lang es`, and look. The CLI has had no equivalent of
`screens.mjs` — nothing renders its output for a person — which is why a string this prominent
survived. UI-50 queues that harness.

**Two neighbouring paths were checked and left.** `nport 0` already emits the translated, coded
`LOCAL_PORT_INVALID` in all three languages. `nport 99999` gets clap's own untranslated English,
because clap rejects the value before `--lang` has been parsed at all — inherent to argument
parsing, not something a `Message` can reach.

The guard added is deliberately the *neighbouring* mistake, and the test says so: every `Message`
variant must differ across the three languages, which catches an arm that exists and says the English
thing. It could not have caught this one — that string never reached `Message`.

**129. Every `sr-only` control escaped the content scroller and made the whole window scrollable.**
Tailwind's `sr-only` is `position: absolute`, and an absolutely positioned box is clipped by an
`overflow` ancestor **only when that ancestor is in its containing-block chain**. Nothing between the
six `sr-only` elements and the document was positioned, so each of them resolved against the document,
escaped `App.tsx`'s content scroller, and extended the window's scrollable area to wherever it
happened to sit: **784px against a 756px window in English, 845 in Spanish**.

**What it cost is not theoretical.** Focusing a language radio scrolled a 1px off-screen input into
view, and that scrolled the toolbar and the traffic lights out of the window — `header` measured at
`-28`. §6 fixes this window at 1200 × 756; a desktop window whose chrome scrolls away when a control
takes focus is broken in the plainest sense, and keyboard users are the ones who would hit it every
time.

**Found in the Spanish screenshot, and English had it too.** The render showed a clipped toolbar,
which read as a harness artefact until it was measured — the 28px in English clips nothing anybody
would notice, so it survived every previous pass. This is the same lesson as defect 102's light theme
and 128's Spanish: the condition that makes a latent bug *visible* is not the condition that makes it
*exist*.

One `relative` at the scroller fixes all six and every `sr-only` written after them, which is why it
went there rather than on each label. `check:tokens` asserts both halves — the document does not
scroll, and the toolbar is still at the top after a radio takes focus — because the number alone is
not the bug. Verified by removing the `relative`: both fail, at 845 and `-28`.

**128. Spanish had never been rendered, and it told one screen's reader two different numbers.**
The app ships three languages and `screens.mjs` shot two, so `es` had never been looked at — the same
shape as the light theme before defect 102, where every value was known to resolve and nobody had
seen a window in them. The language pass is now a loop over `vi` and `es` rather than a copied block,
which is what made adding the third one a two-line change.

The first render found it. The sidebar meter renders `slots` above **used** of max, and the Tunnels
screen's dashed slot renders `slotsRemaining` — `{free} of {total}` — directly below it. Spanish had
`slots: "Túneles disponibles"`, so that screen said *"2 de 3"* available in the sidebar and *"1 de 3
túneles disponibles"* in the slot, at the same moment. English's "Tunnel slots" and Vietnamese's
"Số tunnel" are neutral nouns and never made the claim; Spanish was the only catalogue that did, and
it is now "Cupos de túnel".

**The check that guards it is a word check and says so.** It asserts no language's meter label
carries a direction word — available, remaining, free — and pins the *other* string as still carrying
one, so it cannot pass by both going neutral. It would miss a phrasing that implies availability
without using one of those words. Verified by reintroducing the old string: one test fails, in `es`
only.

**One more thing was noticed and not changed.** The toolbar's GitHub pill reads *Estrella* in
Spanish — the noun, for a control that means "star this repo", where GitHub's own Spanish UI uses a
verb. That is a register judgement rather than a contradiction, so it is the owner's to make; the
meter was fixed because "available" for a used count is wrong in any register.

**UI-18 will rewrite this meter** to count network capacity rather than a person's own cap, and the
label changes with it. The assertion should be revisited then rather than deleted: whatever it counts,
it still has to say which quantity it means.

**127. The docs sidebar drew a grey chip where §5 says tinted glass — defect 102 again, on the other app.**
`/docs`'s current page was `bg-chip`. §5 does not leave this open: *"Selected is tinted glass, not a
solid fill"*, with a green and a specular edge per theme, and it names **sidebar nav** as the first
place it applies. Defect 102 fixed exactly this on the desktop app's sidebar and on the Inspector's
rows; the site's own sidebar was never looked at, because it is not in the mockup.

**"Not in the mockup" is not "no rule".** `docs/mockup` draws neither this page nor `#faq`, and the
answer is the same one defect 122 reached: the authority is the nearest rule that *does* cover it.
Here that is not even an analogy — the design system covers this control by name. The two sidebars in
the product now agree, which is what a shared token sheet is for.

The row hover moves with it, to §5's `--np-hover-row` pair at the design's `.16s`. **This does not
reopen UI-25's decision** to leave `apps/web` on per-element hovers: that reasoning was about the
marketing page, whose mockup specifies its own hovers, and it does not reach a page the mockup never
drew.

**Asserted in both themes**, because that is where the class hides — 102 was invisible until the
desktop app was rendered in light, and §5's light column is a *different* green under a much stronger
specular (.22/.8 against .26/.32), so a one-theme check would pass on a control that is grey in the
other.

**126. The 33 error pages had no navbar and no footer.**
`/errors/<slug>` is the page every error message in the product points at — and for the seven codes
`apps/cli` does not translate, that URL *is* the entire remedy the user is offered. It rendered a
bare `<main>`: one link back to the index, and no way to the docs, the home page or anything else.
The index was worse, with no way onward at all.

**Nothing said this was deliberate**, and the site's own answer was already sitting next to it:
`docs/mockup` designs neither this surface nor `/docs`, and `/docs` composes `Navbar` and `Footer`
explicitly. These two routes were simply never given them. Same reasoning as defect 122 — when the
design is silent, the nearest thing it *does* draw is the authority, not a framework default and not
an omission.

**125. A decoration was setting the scroll height of every short page.**
An absolutely positioned box is out of flow but still contributes to its containing block's
**scrollable** overflow. The backdrop is 1180px tall, so every page in the site scrolled at least
that far. On the marketing page it is invisible — the content is three times taller. On
`/errors/<slug>` the content ended at 712px and the page scrolled to 1180: **468px of nothing** below
the page the product links to most.

`overflow: clip` on the body, and the choice of keyword is the whole fix: `hidden` would make the
body a scroll container, which is precisely what §7 warns breaks `position: sticky` in the nav — the
reason the backdrop is in its own layer at all (defect 95). `clip` clips without ever becoming
scrollable, so the nav keeps sticking, and both halves are asserted.

**Asserted on the shortest page in the site**, because that is the only place it is visible; a check
against `/` would have passed with the backdrop completely unbounded.

**124. The site mockup's responsive rules are five, and the nav's was never transcribed.**
`NPort Site.dc.html` contains **no `@media` rule at all** — its responsive behaviour is JavaScript,
`const w = this.state.w, sm = w < 760, xs = w < 560` at line 348, feeding `navLinks`, `footerCols`,
`cmpCols`, `sectionPad` and `ctaPad`. Three were transcribed, because defects 107, 108 and 111 were
rebuilding those sections anyway and the values were in front of whoever read them. `navLinks` was
not, so the bar used Tailwind's `sm` (640) and showed every link between 640 and 760 that the design
hides. A design that expresses its breakpoints in a script rather than in CSS is one nobody greps
for.

**The nav then had the design exactly inverted at phone width.** The mockup's capsule is three
groups: the logo, a `navLinks` group that disappears below 760 — *including GitHub, with its mark* —
and an always-visible group holding the coffee pill and Download. Ours had GitHub beside Download in
the always-visible group and the coffee pill hidden below 640. So on a phone the bar showed the link
the design hides and hid the pill the design keeps, which is §8's ask on a site whose only revenue is
that ask.

**The hiding was a reasoned choice against an unread line.** The component's comment argued that at
375px the pill and Download do not both fit and "Download is the one the page is for". They do not
fit — and the design's answer is `flex-wrap:wrap; justify-content:center` on the capsule, which we
had left off. It becomes two lines and keeps everything. A missing layout property turned into a
content decision.

**Found by looking at the page at 390px**, which nothing had ever done: `visual.spec.ts` shoots one
width, and `layout.spec.ts` asserts the breakpoints numerically — which is not the same as seeing
what the page does when they fire. That is what SITE-24's harness is for, and this was its first run.

**123. Two specs asserted opposite things about the backdrop, and the site's suite has been red since.**
`de6a785` added the backdrop pinned to the viewport, with `home.spec.ts` asserting
`position: fixed`. SITE-16 then anchored it to the document at the design's 1180px (defect 106) and
added the behavioural half in `layout.spec.ts` — *"the backdrop scrolls away rather than following
the viewport"* — and did not come back for the value in the older spec. From that commit on, one
element had two specs claiming opposite things and `pnpm test:e2e` failed.

**Nobody could see it.** CI refuses every job for billing (OPS-10), and this tier builds a Worker and
drives it, which is slow enough by hand that nothing ran it. The whole suite is green again: 74
passed, 2 skipped — the two skipped being the Linux visual baselines, which is the *other* reason a
site regression can hide. A stale assertion is not a harmless leftover; it is a second, wrong
authority sitting beside the right one, and the next person to touch the backdrop would have had to
decide which spec to believe.

**122. The one section of the site the design does not draw was the one built from Tailwind's scale.**
`#faq` exists because `FAQPage` JSON-LD requires its questions to be visible on the page carrying the
block — the mockup has no FAQ at all. That was recorded, argued and correct. What followed from it
was not: with no line to transcribe, the section was built from `max-w-3xl`, `text-2xl`, `mt-8`,
`rounded-lg`, `px-5 py-4` and `text-sm leading-relaxed`, every one a framework default. **"The design
is silent" was read as "there are no numbers"**, when what it means is that the numbers have to come
from somewhere else.

It showed, on a page whose other sections had all been corrected: a third distinct left edge, a
heading with no eyebrow where all three neighbours have one, and rows a different height from the
ones directly above them. `layout.spec.ts` even said so out loud — `#faq` was excluded from the
container assertions because "asserting one would be inventing a number", which is true about the
design and left the section on the exact Tailwind step that test exists to catch everywhere else.

`#compare` is the nearest thing the design *does* draw — a bordered card of rows in a container
narrower than the page — so the FAQ now takes its container, its 9px gap, its radius, its row
padding, its row type and its `.16s` hover. Copying the neighbour is transcription at one remove; the
closest Tailwind step is the substitution defects 107, 109, 110 and 111 all were. The assertion is
written as *equality with `#compare`* rather than as the literal 900, because the mockup does not
specify a width here and a number in a test would claim it does.

**The eyebrow is an extension rather than a copy**, and is marked as one: the design gives every
section it draws an eyebrow and draws no FAQ. It is deliberately kept out of `typography.spec.ts`'s
list, which asserts the sections *the design gives* one — a fourth entry there would quietly promote
a choice of ours into a claim about the mockup.

**121. Every border in both apps was drawn at twice the design's width.**
§4: "Borders are hairlines — `.5px solid var(hair)`, never 1px." `--color-hair` carried the colour,
nothing carried the width, and Tailwind's bare `border` is 1px — so all 31 borders in the desktop
window, and every border on the site, were double. It is invisible on any one element and it is the
difference between a surface that reads as glass and one that reads as a box; the design draws `.5px`
throughout and 1px nowhere.

One line fixes it for both apps: `--default-border-width` in the shared `@theme`, which is Tailwind
v4's hook for exactly this. No call site carries a literal, and an element that genuinely wants a
thicker rule still asks by name.

**The measurement is the lesson.** A census of the window reported all 31 borders as `1px` *after*
the fix, which nearly buried it: `getComputedStyle` returns a border's **used** width, and Chromium
rounds that to a whole pixel at any device scale. The rendered check could not observe the value at
all, so the assertion moved to `packages/design-tokens/tokens.test.ts`, where the declaration lives,
and what stayed in the browser is that the divider exists. Reading the production build's emitted
`.border-l{…}` rule is what settled it — before, `1px`; after, `.5px`.

**120. The New Tunnel screen drew its two fields two different ways, and the second was missing half of itself.**
Mockup line 258 builds the subdomain field the way §6 says a combined field is built and the way the
*Forward to* row above it already was: one bordered row, a borderless input, a hairline divider, a
suffix segment. Ours was a plain bordered input at 14px — the nearest Tailwind step to the design's
15 — with no suffix at all, and its hint was 12px text where the design has an 11.5px row led by a
5px dot whose colour carries the state.

**The suffix was missing for a reason that had quietly stopped being true.** It was left off on the
argument that a self-hoster's zone is not ours to print, which is right about the mockup's hardcoded
`.nport.link` and became an argument for printing nothing. The app could not know the suffix because
`/v1/meta` never published it — the registry has modelled `domain` per node since ADR-0049, so the
directory could name the suffix of every node *except* the one you are pointed at. It cannot be
derived from the backend URL either: the gateway is `api.nport.link` while tunnels are `*.nport.link`,
and a self-hoster's two hostnames need not be related.

So `/v1/meta` publishes `domain`, optional for the same reason `activeTunnels` is — `contract-v1` is
frozen and a required field would make an older node fail to parse rather than fail to answer. A node
too old to send one renders `—`, because an empty suffix reads as "no suffix" rather than "not
stated". The availability hint keeps its three states and takes the mockup's three colours; what it
still cannot say is whether a name is *free*, and that is unchanged — there is no availability
endpoint, and inventing one would be a subdomain-enumeration oracle on an account-free service.

**119. `pnpm smoke`'s `--quiet` check threw away the only evidence of its own failure.**
It went red once with a detail of `""` and nothing else, passed on the next run, and there was no way
to say which. Empty stdout is the symptom every possible cause shares — a refusal, a crash, a build
that outran the 60 s deadline — so the report named a symptom and excluded nothing. The check two
functions above it reports the CLI's stderr for exactly this reason; this one **piped stderr and
never read it**.

That is also a hang waiting to happen: an undrained pipe blocks the child once the OS buffer fills,
and `--quiet` is only quiet while nothing goes wrong. It now drains stderr, prints it with the
failure, and says whether the process was still running or had already exited — the distinction that
was missing. The flake itself is still unexplained; the point of this change is that the next
occurrence explains itself.

**118. The Inspector's Live toggle, and a shadow defect 116 replaced with a different wrong one.**
`NPort Desktop.dc.html` line 321 gives that dot a `background` and an `animation` and **no
`box-shadow`**. Defect 116 changed it from `--np-sh-green` — the filled button's drop — to
`--np-sh-dot`, the halo. Both are wrong; the design draws neither. Swapping one wrong value for
another looks like a fix in a diff and is not one, and the only reason it surfaced is that this pass
re-read the element instead of trusting the previous entry.

**Two more in the same control, and they are the ones a user would notice.** `liveDot` is
`st.live ? GREEN : c.mu` — paused is **muted**, ours was `--np-idle`, a different grey. And `liveAnim`
is `np-pulse 2s ease-in-out infinite` when live and `none` when paused; ours never pulsed. So the one
control that says whether capture is running looked the same in both states apart from its label,
while the toolbar's identical 6px dot two rows up pulsed correctly the whole time.

**The button was off too**: `gap:7` against 8, `6px 13px` against `12px 6px`, and its label `510`
against no weight.

**The toolbar's dot was checked and is right.** The mockup gives three 6px dots no shadow and the
tunnel card's 9px one a halo, which is exactly what the tree now has — worth stating, because "fix
every dot" would have been the wrong conclusion from this.

**117. The switch knob and the segmented pill had their shadows crossed, and light is where it showed.**
`--np-sh-knob` transcribes the mockup's `knobSh`, which the design passes to **`seg()`** — the
segmented control's active pill. The **switch** knob carries its own `0 1px 3px rgba(0,0,0,.28)` with
no theme branch at all. Ours had both switches using `knobSh` and **neither segment using anything**:
the three active segments were `--np-chip` with no shadow, where §6 says outright that an active
segment takes a white-22%/`#fff` fill *plus* the knob shadow.

**In dark the mistake is invisible; in light the knob disappears.** `knobSh`'s light value is
`0 1px 3px rgba(0,0,0,.16)` plus a hairline ring — weaker than the switch's `.28` — and a white knob
on a 22%-grey track over a white card had almost nothing to separate it. Settings draws three of them
in a row.

**Found by looking at the light screens after fourteen defects had been verified only in dark.**
`screens.mjs` has rendered both themes since defect 102, and I had been reading the dark ones. The
rendering was there the whole time; nobody had looked. That is the same failure the light pass was
built to fix, repeated one level up — and the cheap habit it argues for is *look at both*, not
*render both*.

**Two tokens, because the design has two things.** `--np-sh-switch-knob` is unconditional, as the
mockup writes it; `--np-seg-on` is per-theme, as §6 states it. Naming the old one `knob` when it
belonged to a segment is what let a switch borrow it — the third wrong-family borrow after defects
103 and 112, and the first where the *name* was the thing that misled.

**116. The Inspector's chrome, and the end of the element-by-element sweep.**
The last unread surface in either app, and five deviations in it:

- **The filter track** lost its `gap:2px` and its hairline entirely — the design draws a bordered
  capsule holding four segments with air between them; ours was a borderless one with none.
- **Its segments** were `12px 4px` against `5px 13px`, unweighted against `510`, and eased on
  `transition-colors` with the plain curve. The design says `transition:all` on §4's **spring** curve,
  which is right: the active pill carries a knob shadow, and a shadow moving is movement.
- **The live dot** carried `--np-sh-green` — the filled button's shadow on a 6px dot, the same
  wrong-family borrow defect 112 fixed on the tunnel card and missed here.
- **The header rows** fixed the key column at 160px and truncated it. The design gives
  `flex:0 1 130px; min-width:96px` and lets the pair **wrap** — so a long header name wraps in the
  design and is cut off in ours, on the one screen whose entire job is showing header names.
- **The body block** had no border, no inset and radius 11 against a stated 12, at 11px with default
  leading against `400 11.5px/1.75`.

**Radius 12 is a fourth off-scale value.** §4's concentric scale is 26 → 18 → 16 → 14 → 11 → 9 → 7,
and the design has now used 10 (the field, defect 85), 6 (the copy chip, defect 110), 3 (the meter,
UI-18) and 12 here. The scale describes most of the design and is not a closed set; §4 already says
the component wins when the two disagree.

**With this the sweep is complete.** Every surface of both apps has been read against its own line in
the mockup: twelve defects, 105 through 116, across the site's seven sections and the app's five
screens. Two surfaces came back clean — History's rows and the site's comparison table — and both
were built from the design's own numbers rather than the nearest utility, which is what the other ten
were not.

**115. The Tunnels screen's three headline numbers rendered at 15px where the design gives 21.**
The stat cards — *Requests today*, *Median latency*, *Edge region* — set their value in mono
**`590 21px/1` at `-.02em`**. Ours was `text-[15px]` with no weight and no tracking: 40% smaller,
unweighted, on the three numbers the screen exists to show. The card around it was `p-3` at a 4px gap
where the design gives `14px 16px` at 6, and its label 10.5px where the design gives 11.

**The dashed slot had a background the design does not draw.** `background:transparent` in the
mockup, `bg-card/40` in ours — so a control whose whole affordance is *emptiness* was tinted like a
filled card. Its padding was `py-7` with no horizontal at all against a stated `24px` all round, its
gap 4 against 5, its label unweighted against `510`, and its sub-label 10.5px against mono 11.5.

**This is the same substitution for the sixth time**, and the sizes are the tell: 15 against 21,
10.5 against 11, 12 against 14. Each is the nearest Tailwind step to a number the design states, and
each is wrong in the same direction — toward the utility scale and away from the mockup.

**What is left unexamined in this app is now the Inspector's chrome** — its filter segments, its
tabs, and the header and body blocks in the detail pane. Everything else has been read line by line.

**114. Six of the window's eight uppercase eyebrows carried a third of the design's tracking.**
§3's eyebrow is `590 10.5px/1` at `.07em`. Two — History's — were right. The other six, in Settings
and New Tunnel, carried Tailwind's `tracking-wide`: **0.025em**, a little over a third of it, and no
weight at all.

**Two right and six wrong is what made the six look deliberate.** A tracking value is invisible one
label at a time; it is unmistakable on a screen with four of them, and Settings has four. The two
correct ones came from defect 82's pass over that screen, which is also why nothing looked obviously
broken afterwards — the surface someone had recently checked was the surface that was fine.

**The Settings field went with them**: the design gives it `10px 14px` at mono `400 13px/1.2` and a
`.2s` transition on `box-shadow` and `border-color`; ours was `12px 8px` at 12.5px with no transition
at all, so its focus ring — §4's, the one control on that screen a keyboard reaches — appeared
instantly rather than easing in.

**The check asserts all of them, not a sample.** A sample of one would have landed on History and
passed while six were wrong; the assertion collects every uppercase element on the screen and requires
one distinct value across the set. `0.735px` is 10.5 × .07, which is what `getComputedStyle` returns
for an `em` tracking — asserting `.07em` would be asserting the source, not the render.

**History and the comparison table are the two surfaces this sweep has found clean.** Both were
transcribed with their own numbers rather than the nearest utility, which is the difference the last
five defects all come down to.

**113. The shell's three chrome elements, and §4's green elevation being three values.**
Continuing defect 112's element-by-element read into the toolbar and the sidebar:

- **Toolbar**: `padding: 0 20px` and a title at `590 14px/1` with `-.015em`. Ours had a 24px gutter
  and a title with neither leading nor tracking.
- **Sidebar nav item**: radius **9** at `8px 10px`, `510 13px/1`, `-.01em`, and a glyph that is a
  16px-wide box at 12px and `.85` opacity. Ours was radius 11 at `10px 7px` with no weight, no
  leading, no tracking, and a 14px-wide 11px glyph at `.7`.
- **New Tunnel**: `padding:9px`, `gap:7`, `590 13px/1`. Ours was `py-2` with no horizontal padding,
  `gap:6`, and `text-sm font-medium` — 14px at 510, a size and a weight the design does not use here.

**And the button's glow was the wrong one of three.** §4's elevation block prints a single `green`
recipe. The desktop mockup draws **three**, differing in the drop rather than the specular:
`0 4px 14px -4px` on *Start tunnel* and the menu bar's *Reopen window*, `0 2px 8px -2px` at `.6` on
the sidebar's smaller *New Tunnel*, and `0 3px 12px -4px` on the supporter OTP buttons. Ours put the
big one on the small button.

**The third gets no token, deliberately.** §11's supporter buttons are unbuilt behind DEC-3, and a
token with no consumer is precisely the orphan `tokens.test.ts` exists to catch — so §4 records the
value and the sheet does not carry it. Recording a number without implementing it is the honest
middle between inventing a token and losing the value.

**Four sections have now undercounted their own values**: §3's weights (defect 67), §5's hover
tokens (83), §5's selected column (102), and now §4's green. The instruction each of them ends with —
read the element's own line in the mockup — is the one that keeps working.

**112. The tunnel card — the primary element of the primary screen — matched the design almost
nowhere.** Reading `NPort Desktop.dc.html` line 163 against `tunnel-card.tsx` value by value, the way
the site sweep read its sections, produced eleven deviations in one component:

| | design | ours |
| --- | --- | --- |
| card radius | 16 | `rounded-lg`, 14 |
| row | `align-items:center`, `gap:16`, `17px 18px` | `items-start`, 12, `p-4` |
| status dot | 9px | `size-2`, 8, nudged down with `mt-1.5` |
| dot glow | `0 0 8px rgba(48,209,88,.7)` | `--np-sh-green` |
| text column | `gap:7` | a `mt-1.5` on the meta row |
| the URL | mono **500 15px/1**, `-.02em` | 13.5px, no weight, no tracking |
| URL row | `gap:10` | 8 |
| Copy | `510` | no weight |
| meta row | `gap:4px 14px`, `400 11.5px/1.5` | 12/4, 10.5px |
| actions | `gap:8` | 6 |
| Inspect, Stop | radius 9, `7px 14px`, `510 12px/1` | radius 11, `12px 6px`, no weight |

**The URL is the one that matters.** It is the single most important string in the app — the thing a
person came to copy — and it rendered at 13.5px unweighted where the design sets 15px at 500 with
negative tracking. Nothing about that looks broken in a screenshot; it just looks quieter than it was
drawn.

**The dot's glow was the filled button's shadow.** `--np-sh-green` is `inset 0 1px 0 …, 0 4px 14px
-4px …` — a specular top edge and a *downward* drop, which is what a raised button wants. A 9px
status dot wants a symmetric halo, `0 0 8px`, and lit from above it reads as a bead rather than a
signal. Third time a wrong-family token has been borrowed: defect 103's `--np-idle` on a switch
track, 104's button ramp on a lease rail, now this.

**`--np-sh-dot-warn` is derived, not transcribed**, and is marked so in the sheet: the mockup only
ever draws a *live* tunnel, so the halo's shape is the design's and the hue is the one §2 gives
`degraded`. Inventing a value is worth saying out loud even when it is the obvious one.

**111. The comparison table let the browser choose its column widths.**
`cmpCols` is `1.6fr 1fr 1fr`, narrowing to `1.4fr .8fr .8fr` below 560px — the feature column a
little under half, the two value columns splitting the rest evenly. Ours was an auto-sized `<table>`,
which sizes by **content**: the columns moved whenever a string did, and *"Free tier, limited"* was
what set the ngrok column's width. Every cell also inherited `text-sm`'s absolute 20px line height
where the design gives `1.4`, and the three header cells `1`.

**A `<colgroup>` and `table-fixed`, not widths on the cells.** The proportion is a property of the
column rather than of any row, and without `table-fixed` the browser is free to ignore the whole
thing. **The `<table>` stays**: this is tabular data with a caption, a column scope and a row scope,
and the design's use of a grid is a layout choice rather than a semantic claim — transcribing it as
divs would trade a real accessibility structure for a visual match nobody can tell apart.

**Asserted as a ratio of the row rather than in pixels**, because the proportion is the claim; the
table's absolute width is already covered by `#compare`'s 900px assertion from defect 106.

**This closes the site sweep that started at defect 105.** Seven defects across six ticks, every one
found by rendering the page and reading the mockup beside it, and the queue's SITE track now holds
only work that is blocked: SITE-1 and SITE-2 ship with the relay, SITE-7 needs the desktop app
buildable for the web, SITE-3 needs the deploy.

**110. The hero was four ad-hoc margins where the design is one 26px column.**
`NPort Site.dc.html` line 56 makes the hero a flex column at a uniform `gap:26px`, its `h1` capped at
**900px** so the headline breaks where the design draws it, and the install block a 10px column under
it. Ours stacked `mt-6`, `mt-10` and `mt-3` — 24, 40 and 12 — with no cap on the headline at all, so
it could run the full 1120px of the section. The install note was `text-sm` (14px) against a stated
12.5. The copy button's *Copy* chip was radius 7, because §4's concentric scale bottoms there and the
design uses **6** — the same off-scale value `--np-r-field`'s 10 turned out to be in defect 85.

**One value is deliberately not transcribed, and it is an accessibility one.** The design sets the
install note in `rgba(235,235,245,.44)`. §11 names `rgba(235,235,245,.54)` as the contrast **floor**
on dark — "do not go below" — so the mockup's own line sits under its own rule. `docs/mockup/README.md`
rule 4 is the licence for exactly this case: the design is not the authority where it contradicts an
invariant, and a contrast floor is one. The note keeps `--np-muted`.

**A second deviation is kept for a different reason: the string has no referent here.** The mockup
puts *"or install from your package manager"* **above** the command, introducing it as the
alternative to the download buttons beside it. This page has no download buttons — they are unbuilt
behind PKG-5 and OPS-8, recorded in defect 90 — so "or" would point at nothing. Ours stays a
reassurance line below the command, and the component says why.

**The comparison table came back almost clean**, which is worth recording because it is the first
section in this sweep that did: its header, its three weights (450 sans, mono 500, mono 400) and its
`14px 20px` cells all match. Two things do not, and are listed for the next pass rather than folded
in here — the design fixes column proportions at `1.6fr 1fr 1fr` where ours lets the browser size
them by content, and the cells inherit a 20px line height from `text-sm` where the design gives 1.4.

**109. Both card interiors were Tailwind's nearest utility rather than the design's values.**
The mockup specifies these to the half-pixel. A **step card** is 24px of padding around a 12px column
gap, its title `590 16px/1.25` at `-.02em` and its body `400 13.5px/1.6`. A **feature card** is 20px
around a 9px gap, its title `590 14.5px/1.3` at `-.015em`, its body `400 13px/1.55`, and its lift
runs `.22s`. Ours used `p-5` for both, `mt-3`/`mt-1` in place of a flex gap, `text-sm
leading-relaxed` for every body, no tracking on either title, and 180ms on the lift.

**None of that is a near miss; it is a different scale.** `text-sm` is 14px and the design asks for
13.5 and 13 in the two places; `leading-relaxed` is 1.625 against 1.6 and 1.55; `p-5` is 20 where a
step card is 24. Every one of them is the closest Tailwind utility to a number the design states
outright, which is the same substitution defect 107 made with spacing and defect 67 made with
weights — three defects now from reaching for the nearest utility instead of reading the value.

**The titles lost their tracking entirely**, which is the part no amount of squinting finds: §3 puts
negative tracking on display sizes, and 16px and 14.5px headings carrying `-.02em` and `-.015em` are
what the design draws. A missing `letter-spacing` looks like a font-rendering difference rather than
a mistake.

**Line heights are asserted in pixels**, because that is what `getComputedStyle` returns for a
unitless multiplier: 16 × 1.25 = 20, 13.5 × 1.6 = 21.6. Asserting the ratio would be asserting the
string this browser happens to print.

**108. The card grids used fixed breakpoints where the design uses fluid tracks.**
`#how` is `repeat(auto-fit, minmax(280px, 1fr))` at a 16px gap and `#features` is
`minmax(248px, 1fr)` at **14px**. Ours were `sm:grid-cols-3` and `sm:grid-cols-2 lg:grid-cols-3`, both
at 16 — a different *mechanism*, not just different numbers. At 640px the old rule put three step
cards in a row the design would have given two, each about 189px wide against a stated 280px minimum.
The footer was flex `justify-between` where the design gives it four fractional columns —
`1.5fr 1fr 1fr 1.3fr`, halving to two below 560px — so its columns sized themselves by content rather
than by the design's proportions.

**The features grid is four columns at the design's own width, and ours renders six cards into it.**
`minmax(248px, 1fr)` in 1120px fits exactly four, and the mockup draws **eight** feature cards: a
clean 4 × 2. `site.ts` renders six, because three claims are `phase-4` and one is `deferred` under
rule 2 — so the faithful grid leaves the last row short.

**That short row is kept rather than designed around.** Hardcoding three columns would tidy it and
would be a different grid from the design's, giving three cards where the mockup gives four at the
same width. It also fixes itself: when Phase 4 flips those `ships` tags the row fills to the design's
4 × 2 with no layout change at all, which is the property a faithful transcription buys and a tuned
one does not.

**107. The site's vertical rhythm used numbers that are not on the design's scale.**
`sectionPad` is `104px 24px 0` above 760px and `72px 20px 0` below; the hero is a literal
`52px 24px 0`; the footer sits `96px` below the page and pads `52px` under itself; the CTA panel is
`56px 40px` inside. Ours were `py-16` everywhere and `pt-20 pb-16` on the hero — **64 and 80, neither
of which appears anywhere on §4's spacing scale** (4, 8, 12, 16, 20, 24, 32, 40, 52, 72, 104). They
are round numbers in `rem` from Tailwind's default scale, which is a different scale than this
design's.

**Zero bottom padding is the load-bearing half.** The design separates sections with the *next* one's
top padding and gives none below, so `py-16` on both sides made every gap 128px where the design
gives 104 — the page was a fifth taller than drawn, and evenly wrong everywhere, which is exactly the
kind of error that looks like a deliberate choice.

**The footer's hairline was drawn edge to edge and the design stops it at the content column.** The
mockup puts the rule on an inner div inside the 1120px box; ours had `border-t` on a full-bleed
`<footer>`, so it ran the width of the viewport. The two rows moved inside the column with it.

**760px is the design's own breakpoint and not one of Tailwind's** — `sm:` is 640 and `md:` is 768 —
so the responsive halves use an arbitrary `min-[760px]:` variant rather than being rounded to
whichever is nearest. Rounding it would have been invisible and wrong at exactly the widths the
design was drawn to change at.

**`#faq` follows the same rhythm by analogy rather than by transcription.** The mockup has no FAQ
section, so nothing there specifies its spacing; leaving it on the old value while its neighbours
moved would have made the one section the design does not cover the one section that looks wrong.

**106. None of the site's three layout containers matched the design.**
`NPort Site.dc.html` specifies all of them as literal numbers, and all three were wrong:

- **The nav is a floating capsule; ours was a full-bleed bar.** Lines 35–36 draw a transparent sticky
  wrapper (`justify-content:center`, `padding:14px 20px`) holding a pill that shrinks to its content —
  radius 999, its own glass, a hairline rim, its own elevation. Ours was a `<header>` spanning the
  viewport with a bottom hairline, which is a shape the design uses nowhere. It is the first element
  a visitor sees.
- **Every section was ~9% narrow.** The design is 1120px for the hero, how-it-works, features, the
  CTA and the footer, and **900px** for the comparison. Ours were Tailwind's `max-w-5xl` (1024) and
  `max-w-3xl` (768) throughout — round numbers that came from the utility scale rather than from the
  design.
- **The backdrop was pinned to the viewport.** It shipped `position: fixed; inset: 0`, so the blooms
  followed the reader down the page and sat behind the comparison table and the footer forever. The
  design bounds them to `height:1180px` from the *document* origin, so they belong to the hero and
  scroll away. §7's own wording is "absolutely-positioned"; `fixed` was never it.

**The last of those corrects something this log said one entry ago.** Defect 105 recorded the blooms
appearing only across the top of a full-page screenshot as an *artifact* of photographing a fixed
layer. That was true of the capture and wrong about the cause: the layer really was fixed, and really
did sit behind every section. A screenshot artifact and a defect looked identical, and calling it the
former closed the question early.

**Two numbers here are not the design's, and are marked as such.** `#faq` has no width in the mockup
— the section exists because `FAQPage` JSON-LD requires visible questions, not because the design
drew it — so it keeps its own and `e2e/layout.spec.ts` deliberately omits it. And the nav's fill is
`--np-window` rather than the mockup's literal `rgba(30,30,34,.55)`: the site mockup is drawn
dark-only, and transcribing that would paint a dark capsule on a white page. Same call defect 95 made
about the blooms.

**`visual.spec.ts` would have caught all three at once and cannot run** — its baselines are recorded
on Linux in CI, and CI is refusing jobs for billing (OPS-10). `e2e/layout.spec.ts` asserts the numbers
instead, which is a tier that survives a blocked CI in a way a baseline does not. Every assertion was
verified against the running page before being written down.

**105. `apps/web/CLAUDE.md` documented a theming mechanism the site does not use.**
Its Tailwind gotcha said *"dark mode is `@custom-variant dark (&:where(.dark, .dark *))"`*. The site
has no `dark` variant and no `.dark` class: `globals.css` declares a **`light`** variant keyed on
`[data-theme="light"]`, ten lines into the file, with a docblock explaining that it must agree with
the token sheet. The doc contradicted the file it describes.

**The trap is that following it would have worked.** Tailwind v4 ships a built-in `dark` variant on
`prefers-color-scheme`, so a `dark:` utility written on that advice compiles and applies — keyed to
the *operating system* while every token is keyed to the attribute. Half the palette on one signal,
half on the other, which is exactly what the `light` variant's own comment exists to prevent.

**It is latent rather than live, and that is worth saying precisely.** Nothing in either app uses a
`dark:` or `light:` utility — zero occurrences — because theming is done by swapping token *values*,
not by variant utilities. And the two signals currently agree by accident: nothing writes
`nport-theme`, so `data-theme` is derived from the OS preference at load. They part company the first
time a user-facing toggle ships (UI-11, DEC-5), which is long after anyone would still be looking at
this.

**Fixed by declaring `dark` rather than by warning about it**, in both apps' stylesheets, keyed on
the same attribute. A comment is the weakest guard this repo has; making the wrong thing impossible
is the pattern defects 102 and 103 established. `apps/web/src/app/theme.test.ts` asserts both variants
are attribute-keyed and that neither mentions a class — read as source, because a rendered page cannot
say *why* a rule matched and today it would match either way.

**Found by rendering the marketing site, which had never been looked at outside CI.** Its only visual
tier is Linux-recorded Playwright baselines that the billing block (OPS-10) has kept from running.
The first screenshot came back light when dark was asked for, which is what exposed the mechanism.
**Two things in those screenshots were artifacts, not defects**, and are recorded so the next reader
does not chase them: a floating dark circle at the left edge is Next's dev-mode indicator, and the
backdrop blooms appearing only across the top of a full-page capture are a `position: fixed` layer
photographed once. Neither is visible to a user.

**104. The tunnel card's lease rail was wrong in all four of its values.**
The design draws a 3px track of `rgba(120,120,128,.2)` under a fill that is a **gradient** —
`linear-gradient(90deg, rgba(48,209,88,.4), #30D158)` — animating its width `1s linear`. Ours was 2px
of `--np-idle` under a flat `bg-green`, easing over 500ms on §4's spring curve. Nothing about it
matched, and the element is on the app's primary screen, twice.

**`linear` is the design's and is kept against §4's two curves.** A lease bar is a clock: an eased
countdown decelerates as it runs out, which is the one thing a countdown must not do. §4 governs
motion that answers a person; this answers time. Recorded in the component rather than left as an
apparent violation.

**The gradient is not the button ramp.** `--np-green-hi`/`-lo` are `#3ADB63 → #28B84C`, the filled
button's stops; this fades the accent in from 40% opacity to full. Two gradients, two jobs — reusing
the button's would have looked close and been wrong.

**It exposed a hole in `tokens.test.ts`'s reachability check.** A gradient is a `background-image`,
and Tailwind v4 has no `@theme` namespace that makes one a `bg-*` utility, so `--np-rail-fill` is
reached directly as `bg-[image:var(…)]` and the test — which scans only the sheet — read it as an
orphan. It is exempted with the mechanism named, and **that exemption is weaker than the other eight**:
the token is genuinely used, just not from inside the sheet, so deleting the call site would leave a
true-sounding claim behind. `check:tokens` carries that weight instead, reading the gradient off the
rendered element. Teaching the token test to scan two apps' sources was rejected: it would couple a
shared package's test to both its consumers.

**`check:tokens` installed an empty stub and therefore had no tunnel card to measure.** Adding one
tunnel to its fixture surfaced the trap `screens.mjs` had already written down — a seeded tunnel puts
a count badge inside the nav button, so its accessible name becomes "Tunnels 1" and `/^Tunnels$/`
stops matching. All 60 assertions were re-run against the new fixture; none regressed.

**103. The switch knob inverted with the theme — a black puck on a green track in light.**
`NPort Desktop.dc.html` writes `background:#fff` on the knob, twice, with no theme branch. The app
built it from `--np-text`, which is 94% white on dark and 88% black on light, so the one control the
design paints white was the one that turned black. **This is defect 66 exactly** — the filled-green
buttons had a theme-dependent ink where the design has a fixed one — and `--np-on-accent` is the
token that defect added to fix it. The switch was never brought along.

**`check-tokens.mjs` has said since UI-20 that a theme-dependent ink is "invisible to any check that
only ever renders one", and then checked two buttons.** The same assertion now runs on the knob, and
it catches the bug in *dark* as well: `rgba(255,255,255,.94)` is not `#fff`, a difference no
screenshot in either theme would ever show. Verified by putting the bug back and watching both themes
fail.

**The off track was wrong in both themes too.** The design gives it the system grey at
`rgba(120,120,128,.34)` dark and `.22` light — the same `rgb(120,120,128)` §2 already uses for
`chip`. Ours used `--np-idle`, a white-and-black wash that **is ours rather than the design's**: the
mockup has no single neutral, it has a switch track, a progress rail and a meter, each with its own
value. `--np-idle` keeps its seven other consumers and the switch gets `--np-track`.

**Two things in that family are found and deliberately not fixed here**, rather than left implied:
the tunnel card's progress rail is `rgba(120,120,128,.2)` at 3px in the design and `--np-idle` at 2px
in the app; and the sidebar meter is one continuous 5px bar with a green *gradient* in the design,
where ours is three discrete segments. The meter belongs to **UI-18**, which already owns that
element and is deferred against the relay on purpose — redrawing it while it still shows the wrong
quantity would be half a change. Both are recorded there.

**102. §5's selected state was specified, and both surfaces that have one drew a grey chip.**
`.claude/DESIGN.md` §5 gives selection a recipe — a green glass fill, a specular top edge, a green
inset ring, and the text colour left alone — and names the three places it applies: the sidebar nav,
selected Inspector rows, and the node radio rows UI-8 has not built. The two that exist both rendered
`bg-chip`, the neutral grey the toolbar pills use. The app never showed the accent on the thing the
reader had chosen, on either surface, in either theme.

**Nothing was undefined, which is why every existing check passed it.** `--np-chip` resolves, so no
computed value came back `none` and no token sat unreferenced — the reachability test added in defect
88 is blind to this by construction. Only the value itself carries the information, so the new
assertion reads the selected nav's computed background and asks whether it is *green*, in both
themes.

**§5 printed only the dark column, and that is the third time this has cost a defect** (67's two
weights, 83's two dash tokens, now this). The mockup's `selTint`/`selSpec` are a lighter green under
a much stronger white specular in light — `.22` and `.8` against `.26` and `.32` — because .26 green
over a white panel reads weaker than the same green over a dark one. §5 now carries both columns and
says why.

**Found by rendering the app in the light theme, which nothing had ever done.** `check:tokens` reads
a handful of computed values under `data-theme="light"`, so the palette was known to *resolve*; no
screenshot of a whole window in it existed. That is a different question — a value can be correct in
isolation and wrong beside its neighbour — and it is the light shot where a grey selection is
unmistakable, because grey-on-white has less to hide behind than grey-on-near-black.
`screens.mjs` now shoots all five screens in light, giving 15 screenshots across two themes and two
languages.

**A second thing turned up in that harness while adding the pass**: a `new-tunnel-vi.png` was written
*before* the language was switched — an English screen under a Vietnamese filename, printing its
`shot` line twice and surviving only because the real Vietnamese one overwrote it later. Whichever
block ran last decided what the review saw, and the reviews in question are defects 99, 100 and 101.

**101. The window is translated; its dates, times and numbers were not.**
Every `toLocale*` call in `apps/desktop` — five of them — formatted against the *runtime's* locale
rather than the language the user picked in Settings. On a Vietnamese screen History printed
`Hôm qua` in one row and `Aug 2` in the row below it, `1,204 yêu cầu` with an English separator
inside a Vietnamese phrase, and the Inspector timestamped an exchange `6:46:01 PM` where Vietnamese
uses a 24-hour clock. **One column, two languages** is the sharpest form of it: `whenLabel` returns a
translated word for the last two days and a formatted date beyond them, so the inconsistency is
inside a single function's return value.

**A sentence in `i18n.ts` is what produced it**, and it was not wrong so much as read as answering a
question it does not: *"No date or number formatting: `Intl` does that at the call site, where the
value is."* That says **where** a value is formatted. It was taken as saying **which locale** formats
it, and `history-state.ts` line 30 had written the misreading down as deliberate — a comment
asserting the OS's locale was the intended one. A wrong rule with a rationale attached survives
review; that is what makes this worth a defect number rather than a quiet fix.

**Found in the Vietnamese screenshot, which is now three for three** (defects 99, 100 by way of the
same pass, and this). English is the runtime's locale in the harness *and* the app's default, so from
`en` the bug is invisible by construction — the two locales agree and every value looks right. The
tests are asserted against `vi` and `es` for the same reason.

**Spanish groups nothing at four digits** — `1204`, not `1.204` — which is correct Spanish and is
pinned in the test, because the fix is "ask `Intl` in this language" and the tempting wrong fix is
"insert the separator ourselves".

**`apps/cli` cannot drift this way and was checked rather than assumed.** It formats a fixed
`{:02}:{:02} UTC` and has no locale layer at all, so its language selection reaches every word it
prints by construction. The exposure is specific to a surface with `Intl` under it.

**100. The Inspector's detail pane showed three facts where the design draws five.**
`NPort Desktop.dc.html` line 346 is one flex row at `gap:18px` holding five bare spans: the status
and its reason phrase, the duration, the size, the visitor's IP, and the time. Ours rendered time,
duration and size. The missing one that matters is the **status** — the single most important thing
about a response, absent from the pane that exists to explain one exchange, while the list two
columns to its left has coloured it green, orange or red since the screen was built. `UiExchange` has
carried `status` all along; nothing needed capturing to show it.

**Two of the five are honest blanks, and stay drawn** (`apps/desktop/CLAUDE.md`: a control whose data
does not exist is rendered inert with the reason on it, never deleted). `core::inspector` does not
capture the **visitor's IP** — that is a `crates/core` change with its own test tier, so the span
holds `—` with the reason in its title. The **reason phrase** is the same absence: the design writes
"500 Internal Server Error" and we hold the number. Mapping codes to prose in the UI would invent a
table the origin already sent us and `core` did not keep, so the number renders alone and a failed
exchange spends both halves of that span on `failed` plus the failure.

**The first attempt at the fix was wrong in the way this log keeps recording.** I reached for the
list's `Status` component and joined the facts with `·`, from memory of what a meta row looks like.
The design does neither: no punctuation — `gap:18px` is the separator — and no tint, the whole row
being one muted 11px mono. Per-status colour belongs to the list, where colour is how you scan a
hundred rows; a pane showing one response does not need to be told twice. Reading line 346 before
writing the second version is the only reason the shipped row matches.

**`check:tokens` gained the first assertion in it that counts rather than measures.** Every other
check there reads a computed value off an element that exists, which is precisely the check that
cannot see two facts that were never built — the old row had no 18px-gap element at all. The new one
finds the row by that gap and asserts five spans, 11px, one colour.

**99. Two of New Tunnel's three section labels were captions, and the design makes them headings.**
`NPort Desktop.dc.html` gives *Forward to*, *Public subdomain* and *Options* one treatment — 590 at
12px in the text colour, lines 219, 257 and 268. Only the first had it. The other two rendered as
muted body, so the screen read as one heading followed by two captions belonging to the fields above
them, rather than three peers.

**Found by looking at the Vietnamese screenshot rather than the English one.** In English the three
labels are short and the difference reads as emphasis; in Vietnamese — *Chuyển tới*, *Tên miền phụ
công khai*, *Tuỳ chọn* — one white label above two grey ones is unmistakable. That is the second time
a translated screen has shown something the English one hid, and it is worth stating as a habit: the
translation is a second rendering of the same layout, and different string lengths surface different
mistakes.

**The rest of the Vietnamese pass came back clean**, which is the other half of the finding: the
Support card's row wraps its coffee pill onto a second line, which is the design's own
`flex-wrap:wrap` doing what it says; the Options card's divided rows hold; the combined *Forward to*
field holds; and every control that defects 85–88 reshaped keeps its shape under longer strings.

**98. The file whose job is saying where everything lives had no line for `scripts/`.**
The root `CLAUDE.md` maps `apps/`, `crates/`, `packages/`, `schema/`, `infra/` and `docs/`. It has
never mapped **`scripts/`** — ten files including `smoke.mjs`, which `docs/TASKS.md` rule 5 makes
mandatory after any change to four different directories, and `deploy-check.mjs`, which is a CI gate.
A map that omits the directory holding the repo's gates sends the next reader looking for them in
`package.json`.

Three smaller staleness fixes went with it:

- **`apps/web/CLAUDE.md`'s layout block** did not list `marks.tsx` or `copy-command.tsx`, the second
  being this app's only `"use client"` — exactly the thing rule 5 says needs justifying, and the file
  that documents rule 5 did not mention the one file it applies to.
- **`apps/desktop/CLAUDE.md`** described `check-tokens.mjs` as covering "§2/§3/§5". Defects 85 to 88
  added §4's motion and elevation and §6's geometry; it covers §2–§6 now.
- **The X-track header** said "X-1 to X-3 are blocked by DEC-5" — which defect 97 falsified an hour
  earlier by closing X-3, and which was wrong about X-3 anyway.

**The 90-line cap is what made this cost more than a line.** Adding two components pushed
`apps/web/CLAUDE.md` to 93, so three lines had to be found by merging entries that were genuinely one
subject. One attempt merged the two `e2e/` lines and broke a path `verify-docs` resolves — the check
caught it immediately, which is the argument for a doc rule that a program enforces rather than one
people remember. The root file is at 130 of 130, so its new line came from merging two package
entries.

**97. A decision made five days ago was still listed as owed, in two documents.**
X-3 asked *"what does the app look like where `backdrop-filter` is unsupported or slow"*, and
`docs/FEATURES.md` §14 asked the same thing in its own words. **ADR-0050 answered it on 2026-08-08**
— it quotes that instruction verbatim in its Context and decides both halves: an engine without the
property keeps the translucent colour over an opaque page and simply does not blur, *"there is no
fallback to write"*; detecting blur performance at runtime and degrading is rejected by name, because
a frame-timing heuristic that flickers between two appearances is worse than either of them; and Linux
is expected to stay opaque indefinitely as a product decision rather than a gap.

**One of the three documents was updated when the ADR landed and two were not.**
`apps/desktop/CLAUDE.md` says *"The glass question is settled — ADR-0050"* in its gotchas. The queue
and the feature checklist kept asking. An open item that is already answered costs the same as a
missing one: somebody works it, or routes around it, or — the case here — an agent skips it every tick
as "undesigned" and never checks whether that is still true.

**Defect 86 is why this surfaced now.** Until it landed, no surface in the app carried
`backdrop-filter` at all, so the question the ADR answers had nothing to answer about, and the stale
entries read as accurate. Building the thing is what made the doc claim checkable.

**X-1 and X-2 stay open and are not the same shape**: the Windows and Linux *shells* need design work
that DEC-5 gates, which is a decision nobody has made rather than one nobody recorded.

**96. Two row timings from defect 87 were mapped to the wrong lines, and the design has two
keyframes this sheet does not.**
Defect 87 read the mockup element by element and got two of the twenty-four wrong, in the way that
kind of pass fails: by matching the right *value* to the wrong *element*. Line 456 is History's
**Recent** row at `.16s` and line 481 is Settings' **Preferences** row at `.18s`; the mapping had them
swapped, so History's rows ran at 180 and Preferences' rows carried no transition at all. Both
corrected. The inspector row's 160 was right for a different reason — line 329, which is genuinely
`.16s`.

**The lesson is about the method, not the numbers**: reading a design element by element beats reading
its summary, and it still needs the element identified rather than the line number trusted. Two of
twenty-four is the error rate of that pass, and it is worth knowing.

**`np-row` and `np-tray` are the design's and are deliberately absent**, now stated in the sheet
beside the three that are there:

- **`np-row`** animates each inspector request row in. ADR-0021 virtualizes that table, so a row
  animates whenever it enters the DOM — every scroll, not every arrival. The mockup's list is a static
  demo of eight rows and never meets that. `docs/mockup/README.md` rule 4: the design is not the
  authority on behaviour.
- **`np-tray`** belongs to the menu-bar popover, which UI-5 owns and nobody has built. It arrives with
  the surface rather than sitting in the sheet unused — the same rule the token reachability test
  enforces for custom properties (defect 88).

**95. The site had no backdrop, and the card that asks for money looked like every other card.**
`NPort Site.dc.html` line 32 is the page's most distinctive surface: four radial blooms — blue,
purple, green, orange — over a `170deg` ramp from `#12121a` to the page colour, blurred 20px and
drifting on a 28-second loop. The site painted a flat fill, which is the one thing §2 says a surface
must never be: *"Never use opaque panel fills. Every surface is an alpha over the blurred backdrop."*
**Every glass token in the sheet composites over this**, and without it they composite over nothing —
which is why the site's cards have always read flatter than the same tokens do in the app.

**Its own layer, and §7 says why**: *"putting `overflow-x:hidden` on the page root makes it a scroll
container and breaks `position:sticky` in the nav."* The nav is sticky, so the e2e asserts both halves
— the layer exists, and the nav still holds the top after a 1200px scroll.

**Colours come from the tokens, not the mockup's literals** (ADR-0014). Its blue is `#007AFF` where
§2's is `#0A84FF` — two points apart, and the token is the authority. `color-mix` turns a token into a
translucent stop without restating it as an `rgba`, which is what would have put four raw colours back
into a stylesheet.

**Dark only.** The blooms would wash out text on light and the ramp assumes a near-black ground;
light keeps `--np-page`, which is what it already had.

**And the supporter card was neutral.** The design fills it with a yellow ramp and a yellow hairline
(line 170) — §8's rule that a coffee surface is always the brand yellow. It rendered as one more grey
card, so the single place on the page that asks for money looked exactly like the places that do not.

**94. The hero headline was one flat colour at the wrong size, and the design draws it in two tones.**
`NPort Site.dc.html` line 61 sets the page's first sentence at `clamp(44px, 6.4vw, 76px)/1.03` with
`-.04em` — the bottom of §3's display range — and renders **the second line at 42% white**, so
*"your rules."* recedes and the claim above it carries the weight. This rendered both lines in one
colour at 36→60px with line-height 1.25: a headline that fills more vertical space and says less.

The supporting line was 18px at 1.75 in a 672px measure where the design gives 17px at 1.6 in 600px.
A supporting line is meant to be read in two or three lines under the headline rather than becoming a
paragraph, and the measure is what decides that.

**`--np-headline-echo` is a new token** because 42% white is not `muted` — that is
`rgba(235,235,245,.54)` on dark and a different colour entirely on light. The light value is the same
42% against the other ground rather than something transcribed: the site's design is dark-only, and
saying so is better than implying a source that does not exist.

**The assertion pinned the wrong theme and failed on its first run.** The site renders in whichever
theme the visitor last chose, so it now asserts the **alpha** — 42% is the design's number; which ink
carries it is the theme's business. That is the second time this session a check has been written
against one theme and had to be made theme-agnostic (defect 66 was the first, in the other app).

**93. The navbar had no logo, and the step numbers were tags rather than steps.**
Two smaller transcription gaps from the same sweep:

- **The brand mark is missing from the nav.** `NPort Site.dc.html` line 38 puts a 19px logo beside the
  word; the header rendered the word alone. §10 requires both variants with a literal `src` and a
  `display` toggle, and defect 70 shipped exactly that to the footer — the nav is the one place on the
  page a reader looks for a mark *first*, and it was the place without one.
- **The step number was a grey capsule.** The design gives it a 26px box at radius 8, filled with green
  at 18%, a green hairline, and the number in mono 600 — the same tint the request-path diagram gives
  the machine. A grey pill reads as a tag; a tinted square reads as a step, which is the whole job of a
  numbered list somebody is meant to follow.

Neither is subtle once seen and neither was visible in a diff, because both are elements that *look*
fine in isolation: a word is a plausible brand, a capsule is a plausible chip. They are only wrong
against the drawing.

**92. The comparison table — the one place the page names a competitor — was set in the wrong face,
weight and colour throughout.**
The design sets **every value in mono at 500** and colours the NPort column green. Both columns
rendered in the UI face, ours white and ngrok's muted, so the emphasis the section exists for was
simply absent: a reader scanning the table saw two equally-weighted lists rather than a claim.

The header row was sentence-case 14px where the design gives it the **same uppercase eyebrow
treatment** — 11px, 590, `.07em` — as every other label on the page, which is what makes it read as a
label rather than a first row. The feature column takes 450, the weight §3's prose does not name and
defect 67 added a token for. Row padding is 14/20 rather than 12/16, and the rows take the hover the
design gives them: `.16s`, the fastest transition in the design, because a table row that animates
slowly feels broken.

**Nothing here changes a claim** — `site.ts` still owns every string and `ships` tag, and this is only
how they are set. Worth stating because a diff that touches the ngrok column looks like it might not
be.

Checked by computed style rather than class name, for the reason the weight assertions already give:
a utility that resolves to nothing is indistinguishable from one nobody wrote.

**A JSX comment inside a `.map()` body broke the build** — the second time this session, after
`App.tsx` in defect 86. `{/* … */}` beside the returned element makes two children where one is
allowed, and the error names an unused parameter rather than the comment.

**91. The page's only diagram was a sentence.**
`NPort Site.dc.html` line 107 puts an 18px panel between features and the CTA holding four hops with
an arrow between them — **Internet → Cloudflare Edge → Cloudflare Tunnel → Your localhost** — each
tinted from §2's accent palette: orange for the edge, blue for the tunnel, green for the machine, and
a mono subtitle under each (`330+ cities`, `encrypted`, `:3000`). `powered-by.tsx` rendered one
paragraph. It is the only diagram on the page and the one element that answers *where does my traffic
go* without prose.

**The sentence stays** — it says the thing the hops cannot, that this is the same anycast network,
TLS and DDoS protection Cloudflare's own customers get.

**Tailwind cannot build a class name at runtime**, so each hop carries its utilities written out
rather than interpolated from the data. `text-${colour}` compiles to nothing, which would have been
four hops with no tint and a diff that looked correct.

**SITE-1 will edit this, and the file says so.** The third hop is the Cloudflare Tunnel data plane and
the relay replaces it (REL-3); `docs/TASKS.md` withdraws those claims *with* that task rather than
before it, so the hop is accurate today and the next reader finds that out in the component.

**The list is labelled** — `aria-label="How a request reaches your machine"` — because four tinted
words in a row are a diagram to a sighted reader and an unexplained list to everybody else. The label
is also what made the assertion possible: the first version matched **six** items, since three other
lists on the page mention Cloudflare.

**90. The install command is a copy button in the design and was a `<pre>` in both places it appears.**
`NPort Site.dc.html` line 75 draws the hero's command as a `<button>`: the command in mono, a green
`$` outside it, and a `Copy` chip that becomes `Copied`. The site rendered a bare `<pre>` in the hero
**and** in the download CTA, so the one interaction the design gives its most-read element was to
select the text by hand. It is the site's entire interaction budget and it was not spent.

**The `$` is drawn separately for a reason, and that is the assertion worth having**: the clipboard
gets `npx nport 3000` and not `$ npx nport 3000`. A copy button that hands somebody a shell prompt is
the classic version of this bug, so the e2e clicks the button and reads the clipboard back rather than
checking that a button exists.

**`"use client"` with a reason** (`apps/web/CLAUDE.md` rule 5): reading the clipboard is not something
a server component can do. One button, one boolean, no library — v2 spent about forty lines of vanilla
JS on the same job.

**Two more things the hero draws and this deliberately does not**, now recorded in the file rather
than absent without comment:

- The **star pill above the headline** — `★ 494 stars on GitHub · MIT licensed`. Its count is a live
  GitHub figure (§11, blocked by DEC-3) and its second half is a licence claim, which is DEC-6's to
  make. Building it would add a claim to the page that a pending decision may have to remove, which is
  the opposite of what defect 81 asked for.
- **"Download for macOS" and its per-OS alternatives.** There are no installers — PKG-5 is blocked on
  OPS-8's signing identities — and a download button that downloads nothing is the falsest thing this
  page could say.

**Two existing specs named the old markup** and were updated to follow it rather than deleted: what
they assert — the command is on the page, and the page and the OpenGraph card read the same string —
is unchanged.

**`licence:check` failed on the comment explaining the star pill**, because it quoted the label, and
the scan half cannot tell a quotation from a claim. That is the second time (defect 82 hit it in
`i18n.ts`), so the rule is now written in the script: **describe the copy, do not quote it.** Keeping
comments in the scan stays deliberate — a claim that migrates into one is still shipped to anybody
reading the source.

**89. The site draws six card radii and used one, and its CTA is a card that was never built.**
Eight sweeps of the desktop against its mockup found eight defects; the site had had three. Reading
`NPort Site.dc.html` the same way:

- **The download CTA is a 24px glass panel** (line 161) holding the logo mark, the heading, the copy,
  the buttons **and the supporter card nested inside it** at 20px. The section shipped as bare text on
  the page background with the supporter card as a sibling below it. It is the largest single element
  on the page and it was not there.
- **Every card was 14px.** The design gives the step cards 18, the feature cards 16, the comparison
  table 18, the hero and download command blocks 11, the supporter card 20. One radius for six roles
  flattens the hierarchy the concentric scale exists to express.
- **The feature cards do not lift.** The design lifts them 3px on hover with a lighter fill and the
  specular edge — its own value, where §5's cards lift 2. Ours had no hover at all.
- **The nav blurred at Tailwind's generic 24px with no saturation** where the design says
  `blur(40px) saturate(190%)`.

**§2's panel recipe finally has a consumer**: the CTA card is the surface it was written for, which is
worth stating because defect 86 left `panel` and `chip` deliberately unused and said the sheet and the
tray would claim them. One of them was already owed by a section that had never been built as a card.

**Two radii the scale does not reach** — 24 and 20 — are now `--np-r-cta` and `--np-r-sheet`, named for
the component as `window` and `field` are. §4's concentric scale stops at 18 and the site starts above
it.

**One deliberate retention.** The mockup's CTA has no install command; ours keeps its `<pre>`, because
the design puts that command only in the hero and a download section whose reader has to scroll back
up for it is worse than one line of duplication. Recorded rather than silently kept.

Checked by an e2e assertion on **presence and containment** — the card exists, it is 24px, it carries
the panel blur, and the supporter heading resolves *inside* it. A visual baseline recorded from the
page without the card would have agreed with itself forever, which is defect 68's lesson.

**88. §6's field inset compiled to nothing, and three more surfaces read flat.**
`--np-sh-inset` is declared in both themes and **reached `@theme` never**, so `shadow-inset` was a
class nobody had defined: every field in the app rendered with no inset shadow, and the CSS was valid,
so nothing said a word. That is the fourth token in a row specified by the design, transcribed here,
and mapped into nothing — §3's weights (67), §5's hovers (83), §2's blur recipes (86), this.

**So it is now a test, not a habit.** `tokens.test.ts` walks every `--np-*` token and fails on any
that nothing references, against a list of nine exemptions each carrying its reason. Mutation-verified
by deleting one mapping. The exemptions are worth reading: the **traffic-light colours** have no
consumer because `titleBarStyle: "Overlay"` means macOS draws the real ones over the sidebar's
40px of padding — drawing our own would double them — and they are kept for X-1 and X-2, where there
is no overlay. The three **duration tokens** are exactly §4's `.18s/.22s/.35s`, and Tailwind v4 has
no duration namespace, so they cannot become utilities; defect 87's numbers live in class names taken
per element, six of them rather than three.

**The one orphan that was a bug: `--np-dash`.** The dashed *Start another tunnel* slot was drawn with
`hair` — 11% — where the design gives it its own 18% token. A dashed affordance at hairline strength
is the thing the dash is meant to announce.

**§4's specular edge was on five surfaces and the design draws 23.** *"Every raised glass surface
carries a specular top edge — the single most identity-defining detail; omit it and the surface reads
flat."* The sidebar's capacity meter, the three stat cards on Tunnels and the presets card had no
shadow at all. Both switch tracks were missing §6's inset too.

**And two more row-groups were built as cards.** New Tunnel's *Options* and Settings' *Preferences* are
each **one** 14px card with hairline-divided rows in the design (lines 269 and 479); both shipped as
three separate bordered mini-cards with gaps. That is the Support card's defect (82) a third and
fourth time, which is enough repetitions to name the pattern: when the design groups rows, it groups
them in one card, and a `gap` between bordered boxes is what it looks like to have missed that.

**87. Every transition in the app ran at one duration, on a curve the design never uses.**
`duration-200 ease-np` appeared at 24 of 25 sites. §4 names three durations — 180 hover, 220 state,
350 theme — and **the design uses six**: `.26s` for the switch, `.2s` for the sidebar card's lift and
the nav row, `.16s` for an inspector row. None of the six is 200 except the two that genuinely are, so
the single value was wrong nearly everywhere: hovers were slow, rows were sluggish, and the theme swap
— which the design gives 350ms across three whole surfaces — did not exist at all, because those
surfaces were not painted until defect 86.

**The easing was wrong in the other direction.** §4 splits it: the spring curve
`cubic-bezier(.32,.72,0,1)` for anything that moves or scales, plain `ease` for colour and opacity.
Every colour transition here carried `ease-np`, the spring — a curve that overshoots, applied to
things that cannot overshoot. Tailwind's own default for `transition-colors` is a third curve again,
so "leave it off" was never the fix; `--ease-plain` had to be named.

**§5's card lift came out of the same reading.** *"Cards lift on hover: `translateY(-2px)` plus a
deeper shadow"* — the tunnel card had no hover state at all, and `--np-sh-card-hover` was one more
token with no consumer, which is now the fourth of those (67, 83, 86, 87).

**Mapped per element, and the bulk pass is what proved that necessary.** A first sweep gave every
Settings control 180ms; the segmented control is 220 in the design, and `check:tokens` caught it as
`0.18s` against a wanted `0.22s`. The Preferences switches then read `0s` — they carried no transition
at all, so the moment UI-5 wires them up they would snap. Drawn inert is not the same as drawn wrong.

**86. Nothing in either app was ever blurred, and an ADR says otherwise.**
§2 gives four blur recipes — window `blur(64px) saturate(190%)`, panel 50/180, bar 40/180, chip 30/180
— and `packages/design-tokens/tokens.css` has carried all four as `--np-blur-*` since it was written.
**They had no consumer of any kind**: no utility, no class, no call site. `apps/desktop` contained the
string `backdrop` only inside comments.

**ADR-0050 states the opposite as settled fact** — *"`backdrop-filter` stays in the component styles
unguarded. Where it is unsupported the surface keeps its translucent colour over an opaque page and
simply is not blurred; there is no fallback to write."* That is the arrangement its entire argument
rests on: opaque window by default, `data-glass="on"` per platform later, and the blur already in
place so turning transparency on yields glass rather than a rewrite. The tree had the first half and
not the second, which is the third time a design value has been tokenised and never reached a surface
(defects 67, 83).

**The exact mapping is narrower than §2's table, and reading the design is what says so.** Inside the
window the mockup blurs exactly two surfaces: the window itself (64/190) and the toolbar (40/180). The
panel recipe belongs to the onboarding overlay and the sheet, the chip recipe to the demo chrome and
the tray popover — none of which is built (UI-5, UI-7). Sprinkling all four would have been the same
mistake in the other direction.

**Three glass surfaces were also simply not painted.** `--np-window`, `--np-content` and `--np-detail`
had no call site either, so the window layer, the content column and the inspector's detail pane were
all the bare page colour — one flat plane where the design layers three.

**Classes, not Tailwind utilities**, for the reason §2 states outright: *"Always ship the `-webkit-`
prefix alongside `backdrop-filter`."* A recipe is two properties in one declaration, and a call site
that remembers `backdrop-blur` and forgets `backdrop-saturate` is a recipe half-applied.

**The check is split, after getting it wrong once.** `check:tokens` reads the computed
`backdrop-filter` on both surfaces — the only way to tell a class that resolves from one that does
not, since an undefined custom property yields `none`, which is indistinguishable from never having
written the rule. The prefix is *not* checked there: Chromium does not expose
`-webkit-backdrop-filter` as a computed property, so that assertion read `undefined` and would have
failed forever on a rule that is present. It is a fact about the declaration, and `tokens.test.ts`
asserts it as text.

**85. §6's geometry had never been measured once, and three controls were the wrong shape.**
The design system states the numbers outright — a 224px sidebar, a 52px toolbar, a 38 × 22 switch
with an 18px knob, fields at radius 10, a segmented control that is a **capsule track**. Nothing
had ever compared any of them to what the app renders. Three were wrong:

- **The segmented control was an 11px box with 5px segments.** §6's word is "capsule", and the mockup
  draws `border-radius:999px` on both the track and its segments. There are four of these in the
  window — the inspector's filter and its tabs, the theme switch, the language picker — so one wrong
  shape is wrong in four places.
- **Fields rendered at 11 where §6 says 10.** Seven elements in the design use 10: every input, and
  the buttons that sit inside a combined field row.
- **The dashed slot rendered at 14 where the design says 16.**

**The token sheet is why the last two happened**, and §4 is why nobody noticed. Its concentric scale
reads 26 → 18 → 16 → 14 → 11 → 9 → 7, and the sheet carried every step **except 16**; 10 is not on
that scale at all, because §6 introduces it and §4 never mentions it. So a field written as `rounded-md`
looked like it was on the scale — it was, just not on the design. Both radii now exist as
`--np-r-panel` and `--np-r-field`, and §4 says which document wins when the two disagree.

`check:tokens` now measures the sidebar, the toolbar, the slot, the segmented track and its segments,
the switch knob and the field radius. The four that were already right are pinned too — a number that
is correct today and unchecked is the next defect on this list.

**84. `pnpm screens` always exited 1, and every harness run leaked its dev server.**
All three scripts start vite in the background and stop it with `kill %1`. **There is no job control
in the `sh` an npm script runs in**, so `%1` is not a job: the kill fails, the server survives, and in
`screens` — which had no `status=$?` — the script's exit code *is* the failed kill's. So it could
never have been added to CI, and locally each run left a port held. That is what made this one
findable: the geometry probe above could not start a server, because two earlier runs were still
holding 1420 and 1422.

Fixed with `$!` captured into a variable. Verified four ways rather than by reading it: each script
exits 0 on success, no vite process survives, a deliberately broken assertion still exits 1, and
nothing is left behind after a failure either. `check:inspector` and `check:tokens` were already
exiting correctly — their `status=$?` covered the bug's visible half — so CI was reporting the truth,
while quietly leaking a Worker-sized process on every run.

**83. §5's hover system was specified in full and built nowhere, so every control in the window
hovered the same.**
`.claude/DESIGN.md` §5 opens with *"read this before styling any control"* and gives a table of hover
tokens per theme. None was in `packages/design-tokens/tokens.css`. Both apps approximated with
`hover:bg-rim` and `hover:text-text`, which means a sidebar nav row, a capsule button and a chip on a
card all brightened by the same amount — where the design gives them three different fills and two
different specular edges, and gives the Stop button a red wash nothing here had.

**Ten tokens, where §5's prose names eight.** `--np-hover-dash` and `--np-hover-dash-fill` are the
dashed *Start another tunnel* slot's border and fill — the only hover rule in the window that moves a
border colour — and they exist only in the mockup's own `:root` block. Tokenising from the table would
have left that control with no hover at all. This is defect 67 exactly: a design-system section that
summarises the design and is quietly short of it, so §5 now carries both values and a line saying to
read the `.dc.html` instead.

**Mapped element by element, not by search-and-replace.** The mockup's `style-hover` attributes were
read for each of the 22 sites: capsule controls take fill + `hover-spec`, list rows take
`hover-row` + `hover-row-spec`, chips sitting on a card take `hover-strong` with `hover-text`, Stop
takes `hover-danger` with `hover-danger-text`, and the dashed slot takes the dash pair. Getting this
from one blanket rule would have been the same mistake in a new coat.

**Light is not an inversion of dark**, and the token that proves it is `--np-hover-row-spec: none` —
a specular edge on a light row would be white on near-white. It reads like an omission and is a
value; both the package test and `check:tokens` pin it.

**Checked by hovering, not by reading class names.** `hover:bg-hover-fill` compiles whether or not
the custom property resolves, and an unresolved one yields a transparent background — indistinguishable
from having no hover rule, which is the state the app was in. `check:tokens` now hovers the toolbar's
star pill in both themes and reads the computed fill and box-shadow. Its first run failed at 251,251,251:
the read landed mid-`transition-colors`, not on a wrong token, and the wait is now longer than the
200ms transition with the reason on it.

**`apps/web` deliberately untouched.** `NPort Site.dc.html` references none of these tokens; the
site's hovers are written per element. Applying the desktop's system there would be invention.

**82. Settings' Support card is three rows in the design, and shipped as one flat card missing two
of its five controls.**
`NPort Desktop.dc.html` draws a 14px card with hairline-divided rows: the ask, the project links,
then §8's attribution. What shipped was a single glass panel with a title, a body, a bordered
*Buy me a coffee* chip and a *Star on GitHub* link — and **npm and *Report an issue* nowhere at all**,
the same absent-rather-than-wrong shape as the site's navbar pill (defect 65).

**The coffee pill was defect 61 a second time.** §5 says the coffee surface is a true accent button,
not glass: solid `#FFDD00`, near-black ink, §8's Cookie label with the cup. The sidebar card was
fixed in defect 61; this one — the *larger* of the two treatments in the design — was still a
bordered chip with the label in the UI face.

**The attribution row was in the right shape and the wrong place.** Defect 71 built it as a detached
page footer under the form; the design has it inside the card, as the third row, with the card's own
hairline above it. Support also precedes Language in the design, and did not here.

**Found by reading the `.dc.html` after noticing the file's own docblock named the handoff** —
`handoff/desktop/index.html`, one export behind (defect 75). That is the second defect this export
gap has produced, and the docblock now names the design.

Copy comes from the mockup verbatim, which settles a §8 rule the invented strings broke: the title is
*"No paid tier. Coffees cover the server bill."* — the exact sentence §8 gives for stating the reason
with the ask. **Its second sentence is deliberately not carried**: it points at the Supporter account
section, which is §11 monetisation blocked by DEC-3, and copy naming a control the window does not
have is worse than copy that stops early. The sponsored slot and that section stay unbuilt for the
same reason — an inert control is honest, an inert email field invites a real address.

**Replacing that invented title removed a DEC-6 claim in three languages.** Settings said NPort was
free and open source where the design says nothing about a licence; the inventory is now eight
claims in five files, and `pnpm licence:check` was what noticed, one commit after it was written.

**It also found its own weakness, immediately.** The English half of that entry passed while both
translations failed, because the comment left behind explaining the removal quoted the withdrawn
string — a plain `includes` cannot tell a claim from a comment about a claim. The presence half now
strips comment lines; the scan half deliberately does not, so a claim that migrates into a comment
still surfaces. The `i18n.ts` comment no longer repeats the wording either, and says why.

**Checked, not assumed.** `check:tokens` gained the card's four strings and the pill's two computed
colours; `screens` renders it. §5's eight hover tokens turn out to be tokenised nowhere in either app
— UI-20's shape again — filed as UI-25 rather than folded in here.

**81. The inventory that answers the licensing question was missing the two claims with the widest
reach — and its own count disagreed with its rows.**
DEC-6 is the owner's call on relicensing, and it carries the table of every place the product tells a
user it is MIT and open source. That table is what somebody works through the day the decision lands,
so a claim it omits is a claim that outlives the decision. It said *"seven places"*, listed **six**
rows, and named one claim per file where two of those files carry two each.

The two missing ones are the two that travel furthest. `SITE_DESCRIPTION` in `apps/web/src/lib/seo.ts`
is the meta description on **every** page and the OpenGraph card; the *"What is NPort?"* FAQ answer is
rendered as prose **and** emitted as `FAQPage` JSON-LD. The table named `seo.ts` only for its keyword
list and `site.ts` only for the comparison row — so working the list as written would have left the
site describing itself as open source to every crawler that reads it, which is the same
structured-data-starts-lying failure `apps/web/CLAUDE.md` names.

**Fixed with a guard, not just a correction**, because this is a list that goes stale silently:
`pnpm licence:check` (`scripts/licence-claims.mjs`, in CI) checks the table against the tree in both
directions — every listed claim still exists where it says it does, and no unlisted file makes one.
Mutation-verified both ways: a claim added to `apps/gateway` fails, and rewording *MIT licensed* to
*MIT-licensed* in Settings fails.

**The inventory half is what covers the translations.** A scan for "open source" walks straight past
*mã nguồn mở* and *código abierto* — the same claim in Vietnamese and Spanish, two of the three
languages Settings ships. The English regex finds new files; only the listed strings find those.

Seventeen `package.json` and `Cargo.toml` files also declare `MIT`, and now have a row of their own:
they publish to npm and crates.io under PKG-2 and PKG-3. Not scanned — they restate `LICENSE` in
machine-readable form rather than writing prose at a reader, and `cargo deny` already reads them.

**80. The Worker-shape guard ran only at deploy time, and deploys do not happen on `main`.**
`pnpm deploy:check` refuses a config where `apps/node` or `apps/registry` grows a route, and its own
message says why: *"a reachable internal Worker lets any caller set their own `x-nport-source-hash`
(ADR-0049)"* — every per-source cap in `docs/ARCHITECTURE.md` §7 rests on that header being
unforgeable, and a routed internal Worker lets a caller supply it directly.

**It was wired into `deploy.yml` and nowhere else.** `deploy-staging.yml` fires on
`v3-new-architect`, so a push to `main` never ran it: a route smuggled into either Worker stayed green
through CI and surfaced only when somebody deployed. Now a step in the `typescript` job, which costs
nothing — it reads the checked-in wrangler configs, needs no credential and no network.

**Verified by mutation before wiring it, because a guard nobody has watched fail is a guess.** Adding
`sneaky.nport.link/*` to `apps/node/wrangler.jsonc` makes it exit 1 and name both the file and the
reason; removing it makes it pass. The same shape as UI-19 — a working check with no CI coverage —
and found the same way, by asking what actually runs rather than what is documented to exist.

**The gateway's other claims were checked in the same pass and all held**: `apps/node` and
`apps/registry` declare zero routes with `workers_dev: false`; the gateway holds no Cloudflare
credential; it has no Durable Object and no cron.

**79. CI is red for a reason no commit can fix: GitHub Actions refused every job for billing.**
2026-08-13, run 31672345528 on `0dff488`. All seven CI jobs and both `codegen-drift` jobs failed in
two to three seconds each, never having started, with one annotation apiece: *"The job was not
started because recent account payments have failed or your spending limit needs to be increased."*

**Read the shape before reading the logs.** A comment-only change to one TypeScript docblock cannot
fail `cargo-deny`, and it certainly cannot fail it on three platforms at once. Everything failing
simultaneously, in seconds, is infrastructure — and the annotation says so plainly, while
`--log-failed` returns nothing at all because there are no logs to return. `gh run view <id>` without
a filter is what surfaced it.

**The repository is private, so Actions minutes are metered.** The nightly smoke matrix runs three
OSes against the live edge, and this session pushed roughly twenty times; both draw on the same
budget. Whether that is the cause or a coincidence of timing, a push-per-task cadence on a private
repo has a cost that a public one does not, and it is worth knowing before choosing to resume one.

**Nothing is wrong with the tree.** The full definition-of-done gate passed locally on this commit:
lint over 221 files, 226 `apps/node` tests, 390 Rust tests, clippy at `-D warnings`, no codegen drift,
`verify-docs` matching, smoke proved. **`0dff488` is pushed and unverified by CI**, which is the one
thing to remember when the account is sorted: re-run the workflow rather than assuming it is green.

**78. Two of the four shared packages had no commit scope, and the list that says so exists three
times.** The allowed scopes covered every app and every crate and exactly one package — `contract`,
which qualifies only because a crate shares its name. `packages/design-tokens` and
`packages/worker-kit` had none, so a change touching only one of them could not be scoped honestly.
It never surfaced because token work always rode inside a `fix(web)` or `fix(desktop)`, until a commit
that touched the package alone was rejected by the hook.

**Scoped `docs` at the time and recorded rather than worked around**, which is what made this fixable
now: the gap was written down in the roadmap instead of being absorbed by a plausible-looking scope.

**The list lives in `lefthook.yml` twice — the regex and the echoed help — and in the root
`CLAUDE.md` a third time.** The hook's own comment records defect 53, where `api` was removed from
the regex and left in the help, so a rejected commit was told its scope was valid. Three copies is the
standing cost of a commit hook that cannot read a markdown file; all three now carry the same
thirteen, and the comment says why there are three.

**Verified both directions**, because a pattern edit that only ever accepts is half-tested:
`design-tokens` and `worker-kit` now pass, `web` still passes, a bare `docs:` still passes, and
`api`, `tokens` and `wip` are still refused.

**77. Two parsers of the same string, checked separately, agreeing by transcription.** `Lang::parse`
and `parseLang` both read the language tag out of `~/.nport/config.toml`, and the TypeScript test said
its cases *were* the Rust's — copied across by hand. Each suite checked its own side, so either could
have changed and both would have stayed green. Not a live bug: read against each other they agreed.

**Recorded because the near-miss is the finding.** This is defect 73's shape — a cross-surface
contract with no enforcement — caught one step earlier, while both halves still matched. The fix is
21 hand-authored cases in `crates/cli/tests/fixtures/lang-tags.json` that both suites read.

**The first attempt at the fix was worse than the problem.** UI-23 as filed said "a fixture
`cargo xtask` emits", which would have taken its expectations from the code under test and certified
whichever parser produced them. Corrected before building. Writing the rule out by hand also produced
four cases neither suite had — `eng`, `e`, `envy` and `.vi` — and `envy` is the one that catches a
`startsWith` implementation, which is the mistake a reimplementation would actually make.

**76. DEC-6's scope is documents, and the licence claim is also a product feature.** The task names
`README.md`, the root `CLAUDE.md`, `LICENSE` and `docs/SELF_HOSTING.md`. It names none of the seven
user-facing places that assert the same thing: a comparison row reading *Open source — NPort MIT,
ngrok Proprietary*, the download CTA's *"Free forever. Open source. No account."*, the site footer's
*Open source* column and *MIT licensed* attribution, `"open source tunnel"` in the structured-data
keywords, *"NPort is free and open source"* in the desktop's Settings in three languages, and the
desktop attribution row.

**The failure mode is specific rather than theoretical.** Answer DEC-6 with "close it", follow its
list, and the result is a shipped product still telling users it is MIT — including a table that
asserts a competitor is *Proprietary* by contrast. `ships: "3.0"` on that row means it renders today.

**Not a decision, a scope correction.** DEC-6 stays the owner's and stays unanswered; what changed is
that its list is now complete, so whoever answers it can see everything the answer moves. The two
attribution rows were already annotated with DEC-6 when they were added two days ago — that habit is
what made the rest of the inventory findable.

**75. The flattened handoff is a day older than the design it claims to flatten, and two files
describe it as equivalent.** `docs/mockup/handoff/desktop/index.html` and `handoff/shared/tokens.css`
were both last written on **2026-08-04** (`1f88bda`); `NPort Desktop.dc.html` and `NPort Site.dc.html`
on **2026-08-05** (`67dea34`). The 08-05 re-export refreshed the design files and left `handoff/`
behind.

**Two strings prove the drift rather than merely suggesting it.** The handoff labels New Tunnel's
field *Local port*; the design file labels it **Forward to**. The handoff renders a slot count as
*"1 slot free"* — the exact string `.claude/DESIGN.md` §8 forbids, "Counts read '1 of 3 slots
remaining', never '1 slot free'" — and the design file does not contain it at all. Both differences
point the same way: §8's correction was written against a phrasing that now survives only in the
stale copy.

**`docs/mockup/README.md` rule 45 says two things went wrong on the 2026-08-05 export.** A third did.
The rule now names refreshing `handoff/` as part of an export, because a flattening that silently
stops matching is worse than no flattening — it reads as a second opinion and is actually a memory.

**This retroactively settles UI-22.** Defect 72 changed the field from *Local port* to *Forward to* on
the design file's authority, and *Local port* turns out to trace to the stale handoff. The choice was
right, and it was right for a better reason than the one I gave: not merely that the `.dc.html` is
named as the approved design, but that the other file is a year-old-in-project-time snapshot.

**It also caveats defect 74, shipped one commit earlier.** That test pins `packages/design-tokens`
against `handoff/shared/tokens.css` — the 08-04 artifact. It proves the transcription matches *that
export*. A token changed on 08-05 would be invisible to it, because the design file states its glass
values through template variables the test cannot read. The test is still worth having; it is a
regression guard on the transcription, not a proof that the transcription tracks the latest design.

**A note the commit for this could not carry.** `packages/design-tokens` has no commit scope. The
allowed list in the root `CLAUDE.md` is `gateway|node|registry|web|desktop|cli|core|protocol|contract|
ci|docs`, which covers every app and crate and exactly one of the four shared packages. Token work has
always ridden along inside a `fix(web)` or `fix(desktop)`, so the gap never showed until a change that
touches only the package. Scoped `docs` here because the subject is the mockup transcription and two
documents move with it; adding a scope is a conventions change and wants the owner, not a commit.

**74. Nothing had ever checked the transcription the token sheet is built on — and it turned out to
be correct.** `packages/design-tokens/tokens.css` opens with "Transcribed from
`docs/mockup/handoff/shared/tokens.css`", 61 shared values copied by hand, verified by nobody. Diffing
them found **zero value differences**: every colour, radius, shadow, blur and duration matches. This is
recorded as a defect number because the *absence of the check* was the defect, not the transcription.

**The eleven tokens we do not carry are the 4px spacing scale, and omitting them is right.** Tailwind
v4's `--spacing` is already `.25rem`, so `p-1` through `p-26` yield exactly those values with no token
at all; transcribing them would give every spacing fact two definitions. The test exempts them by
name and asserts the exemption covers exactly eleven, so a future omission cannot hide behind it.

**Two rounds of false positives, both mine, both instructive.** The first comparison reported 31
differences — all Biome reformatting the export's `.07` to `0.07`. The second, after I normalised,
reported 12: trailing zeros (`0.70` versus `0.7`) and, more interestingly, a bug where I stripped
whitespace *before* padding bare leading dots, so `inset 0 .5px` collapsed to `inset0.5px` and ours to
`inset00.5px`. No amount of dot-padding recovers a boundary the strip has already destroyed. Both are
now settled by running every decimal through `parseFloat`, before the strip.

**Verified by mutation**, as `check-tokens.mjs` was: changing one alpha channel from `.62` to `.60`
fails the test and names the token. A comparison that has only ever agreed with itself is not evidence.

**Why it belongs in a test rather than a one-off.** `docs/mockup/README.md` rule 45 already says to
check two things after every re-export, because two things went wrong on the 2026-08-05 export. A
token that changes silently in an export is a third, and no one is going to catch it by eye across 61
values. The test reads the mockup as the authority, which is not the same as linting it — the README
excludes that directory from Biome, lefthook and `verify-docs` because *its own* findings are not
actionable.

**73. Three documents describe a cross-surface theme handshake that does not exist and could not
work.** `apps/web/src/app/layout.tsx`, `docs/TESTING.md` and `apps/web/e2e/theme.spec.ts` each said the
site honours a `localStorage["nport-theme"]` key **that `apps/desktop` writes**. The desktop writes no
such key — `index.html` hardcodes `data-theme="dark"` and nothing in `src/` or `src-tauri/src/` ever
writes either — and it could not have: a Tauri WebView runs on its own origin with its own
`localStorage`, so nothing it stores is reachable from a page served by nport.link. The claim was not
merely unimplemented; it was unimplementable as stated.

**The reader is left in `localStorage`, and the writer never existed**, which means the OS preference
is the only branch of that script that has ever run. The tests pass because they assert the OS branch
and the stored branch independently — setting the key themselves — so nothing ever asked who sets it
in production.

**Neither surface has a theme control, and only one of them said so.** `theme.spec.ts` opens with
"There is no theme toggle" and explains why (the site mockup draws none). The desktop's absence was
recorded in a script comment I wrote two days ago and in no document at all — while the light half of
`packages/design-tokens` is complete, and `check:tokens` exercises it by setting `data-theme`
directly, which is exactly the kind of green check that makes an unreachable feature look reachable.

**Found by refusing to trust a dismissal.** Defect 72 turned up a false positive in the string-diff
filter, so this pass re-checked the strings that filter had waved through. *Dark* and *Light* were
correctly dismissed — the mockup's toggle is demo chrome, beside "NPort for Mac", which §9 says
`embed: true` hides — but chasing why they were absent is what surfaced the handshake.

**72. New Tunnel's first field is not the field the design draws.** `NPort Desktop.dc.html` labels it
**Forward to** and gives it a combined `host : port` row — §6's "Combined fields (host : port,
subdomain + suffix) are one bordered row with borderless inputs inside and a hairline divider". Ours
was a bare port input labelled *Local port*, with the host nowhere.

**The host is genuinely unsupported, which is why it is now drawn inert rather than wired.** The Tauri
command takes `local_port: u16`, nothing below it carries a host, and `docs/FEATURES.md` §7 still has
the CLI's `--host` unticked — the design's `-h <host>` collides with `--help`. `apps/desktop/CLAUDE.md`
is explicit about this case: a control whose data does not exist yet is rendered as designed and
inert, with the reason on it, not deleted. Deleting it hides that the app is unfinished; filling it in
would promise routing no layer performs.

**Found by resolving two leftovers from defect 71's diff rather than moving on.** That pass produced
56 absent strings and I filtered 54 as explained by the queue. Two were not: *Stop* and *Forward to*.
*Stop* turned out to be a **false positive** — it is in the catalogue and on the tunnel card, and the
extraction simply never reached it. *Forward to* was real. Worth recording that the filter had a
false positive in it, because the next person running this diff will be tempted to trust the filtered
list rather than check the residue.

**71. The desktop app has no attribution row, and calls the control plane something the design does
not.** Settings ends, in `NPort Desktop.dc.html`, with a hairline-topped row: the Cloudflare mark and
"Powered by Cloudflare" · "MIT licensed" · "Created by Nick — Ngoc Pham" · "Made with ❤️ in Vietnam".
§8 fixes those four strings and says attribution is footer-only; Settings is the app's only footer.
None of it existed. The backend field was labelled *Backend* where the design labels it **Control
plane** — a deviation UI-12 actually noticed in passing, used to identify which field to validate, and
did not fix.

**Found by running defect 70's method on the other surface.** Every static string the desktop mockup
draws was extracted and diffed against the running app's `innerText` across all five screens: 79
strings, 56 absent. Most are legitimately unbuilt — onboarding (UI-7), the tray and menu bar (UI-5),
the supporter flow (DEC-3), the Nodes screen (UI-8) — and filtering to screens that *are* built left
exactly these. A diff that returns 56 results is only useful because the queue explains 54 of them,
which is an argument for keeping the queue honest rather than for the diff.

**The attribution row is deliberately not translated**, and that is a decision rather than an
oversight: a licence identifier, a brand statement and two lines of attribution are quoted verbatim by
§8, and `i18n.ts`'s no-copied-string check would need each exempted for saying the same thing in three
languages. The *label* is translated, because it names a thing rather than crediting one.

**70. The site drew none of §10's brand marks, and the token for one of them had never existed.**
`.claude/DESIGN.md` §10 says to ship both logo variants with a literal `src` and toggle `display`, and
to inline the GitHub, npm and Cloudflare marks as SVG with `fill="currentColor"`. The footer had a
text wordmark with no logo beside it, text links with no marks, and **no Cloudflare line at all** —
the design builds its whole brand column around one. `apps/web/public/` held no logo file, though
`apps/desktop` has shipped both variants since defect 61.

**`--np-cloudflare` was missing from the token sheet entirely.** §2's accent table lists
`cloudflare #F6821F` with the note "Cloudflare mark only"; nothing in `packages/design-tokens` defined
it, because nothing had ever needed it. The defect-66 pattern in reverse: there, a token existed and
no call site reached for it; here the call site was missing, so the token's absence was invisible.

**Found by diffing text, not by reading.** Every static string the design draws was extracted from
`NPort Site.dc.html` and searched for in the built HTML — 28 strings, 4 absent. One was a documented
deviation (the Features heading promises the Phase 4 inspector), one was a paraphrase where the design
gives an exact sentence, and two were this. That mechanical check found in one pass what three careful
readings of the same file had missed, and it is worth keeping: `typography.spec.ts` now asserts the
marks' presence, and the footer tagline is the design's sentence to the word.

**The fourth string is a real gap and is not fixed here.** "The real app, running right here. Click
anything." captions an embedded, interactive instance of the desktop app on the marketing page —
`docs/mockup` imports the whole `NPort Desktop` component with `embed: true`, which is the mode
`.claude/DESIGN.md` §9 defines. That is a feature, not a mark, and it is filed as SITE-6 rather than
squeezed into a footer commit.

**69. The step that installs `capnp` could not fail, so a Chocolatey outage arrived as a build-script
error five minutes later.** `.github/actions/install-capnp` ran `choco install capnproto -y`, the
community feed answered **503**, choco printed "Chocolatey installed 0/0 packages" and **exited 0**.
The step was marked successful. The run then died in `cargo clippy` with "failed to run custom build
command for `nport-protocol`", with the sentence naming capnp buried inside the build script's own
error — which is, word for word, the failure that action's docblock says it was extracted to prevent.
It reproduced the bug it was written to fix, one layer up.

**An install step that cannot fail is worse than none**, because it moves the error away from its
cause. Now: three attempts with a widening gap for the transient, then `command -v capnp` as the thing
the exit code actually means. Linux and macOS get the same check — neither failed here, and a guard
that only covers the platform that happened to break is how the next one gets missed.

**Windows and Linux were green on the previous commit and red on this one, with nothing between them
touching Rust.** Worth stating plainly because the tempting read was "my change broke it": the Linux
failure was a real doc error of mine, the Windows one was an unrelated upstream outage, and they
landed in the same run.

**A rename's documentation consequences are invisible until it is committed.** `cargo xtask
verify-docs` resolves "tracked file" against `HEAD`, so while a `git mv` sits staged the *old* path
still resolves and a comment naming it still passes. Local verify-docs went green, the commit landed,
and the same check failed in CI on the same tree. Not a bug in the checker — but anyone renaming a
file should run `verify-docs` **after** committing, not before.

**68. The marketing site has never drawn a single section eyebrow, and the design puts one above
every section.** `NPort Site.dc.html` sets `How it works`, `Features` and `Comparison` as green
`590 11px` uppercase labels at `.09em`, each sitting above its `<h2>`. Not one of the seven section
components renders an eyebrow of any kind — grepping `apps/web/src/components/sections/` for
`uppercase` returns nothing outside the footer column headings added two commits ago.

**Fixed 2026-08-13** (SITE-5), with the assertion deliberately on presence: `typography.spec.ts`
fails if a section the design gives an eyebrow renders none, before it checks any of the three
declared properties.

**Third instance of the same failure and the first one nobody was looking for.** Defect 65 was a
missing nav pill, then a missing footer column; this is a missing element in three sections. Each was
found by reading the design file rather than the implementation, and each was invisible to every check
in the repo — a page with no eyebrow renders perfectly, passes every behavioural spec, and matches a
visual baseline recorded from the same wrong page. The baseline only catches *changes*, so an element
absent since the first commit is exactly what it cannot see.

**§3's eyebrow letter-spacing is a desktop value quoted as a global one.** It gives `.07em`. The
desktop mockup does use `.07em`, 13 times; the site mockup uses `.09em`, 6 times. Both apps are
currently correct — `history.tsx` at `.07em`, the new footer headings at `.09em` — but by coincidence
of who wrote each, not because anything recorded that they differ. Corrected in §3.

**67. Every display heading on the marketing site rendered at body weight, because `font-display` is
a font-*family* token and reads like a weight.** The hero h1 and all five section h2s carried
`font-display text-2xl tracking-tight` and no weight utility at all. `--font-display` is the SF Pro
Display family; the class sets `font-family` and nothing else, so the headings inherited 400 where
`NPort Site.dc.html` sets `600 clamp(28px,3.4vw,40px)`. A heading that looks like a heading because it
is large is not the same as one the design specified, and nothing in the tree could tell the
difference — there was no weight token for it to disagree with.

**§3's summary is not the design, and this is the second time that mattered.** It says the weights are
"510 (medium) and 590 (semibold), not 500/600". The mockups also use **450**, fourteen times, for the
site's nav and footer links, and **500** for mono counts — a monospace face's optical weights are not
the sans's, and the design tracks that even though the prose does not. Reading the summary would have
produced a tokenisation missing two of the five weights actually drawn.

**`medium` and `semibold` are overridden, not supplemented.** Tailwind ships them at 500 and 600; §3
names 510 and 590 *as* those two words. Redefining them in the `@theme` block corrected 27 call sites
in `apps/web` without touching a component, and means the next `font-medium` anybody writes is right
by default. A parallel `font-medium-510` would have left the wrong utility as the shorter one to type,
which is the mechanism behind every one of defects 60 through 66.

**The queue entry that scheduled this got two facts wrong**, both in the direction of making the work
sound smaller and tidier than it was — `apps/desktop` was already using 510 and 590 as arbitrary
values in eight places, and "all seven type roles" undercounts what the mockups draw. Written from
§3 without opening the design files. Corrected in place rather than quietly worked around.

**66. `--np-green-hi` and `--np-green-lo` are named "filled-button gradient stops" and were reached
for by nothing, so every filled green button in both apps was flat — and the desktop's ink was
inverted on the theme it ships.** Found while sweeping §2's accent table against `apps/web`, which
defect 64 said had never been checked; the site was the entry point and the app had the worse half.

**Both mockups agree and neither app followed them.** `NPort Site.dc.html` and `NPort Desktop.dc.html`
paint every filled green control `linear-gradient(180deg,#3ADB63,#28B84C)` with `color:#fff` — seven
occurrences between them, no exceptions. The tokens for the two stops have existed in
`packages/design-tokens/tokens.css` since the sheet was written. Nothing imported them.

**The ink is the part that was actually wrong rather than merely flat.** The site's Download button
used `text-black`, the only Tailwind default-palette colour left anywhere in `apps/web` and a
violation of rule 4 on its own. The desktop's two buttons used `text-page` — and `--np-page` is
`#07070a` on dark, `#f2f2f6` on light, so the label flipped with the theme and rendered *near-black*
on the theme the app opens in. A white-on-green button is white in both themes, which is why
`--np-on-accent` is defined once outside the theme blocks rather than twice inside them.

**A gradient is not a token, so the flat fill could never have been caught by the "no raw hex" rule.**
Both stops were tokenised and both were spelled correctly at every call site — as `bg-green`, a third
token that also exists and is also right for dots, meters and switch tracks. This is the failure mode
`.claude/DESIGN.md` §2 is least able to defend against: a rule that is followed and still not obeyed.
Hence the assertion harness rather than another paragraph.

**65. The site's navbar claimed to have dropped nothing from the mockup's nav, and had dropped the
coffee pill entirely.** `navbar.tsx`'s docblock read "The mockup's nav is `How it works · Features ·
vs ngrok · GitHub · Buy me a coffee · Download`. Kept, minus nothing — every destination exists." Five
of the six were there. The one in a saturated accent was not, and had never been.

**The download CTA had the opposite problem — present, and drawn as something else.** A
`rounded-pill bg-yellow … text-black` capsule with the label in the UI face, where the design gives a
14px-radius block, a 17×24 cup glyph and a 27px `Cookie` label. §8 is unambiguous that a Buy Me a
Coffee label is *always* Cookie with the cup, and this is the second app to have got it wrong the same
way: `apps/desktop` was corrected in defect 61 and the site was not swept then, which is exactly the
one-surface habit defect 64 called out.

**There were three, and the first pass found two.** The mockup draws the pill in the nav, in the
download CTA **and** in a *Support* column in the footer — an 11×16 cup and a 20px label, above §8's
"No paid tier. Coffees cover the server bill." Ours had no Support column at all: no ask, and no
reason. Found by re-reading the design *after* believing the task was finished, which is the only
reason it was found at all — SITE-4's own wording named two surfaces, so following the queue entry
literally would have closed the task with a third of it missing. The e2e count is now asserted at
three so dropping one fails rather than needing a reader to notice.

**`apps/web/public/` did not exist.** The cup is the first static asset the site has ever served, so
the e2e assertion that `/buy-me-a-coffee.png` returns 200 is load-bearing in a way it would not be in
an app that already had a working asset path.

**`Cookie` is still not bundled** — the mockup pulls it from Google Fonts and this repo ships no
webfont. Both surfaces now declare `font-coffee` with the design's own fallback so a system cursive
stands in and the face can be dropped in later. That decision is UI-17 and covers two apps now, not
one.

**64. The same focus-ring hole was in the website, and the sweep that found it had only looked at one
surface.** `.claude/DESIGN.md` opens by saying it is the reference for "the NPort desktop app **and
marketing site**", and §11 asks for the ring on every control. Defect 60 fixed `apps/desktop` and
stopped there; `apps/web` had no focus styling of any kind.

**The lesson is about the sweep, not the ring.** Four defects had been found by reading the design
against *the app*, and the design covers two surfaces — so every rule checked so far is worth
re-checking against the site. The coffee pills are already known to differ (below); §2's accent table
and §4's radii have not been checked there at all.

**Deliberately baseline-safe.** `apps/web` has committed visual baselines that CI compares on Linux,
and a `:focus-visible` rule renders nothing without a keyboard — the screenshots are taken with
nothing focused, so no recorded pixel changes. The site's *coffee pills* are a different matter and
are queued rather than fixed here: they change pixels, so they need the record-and-review round trip
`docs/TESTING.md` § Frontend e2e describes.

**63. Every switch in the app was the wrong size, and the focus ring existed in three different
recipes.** Found by sweeping `.claude/DESIGN.md` against the tree deliberately, rather than one
element at a time — which is what the three preceding defects earned.

**§6 gives the switch exact numbers**: "38 × 22, knob 18, `translateX(16px)` when on". Ours was
30 × 22 with a 14px knob and 12px of travel — every dimension scaled down by about a fifth, in both
places that draw one. Nothing was *broken*, which is why it survived: a smaller switch still toggles,
and only a specification says it is wrong.

**The ring was three rings.** Defect 60 added a global `:focus-visible` rule at §11's 3.5px/28%, but
two labels wrap a visually hidden radio — `sr-only` clips the input to a pixel, so the ring has to be
drawn on the label instead, and those two predate the global rule and disagreed with it *and each
other*: the Inspector's filter used a 2px ring at full opacity, the Settings language picker a 3.5px
outline at 30%. Unified on the one recipe.

**And the global rule itself broke ADR-0014** the day it landed: `outline: 3.5px solid
rgb(48 209 88 / 0.28)` is a colour written into a stylesheet, which the convention forbids in as many
words. `--np-focus-ring-color` now carries it, beside the box-shadow form the sheet already had.

**62. The app shipped no logo, and its version block invented a line the design does not have.**
`.claude/DESIGN.md` §10 lists three assets and gives an explicit instruction for two of them — "ship
both logo variants with literal `src` and toggle `display`" — together with the failure it exists to
prevent, "a templated `src` 404s during render". **Neither file was in the app.** The mockup puts a
24px mark beside the version; ours had the text alone.

The second line was "Desktop app". The mockup's is an **update status** — "Up to date" — which is a
different kind of statement: one the app cannot make, because nothing checks and the updater is
PKG-6. Drawn now with the value missing and the reason on hover, rather than either omitting the
element or printing a claim.

**Same shape as 60 and 61**: a rule written in the design, an asset or token sitting ready, and
nothing in the app reaching for it.

**61. The sidebar's coffee card was a glass panel, and the toolbar held a control the mockup does
not draw.** Two fidelity defects in the chrome, found by reading the design rather than the screens.

**The coffee card.** The mockup fills it with `#FFDD00`, sets its text near-black, puts the Buy Me a
Coffee cup glyph beside a 21px `Cookie` label, and lifts it 2px on hover. Ours was `bg-card` with
muted text at 12/11/11 — the treatment every *other* card gets, so the one element on the screen that
is meant to be a solid accent read as one more panel. `.claude/DESIGN.md` says this three times: §5
("the coffee pill stays solid — a true accent button, not glass"), §8 ("always set in Cookie with the
cup icon and `#FFDD00`") and §10, which lists the asset to ship. The asset was not in the app at all.

**The toolbar.** The mockup draws a **GitHub star pill** there — mark, gold ★, "Star", and a divided
segment with the count. Ours drew a *Buy me a coffee* link, which the design puts in the sidebar and
nowhere else: an invented control, on the screen the mockup is the authority for. The star pill is
now drawn as designed with its count as `—`, because a live count is `docs/FEATURES.md` §11 and DEC-3
blocks it — `apps/desktop/CLAUDE.md`'s rule, since a zero would claim nobody has starred it.

**Two tokens existed for this and were never referenced**: `--np-star` and the `np-pulse` keyframes,
the latter being the mockup's live-dot animation, which ours replaced with a static glow. That is the
same shape as defect 60's unused `--np-focus-ring` — **the token sheet is ahead of the app, and
nothing checks the gap.**

**The `Cookie` face is not bundled** and no webfont is loaded at all, so the label falls back to the
system cursive the design's own stack names. Declared rather than approximated, and UI-17 carries
bundling it: a font binary in the repo is a licence and supply-chain decision, not a styling one.

**60. Every control in the app focused invisibly, against a rule the design had written down.**
`.claude/DESIGN.md` §11 asks for "visible focus rings on every control (the green 3.5px ring)", §4
gives the recipe, and `packages/design-tokens/tokens.css` has held `--np-focus-ring` since the sheet
was written. **Nothing referenced it.** One control in the whole window had a focus style — the
Inspector's filter labels — and every other button, link and field showed nothing at all to a
keyboard.

**It survived because a focus ring is invisible to the thing that checks the screens.** The
screenshot harness clicks, and `:focus-visible` deliberately does not fire for a mouse, so a run that
found four copy deviations in ten minutes could not have seen this in any number of passes. The proof
had to Tab.

Fixed as one global rule rather than a class per component, because "every control" is not something
thirty components can be trusted to remember. `outline` rather than the token's `box-shadow`: they
render the same for a solid ring, and an outline does not overwrite the shadow a control already
carries — the New Tunnel button keeps its green glow while focused, which a `box-shadow` ring would
have replaced.

**A second §11 rule was broken in the same screen.** The Settings language picker is a segmented
control, which §11 says is a `radiogroup`/`radio`; it was three `aria-pressed` buttons, announcing
three independent toggles rather than one choice of three. The Inspector's filter had it right all
along, with a comment explaining why — so the app disagreed with itself and with the design.

**59. `Backend::parse` could not parse an IPv6 address, and silently ignored the port on one that
it could.** `http://[::1]` was refused outright; `http://[::1]:8787` parsed, kept the whole
`[::1]:8787` as the host, and connected to port 80. The authority was split on its **last** colon,
guarded by "unless what precedes it ends in `]`" — which is the right instinct applied to the wrong
half: in `[::1]` the last colon is *inside* the brackets, so the split yields `[:` and `1]`, and
`1]` is not a port.

**Found by writing the mirror, not by using it.** UI-12 needed the same rule in TypeScript so the
desktop app cannot save a config the CLI refuses, and transcribing it line by line is what made the
bracket case visible — the first version of the TypeScript test asserted the buggy behaviour and
passed. Nothing had exercised an IPv6 backend, because every fixture and every doc uses a hostname.

The fix parses the authority the way RFC 3986 delimits it: brackets bound the address, and only a
colon *after* the closing bracket is a port. The host is stored **unbracketed**, which is what
`TcpStream::connect` and rustls both take, and `Backend::host_header` puts the brackets back for the
one place the wire wants them — a `host` header, where the address's own colons would otherwise be
indistinguishable from a port's.

**58. The first push to the private remote went red on a caret nobody had looked at.** UI-2 added
`@tanstack/react-virtual` with `pnpm add`, which writes `^3.14.9` into `apps/desktop/package.json`
*and* into `pnpm-lock.yaml`. Pinning it exactly in the manifest afterwards — ADR-0022, exact pins —
left the lockfile still recording `^3.14.9`, and `Codegen drift` failed in ten seconds with
`ERR_PNPM_OUTDATED_LOCKFILE`.

**Everything local passed, and would have kept passing.** `pnpm install` reconciles the two files
silently, so every local command after the edit saw a consistent tree; `--frozen-lockfile` is CI's
and refuses instead. That asymmetry is the defect: the check that catches it was five minutes and one
round trip away from the mistake.

**Fixed in the hook rather than only in the lockfile.** `lefthook.yml` gains a `pre-push` job running
`pnpm install --frozen-lockfile --ignore-scripts --lockfile-only` — 184 ms, no mutation, and verified
to fail by putting the caret back. It is the first `pre-push` hook in the repo, and the reason it is
`pre-push` rather than `pre-commit` is that the failure only matters at the point of a round trip.

**57. The sidebar told every user they were running on their own Cloudflare account.**
`apps/desktop/src/components/sidebar.tsx` printed "Running on your own Cloudflare account." under the
tunnel-slots meter, unconditionally, transcribed faithfully from
`docs/mockup/handoff/desktop/index.html`. Nobody has ever connected an account — the app has no way
to — so the sentence was false on every run the app has ever had.

**It is the same sentence as defect 56, one surface further out.** The meter above it reads
`maxConcurrentPerSource`, which is NPort's own per-caller cap; attributing it to a Cloudflare account
is exactly the conflation ADR-0052 corrected in `.claude/DESIGN.md` §1 and §8, and §8 says in as many
words never to print it. That sweep corrected the *rule* and the site's copy and did not reach this
component, because nothing connects a copy rule to a string in a `.tsx` file.

**The transcription was not the mistake; treating the mockup as authority on a claim was.**
`docs/mockup/README.md` rule 4 already says the design loses where it contradicts an invariant, and
this is that case — the design's fiction had the user's own account carrying their tunnels, which
ADR-0055 has now withdrawn as a product path. The fix is the line §8 prescribes plus a comment on the
component saying why it deviates, since the next person diffing against the mockup would otherwise
put it back.

**What has no answer yet is how a copy rule gets enforced.** `apps/desktop`'s browser tier is owed and
unrunnable (`docs/TESTING.md` § Frontend e2e), so what caught this was reading the file for something
else — the same way defect 54's four deviations were caught by looking at screenshots. A rule that
only holds when somebody happens to read the right file is not holding.

**56. The global cap was five times larger than anything the zone could hold, and every number the
node published inherited the mistake.** `MAX_ACTIVE_TUNNELS: 1000` in production, against a zone that
allows **200 DNS records** — and `#provision` creates one `CNAME` per tunnel before the lease goes
`ACTIVE`. Minus the apex, `www`, `api` and the `_nport-node` TXT, the reachable ceiling was ~196. The
configured number overstated it by **5.1×**.

**What made it invisible is that nothing had ever reached it.** Past the ceiling `createDnsRecord`
returns a non-retryable 400, the saga compensates exactly as designed, deletes the tunnel it just
made, and answers `PROVISION_FAILED` — a code that reads as "the node is broken", not "the node is
full". `503 CAPACITY_EXHAUSTED` would never fire, because the cap it guards was unreachable.

And the wrong number did not stay put. `GET /v1/meta` published it, `register.ts` sent it to the
registry as claimed capacity, and `crates/core::discovery` ranks nodes on exactly that field — so a
client choosing between nodes was told about eight hundred slots that could not be filled, by the one
component ADR-0049 had decided to trust without verification.

**Three things about the shape are worth keeping.** First, it is the same class as defects 34, 36 and
46: *a claim about work happening somewhere else in the pipeline*, invisible to the layer making it.
`apps/node` had no idea what its zone allowed and no way to find out — the limit is a property of the
Cloudflare **plan** and is not exposed by the API at all. Second, staging was safe by accident:
`MAX_ACTIVE_TUNNELS: 100` sits under the same 200-record zone, so the one environment that runs
continuously could never have shown it. Third, the number that would have settled it — peak
concurrency — was not recorded anywhere, so "is this urgent" had no answer either.

The fix is not a better constant (ADR-0052). The cron measures the zone's record usage once every
five minutes, the `Registry` DO subtracts the live leases to get the *structural* remainder, and the
enforced cap becomes `min(MAX_ACTIVE_TUNNELS, ZONE_RECORD_LIMIT − structural − 10)`.
`MAX_ACTIVE_TUNNELS` demotes from *the* cap to a ceiling **on** the cap, `scripts/deploy-check.mjs`
refuses a config where the two disagree, and `peak_active` now accumulates so the next capacity
decision has a measurement behind it instead of an argument.

**55. A test about arithmetic failed on a timeout.** `abuse-controls.test.ts`'s "never exceeds the
configured ceiling" made **400 sequential Durable Object round-trips** to drive the proof-of-work
difficulty past its cap. Reaching the cap takes 24 — one bit per `CREATES_PER_EXTRA_BIT` creates,
across six bits of headroom — so the loop was sixteen times longer than the property needed, and slow
enough that a loaded runner blew vitest's 5 s default.

Same signature as defect 45: **green on `CI`, red on `Deploy staging`, same commit.** Two workflows
running the same suite on differently-loaded runners is the only thing that distinguishes a test
whose *runtime* decides the result from one whose logic does.

The number was 400 because `CREATES_PER_EXTRA_BIT` was module-private, so the test could not compute
the real bound and reached for one comfortably past it. Exporting the constant makes the loop
derived: `(ceiling - floor) * CREATES_PER_EXTRA_BIT * 2`. That is 48 hops rather than 400, the test
runs in 375 ms rather than timing out, **and it stays correct if either bit setting changes** — which
the magic number did not.

**Raising the timeout would have been the wrong fix.** It would have kept a test that takes seconds
to assert `min(a, b)`, and moved the threshold rather than the cause. The guess was the defect.

**54. Four screens had been built without anyone looking at them, and four of them were wrong.**
`tauri dev` does launch on this machine — the process runs — but the window cannot be captured
without screen-recording permission, which is why "no browser tier" had been treated as "no way to
see it". It is not: the WebView's content is a page, Tauri's `invoke` and `listen` both go through
`window.__TAURI_INTERNALS__`, and stubbing that one object renders every screen in Chromium with
data instead of an error state.

`pnpm --filter @nport/desktop screens` does that. **Its first run found four deviations from
`.claude/DESIGN.md` in about ten minutes**, none of which any test could have caught:

- The toolbar used a display face at 19px where §6 asks for **52px tall, title 14/590, subtitle mono
  12** — so the chrome was shouting where the design has it recede.
- HTTP method colours were **invented**: muted GET, green POST, on a theory that writes should stand
  out. §2's accent table assigns them — green GET, blue POST, orange PUT, red DELETE, purple PATCH —
  and the invented scheme put the *primary accent* on POST while leaving the commonest method unlabelled.
- The empty-slot button read **"1 of 3 slot remaining"**. §8's example is "1 of 3 slots remaining":
  the plural attaches to the total, not to what is left.
- **New tunnel printed its title twice**, once in the shared toolbar and once in its own body — a
  regression from adding the toolbar, invisible to anyone who had not seen the screen.

**What is worth keeping is the ratio.** Every one of these had been reviewed, committed, and
described in a commit message; the state behind them is covered by 48 passing tests. None of that
touches what a person sees. The harness is not a browser tier — it renders in Chromium and says
nothing about WKWebView, WebView2 or WebKitGTK — but it removes the excuse for never having looked.

**53. The commit hook rejected `api` as a scope and then listed it as a valid one.** The regex dropped
it with the ADR-0049 rename; the help text printed on failure did not. So the one person who would
ever see that message — somebody whose commit was just refused — was told the scope they used is
allowed.

Found by having a commit refused for an unrelated reason (`revert` is not a type here) and reading
the message properly. **A rejection message is code**, and this one had been wrong since the rename
because nothing reads it except at the moment it is least likely to be questioned.

**52. `.claude/DESIGN.md` §8 and the site mockup disagree about the word "free", and applying the rule
literally made the site worse.** §8 says *"Never say 'free' as a pricing claim"*, so the feature card's
"Always free, always yours. No paid tier gating the URL you want." was rewritten to name the Cloudflare
quota instead.

**That string came from `docs/mockup/NPort Site.dc.html`.** So does "Free forever. Open source. No
account." on the CTA, and the comparison table's `Price | Free` row — the design says it in three
places, and the rewrite left the site saying two different things about the same subject.

**§8 carries its reason, and the original already satisfied it.** The rule reads in full: *"Never say
'free' as a pricing claim. The 3-tunnel cap is a Cloudflare account quota, not a paywall — say so."*
The mockup's second clause, "No paid tier gating the URL you want", is that. The rule is about not
framing the cap as a free-tier limit; it is not a ban on the word.

Reverted. The site keeps the design's copy, and `apps/web/CLAUDE.md` records that this specific
disagreement resolves toward the mockup until somebody decides otherwise — it is product positioning,
not a technical constraint, and `docs/mockup/README.md` rule 4 reserves the override for conflicts
with an *invariant*, which this is not.

**The desktop half of the same sweep stands**, because it has no such conflict: §8 also says counts
read "1 of 3 slots remaining", never "1 slot free", and the empty-slot button was rendering the
disallowed string verbatim with nothing in the mockup contradicting the correction.

**Worth the note: a rule with its reason attached is checkable, and one without is guessable.** §8 is
two sentences and the second is what settled this. A one-line "never say free" would have left the
rewrite looking correct.

**51. The baseline-recording job could only run when there was nothing to record.** `web-e2e`'s record
step was guarded on the commit marker alone, so it inherited the default: **skipped if an earlier step
failed**. The earlier step is the comparison. A baseline can only need re-recording when the comparison
fails, and when it fails the recorder does not run.

**It looked like it worked, once.** The first recording happened when no baseline existed, so
`visual.spec.ts` skipped, the job was green, and the step ran. That single success is what made the
arrangement look proven — the failure mode was invisible until the first *legitimate* change to the
page, which arrived with `.claude/DESIGN.md` §8's copy correction.

`always() &&` on the step and its upload. The marker still decides *whether* to record; `always()`
decides that a red compare is not a reason to skip it, which is exactly backwards from the default.

**A guard whose only exercise was its trivial case.** The recording path had been used once, in the
one state where it could not distinguish itself from a broken one — and it was written, reviewed and
documented in the same commit that used it. Nothing about the code was wrong; the *test of the code*
was a case that did not discriminate.

**50. `pnpm smoke` was a test of the machine it ran on.** Two of its checks went red with the CLI
printing Spanish. Nothing in the repository had changed: `~/.nport/config.toml` on the developer's
machine held `lang = "es"`, `config::path` reads `NPORT_HOME` before `HOME`, and the harness set
`NPORT_HOME` for exactly one of its sections — the config-file checks, which needed their own. Every
other CLI it spawned inherited the ambient environment and loaded the real file.

**The language was the harmless version.** A `backend` in that file would have pointed the whole run
at somebody else's control plane, and the failure would have read as a broken tunnel rather than as a
misread config — a wrong answer that names the wrong thing.

**It stayed hidden because CI has no home directory to leak.** The harness passed there and failed
only on a machine that had actually used the tool, which is the reverse of the usual asymmetry and
the reason nobody met it sooner.

Fixed with one run-scoped `NPORT_HOME` applied to every spawn, including the config section, so there
is one rule rather than one exception. Verified the way it was found: smoke passes with `lang = "es"`
still in the real file.

`docs/TESTING.md` already carried the sibling lesson — *"a harness that shares state between runs is
measuring the previous run"*, from the smoke work in 2b. This is the same fault one level out:
sharing state with **whoever is running it**. The rule is now written that way.

**49. This document's own status table said `apps/desktop` was a booting scaffold, four screens into
building it.** The operator noticed, not a check. Each Phase 4 commit updated the phase's *section*
and left the row at the top untouched — the row being the thing anybody actually reads, and the one
the table's own preamble says must agree with its section: *"a row that disagrees with its section is
a bug in this table"*.

Five other files said the same thing: the root `CLAUDE.md`, `docs/CONTRIBUTING.md` ("`apps/web` and
`apps/desktop` are scaffolds" — both false by then), `apps/desktop/CLAUDE.md`'s own layout note,
ADR-0048's testing scope, and two rows of the features map.

**The ninth instance of the shape** (34, 35, 37, 38, 42, 44, 46, 47) and the least excusable: defect 46
was the same failure eight commits earlier, its fix was a `verify-docs` check, and the lesson written
down then — *"worth repeating after any deploy that changes topology"* — was scoped to deploys when
the actual trigger is **any status changing at all**. Writing a status in one place and reading it in
another is the whole mechanism, and knowing that did not stop me doing it.

`check_operations_inventory` catches a missing Worker because a Worker is a file on disk. Nothing
mechanical can catch "this row describes last week", which is what makes it recur. The one honest
mitigation is a habit rather than a check: **when a commit changes what is true, grep the repository
for the old claim before writing the new one** — the sweep takes about four minutes and has now found
something every single time it has been run.

**48. A tunnel that ended by itself was never removed from the desktop app's registry.** Only
`stop_tunnel` and the quit-time drain ever shrank it, so a lease expiring — or every connection
giving up — left the `Tunnel` in the map for the life of the process. `list_tunnels` reported a
tunnel that was gone, a reloaded window seeded a row for it, and the handle was retained.

The pump was already watching for exactly the event that says so: `Stopped` is always the last one,
and it arrives whether the user asked or the tunnel ended on its own. It just did not act on it.

**Removing by name would have been the wrong fix**, and the wrong fix here is worse than the bug. A
dead tunnel's pump wakes up to clean up, and by then the same subdomain may belong to a *new* tunnel
— so a plain `remove` evicts the live one on the dead one's behalf, and the app shows nothing while
a tunnel is still serving with nothing able to stop it. Entries now carry a monotonic id and removal
is `remove_if(subdomain, id)`: "remove this tunnel", not "remove whatever is called that". Both
directions are tested.

**Two smaller ones in the same sweep**, both from reading three commits of fast UI work rather than
from a failure:

- **The Copy button failed silently.** `navigator.clipboard` needs a secure context, and a Tauri app
  is served from a custom protocol whose treatment differs across WKWebView, WebView2 and WebKitGTK.
  Unhandled, the promise rejects and the most-used control on the card does nothing at all. It now
  says so. `@tauri-apps/plugin-clipboard-manager` is the real fix and needs a running window to
  evaluate. Its reset timer also leaked into an unmounted component, which a stopped tunnel makes
  reachable — the card unmounts well inside the 1.4-second window.
- **`onStarted` also fired on Cancel.** A prop name that lies is the kind a later reader believes
  when hanging a toast or an analytics call off it. It is `onDone`.

**Found by rereading my own recent code rather than by a test failing**, which is the only way this
set was reachable: none of it is visible without a running window, and the app has no browser tier.

**47. `apps/desktop`'s rule 4 told everyone to add a capability entry for every command, and Tauri
does not work that way.** It read: *"Every new command needs a capability entry in
`src-tauri/capabilities/default.json`, or it is denied at runtime with a confusing error."* Tauri v2's
ACL gates **plugin and `core:` permissions**; a command registered in `generate_handler!` is invocable
without an entry.

The disproof was sitting in the repository the whole time. `health` has never had an entry, appears in
no capability and in none of the generated ACL manifests under `src-tauri/gen/schemas/`, and the
scaffold's whole purpose is that its IPC round-trip works — three files say so. A rule and a working
counterexample coexisted for as long as the scaffold has.

**The cost of believing it is worse than the cost of ignoring it**, which is why this is a defect and
not a nitpick: there is no `app:allow-start-tunnel` permission to add, so following the rule means
inventing one, and an unknown permission fails the build with an error about the ACL rather than about
the invented name. The rule would have sent the next person debugging the wrong layer.

Found by trying to obey it — writing three commands and going to add their entries. That is the only
way this class gets caught: a rule about something that does not exist reads exactly like a rule about
something that does, right up until you go looking for the thing.

**Eighth instance of the shape** (34, 35, 37, 38, 42, 44, 46), and the second in two days whose
disproof was one `grep` away. What is different here is that the claim was about a *third party's*
behaviour rather than about this repository's own work — which makes it the one kind `verify-docs`
will never catch, since nothing in the tree contradicts it.

**46. Eight places said federation was not deployed, on a deployment that had been federated and
serving for a day — and the operations runbook named the wrong Worker as the front door.** The root
`CLAUDE.md`, `docs/ARCHITECTURE.md`, `docs/API.md`, `apps/registry/CLAUDE.md` and three separate lines
of this file all said some form of "written and not deployed". `GET /v1/nodes` had been listing node #1
as `up` throughout, and this document's own Phase 5 checklist said `[x] **Deployed to staging**,
2026-08-07` eight lines above a table row saying nothing was.

`docs/API.md`'s line is the one worth keeping as an exhibit. It read: *"The gateway and the registry are
**written and not deployed**. This said 'design, not implemented' for two phases after it stopped being
true."* A sentence apologising for having been stale, while being stale. The status line there now names
dates rather than a stage, because a date cannot quietly stop being true.

**The runbook was the part that mattered.** `docs/OPERATIONS.md`'s inventory — the table someone reads
during an incident — listed two Workers where there are four, and attributed `api.nport.link` to
`nport-node`. Under ADR-0049 the node has **no route at all**; the hostname is the gateway's. Somebody
debugging a reported outage would have gone looking for a Worker that cannot be curled, and the
Durable Object row named two classes where four exist across two Workers. Its *Secrets* section was
correct and even cites ADR-0049 by name, which is how the inventory survived: the file had been
half-updated, and the updated half made it look done.

**The seventh instance of the shape** (34, 35, 37, 38, 42, 44), and the first where the false claim was
about *this repository's own running infrastructure* rather than about code. That makes it the cheapest
of all of them to have checked — one `curl` answered it — and it survived a day anyway, because nothing
routine re-reads a status line. Found by grepping every `Status:` heading in the repo and checking each
against the live deployment, which took about four minutes and is worth repeating after any deploy that
changes topology.

**45. A rate-limit test could be split across two counting windows and prove nothing, and it took two
CI workflows disagreeing about the same commit to show it.** `dispatch.test.ts` sent up to 90 requests
from one source against a limit of 60 and asserted a 429 arrived. Cloudflare's limiter counts in a
**fixed window aligned to the wall clock**, not a sliding one, so a loop that straddles a boundary has
its requests split — 40 in one window, 50 in the next — and neither side reaches the ceiling. The
assertion then fails having demonstrated nothing about the limiter.

Rare by construction: it needs a boundary to land inside a loop that takes about four seconds, and then
to land in the middle third of it. That is why it survived. The run that caught it was **green on `CI`
and red on `Deploy staging` for the same commit**, which is the only signature this class of fault has —
a test that fails for a reason unrelated to the code cannot be distinguished from one that found
something, except by noticing the same code passed elsewhere.

The bound is now `2 × limit + 1`, which one boundary cannot defeat: two counts summing to more than
twice the limit cannot both be under it. And the limit is **read from `wrangler.jsonc`** by
`vitest.config.ts` and injected as a test-only binding, rather than written into the test. A copy
would fail silently in the more dangerous direction — raise the limit to 200 and a loop of 121 stops
tripping, so the test goes green *by never exercising the thing it names*.

**It is self-validating in the right direction**, which is worth more than the comment explaining it:
if the injected binding ever goes missing the bound becomes `NaN`, the loop runs zero times, and the
test fails. A test whose scaffolding breaks loudly is the only kind worth deriving a number for.

`docs/TESTING.md` already argues that a flaky test is worse than no test — made about a Playwright spec
that raced React's float management. This is the same argument in the backend tier, and the same fix:
find the nondeterminism and remove it, rather than widening a margin until it stops being noticed.

**44. The deploy pipeline's only check on the site was `curl /`, which is green for the one failure the
site has actually had.** ADR-0048 exists because all 33 `/errors/<slug>` pages 404ed *from the Worker*
while `next build` prerendered every one and the unit tests passed. `pnpm test:e2e` was the answer, and
it is a good one — but it runs against a `preview` on localhost. The `verify` job, which is the only
thing that looks at the deployed artifact on the hostname users type, asked for the home page and
nothing else. The home page is the route least likely to be missing, which is precisely why it proves
the least.

`scripts/verify-site.mjs` replaces it: every error slug **read from `schema/errors.json`** rather than
listed, `/docs/cli` (which also proves `schema/cli.json` survived the build), `/sitemap.xml`, and one
slug that must **404**. That last one is the check that gives the other 36 their meaning — a Worker
misrouted to serve a single fallback document answers 200 for every path in a list of paths that are
all supposed to exist, so a suite with no negative case proves only that something is listening.

Verified in both directions before being trusted, because a check that has never gone red is a check
nobody has tested: 37/37 against deployed staging, and 35 failures against `example.com`, whose home
page is a 200 and whose everything-else is not.

**Reading the slug list rather than writing it** is the point of contact with defects 34, 35, 37, 38 and
42. A hardcoded list of 33 paths in a workflow would have been the sixth instance of the same shape on
the day someone renamed a code.

**Found by asking what a green check actually proved**, while confirming G2c's deploy criterion — not by
a failure. The staging site was and is entirely healthy; the gap was in what would have been noticed if
it were not.

**43. `pnpm dev` brought up a registry that answered `INTERNAL` to everything, and the whole gate was
green.** `apps/registry` had no `.dev.vars.example` and was not in the preflight's list, so `POW_SECRET`
was unset: `/v1/health` answered 200 and every `/v1/nodes` request failed with a logged `INTERNAL`. The
gap predates the gateway — the registry was not in the dev stack until it was given a port — which is
also why nothing noticed.

**Found by running `pnpm dev`, which nothing else does.** `pnpm smoke` boots gateway and node on its own
ports and never starts a registry, so no tier covered the dev stack. That is exactly the hazard
`apps/node/CLAUDE.md` records about `src/cloudflare/dev-fake.ts` — a change that breaks `pnpm dev` for
everyone while `pnpm test` stays green — one directory over and with nobody watching for it.

**A second finding from the same session, and it cost more time than the first.** Each `wrangler dev`
binds a devtools inspector port as well as its service port, and those were pinned when the three Workers
were given fixed ports. `workerd` outlives the `wrangler` wrapper that spawns it, so a killed dev session
leaks one holding both. The preflight checked only service ports — so it reported every port free and
wrangler then died with `Address already in use (127.0.0.1:9227)`, naming a port nothing had mentioned.
It now checks both and names the leaked one, with the `pkill` that clears it.

**42. Two files said `apps/desktop/src/generated/bindings.ts` was generated. Nothing generates it, and
it does not exist.** `apps/desktop/CLAUDE.md` rule 3 stated it as fact and its command block said
`pnpm codegen` regenerates it; `docs/conventions/typescript.md` listed it among the files carrying a
`@generated` banner that must never be hand-edited. In fact `tauri-specta` is not a dependency of
anything, `apps/desktop` has no `codegen` script, so `pnpm codegen` does not touch that app at all.

**Two other references to the same file were already honest**, and the contrast is the useful part:
`src/ipc/health.ts` says "from Phase 4 these are typed by … Until that exists the shape is hand-typed
here", and `src-tauri/src/lib.rs` says "From Phase 4". Same file, same absence, four mentions, two of
them true — which is exactly why this class of error survives review. Corrected to the future tense the
honest two already used.

**The fifth instance of one shape**, after defects 34, 35, 37 and 38: a document asserting work that
lives somewhere else in the pipeline. What is new is that this one was found *mechanically*.

**Closed 2026-08-12 the other way: the file will never exist** (ADR-0056). Correcting the tense bought
time rather than an answer, and the answer turned out to be that `tauri-specta` has no stable Tauri v2
release — every v2 version is a release candidate, from `2.0.0-rc.20` in 2024 to `2.0.0-rc.25` in May
2026 — and that its derives would land in `crates/contract`, which is generated, and `crates/core`,
which `apps/cli` shares. Six references withdrawn, and `src/ipc/commands.test.ts` now fails if Rust
and TypeScript name different commands, which is the half of a generator that was actually load-bearing
here.

**`check_source_references` closes the half of that gap which is checkable.** `verify-docs` already
checked the paths in `CLAUDE.md` layout blocks; nothing checked the several hundred references inside
`.ts`, `.mjs`, `.rs` and `.tf` comments, which is where most of this repository's cross-file reasoning
lives. It would have earned its keep during the `apps/api` → `apps/node` rename — ninety files changed
by substitution, and a missed comment reference would have pointed at nothing with every test green.

It is **deliberately weaker than the layout check**, and that is what makes it usable where three earlier
prose sweeps were rejected. A comment names files three ways: fully qualified, relative to itself, and
*generically* — "an app's `wrangler.jsonc`" refers to no single file and cannot be resolved. So the
assertion is only that something by that name exists somewhere. That still catches the failure worth
catching and has no false positives to argue about. Twenty-one findings on the first run reduced to two
real ones after the extraction learned what the layout checker already knew: skip git revisions, home
paths, Windows examples and bare extensions. Planned files are an explicit four-entry list, each with its
reason, because prose has nowhere to put the parenthesis marker a layout block uses.

**What it still cannot do** is check a *capability*. Nothing mechanical would have caught "`pnpm codegen`
regenerates this" — only that the file named did not exist. Defect 38's core claim and this one's second
half remain the kind of thing a person has to notice.

**41. The node stops registering, and nothing said so.** Staging's `GET /v1/nodes` showed
`nport-online-1` as `down` while its own `GET /v1/meta` answered normally — the registry ageing an
entry the node had stopped renewing, with the node itself serving fine. Measured rather than guessed:
`lastSeenAt` advanced twice in an hour where the `*/5` cron allows twelve, and a fifteen-minute watch
after a manual registration saw three ticks pass with no update while the *registry's* sweep on the
same schedule ran on time. So the cron fires and the registration fails.

Reproduced from the other side: the same code, same node id, same proof, run from a laptop against the
live staging registry, registered first time. What differs is that on a **master deployment all three
of the cron's subrequests are same-zone** — `PUBLIC_URL` and `REGISTRY_URL` are both the gateway's
hostname, so the node's self-check and its two registry calls leave the Worker and re-enter its own
zone. A node-only deployment points `REGISTRY_URL` at somebody else's gateway and has no such loop.
`register.ts` asserted that this "is a real request through the edge, not a loopback"; that claim is
what is now in doubt.

**Measured over 90 minutes: 4 registrations where a `*/5` cron allows about 18.** Gaps of 15, 40, 10
and 5 minutes. With `NODE_DOWN_AFTER_SECONDS` at 600 that leaves node #1 listed as `down` more than half
the time, so a discovering client would skip it — which is why this blocked G5 rather than being
cosmetic. **Superseded**: the traffic-driven heartbeat below covers the node a failover test actually
exercises, and the Phase 5 checklist records what is left. Kept because the measurement is still the
evidence for how unreliable the cron is.

**One hypothesis is dead.** Warmth is irrelevant: sixteen minutes keeping the node's isolate warm across
three ticks produced nothing.

**The self-check was not the cause.** Making it non-fatal on silence was deployed at 13:04 and the next
33 minutes — six ticks — produced no registration at all. That change stands on its own merits and is
kept; it simply was not this.

**Two candidates remain, and they cannot be separated from outside:**

1. **The cron fires irregularly.** Cloudflare may drop scheduled events, and nothing here has actually
   measured the node's tick rate — only the intervals between *successful* registrations.
2. **The two registry calls fail on the loopback.** On a master deployment `REGISTRY_URL` is the
   gateway's own hostname, so fetching a challenge and posting a registration both leave the Worker and
   re-enter the same zone.

**A correction worth keeping, because it is the kind of mistake that reads as evidence.** An earlier
note here claimed the gaps being multiples of five "confirms the cron fires reliably". It does not: it
shows only that registrations *land on* tick boundaries, which is equally true if most ticks never
happen. Candidate 1 was never ruled out, and saying it had been would have sent the next person
straight past it.

**CI carries a named allowance for it, `NPORT_KNOWN_STALE_NODE=41` in `deploy.yml`.** The staleness check
in `verify-deployment.mjs` caught this on the first deploy after it landed — 2028 s stale, registry
`down`, `/v1/meta` answering — and would then have failed *every* push, skipping the `smoke` job behind
it and teaching everyone to scroll past the five other checks in that job. The allowance downgrades it to
a warning and names the defect; delete the block when this closes.

It deliberately does **not** also fail when the node looks healthy, which was the first attempt.
`legacy-gap.test.ts` can assert its gap is still open because `/` is either routed or not — a stable
fact. This fault is intermittent, so a two-directional tripwire would go red on whichever side of a cron
tick the check happened to land, at random. **A self-removing tripwire needs a stable state to trip on.**

**Answered by `wrangler tail`, 2026-08-08: the cron is the fault.** Four consecutive invocations, five
minutes apart, every one logging `reconciliation complete` and `node registered` with no exception. So
registration works whenever it is invoked — which kills the loopback theory outright, and with it the
`GATEWAY` service binding that was the candidate fix. Good reason not to have built it on an unconfirmed
cause.

What is left is that Cloudflare cron triggers are **best-effort**, and staging went roughly two hours
without one. That is not a bug to fix in `register.ts`; it is a design that hung a ten-minute liveness
window on a single mechanism with no delivery guarantee.

**Fixed by making liveness traffic-driven as well.** `GET /v1/meta` claims a heartbeat from the Durable
Object hop it already makes — no extra subrequest on the node's most-polled route — and re-registers in
`waitUntil` when the last one is over four minutes old. **A node carrying traffic is provably alive**,
which is better evidence than a scheduler tick, and the two triggers are independent: either alone keeps
a node listed. A node with no traffic still depends on the cron, and that is the right way round —
nobody is affected by an idle node slipping out of a directory nobody is reading.

The claim is atomic rather than a plain staleness check, because `/v1/meta` is polled by every client at
startup and all of them would otherwise register at once, each paying for a proof-of-work solve.
Verified locally end to end: three `/v1/meta` calls produced exactly one registration attempt, and the
attempt ran the whole path — self-check, challenge, solve, POST, response parsed. The refusal it came
back with named its reason, which is this morning's logging fix paying for itself the same day.

**Still open:** whether the earlier two-hour silence was Cloudflare dropping invocations or something
about that account. The fix does not depend on the answer, which is why it did not wait for one.

**Measured again 2026-08-08, deliberately with the traffic path cold** — 21 minutes of polling
`/v1/nodes` only, which reaches the registry and never wakes the node. Two registrations where the
cron allows four, with gaps of 298 s and 899 s: one tick landed, three did not, and then one did. So
the cron is not dead and is not reliable, on an account doing nothing else. That is the same shape as
the original 90-minute measurement (4 where 18 were due) and it rules out the isolate having gone cold
from disuse, since the same account had been deploying and serving all day.

One thing the measurement could not settle: the node sat 903 s past its last registration against a
600 s `down` threshold and was still listed `up`, which means the *registry's* sweep did not run in the
roughly four-minute window where it would have demoted it. A four-minute window against a five-minute
schedule is not evidence of a missed tick — it is one sample of a coin that lands the wrong way often
enough. Worth re-measuring deliberately if the directory's `status` field is ever load-bearing.

 `wrangler tail nport-node --env staging`
for six minutes answers it outright: a line every five minutes — `node registered`, or a refusal, or an
unanswered self-check — means the cron fires and candidate 2 is the fault. *Silence* means the cron is
not firing and candidate 1 is. Nothing observable from outside distinguishes them, which is why this
session stops here rather than guessing a third time.

The logging is ready for that tail. Every refusal carries `details.reason` — the difference between
"publish a TXT record" and "somebody else holds your id" — and `register.ts` fetched it and logged only
the code, while the docblock directly above claimed the reason "names which check failed". So a node
that could not register said `403 REGISTRATION_REFUSED` and nothing more. Now the reason and its
sub-detail are logged, the self-check reports its target, elapsed time and whether it timed out, and a
test pins the shape.

**If it turns out to be candidate 2**, the fix is to stop sending a deployment's own registry calls out
through its own front door. The clean route is a `GATEWAY` service binding on `apps/node`, so the
gateway still applies the client gate and sets the source identity while the request never leaves the
account — but it creates a binding cycle (gateway → node, node → gateway) that a fresh account cannot
bootstrap, so it needs deciding rather than assuming. Not built on an unconfirmed cause.

**The empty directory, and what it cost to see.** The first deploy was green everywhere and
`GET /v1/nodes` returned `[]`. Nothing was wrong with any of the three Workers: **nobody had ever
published the `_nport-node` TXT record for `nport.online`.** So the node registered every five minutes,
the registry resolved a name that does not exist, refused `proof-missing`, and `src/register.ts`
swallowed the failure exactly as designed — one log line, no throw, because a node that cannot be
listed must keep serving tunnels.

`docs/SELF_HOSTING.md` called publishing that record "the operator's job", which is right for a third
party and wrong for us: we own the zone in Terraform already, and a manual DNS step is one that gets
forgotten once and then reads as a bug in the registry. `infra/terraform` now creates it, with the
content read out of `apps/node/wrangler.jsonc`'s `NODE_ID` by `scripts/wrangler-var.mjs` — one value,
two consumers, no third home — and two more `deploy:check` rules: Terraform's rendered record must equal
what `nodeProofRecordName`/`nodeProofRecordValue` produce, and every environment must carry a usable
`NODE_ID`.

**Worth stating plainly: swallowing that failure is still right.** The alternative — a node that refuses
to serve because it could not get itself listed — trades a working tunnel for a tidy directory. What was
missing was not an exception; it was a record nothing created, and now something does.

**One thing the deploy left behind, now cleared.** Renaming the Worker did not delete the old one:
`nport-api` stayed on the staging account with its Durable Objects, while Cloudflare reassigned
`api.nport.online` to `nport-gateway` without complaint — so the feared custom-domain collision never
materialised. **Deleted 2026-08-09** on the operator's instruction, after checking the one thing that
made it a decision rather than a deploy step: deletion destroys those DOs, and any tunnel they still
owned would be stranded if nothing else could see it. Nothing is stranded, because
`apps/node/src/reconcile.ts` sweeps the **account's** tunnel list rather than its own records — the
`nport-` prefix is what marks them, both scripts shared one account, and an orphan with no live lease
is exactly what that sweep exists to remove. Verified after: the four remaining Workers are present,
`/v1/health` answers, and `/v1/meta` still crosses the service binding.

**Still not proved: failover.** G5 wants a *second* node on a second account and domain, with a client
moving to it when the first stops mid-run. One node in the directory cannot demonstrate that, and
`crates/core`'s tests cover the logic against two loopback nodes — what is unproved is the real thing.

**Four mechanical checks landed with this step**, each because a claim was made before it was true:

| Check | What it holds | Why it exists |
| --- | --- | --- |
| `checkReachability` | only `apps/gateway` declares `routes`; every Worker that calls `readForwarded` sets `workers_dev: false` | `apps/gateway/src/types.ts` cited this check by name for a day before it existed. It guards the one assumption a stray config line breaks silently |
| per-Worker secrets | each Worker's `REQUIRED_SECRETS` matches what the deploy hands it, **and** the two `POW_SECRET`s come from different resources | it read `apps/node/src/env.ts` alone, so the registry's secret was never checked and a union would have been satisfied by one shared PoW key |
| `MIN_CLIENT_VERSION` parity | the gateway's enforced floor equals the node's published one, per environment | the gateway enforces it and `/v1/meta` reports it. Drift means a client is refused by a floor it was never told about, and no test can see it — both copies live in configs |
| `check_adr_references` | every `ADR-NNNN` cited anywhere exists | ADR-0049 was cited thirteen times across nine files before it was written |

**The rename is done.** `apps/api` → `apps/node`, `@nport/api` → `@nport/node`, `nport-api` →
`nport-node`, the OpenAPI document renamed to match, and `api` removed
from the commit-scope list — 99 files, and no identifier in the tree now calls the node "api". The
hostname `api.nport.link` is unchanged and always was correct: it names the API a client talks to, not
the service behind it. `docs/API.md` and `crates/core/src/api.rs` keep their names for the same reason.

**It costs staging's Durable Object state**, because a Worker's DOs cannot follow it to a new script
name. Staging leases live an hour and the directory has never held a row, so that is nothing — but the
window to do this for free closed the moment production deployed, and this landed before it. Doing it
later would have meant a migration for a naming preference.

**Two things found while building it, neither fixed there.**

**The v2 shim is now unreachable, deliberately.** `apps/node` keeps `POST /` and `DELETE /` from
`routes/legacy.ts` with ~40 passing tests, and the gateway forwards only `/v1/*` — v3 first, backward
compatibility later. Tested-but-unreachable code is the exact shape seven defects here have been
about, so it is stated rather than left to be found: `apps/gateway/test/legacy-gap.test.ts` asserts
the gap and **starts failing the day `/` is routed**, which is why it is a test and not a note.

**`GET /v1/health` is in `packages/contract` now, as a third table.** It had been documented in
`docs/API.md` as a public endpoint, served by all three Workers, and defined by no route table — so
invariant 7 did not hold for it and none of the three conformance tests covered it. Found by TypeScript
rejecting a comparison against a path the `ROUTES` union does not contain.

`SHARED_ROUTES` holds routes **the front door answers itself**. It is a third table rather than an entry
in either of the other two because it belongs to neither: the gateway answers health and forwards it
nowhere, so calling it a node route or a registry route would be a lie about who serves it. Both
generated documents list it, since both name the same host — omitting it from one would describe that
host as not serving a route it serves.

What the three conformance tests now assert, each a different question: the gateway answers every shared
route *itself* and forwards none of them, with the contract's response shape and without a client
version (uptime monitors send no NPort headers); the node and the registry each also mount one, which is
what makes their service bindings probeable. Both halves verified by breaking them — dropping the
gateway's handler fails 4 tests, dropping the node's fails 5.

`crates/core`'s `DEFAULT_REGISTRY` and the user-facing docs follow after. A node registering does not
need the client to have moved, and sequencing them first would delay the only thing that proves any of
this works.

**`registry.nport.online` is retired**, not aliased. It has never resolved, so nothing depends on it.

**Why not deploy the two-hostname design first and migrate later.** It was written and tested but never
deployed, so there was no user of it, no data in it and no compatibility to keep — the cheapest moment
this design will ever have to change shape. Deploying it first would have bought a migration.

**Why after G2.** Nothing is deployed and the Cloudflare API paths have never met the live API. Federating an unproven provisioning path multiplies one unknown by N. Waiting costs nothing: the instance that closes G2 becomes node #1 and keeps serving `*.nport.link`.

**The registry is advisory.** The client caches the list, so a registry that is down does not stop a tunnel being created. That is what allows a single directory without a single point of failure, and it is the property to protect if this design is ever revised.

**Gate G5.** Two nodes on two Cloudflare accounts and two domains, both listed; a client discovers, picks, provisions, and fails over to the second when the first is stopped mid-run.

## Phase 6 — v2 sunset 🟡

Re-planned by the owner on 2026-12-04: v3 ships and v2 stops on the same day, 2026-12-18. nport 2.2.0 announces the date to v2 users, and from the v3 cut-over the gateway answers every v2 call with an upgrade line. Then `npm deprecate nport@"<3"`, and the node's unreachable shim is removed.

Dates and the exact sequence live in `docs/RELEASE.md` § v2 sunset; the queue is `docs/TASKS.md` § Track Z.

## Ordering constraints

- **Phase 1 precedes everything.** An unproven data plane invalidates the CLI and desktop designs.
- **Phase 1.5 precedes Phase 2.** Without a frozen contract the tracks collide. ✅ closed
- **Phase 4 follows Phase 3.** The desktop app needs a stable `core`.
- **G2 precedes 2c.** ✅ closed. 2a, 2b, and 2c *can* run in parallel once the contract is frozen, and for a while they did. They no longer do: with 2a and 2b both code-complete and nothing deployed, the only work that moved the project was getting a port open, and the site can now be built against a tunnel that demonstrably works rather than one that is only tested.
- **Phase 5 precedes 2c and Phase 4.** ADR-0044. Federation changes `apps/node`'s configuration surface and puts a discovery step in front of the client's entry point, so a site documenting how a client finds a server, and a desktop app whose Nodes screen renders that discovery, are both cheaper to write after it than before. v2 still serves users, so nothing downstream is urgent enough to outweigh writing the contract once.
- **`docs/FEATURES.md` §11 precedes nothing.** It is blocked on an ADR, not on a phase.
- **G2 precedes Phase 5.** ✅ closed. Federating a provisioning path that had never run against the live Cloudflare API would have multiplied one unknown by the number of nodes. It has now run, on three operating systems, so this constraint is satisfied rather than merely waived. Phase 5 touches the contract, `apps/node`, and `crates/core`, none of which the release pipeline owns — so 3 can still run alongside it. **The numbers are a reading order, not a queue.**

## Deferred

Not scheduled. Each needs an ADR to promote. See `docs/ARCHITECTURE.md` §9 for why each is out of scope.

TCP/UDP/ICMP tunnelling (ADR-0020) · custom domains · tunnel password protection · multiple ports per tunnel · CLI traffic inspection · request replay in the desktop inspector · self-hosted control-plane one-click deploy.

**Defending a tunnel against the node that issued it.** From Phase 5 a node runs on someone else's Cloudflare account, and the account that owns the zone can attach a Worker route to the hostname — seeing and modifying full request and response bodies, undetectably from the client. Nothing here defends against that, deliberately: NPort is for development and demos, and the exposure is documented in `README.md`, `docs/ARCHITECTURE.md` §1, and ADR-0031 rather than mitigated. Promoting it would mean some combination of trust tiers with signed node entries, an operator identity, and a client-side consent step — a large surface, and one worth designing properly rather than bolting on. Do not confuse this with the *documentation* of the exposure, which is not deferred and is already written.

**NPort's own page for a dead or unknown tunnel URL, on the Cloudflare Pro plan.** A tunnel whose local app is down already shows the site's `/offline` instead of Cloudflare's 502 (the connector answers 503 with a frame onto it; the edge swaps an origin's 502 body for its own, so 502 does not work). Two cases are left, and neither reaches any code of ours: a tunnel whose client stopped while the lease is alive (Cloudflare `530` / `1033`), and a subdomain no tunnel holds (no DNS record, so the browser shows a DNS error). **Custom Error Rules** cover both — a proxied `*.<zone>` wildcard record plus a rule on `cf.response.error_type in {"1xxx" "5xx"}` serving a ≤10 KB inline frame onto `/offline` — but they are Pro and up, and both zones are Free (checked 2026-12-07; the `nport-ci` token also lacks *Custom Error Rules: Edit*). Tried and ruled out on Free: a wildcard CNAME to the site's custom domain answers 522 rather than reaching the Worker; a `*.<zone>/*` Worker route catches every tunnel's traffic too, which is ADR-0077's reversal. **Waiting on the owner**: Pro when there is budget and enough users to justify it. Issue #74.

Three of those appear in `docs/FEATURES.md` as ordinary backlog items — tunnel password protection as §4's edge basic auth, request replay as §5's **Replay**, and the one-click deploy as §12's own-Cloudflare onboarding. Being drawn in the mockup does not schedule them. **Accounts and monetisation** (§11) belong on this list too, and are the one entry here that contradicts an invariant rather than merely postponing a feature.
