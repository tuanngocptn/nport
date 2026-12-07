# NPort — Feature Backlog

Backend and CLI features, grouped by area. Checkboxes are unbuilt unless noted. The site (`apps/web`,
ADR-0081) and the desktop app (`docs/DESKTOP_PORT.md`, `docs/DESKTOP_SPEC.md`) are tracked in their
own files, not here.

**This is an inventory, not a plan.** `docs/ROADMAP.md` assigns every area below to a phase and says
which are blocked and why. Nothing here is scheduled by being listed here.

**Architecture:** a **registry** holds the list of **nodes**. Each node is an independent Cloudflare
account with its own domain and its own quota. The registry never carries traffic and **never fetches a
node**: nodes report themselves on a cron, and the registry ages what it was told, serving the list to
clients, which pick the best node with a free slot. ADR-0031, ADR-0049.

Each deployment is **three Workers behind one hostname** — a `gateway` that owns the route, a `node`
that provisions, and (on the master deployment only) the `registry`. The two behind the gateway have no
hostname of their own. ADR-0049, `docs/ARCHITECTURE.md` §1.

> **Naming.** Older material calls these "control plane" and "relay node"; the repo calls them
> **registry** and **node** (ADR-0031). The rename is not cosmetic, and ADR-0049 finished it: the
> provisioning service is `apps/node`, not `apps/api`, because "api" belonged to the hostname (then
> `api.nport.link`, `gw.nport.link` since ADR-0108), which is the gateway's. `docs/API.md` keeps its "Control-plane API" title, since it
> documents the API a client speaks rather than the service behind it. `relay` is also misleading:
> a node provisions tunnels, it does not relay their traffic.

---

## 1. Registry

- [ ] Node registry: register, deregister, authenticate a node. **Two of the three are answered and the third is refused**: `POST /v1/nodes` registers *and* heartbeats, deregistration is "stop calling" (ADR-0049), and authentication stays out by invariant 1 — proof of work plus a DNS TXT proof stand in for it
- [x] Node self-registration — a new node announces its domain, URL and capacity on a cron, having first confirmed its own public URL answers. **No credentials**: there are none to announce (invariant 1)
- [x] Mark up / degraded / down on an interval — **not by health-checking**. The registry ages each node's own `last_seen_at`: silence past `NODE_DOWN_AFTER_SECONDS` reads as `down` and stays listed, past `NODE_DELIST_AFTER_SECONDS` the row goes. ADR-0049 replaced the probe this line assumed, because a fan-out that grows with the directory bought nothing a heartbeat does not
- [ ] Collect per-node quota (plan tier, capacity, current usage) — **claimed by the node, not probed** (ADR-0049 reverses ADR-0046). Capacity and usage are done, and what the node claims is now *measured* rather than configured: `min(MAX_ACTIVE_TUNNELS, zone record budget)` (ADR-0052). **The plan tier is modelled only where it bites** — `ZONE_RECORD_LIMIT` is the one plan-dependent number that binds concurrency (200 Free / 3,500 Pro), and the node has to be told it because Cloudflare does not expose it. The tier itself is still not a field, and nothing needs it to be
- [ ] Serve the node list to clients, sorted and filterable
- [ ] Latency hints — either client-measured or edge-region derived
- [ ] Node selection policy: fastest with free capacity, with a documented tie-break
- [ ] Failover when the chosen node dies mid-session
- [x] ~~Private nodes — visible only to their owner~~ — **moot** (ADR-0055): every node is the owner's, so there is no second party to hide one from
- [x] ~~Prevent a rogue node from registering and intercepting traffic (signed registration)~~ — **not built** (ADR-0076): admission is the `_nport-node` TXT proof plus proof of work, and ADR-0054's per-node key is not built
- [ ] Never proxy tunnel traffic, and keep the registry cheap. Note it cannot be *stateless*: the node list is mutable shared state and therefore a Durable Object (`apps/registry/CLAUDE.md`)
- [ ] Public status page fed by the same liveness data — which is now `last_seen_at` per node, not a probe result (ADR-0049)

## 2. Node

- [x] Runs against one Cloudflare account — **`apps/node` already is this**, unchanged
- [ ] Reads its own plan and quota
- [ ] Registers with the registry on boot, heartbeats thereafter
- [ ] Reports capacity, usage, version, region
- [x] Provisions and tears down tunnels on request — **built in 2a**
- [x] Owns its subdomain registry and enforces its own cap — **built in 2a**, `Registry` DO
- [ ] Graceful drain — refuse new tunnels, keep existing ones alive
- [x] Self-host packaging, documented — **`docs/SELF_HOSTING.md`**; one-command deploy is Deferred
- [ ] Node operator dashboard or CLI (usage, logs, health)

## 3. Node selection in the client

- [x] Automatic node choice with a manual pin — CLI `--node`
- [x] Full and offline nodes are listed but not chosen, never hidden
- [ ] Real latency measurement from the client, not a static number
- [ ] Re-check all — actually ping each node
- [ ] Remember the last-used node across launches
- [ ] **Decide the URL scheme.** See Open questions

## 4. Core tunnel engine

