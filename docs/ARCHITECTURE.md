---
applies_to:
  - apps/gateway/src/**
  - apps/node/src/**
  - apps/registry/src/**
  - crates/core/src/**
  - packages/contract/src/**
---

# Architecture

How NPort v3 works. For *why* it is built this way, see `docs/DECISIONS.md`. For the connector wire protocol, see `docs/PROTOCOL.md`.

**Status: staging is live and federated**, and every section here describes code that runs. ADR-0049's
shape — §1's topology and §7's placement of the rate limiter — was deployed on 2026-08-07: three Workers
behind one hostname, and a real client has reached a node through the directory. What §1 still describes
ahead of reality is **more than one node**: there is one, and G5 wants two on two accounts
(`docs/ROADMAP.md` § Backend first).

## 1. System context

```
┌─ developer's machine ────────────┐         ┌─ Cloudflare ──────────────┐
│                                  │         │                           │
│  localhost:3000 ◄── nport CLI ───┼── QUIC ─┼─► edge (7844)             │
│                    or desktop    │         │     │                     │
│                        │         │         │     ├─ Tunnel <uuid>      │
└────────────────────────┼─────────┘         │     └─ DNS CNAME          │
                         │                   │        myapp.nport.link   │
                         │ HTTPS             │                           │
                         └───────────────────┼─► gw.nport.link          │
                                             │     nport-gateway         │
                                             │       │ service binding   │
                                             │       └─► nport-node       │
                                             │           (no hostname)   │
   end user ─── https://myapp.nport.link ────┼─► edge ──► the tunnel     │
                                             └───────────────────────────┘
```

**One hostname per deployment, and one Worker behind it with a route** (ADR-0049). `nport-gateway`
owns `gw.nport.link`, applies the cross-cutting concerns once — client gate, rate limit, request id,
source identity — and dispatches over service bindings. `nport-node` and `nport-registry` declare no
`routes` and set `workers_dev: false`, so a request can reach them only through the binding.

| Actor | Trust | Notes |
| --- | --- | --- |
| Developer running the CLI | untrusted | Anonymous. No account exists to authenticate. |
| End user of a tunnel URL | untrusted | Never touches NPort infrastructure; the edge routes them straight to the tunnel. |
| `nport-gateway` | trusted, holds no credential | Terminates every public request — the largest attack surface in a deployment, and deliberately unable to provision anything. |
| `nport-node` (a node) | trusted | Holds the Cloudflare API token. The only component with credentials. Unreachable except through the gateway. |
| `nport-registry` | trusted, holds no credential | The directory. Master deployments only. Unreachable except through the gateway. |
| Cloudflare edge + API | external dependency | Provides TLS, DNS, DDoS protection, and the data plane. |

**The trust boundary that matters:** because there are no accounts, no Worker can authenticate *who* is asking. It can only make claims verifiable and make abuse expensive. Every design decision in §7 follows from that.

**The second trust boundary is a deployment property, not a cryptographic one.** `nport-node` and
`nport-registry` believe the `x-nport-source-hash` header the gateway sets, and their entire reason
for believing it is that nothing else can reach them. A `routes` entry on either would break that
silently: every deploy would still succeed and any caller who found the hostname could adopt any
identity, defeating all three per-source controls at once. `checkReachability` in
`scripts/deploy-check.mjs` fails the deploy instead.

**No byte of tunnel traffic transits a Worker of ours.** Bodies flow edge → connector → localhost; `apps/gateway`, `apps/node` and `apps/registry` are never in the request path, and provisioning and reaping are the whole of their involvement. The connector is the only data plane — a Worker relay built to lift the per-zone ceiling was removed by ADR-0077.

**That is not the same as nobody seeing it.** The hostname lives in a Cloudflare zone, Cloudflare terminates TLS there, and the account that owns the zone can attach a Worker route to it — which sees full request and response bodies, and which the tunnel's owner cannot detect. Today that account is ours. From 3.x it may be a third party's (ADR-0031), and the honest statement of the property is therefore: **traffic reaches your machine from the edge of whichever account provisioned the tunnel, and is exposed to whoever runs it.** NPort targets development and demos, which is what makes that acceptable; hardening it is unscheduled in `docs/ROADMAP.md` § Deferred.

### Topology from 3.x — a registry and many nodes

The diagram above is one node. **A Cloudflare zone lives in exactly one account, and a
`<tunnel-id>.cfargotunnel.com` CNAME only routes when the record and the tunnel are in the same
account**, so `*.nport.link` cannot be spread across accounts. Every shard needs its own domain as
well as its own account, which is what forces the shape below (ADR-0031).

```text
   nport CLI ──────────► https://gw.nport.link/v1/nodes   (nport-registry)
   or desktop            the directory, behind the same hostname as node #1
        │
        │ probes a few, picks the fastest with capacity
        │
        ├──► gw.nport.link   node #1, our account   ──► *.nport.link
        ├──► api.nport.dev    node #2, someone else  ──► *.nport.dev
        └──► …                anyone may run one

   each node, on its own cron:  GET  <PUBLIC_URL>/v1/health   (am I reachable?)
                                GET  <registry>/v1/nodes/challenge
                                POST <registry>/v1/nodes        (id, url, domain, capacity)
```

**A node operator deploys two Workers, not three.** `nport-gateway` and `nport-node`; the registry's
code never reaches their account. Role is a deployment, not a configuration flag — a node-only
deployment omits the `REGISTRY` binding, so `/v1/nodes` does not exist there rather than 404ing.

The registry is **advisory, not load-bearing**: the client caches the list, so a registry that is
down costs nothing. Selection is the client's — the registry never assigns a node.

**Liveness is pushed, not polled** (ADR-0049). The registry fetches no node. It records `last_seen_at`
from each registration and ages the list: silence past `NODE_DOWN_AFTER_SECONDS` reads as `down` and
stays listed, silence past `NODE_DELIST_AFTER_SECONDS` deletes the row. A node that stops registering
is presumed gone, which is a stronger claim than a probe could make — a probe proved only that the
registry could reach the node, while a heartbeat proves the node is running, configured, and able to
reach the registry, having first confirmed its own public URL answers.

Enrolment is open and anonymous, gated by proof of work, a DNS TXT proof of domain control, and the
node's own reachability check. There is no shared secret, and therefore **no assurance about who runs
a node** — see the trust note in §1 and § Deferred in `docs/ROADMAP.md`.

## 2. Components

| Component | Responsibility | May talk to |
| --- | --- | --- |
| `crates/protocol` | Connector wire protocol: edge discovery, QUIC/HTTP2 transport, capnp registration, per-stream framing | Cloudflare edge |
| `crates/core` | `TunnelManager`: provision → connect → proxy → teardown. Connection pool, reconnect, local proxy, event stream, optional inspector. **Headless.** | `crates/protocol`, `crates/contract`, a node's public hostname, localhost |
| `apps/cli` | Argument parsing, terminal rendering, config file, i18n, signal handling | `crates/core` |
| `apps/gateway` | **The front door.** Owns the deployment's one route. Client gate, rate limit, request id, source identity, `/v1/health`, the `/` redirect — then dispatch by path prefix. Holds no Cloudflare credential and no storage | `NODE` and `REGISTRY` service bindings |
| `apps/node` | **A node.** Control plane: validate, claim, provision, heartbeat, reap. One Cloudflare account, one zone. No route | Cloudflare API, its own Durable Objects, its own `PUBLIC_URL`, the registry |
| `apps/registry` | **The directory.** Accepts node registrations, ages what it lists, answers `GET /v1/nodes`. Holds no credentials, provisions nothing, and fetches no node (ADR-0031, ADR-0049). No route | a DNS-over-HTTPS resolver |
| `packages/contract` | The API contract: zod schemas, OpenAPI, error registry | — (build-time authority) |

`crates/core` being headless is an invariant, not a preference: the CLI renders the `TunnelEvent` stream to a terminal, a GUI would render it completely differently, and any `println!` in `core` would corrupt a GUI's IPC channel. The frontend is being rebuilt outside this tree.

## 3. Request paths

### 3a. Provisioning

```
CLI                          apps/node                    Cloudflare API
 │                               │                             │
 ├─ probe localhost:3000 ────────┤                             │
 │  (in `core`; both clients)    │                             │
 ├─ GET /v1/challenge ──────────►│                             │
 │◄─ challenge + difficulty ─────┤                             │
 ├─ solve proof-of-work          │                             │
 ├─ POST /v1/tunnels ───────────►│                             │
 │   {subdomain, pow, client}    ├─ normalize + validate       │
 │                               ├─ SubdomainLease DO:         │
 │                               │   idFromName(subdomain)     │
 │                               │   ├─ state must be free     │
 │                               │   ├─ journal CLAIMING       │
 │                               │   ├─ create tunnel ────────►│
 │                               │   ├─ fetch its token ──────►│
 │                               │   ├─ journal TUNNEL_CREATED │
 │                               │   ├─ create CNAME ─────────►│
 │                               │   ├─ journal DNS_CREATED    │
 │                               │   ├─ journal ACTIVE         │
 │                               │   └─ set alarm              │
 │◄─ {url, token, ownerToken, ───┤                             │
 │    expiresAt}                 │                             │
 ├─ connect (docs/PROTOCOL.md) ──┼─────────────────────────────┼─► edge
```

Each saga step is **journaled to Durable Object storage before the side effect it describes**. That ordering is what makes recovery possible: on replay, a journal entry means "this may have happened", so compensation is idempotent and safe to re-run.

### 3b. Inbound request

```
end user → https://myapp.nport.link
  → Cloudflare edge (TLS terminated, DDoS filtered, CNAME → <uuid>.cfargotunnel.com)
  → edge checks the tunnel's ingress rules for this hostname (ADR-0071)
  → edge opens a QUIC stream to the connector, sends ConnectRequest
  → crates/core reconstructs the HTTP request, forwards to localhost:3000
  → response streamed back as ConnectResponse + raw bytes
  → (inspector enabled) a copy of the exchange lands in core::inspector
```

`apps/node` is **not on this path**. Tunnel throughput does not consume Worker CPU, Worker requests, or DO time — only provisioning does. This is what makes a free tier viable.

### 3c. Heartbeat

The connector sends `POST /v1/tunnels/:subdomain/heartbeat` with the `ownerToken` every **30 s**. The DO records `last_heartbeat_at` and re-arms its alarm.

Distinct from the QUIC 1 s keep-alive in `docs/PROTOCOL.md` §12 — that keeps the *edge connection* alive; this keeps the *lease* alive. Both are needed: the edge connection can be healthy while NPort has lost track of the lease, and vice versa.

### 3d. Teardown

On Ctrl+C: stop accepting new exchanges → `unregisterConnection()` on each edge connection → drain in-flight requests within the grace period → `DELETE /v1/tunnels/:subdomain` with the `ownerToken` → DO runs compensations and clears the lease.

Must be idempotent and re-entrant. v2's second Ctrl+C fired a second DELETE; ours must not.

### 3e. Expiry

Each lease's own DO alarm fires at `min(expires_at, last_heartbeat_at + 120s)`. The alarm deletes the DNS record (after the ownership check in §7), deletes the tunnel, and clears the lease.

With `LEASE_TTL_SECONDS = 0` there is no ceiling (ADR-0110): `expires_at` is stored as `Number.MAX_SAFE_INTEGER`, so the `min()` is the heartbeat term alone and the index and quota holds need no special case. The wire says `0`.

**Expiry is per-object and self-driven.** This is the fix for v2's cleanup ceiling: teardown throughput scales with the number of tunnels instead of being capped by one cron invocation's subrequest budget.

### 3f. Reconciliation

A `*/5` cron sweeps for **orphans only** — Cloudflare tunnels or DNS records with no corresponding lease, which can exist if a DO was destroyed or a saga compensation failed permanently. It walks a paginated cursor persisted in the `Registry` DO, so each run resumes where the last stopped: bounded per invocation, unbounded over time.

It is a safety net, not the primary mechanism. If reconciliation is deleting things regularly, something in §3e is broken.

## 4. State model

| State | Lives in | Lifetime | Authority for |
| --- | --- | --- | --- |
| Lease (ownership, timing) | `SubdomainLease` DO, SQLite | until expiry or delete | who owns a subdomain, when it expires |
| Global index, sweep cursor, counters | `Registry` DO (singleton), SQLite | permanent | reconciliation progress, global caps |
| Tunnel + DNS record | Cloudflare | mirrors the lease | actual routing |
| Tunnel token | connector memory only | process lifetime | — |
| `ownerToken` | connector memory; **hash only** server-side | lease lifetime | proof of ownership |
| User config | `~/.nport/config.toml` | user-managed | language, backend URL |

```sql
-- SubdomainLease DO
CREATE TABLE lease (
  subdomain         TEXT PRIMARY KEY,
  tunnel_id         TEXT,
  owner_token_hash  BLOB,      -- SHA-256; the token itself is returned once and never stored
  state             TEXT,      -- FREE | CLAIMING | TUNNEL_CREATED | DNS_CREATED | ACTIVE | RELEASING
  saga_step         TEXT,
  created_at        INTEGER,
  expires_at        INTEGER,
  last_heartbeat_at INTEGER,
  client_version    TEXT,
  ip_hash           BLOB,      -- HMAC(ip, rotating secret); raw IPs are never stored
  legacy            INTEGER    -- created through the v2 shim, and therefore deletable by source hash
);
```

**One DO instance per normalized subdomain**, addressed by `idFromName(subdomain)`. This is the load-bearing choice: a DO is single-threaded, so concurrent claims for the same name serialize by construction and the second one gets a clean 409. No locking protocol, no CAS loop, no race.

`docs/DECISIONS.md` ADR-0011 records why not KV (eventually consistent, no compare-and-set, so it cannot prevent a double-claim) and why not D1 alone (a `UNIQUE` constraint gives atomicity but D1 has no timers, putting expiry back on the cron and reintroducing the throughput ceiling).

## 5. Failure modes

| Failure | Detection | User impact | Recovery |
| --- | --- | --- | --- |
| Saga fails mid-provision | journal + alarm | create returns an error | alarm re-drives compensation; no orphan persists |
| Isolate dies mid-saga | alarm on restart | create appears to hang, then errors | DO storage survives; compensation replays |
| Cloudflare API down | 5xx / timeout | cannot create tunnels | retry with backoff; `503 CAPACITY_EXHAUSTED` after budget |
| Connector loses an edge connection | QUIC idle timeout | brief partial capacity | rotate edge address, re-register that index |
| Connector process killed (SIGKILL) | heartbeat stops | tunnel URL dead within 120 s | alarm reaps the lease |
| DO destroyed | reconciliation | subdomain stuck until sweep | cron finds the orphan and cleans it |
| **Cloudflare changes the connector protocol** | `protocol-canary.yml` within 6 h | **every installed client breaks** | see below |
| Local port not listening | pre-flight probe in `core` | immediate clear error | fail before provisioning anything, in both clients |
| Local port stops listening mid-session | connect refused per request | visitors get a 503 page framing the site's `/offline`, not Cloudflare's 502 | nothing to do; the next request after the app is back goes through |
| Abuse spike | rate limits + global cap | legitimate users see 429/503 | raise PoW difficulty; caps in `docs/OPERATIONS.md` |

**The protocol-change failure mode is unique to v3 and has the largest blast radius in the entire system.** v2 delegated it to `cloudflared`, which auto-updated. We own it now: an edge change breaks every installed binary at once, and users cannot fix it themselves. Three mitigations, in order — the 6-hourly canary so we learn before users do; the HTTP/2 transport as an independent fallback path; and a fast release pipeline so a fix reaches npm/Homebrew/Scoop in hours. `docs/OPERATIONS.md` carries the incident playbook.

## 6. Capacity and cost

Tunnel traffic costs nothing on the Workers side, because it never transits a Worker. What the Workers pay for is provisioning, heartbeats and reaping.

| Resource | Constraint | Consequence |
| --- | --- | --- |
| Worker subrequests | 50 (free) / 1000 (paid) per invocation | Provisioning makes 4 Cloudflare calls, teardown 4, both asserted by test; reconciliation pages deliberately |
| DO alarms | one pending per object | Sufficient — expiry and heartbeat timeout share `min()` |
| DO SQLite | free-plan eligible since Apr 2025 | Storage cost is not a blocker |
| Heartbeats | 1 per tunnel per 30 s | The dominant request cost; tune the interval, not the architecture |
| Cloudflare API rate limits | 1,200 per 5 min per account | 7 calls per tunnel lifecycle, so ~1,700 lifecycles/hour |
| **DNS records per zone** | **200** (Free, zone created ≥ 2024-09-01) / 1,000 (older) / 3,500 (Pro) | **The binding ceiling on concurrency.** One `CNAME` per active tunnel |
| `cfd_tunnel` per account | 1,000 | The next ceiling after the zone. Not liftable by plan |

v2's ~480 teardowns/day ceiling is gone: per-object alarms scale with tunnel count.

**The ceiling is concurrency, not growth, and that distinction is the whole capacity story.** Both
Cloudflare resources are returned on teardown, and teardown happens at
`min(expires_at, last_heartbeat_at + 120s)` — so a slot comes back about two minutes after the client
exits, not after the four-hour lease. Lifetime tunnels are unbounded; simultaneous ones are not.

**Which is why the cap is derived rather than configured** (ADR-0052, ADR-0094). The enforced number
is `record limit − structural`: the record limit comes from the zone's plan (200 Free, 1000 paid),
and the structural record count is measured by the reconciliation cron every five minutes. There is no
configured ceiling — a node always offers all its plan allows. What it *reports* as
`maxActiveTunnels` is the plan's number as-is, 200 or 1000, a few above where it refuses.

Past the account's 1,000 tunnels there is no single-account fix: capacity is added by adding nodes
(§1), each with its own account and domain.

## 7. Security

**No accounts means no identity.** The API cannot know *who* is calling, so it makes claims verifiable and abuse expensive rather than trying to authenticate.

### Ownership without accounts

Create returns a 256-bit `ownerToken`, once. The server stores only `SHA-256(ownerToken)`. Delete, refresh, and heartbeat require it. This closes v2's hole where `DELETE {subdomain, tunnelId}` was accepted from anyone — including for the `api` subdomain itself.

### Never delete a record you cannot prove you own

Before deleting a DNS record, verify it is a `CNAME` whose content is exactly `<expected_tunnel_id>.cfargotunnel.com`. Any mismatch is `409 DNS_CONFLICT` plus a log line for manual review — **never a delete**.

This is an invariant because v2's takeover path was a *deliberate feature*: any anonymous caller could claim a name whose tunnel looked `down`/`degraded`/`inactive`, deleting the incumbent's tunnel and DNS record. A user whose connection merely flapped could lose their subdomain to a stranger. In v3 a lease cannot be taken while `ACTIVE`, and reclaim happens only after alarm-driven teardown completes.

### Abuse controls

| Layer | Where | Mechanism |
| --- | --- | --- |
| Edge | Cloudflare zone | Rate limiting on `gw.nport.link` |
| Per-source | **`apps/gateway`** | Workers rate-limit binding keyed on `HMAC(source, rotating_secret)` + ASN, where `source` is an IPv4 address whole or an IPv6 address narrowed to its 64-bit prefix. **Raw IPs are never stored, and no other Worker ever sees one** — the gateway forwards the hash (ADR-0049) |
| Cost | `apps/node`, `apps/registry` | Stateless proof-of-work on create: a challenge endpoint returns an HMAC'd challenge; the write requires a nonce with N leading zero bits. ~100 ms for one user, prohibitive at scale, invisible in the CLI. The node's difficulty rises per source with recent creates (ADR-0028) and for everyone once the node is past half full (ADR-0079). **The two services sign with different secrets**, so a node's challenge is not redeemable at the registry — which is why the registry's sits at `/v1/nodes/challenge` rather than sharing a path |
| Concurrency | `apps/node` | Per-source cap on simultaneous leases and hourly creates, keyed on the forwarded hash |
| Global | `apps/node` | The zone record budget → `503 CAPACITY_EXHAUSTED`. The budget is measured, not configured (§6, ADR-0052) |
| Browser | all | **No CORS headers at all**, so no web page can drive the API |
| Client | **`apps/gateway`** | Required client identification with a minimum-version gate → `426 CLIENT_TOO_OLD`, applied once in front of both services |

Proof-of-work is the load-bearing control: it is the only one that raises attacker cost without an account or a stored identifier.

**Every per-source layer is only as good as what "a source" means, and over IPv6 the obvious answer is wrong.** Keyed on the full address, the per-source rate limit, the concurrency cap and the hourly quota were all free to bypass: a client is allocated a 64-bit prefix at the very smallest and picks the remaining bits itself, so each request could arrive as a new source at no cost. Identity is therefore keyed on the **prefix** — the part the client does not choose — with IPv4 addresses used whole and IPv4-mapped addresses treated as IPv4 (ADR-0033). Grouping too coarsely puts a few unrelated customers behind one provider's shared prefix on one cap; grouping too finely means there is no cap at all, so the trade-off only runs one way.

The ASN is additional key material and **not** a defence against a distributed attacker: adding it can only split one identity into two, never merge two into one, so hosts spread across one network still key separately. What bounds a botnet is the global cap and proof of work.

**Two per-machine bypasses are closed by ADR-0079.** The zone answers over **IPv4 only**, because an IPv6 client can hold many /64s and each was a fresh source; and an IPv4-mapped IPv6 address keys as the plain IPv4 it carries, so one machine reaching the gateway both ways is one source. A VPN or proxy pool is still a new source per address, and nothing without accounts can change that: "one machine" is not observable, only "one address". There is deliberately **no per-network cap** — it refused real users on a large ISP (ADR-0079, Rejected).

### Reserved subdomains

A real deny list, not v2's single `['api']` entry — infrastructure (`api`, `www`, `mail`, `smtp`, `ns1`, `mx`, `_acme-challenge`, `_dmarc`), product (`app`, `docs`, `blog`, `status`, `cdn`, `admin`, `dashboard`, `staging`), and phishing-prone names (`login`, `signin`, `secure`, `verify`, `account`, `billing`, `paypal`, `wallet`), plus the `smoke-*` and `nport-*` prefixes.

**The list answers two questions, and only one of them is the sweeper's.** "May a stranger claim this?" is `isReserved`, and every entry above says no. "May cleanup delete the record behind this?" is `isProtectedFromCleanup`, and for the two NPort-owned prefixes the answer is **yes** — nobody but us creates a `nport-` or `smoke-` name, so an orphan carrying one is exactly what the sweep is for. Sharing one predicate between both questions meant the sweep skipped every orphaned *generated* name, which is the default naming and therefore most orphans (ADR-0036).

### Subdomain validation

Normalize, then validate. Normalize: trim, NFKC, lowercase, strip a pasted hostname's suffix — **the node's own domain**, from `CF_DOMAIN`, not a hardcoded `.nport.link`: every node serves a different zone (ADR-0031), and a node that normalized against ours refused the URLs it had just handed out (`docs/ROADMAP.md`, defect 36). Validate: `^[a-z0-9]([a-z0-9-]{1,61}[a-z0-9])?$`, 3–63 characters, reject `xn--` and `--` at positions 3–4, reject reserved names and confusable/brand-impersonation patterns.

v2 had **no validation at all** and interpolated the raw value into hostnames and into Cloudflare API query strings unencoded, so `a.b.c`, `*`, and values containing `&` or `#` all passed. Mirror the validator in Rust for instant local feedback, and test both against one shared fixture set so they cannot diverge.

