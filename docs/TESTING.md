---
applies_to:
  - "**/*.test.ts"
  - "**/tests/**"
  - crates/protocol/tests/**
---

# Testing

The strategy spans two languages, three runtimes (Node, `workerd`, native), and a live external service. That is why it lives in one document instead of being scattered across five `CLAUDE.md` files.

**Status: implemented for every app and crate.** The site (`apps/web`, ADR-0081) has unit tests in the `Unit (TS)` row and a Playwright tier, `Site (e2e)` below. The desktop app is in this tree again (`docs/DESKTOP_PORT.md`) and its tiers are the three `Desktop` rows below.

## Tiers

| Tier | Where | Runner | Speed | Runs in |
| --- | --- | --- | --- | --- |
| Unit (TS) | `apps/*`, `packages/*` | Vitest | ms | every commit |
| Integration (Workers) | `apps/node/test` | Vitest + `@cloudflare/vitest-pool-workers` | ~s | every commit |
| Integration (Workers) | `apps/registry/test` | same pool | ~s | every commit |
| Integration (Workers) | `apps/gateway/test` | same pool, services stubbed | ~s | every commit |
| Unit (repo scripts) | `scripts/lib/*.test.mjs` | `node --test`, the tail of `pnpm test` (`turbo` only sees workspace packages) | ms | every commit |
| Unit (Rust) | inline `#[cfg(test)]` | `cargo test` | ms | every commit |
| Snapshot (Rust) | `crates/protocol/src`, inline | `cargo test` + `insta` | ms | every commit |
| Property (Rust) | `crates/protocol/src/connect.rs` | `proptest` | ~s | every commit |
| **Golden fixtures** | `crates/protocol/tests/fixtures` | `cargo test` | ms | every commit |
| **Shared corpora** | `packages/contract/fixtures`, `apps/cli/tests/fixtures`, `crates/core/tests/fixtures` | `cargo test` + Vitest, both sides | ms | every commit |
| Desktop (whole app) | `crates/ui/tests/it` | `cargo test` + `egui_kittest`, driven through the AccessKit tree on the `Fake` backend | ~s | every commit |
| Desktop (e2e) | `crates/ui/tests/e2e.rs`, `scripts/desktop-e2e.mjs` | `pnpm desktop:e2e`: the real app against deployed staging (`scripts/desktop-e2e.mjs` names the default and the override), a visitor through a real tunnel | ~1 min | on demand, claims a lease |
| Desktop (staging) | `crates/ui/tests/staging.rs` | `cargo test -p nport-ui --test staging -- --ignored`: a real lease on `gw.nport.online`, three 20-request bursts polled the instant `Started` arrives; every request must be a 200 and the inspector must count each (a 522 is defect 205 come back) | ~20 s | on demand, claims a lease |
| Desktop (screenshots) | `crates/ui/tests/it/shots.rs` | `cargo test -p nport-ui --test it shots -- --ignored`, wgpu, PNGs to read and not to compare | ~25 s | on demand, after a layout change |
| Site (e2e) | `apps/web/e2e` | `pnpm test:e2e`: Playwright against the built site Worker (ADR-0048), live demo included (ADR-0084); visual baselines on Linux, or anywhere with `NPORT_VISUAL=1` | ~1 min | `ci.yml` `web-e2e`, every push |
| Live edge | `crates/protocol/tests/live` | `cargo test -- --ignored` | ~30 s | nightly, releases |
| **Smoke (local stack)** | `scripts/smoke.mjs` | `pnpm smoke` | ~40 s | before a push, after any dev-fake or CLI change |
| Live tunnel (nightly) | `.github/workflows/nightly-tunnel.yml` | real tunnels, 3 OS, plain and over MCP (`pnpm smoke:mcp`) | minutes | nightly 03:20 UTC |
| Smoke (per deploy) | `.github/workflows/deploy.yml`, `Prove a tunnel` | a real tunnel, Linux | minutes | every staging deploy |
| Canary (protocol) | `.github/workflows/protocol-canary.yml` | live handshake | seconds | every 6 h — **Phase 3, not yet written** |

One row still describes what will exist rather than what runs: **`protocol-canary.yml` is not written** (Phase 3). Everything else is real and gated.

**The two rows above are not a duplicate, and they are separate workflows so nobody has to work that out from a comment.** `Prove a tunnel` runs immediately after a staging deploy and asks *can the thing just deployed carry traffic* — the last link in gate → terraform → deploy → verify, and without it a broken deploy would sit undetected until the small hours. `Monitor / nightly tunnel` asks *does the edge still work for installed clients*, on macOS and Windows, which is Gate G2's cross-platform criterion and the half no self-hosted runner can cover; it also pays for `--expiry`, two and a half minutes and an extra create for a property that does not change between commits.

**It was briefly a job inside `ci.yml`, and that was the wrong shape.** CI answers *is this commit good*; this answers *does the edge still work*, on a clock, for a tree nobody just pushed. Folding them made `ci.yml` carry a `schedule:` trigger it had no other use for and forced `if:` guards onto the status jobs so a cron run would not post a verdict about a commit that did not exist — and the job showed up as a permanently grey row on every dispatch, which is nearly all of them.

They overlap by one Linux create a night. That is deliberate: a nightly that answers for all three platforms in one place is worth more than the create it saves by sending somebody to another workflow for a third of the answer. What is **not** affordable is running the 3-OS matrix per push — three creates against the environment's per-source hourly cap, roughly a hundred times a day, would exhaust the cap and start failing for reasons unrelated to any commit. Three runners rather than the six targets the plan named, either way: the other three are cross-compiled and GitHub has no runner to smoke them on.

## What must be which

**Unit** — pure logic: subdomain normalization and validation, the reserved list, PoW verification, version comparison, argument parsing, i18n resolution, error-code mapping. Anything with a decision table belongs here, and these are the tests that will catch the most regressions per second of runtime.

**Every Worker asserts it serves its own contract.** `apps/*/test/conformance.test.ts` reads Hono's registration table and compares it with `ROUTES` or `REGISTRY_ROUTES` from `packages/contract`. Before these existed, the contract was the authority (invariant 7) and the only thing verifying it was the generated OpenAPI — which describes the contract to itself. The registry's challenge path moved in the contract and stayed put in the app with the whole suite green. The gateway's version asks the third question the other two cannot: not whether a Worker implements its table, but whether a request for that table can reach it at all.

**The gateway's services are stubbed rather than bound to the real Workers.** Its `vitest.config.ts` answers `NODE` and `REGISTRY` with handlers that echo the request back, so a test can assert on the headers the gateway *set* — including that it overwrites a forged `x-nport-source-hash`. Binding the real services would test three Workers and answer a different question.

**A test of an internal Worker sends `x-nport-source-hash`, not `cf-connecting-ip`.** That is what arriving through the gateway looks like, and `apps/node` and `apps/registry` both fail closed without it (ADR-0049). `apps/node/test/gateway.ts` and `apps/registry/test/nodes.test.ts`'s `GATEWAY` constant supply it.

This made the per-source tests **more** honest rather than less. They used to send an address and rely on the middleware to hash it, so every concurrency-cap and quota test was silently also a test of the HMAC — and when the hashing moved, two of them started passing for a reason unrelated to their names. The hashing is now tested once end to end at the gateway and unit-tested in `packages/worker-kit/src/ip-hash.test.ts`; the caps are tested against a fixed identity, which is what they are about.

**Coverage that moves must move, not evaporate.** ADR-0049 relocated nine tests out of `apps/node` and deleted four that could no longer mean anything, and each departure left a comment saying where it went and why — including the one with no new home: `POST /` is unreachable behind a gateway that routes only `/v1/*`, so the legacy path's rate-limit test is *stated as missing* rather than quietly dropped. Since v2 was retired the gateway answers `/` itself, so that shim stays unreachable until Z-3 removes it; `apps/gateway/test/v2-retired.test.ts` holds what an old client is told instead.

**Workers integration, not unit** — anything touching Durable Object storage, alarms, or bindings. Mocking a DO proves nothing: the entire lease design rests on single-threaded execution, at-least-once alarms, and storage surviving isolate death. Test the real semantics in `workerd` or don't claim they work.

Specifically must be integration tests: concurrent claims for the same subdomain serialize and the loser gets 409; a saga interrupted mid-flight compensates on alarm; expiry fires at `min(expires_at, last_heartbeat + 120s)`; the reconciliation cursor resumes correctly; an alarm delivered twice does not double-delete.

**Golden fixtures, not snapshots** — every protocol frame. See below.

### The fake Cloudflare API, and why it is not the fake edge this document rejects

`apps/node/test/fake-cloudflare.ts` is a stateful in-memory Cloudflare REST API: it holds tunnels and DNS records in maps, answers lookups from them, and can be told to fail a named operation. `apps/node`'s tests install it by replacing `globalThis.fetch`, which reaches inside a Durable Object because the pool runs the Worker under test in the same isolate as the test file.

This looks like the thing "Deliberately untested" rules out for `crates/protocol` — a hand-built fake that encodes our assumptions and therefore passes exactly when we are wrong. The distinction is what each fake is being asked to prove:

- A fake *edge* would be asserting our reading of an **undocumented wire protocol**. It would agree with us by construction, which is why golden fixtures come from `cloudflared` instead.
- The fake *Cloudflare API* asserts nothing about Cloudflare. It exists so the saga's own state machine can be exercised: that a failed DNS write leaves no tunnel behind, that compensation finds a tunnel by name when it has no ID, that teardown refuses a record it cannot prove it owns. Those are claims about **our** logic, and they need a collaborator that has state, not one that is correct.

What it therefore does **not** prove is that the request shapes are right. That gap is real and recorded in `docs/ROADMAP.md` §2a: the Cloudflare API paths have never run against the live API. A stub returning canned replies would have hidden it just as well while feeling safer.

#### There is a second fake, and it must never be the one under test

`apps/node/src/cloudflare/dev-fake.ts` is a *different* in-memory Cloudflare, for `wrangler dev`. It exists so `pnpm dev` can provision without credentials (`docs/CONTRIBUTING.md`), it has no failure injection, and it lives in `src/` rather than `test/` because it ships in the dev bundle.

The two can collide, and did. `@cloudflare/vitest-pool-workers` reads `apps/node/.dev.vars` alongside `wrangler.jsonc`, so the `FAKE_CLOUDFLARE=1` that every local dev session sets also reached the test isolate — routing the saga through the dev fake and straight past `test/fake-cloudflare.ts`. Thirty-six tests failed, and every one of them pointed at the saga rather than at the configuration.

The fix is the rule: **anything the suite's meaning depends on is set explicitly in `vitest.config.ts`**, never inherited from whatever is on a contributor's machine. `FAKE_CLOUDFLARE` and `MIN_CLIENT_VERSION` are pinned there now for exactly that reason. When a test starts behaving differently on CI than locally, that block is the first place to look.

## Golden byte fixtures

The regression net for `crates/protocol`. Byte-exact captures of real frames, asserted unchanged.

```
crates/protocol/tests/fixtures/
├── README.md                        provenance, capture date, edge colo, redaction
├── connect_request_http.bin         ✅ live edge, 2026-08-03
├── connect_request_websocket.bin    ✅ live edge, 2026-08-03
├── connect_response_200.bin         ⬜ needs cloudflared
├── connect_response_error.bin       ⬜ needs cloudflared
├── register_connection_call.bin     ⬜ needs cloudflared
├── register_connection_return.bin   ⬜ needs a teed control stream
└── control_stream_bootstrap.bin     ⬜ needs cloudflared
```

`tests/golden_fixtures.rs` decodes each one with the real codecs and asserts its structure, and `crates/core`'s `exchange` tests replay the two request fixtures **end to end** into a loopback origin — the same bytes driving the whole proxy rather than only the decoder, which is the closest thing to an integration test that needs no network. Each `.bin` also pairs with an annotated hexdump in `docs/PROTOCOL.md` or the fixtures README, so a human can see what each byte means without a capture tool.

### The two directions have different provenance rules

**Frames the edge sends can be captured by our own client.** A `ConnectRequest` originates at Cloudflare, so recording one as it arrives yields authentic edge bytes — better provenance than capturing cloudflared, which would only be relaying them. `NPORT_FIXTURE_DIR` makes the spike do this, teeing the reader so the recorded extent is by construction the extent the decoder consumed.

**Frames the client sends must come from cloudflared.** `ConnectResponse`, the registration call, and the control-stream bootstrap are ours to emit, so capturing them from our own client would assert only that the code agrees with itself. Our encoders are covered by `insta` snapshots instead, which is a genuinely weaker claim — it catches *our* regressions, not a disagreement with cloudflared.

### Capturing the client → edge direction

Not done yet, and it needs cloudflared installed locally. Two viable harnesses:

1. **A local fake edge, preferred.** `cloudflared --edge 127.0.0.1:7844 --cacert <our-ca.pem>` works because `tlsconfig.CreateTunnelConfig` *replaces* the root pool when `--cacert` is given rather than adding to it — so cloudflared will trust a self-signed edge and talk to us. Record every byte it sends. Fully reproducible and scriptable as an xtask command; the cost is implementing the edge half of the registration RPC.
2. **`SSLKEYLOGFILE` plus Wireshark**, decrypting QUIC and diffing frames against ours. No new code, but manual and unrepeatable in CI.

Neither is a prerequisite for anything downstream: the fixtures protect against future drift, and the frames in question are already verified against the live edge by the fact that registration and proxying work.

### Redaction

The edge stamps the capturing machine's public IP into `Cf-Connecting-Ip` and `X-Forwarded-For`. Fixtures are committed to a public repository, so the capture path overwrites those values **in place and at the same length** before writing — preserving every Cap'n Proto offset while removing the PII. Details and the guard test are in the fixtures README.

### Reviewing a fixture change

A changed fixture means one of: our encoder changed (justify it), the pinned cloudflared commit moved (update `docs/PROTOCOL.md` §1 and re-verify), or **the edge changed** (incident — see `docs/OPERATIONS.md`). Never accept a fixture diff without deciding which of the three it is. Fixtures are CODEOWNER-gated for this reason.

## Enforcement

The policy is not advisory. `.claude/hooks/require-tests.sh` runs as a `Stop` hook and blocks a turn that changed source in an area without touching that area's tests, at per-area granularity. The area-to-tier mapping and the exemption list live in `.claude/skills/testing-policy/SKILL.md`.

It checks that a test artifact changed, which is a proxy for coverage rather than coverage itself. That limit is deliberate — anything stricter produces false positives on renames and module declarations — and it means the hook catches forgetting, not gaming.

## Snapshots

`insta` covers every encoder in `crates/protocol` at a level above raw bytes — the parsed structure, so a refactor that preserves semantics but reorders fields is visible and reviewable.

`cargo insta review` to accept. Never `cargo insta accept --all` on a protocol change; read each one.

## Property tests

`proptest` for anything with a roundtrip or an invariant. **This list was a plan and read as a
description** — `proptest` was a workspace dependency with no call site in any crate while five
documents said the tier ran (defect 142). Every line is now settled — written, covered elsewhere, or
not definable and why:

- ✅ the `ConnectRequest` codec roundtrips — arbitrary `dest` and metadata, repeated keys included,
  through the reader the edge talks to (`crates/protocol/src/connect.rs`)
- ✅ a `dest` carrying any byte that would reframe the request line is refused **wherever it sits**,
  which is the half a fixed-position case set gets wrong
- ✖️ `encode(decode(bytes)) == bytes` from the golden fixtures — **not definable, and that is
  settled** (defect 143). The fixtures are `ConnectRequest`s, a frame only the *edge* sends, so this
  crate ships no encoder for one; the only encoder is a test double, and roundtripping through it
  would assert that the double agrees with the reader. `docs/PROTOCOL.md` § Conformance carries the
  same reasoning
- ✅ `normalize(normalize(s)) == normalize(s)` — idempotence. **It did not hold** (defect 149)
- ✅ a validated subdomain always produces a hostname that parses as a DNS name
- ✅ PoW verification accepts exactly the nonces the solver produces — **covered twice, by examples
  rather than by a generator, and left that way deliberately.** `packages/worker-kit/src/pow.test.ts`
  drives `solveChallenge` into `verifyChallenge` and pins the neighbourhood that matters: bit counting
  rather than hex digits, monotonicity in the difficulty, a difficulty edited down, a foreign secret,
  the last valid millisecond, and malformed input. The cross-language direction — the **Rust** solver
  against the TypeScript verifier, which is the one production runs — is what `pnpm smoke` exercises
  every time it provisions through the real binary. A generator here would add a dependency to
  restate what two mechanisms already assert

**Three rules have a shared corpus.** A pair that agrees only by hand is a pair that drifts while both suites are green — which is not a prediction, it is what happened to the third one. The last two are read only by Rust today; a frontend that parses the same values should read them too:

| Rule | Corpus | Read by |
| --- | --- | --- |
| Subdomain normalization | `packages/contract/fixtures/subdomains.json` | `packages/contract/src/subdomain.test.ts`, `crates/contract/src/subdomain.rs` |
| Language-tag parsing | `crates/cli/tests/fixtures/lang-tags.json` | `apps/cli`'s `Lang::parse` |
| Backend-address parsing | `crates/core/tests/fixtures/backends.json` | `crates/core`'s `Backend::parse` |

The corpus lives beside whichever side is the authority, and **is hand-authored, never generated from either implementation** — a corpus produced by one of them agrees with it by construction, which is trap 1 in `.claude/skills/testing-policy/SKILL.md`.

The subdomain normalizer is the highest-value target: it runs in **both** TypeScript and Rust, and the two must never disagree. Both are driven from `subdomains.json` — so a divergence fails a build rather than producing a hostname the server accepts and the client rejects.

**`backends.json` is the one that proves the paragraph below rather than illustrating it.** Both sides had tests; each had its *own* cases; a padded URL was tested by neither, so Settings accepted `" https://gw.nport.link "`, wrote it to the config, and the CLI refused it — the exact failure UI-12 exists to prevent. It also carries a `saves` column, because the two sides are allowed to differ in one direction: the GUI normalises before storing, and what it stores must itself be in the corpus as something the parser accepts.

**That was aspirational for the whole of Phase 2 and read as done.** This paragraph, `subdomain.ts`'s docblock, and the fixture file's own `$comment` all described two consumers; there was one, because the Rust mirror did not exist (`docs/ROADMAP.md`, defect 34). Two lessons came out of writing it, and they generalise past this file:

- **A shared fixture is only as good as the cases in it.** The mirror passed all nine normalization cases with the trailing-dot strip hoisted out of the suffix loop — a real bug — because the input that distinguishes them lived in the TypeScript *test file* rather than in the shared fixture. Any case that pins a rule both languages implement belongs in the fixture; a case only one suite can see is how the halves drift while both are green.
- **The two must agree on the rejection *reason*, not merely on rejecting.** Every length check runs before the charset check, so the unit a language counts in decides what the user is told. `String.length` counts UTF-16 code units, so the Rust side does too (`wire_length`), and a non-ASCII and an astral case are in the fixture to hold it there.

Adding a case to the fixture is the way to change either side. Add it first, then make both pass.

## Live-edge tests

`#[ignore]` by default so `cargo test` stays hermetic and offline. They need a real Cloudflare tunnel token and outbound UDP 7844.

```bash
NPORT_TEST_BACKEND=https://gw.nport.link cargo test -p nport-protocol -- --ignored
```

They create real tunnels and **must clean up in a `Drop` guard**, not at the end of the happy path — a panic mid-test otherwise leaks a lease until expiry.

**They must ask for a *generated* name, not `smoke-anything`.** This paragraph used to say the opposite, and it was wrong twice over: `smoke-` is a reserved *prefix*, so claiming one is a `403`; and reserving a prefix is what makes reconciliation **skip** it, which is the reverse of "so reconciliation can identify them" — a leaked `smoke-` lease would have been the one thing cleanup never reaped. A generated `nport-<base32>` name is unguessable, recognisably ours, and reapable. ADR-0036.

### Manual live drivers — Phase 1 only

Throwaway harnesses under `crates/protocol/tests/live/` and `examples/`, driven by hand because they need a tunnel and a person watching. None is a test: `cargo test` never runs them, and they all disappear when `crates/core` takes over the connection lifecycle.

```bash
./crates/protocol/tests/live/tunnel.sh builtin ws-spike 180   # provision, serve, delete on exit
cargo run -p nport-protocol --example ws_client -- wss://ws-spike.nport.link/
./crates/protocol/tests/live/pool.sh builtin pool-spike       # 4 connections, 30 min — criterion 4
```

`tunnel.sh` provisions through the live v2 API, runs the spike, and deletes the tunnel from a `trap` so Ctrl+C still cleans up. Pass a port instead of `builtin` to expose a real local server; `builtin` uses the spike's own origin, which serves a fixed body over HTTP and echoes over WebSocket.

`ws_client` is what closes G1 criterion 3: it alternates text and binary messages, asserts each comes back byte-identical, and finishes with one 64 KiB frame — small frames can round-trip perfectly through a pipe that truncates at a read-buffer boundary. `NPORT_WS_RESOLVE=<edge-ip>` bypasses a resolver that negative-cached the record's NXDOMAIN, which macOS does aggressively for a name created seconds ago.

`pool.sh` closes criterion 4, and **its exit code is the verdict** — the `pool` example prints a four-line checklist and fails if any part did not hold, so nobody has to interpret a wall of log. `NPORT_POOL_KILL_EVERY` forces a disconnect on a rotating connection index; that is a *local* close, so it exercises detection, rotation, and re-registration but not the QUIC idle-timeout path, which needs the network to genuinely disappear. Toggle Wi-Fi for that, and say which one you ran when you report a result.

Run a traffic loop alongside it. Four connections staying registered is the criterion, but a connection can be registered and unroutable; a stream of `200`s across the forced disconnects is what proves it wasn't.

**The token reaches these only through the environment.** Never argv — `ps` shows argv to every local user, which is the v2 defect this rewrite exists to remove.

## Smoke tests

There are two, and they answer different questions.

### `pnpm smoke` — the local stack, on demand

**Every CLI it starts gets a throwaway `~/.nport`.** `config::path` reads `NPORT_HOME` before `HOME`, so without one every spawned binary loads the *developer's* config: a `lang` there turns assertions about English output red, and a `backend` there would point the whole run at somebody else's control plane and fail as though the tunnel were broken (`docs/ROADMAP.md`, defect 50). CI has no home directory to leak, so this passed there and failed only on a machine that had used the tool. **The rule is one home per run and no exceptions** — including the checks that write configs on purpose, which take their own inside it.

**Every run uses a fresh source address, and one control is lifted deliberately.** The per-source hourly quota and the ADR-0028 difficulty dial are cumulative, so a harness that reuses an address competes with its own history — repeated runs got slower until a proof-of-work solve took long enough to look like the server crashing. Sources are randomised inside the documentation ranges; the hourly quota is raised for the run because the CLI cannot set `cf-connecting-ip`, so every invocation of the binary arrives as the same source. The *concurrency* cap keeps its real value, because that is the one the IPv6 check asserts.

`scripts/smoke.mjs`. Starts `wrangler dev` and a local origin on ports of its own, then drives the real Worker and the real `nport` binary: proof of work at the deployed difficulty, a claim, the journaled saga, the URL, a graceful Ctrl+C, and the lease gone afterwards. It also re-checks the fixes that only a running stack can prove — the per-source cap over IPv6 (ADR-0033), the oversized-input bound (ADR-0034), and the connector-token fetch (ADR-0032).

**It exists because `pnpm test` covers none of that.** The vitest suite runs in real `workerd`, but it never starts `wrangler dev`, never runs the binary, and never loads `src/cloudflare/dev-fake.ts` — so a change to the dev fake could break `pnpm dev` for everybody with the whole gate green. That nearly happened when the connector token moved to its own endpoint, and the first run of this script found two real defects that eleven review passes had not.

The credential is fake, so the edge refuses registration on purpose: everything up to the lease is real, the QUIC dial genuinely happens, and what gets exercised past that point is the retry ladder and the release. A tunnel that carries traffic needs a deployment.

### `smoke.yml` — the only test that opens a port on the internet

**Written and running.** Nightly at 03:20 UTC, on every staging deploy, and on demand, across macOS, Linux and Windows. It provisions a real lease on the deployed control plane, dials Cloudflare's edge over QUIC, creates a tunnel under a **generated** name, asserts a **byte-exact** response through it, exercises a WebSocket echo, then shuts down gracefully and verifies the lease is gone. It is the mechanism behind Gate G2's cross-platform criterion.

Three runners rather than the six targets the plan named: the other three are cross-compiled and GitHub has no runner to smoke them on. **What remains for Phase 3** is the artifact it installs — today it builds the CLI from source, and once the npm packages, Homebrew tap and Scoop manifest exist it should install the *published* one, which is a different claim and the one users depend on.

v2's smoke test only checked that the process stayed alive for 30 s and that the log contained no error strings. It would have passed while serving nothing. Assert on the response body.

## Protocol canary (Phase 3, not yet written)

`protocol-canary.yml`, every 6 hours: minimal handshake against the live edge, no local server, no HTTP request. Just discovery → QUIC → register → unregister.

On failure it opens or updates **one pinned issue** (never a new issue per run) and notifies. This is the earliest warning for the highest-blast-radius failure in the system — an edge protocol change breaks every installed client at once, and users cannot fix it themselves.

Deliberately narrow: it should fail only when the protocol actually breaks. A flaky canary that people learn to ignore is worse than none.

## Coverage

No numeric threshold — a percentage target drives tests written for the metric. Instead, these must have tests, and a PR touching them without one gets sent back:

- every branch in subdomain validation and normalization
- every state transition and compensation in the provisioning saga
- every error code's status mapping
- every protocol frame encoder and decoder
- argument parsing, including the malformed cases v2 got wrong (`nport -s app 3000`, `-s -l vi`, unknown flags)
- shutdown paths, including double Ctrl+C and shutdown mid-provision

## Deliberately untested

Stated so nobody mistakes a gap for an oversight:

- **Cloudflare's own behaviour.** We test our client against it; we do not test their API.
- **`crates/protocol` against a fake edge.** A hand-built mock edge would encode our *assumptions* about the protocol, so it would pass precisely when we are wrong. Golden fixtures plus live tests instead.

## Running things

```bash
pnpm test                      # all TS
pnpm --filter @nport/node test  # Workers integration only
cargo test                     # all Rust, hermetic
cargo test -p nport-protocol   # protocol only
cargo test -- --ignored        # live edge, needs network + token
cargo insta review             # review snapshot changes
```