- [x] Start a tunnel: bind `host:port` → request subdomain → open the tunnel — **built in 2b**
- [x] Stop a tunnel, release the subdomain, tear down the connection — **built in 2b**
- [ ] Enforce the node's quota; block Start when it is full
- [x] 4-hour lifetime, server-owned; auto-cleanup on expiry — **built in 2a**, alarm-driven
- [ ] Countdown timer, persisted so restarts don't lose the clock. Display only — the server owns the clock (invariant 3)
- [x] Reconnect on network change / laptop wake without dropping the subdomain — **built in 2b**
- [x] Detect the local target being down — **built in 2b**, `LOCAL_PORT_CLOSED`, probed *before* provisioning
- [x] Subdomain availability checked against the server, not local state — **built in 2a**
- [x] Random subdomain generator when the field is blank — **built in 2a**, server-side
- [x] Forward to any reachable host — `127.0.0.1`, LAN IPs, container names — **built**: `TunnelConfig::local_host`, `--host`, and the desktop host field (ADR-0093). The target never reaches the API, so it reopened nothing frozen at 1.5
- [ ] Validate host: reject unreachable, warn on public IPs
- [x] WebSocket pass-through — **built in 2b**, and SSE works because `core::exchange` streams
- [ ] Basic auth option (username/password at the edge) — **deferred**: `docs/ARCHITECTURE.md` §9's "tunnel password protection", out of scope for 3.0 until an ADR promotes it

## 5. Request inspector

- [x] Capture every request/response through the tunnel — **built in 2b**, `core::inspector`
- [x] Ring buffer with a cap — **settled: 1000 exchanges, 32 KiB body preview**
- [x] Body size limit before truncation — **32 KiB**, counted beyond that
- [ ] **Replay** — re-issue a captured request against the local target. **Deferred**, and listed as such in `docs/ROADMAP.md`
- [ ] Redact `authorization` and `cookie` in any export
- [ ] **Decide: is the inspector per-tunnel or global?** `core::inspector` is currently one ring per `Tunnel`, so per-tunnel is the cheaper answer and a global view is a merge in whichever client shows it. Multi-node makes this more pressing

## 6. CLI flags and config

- [x] `--node` to pin a node — free as a long flag; no short form, since short flags are scarce
- [x] **`-h <host>` is unavailable** — shipped as `--host`. `-h` is `--help`, asserted by a test, and taking it would break the rule that help answers immediately (`crates/CLAUDE.md` CLI rule 2). Use `--host`, or fold it into the positional as `host:port`
- [x] Read **`~/.nport/config.toml`** — the schema lives in `crates/core` so any client reading the same file cannot drift from the CLI (ADR-0051)
- [x] Custom backend URL — **built**, CLI `--backend` and the config file
- [x] Default node directory (the "Registry URL" setting) — `nport_core::config`
- [ ] **No analytics** — ADR-0015 forbids telemetry

---

## Open questions

1. **URL scheme — and both obvious options may be unbuildable.** A Cloudflare zone lives in
   exactly one account, and a `<tunnel-id>.cfargotunnel.com` CNAME only routes when the record and
   the tunnel are in the same account (ADR-0031). So flat `sub.nport.link` across nodes **cannot
   route**, and per-node `sub.fra.nport.link` requires `fra.nport.link` to be its own zone in that
   node's account — Cloudflare's subdomain setup has historically been Enterprise-gated, and
   universal SSL does not cover a third label. The scheme ADR-0031 chose is **one domain per node**:
   `sub.nport.link`, `sub.nport.dev`, `sub.nport.sh`.
2. ~~**CLI flags**~~ — answered in §6. `-h` is taken by `--help`; use `--host`. `--node` is free.
3. ~~**Inspector scope**~~ — answered in §5. Per-tunnel is what `core::inspector` already does.
4. ~~**Own Cloudflare = own node?**~~ **Answered 2026-08-12 in ADR-0055, and the answer is wider than
   the question: nobody but the owner adds a node.** No client connects an account, and the directory is closed to everyone else. The premise was
   false either way — connecting an account would swap a quota that is not the binding constraint, the
   3 being `MAX_CONCURRENT_PER_SOURCE`, ours and per caller (ADR-0052, question 7 below).
5. ~~**Sponsored cards**~~ — frontend monetisation, removed with the frontend.
6. ~~**Node trust — reopened, and it contradicts §1 and ADR-0031.**~~ **Answered by ADR-0076:
   enrolment stays open, gated by the DNS TXT proof and proof of work**; ADR-0054's per-node key is not
   built. **Disclosing the exposure in the UI remains unbuilt and is not covered by that decision**.
7. ~~**Is the 3 / 25 quota a Cloudflare limit or ours?**~~ **Answered 2026-08-12 — it is ours, and
   "Free = 3, Pro = 25" was never a Cloudflare limit at all.** `MAX_CONCURRENT_PER_SOURCE: 3` is
   NPort's per-caller abuse cap, so adding accounts does not lift it: it is enforced per caller,
   not per account. Cloudflare's real per-account ceilings are **200 DNS records per zone** (Free,
   for a zone created on or after 2024-09-01 UTC — one record per active tunnel) and **1,000
   `cfd_tunnel` objects per account**. The capacity argument for federation stands, but it rests on
   those two numbers rather than on the 3, and the two are five orders of magnitude apart in what
   they mean. See ADR-0052 and defect 56.