Generated names are `nport-<base32(8 random bytes)>`. v2 used `user-<random 0..9999>` — a 10,000-name space with `Math.random()` and no collision retry, so guessing someone's tunnel URL was trivial.

### Secrets

**`apps/node` holds the only Cloudflare credentials**, and it is the Worker that cannot be reached from outside: `CF_API_TOKEN` (scoped to `Cloudflare Tunnel Write` and `DNS Write`, and nothing else), `CF_ACCOUNT_ID`, `CF_ZONE_ID`, `CF_DOMAIN`, plus its own `POW_SECRET`. The gateway terminates every public request and can provision nothing — which is the point of the split, since it is the largest attack surface in a deployment.

`apps/gateway` holds `IP_HASH_SECRET` and nothing else. `apps/registry` holds a `POW_SECRET` that **must differ from the node's**. Inventory and rotation in `docs/OPERATIONS.md`.

**No secret ships in any client artifact.** v2 shipped its GA4 measurement ID *and API secret* in the published npm bundle.

Upstream errors are never surfaced: raw Cloudflare messages map to `502 UPSTREAM_CLOUDFLARE_ERROR` with a `requestId`, and detail goes only to Workers logs. v2 echoed raw CF error text to unauthenticated callers.

## 8. What changed from v2

The v2 implementation on `main` had twenty defects worth designing against. Grouped by root cause:

- **No storage.** The Cloudflare API *was* the datastore — tunnel name meant ownership, `created_at` was the only timestamp, `status` the only liveness signal. This single choice caused the takeover hole, the create races, the client-side time limit, and the cleanup ceiling. → §4.
- **Errors as strings.** Every failure returned HTTP 500 with the taxonomy encoded as message prefixes (`SUBDOMAIN_IN_USE:`) that the CLI matched with `String.includes`. → `docs/ERRORS.md`, ADR-0018.
- **Non-atomic provisioning.** No rollback when DNS creation failed after tunnel creation; conflict checks swallowed their errors and continued anyway. → §3a.
- **A supervised Go binary.** Health inferred by substring-matching `cloudflared` stderr; the token passed in argv where `ps` could read it; five accreted layers of binary-permission workarounds; no checksum verification on a download pinned to `releases/latest`. → `docs/PROTOCOL.md`.
- **A CLI that fought its user.** No `--help`, no `-p/--port` (positional only, so `nport -s app 3000` silently used port 8080), unknown flags ignored, and a first-run language prompt with no TTY check that ran *before* `--version` and hung CI. → ADR-0019, `crates/CLAUDE.md`.

Full defect-by-defect mapping is in the approved plan; each fix is an explicit requirement in the relevant section above.

## 9. Non-goals

Out of scope for 3.0. Each would need an ADR to reconsider.

- **TCP, UDP, and ICMP tunnelling.** HTTP and WebSocket only. Removes the entire datagram protocol surface (`docs/PROTOCOL.md` §10).
- **Custom domains.** `*.nport.link` only.
- **Accounts, teams, dashboards, reserved-subdomain ownership.** Invariant 1.
- **Tunnel password protection or access policies.**
- **Multiple ports per tunnel.**
- **Traffic inspection in the CLI.** `core::inspector` exists for a GUI, so the CLI stays lean.
