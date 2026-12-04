# Self-hosting

Run your own control plane on your own domain. Clients point at it with `--backend`.

Reasons to: you want your own domain instead of `*.nport.link`; you need tunnels without the public instance's time limit; your organisation cannot send subdomain names to a third party; or you want a private instance with no abuse controls in the way.

**Status: followable.** `apps/node` is feature-complete and deployed (`docs/ROADMAP.md` §2a), so the steps below describe software that exists. What has *not* happened is somebody other than us following them end to end on a fresh account — and every var name and flag on this page was wrong until 2026-08-07 (defect 39), so treat a discrepancy as this page's bug and report it.

## What you get and what you own

Self-hosting replaces **only the control plane**. The data plane is still Cloudflare's edge, so you still get global anycast, TLS, and DDoS protection. NPort's connector talks to Cloudflare directly either way (`docs/ARCHITECTURE.md` §3b).

**This is the only route, and the deployment it produces is private.** There was a shorter one — fork
the repository, set five values, run one workflow — for listing a *public* node in our directory. It is
retired (ADR-0059): the directory is the project owner's alone (ADR-0055), so an automated path for
strangers to join it had nothing left to do. What you get by following this page and setting no
`NPORT_*` values is a private deployment, which is what it was always right for.

**You deploy two Workers, not one** (ADR-0049). `apps/gateway` owns your hostname and applies the cross-cutting concerns; `apps/node` provisions tunnels and has no hostname at all. You do **not** deploy `apps/registry` — that is the public directory, one deployment in the world, and its code never needs to reach your account.

You become responsible for: your Cloudflare bill, your own abuse controls and caps, your API token's security, and keeping the deployment current when the protocol changes (`docs/OPERATIONS.md`).

**Your deployment is a private node, and it stays private by default.** Under ADR-0031 a deployment of gateway + node is a **node**, and nodes may list themselves in a public directory so that any client can discover them. Yours will not: listing requires `REGISTRY_URL`, and leaving it unset — which is what happens if you follow this guide and do nothing extra — means the node never registers, never appears in `GET /v1/nodes`, and is reachable only by someone who knows its URL and passes it with `--backend`. There is no opt-out to remember, because there is no opt-in you did not make.

## Prerequisites

- A domain on Cloudflare with nameservers delegated. A subdomain of an existing zone works — `tunnels.example.com`, with tunnels at `<name>.tunnels.example.com`.
- A Cloudflare account. **The free plan is sufficient to run a node**: Workers, Durable Objects with
  SQLite, and DNS all have free tiers, and NPort's own staging runs entirely on one.
- Node 24, pnpm 10, and `wrangler`.

## Setup

### 1. API token

Create a scoped token with exactly two permissions, both set to **Edit**:

| Permission group | Policy resource |
| --- | --- |
| Cloudflare Tunnel | Entire Account |
| DNS | your zone |

They sit in **different policies**, because a policy's resource selector decides which groups it
offers: an Entire Account policy lists no zone permissions at all. Add the account one, then
**+ Add policy** for the zone. (In the API these are the groups `Cloudflare Tunnel Write` and
`DNS Write` — `Write` is what the `Edit` toggle sets.)

Make it under **Manage Account → Account API Tokens**, not My Profile. An account-owned token
outlives the person who created it and cannot hold a user-scoped permission, and the control plane
never calls a `/user/…` endpoint. The one thing it costs: an account token cannot discover which
account it belongs to, so `CF_ACCOUNT_ID` below is not optional.

**Do not use the Global API Key.** It grants full account control, and unlike v2, v3 does not accept it.

These are the same two permissions this project's own deployment gives the Worker
(`docs/DEPLOYMENT.md` § 2b) — they are the entire Cloudflare surface `apps/node` touches. If one list
changes, the other is wrong. **Only `apps/node` gets the token**; the gateway holds no Cloudflare
credential, which is the point of putting it in front — it terminates every public request and cannot
provision anything.

### 2. Configure and deploy

```bash
git clone https://github.com/tuanngocptn/nport.git
cd nport && corepack enable && pnpm install
```

In `apps/node/wrangler.jsonc`: set `name` to your own Worker name and leave `durable_objects` and
`migrations` untouched. **Do not add `routes`, and leave `workers_dev: false`** — that Worker is meant
to be unreachable except through the gateway, and it trusts the identity the gateway forwards *because*
nothing else can reach it. Give it a hostname and any caller could choose their own source identity and
walk past every per-source cap you have set.

In `apps/gateway/wrangler.jsonc`: set `name`, set `routes` to your hostname, and remove the `REGISTRY`
entry from `services` — you are not running a directory, and a binding to a Worker that does not exist
fails the deploy.

**Deploy the node first.** The gateway's `services` binding must resolve at deploy time.

```bash
cd apps/node
pnpm wrangler deploy          # DO migrations apply on first deploy
pnpm wrangler secret put CF_API_TOKEN
pnpm wrangler secret put CF_ACCOUNT_ID
pnpm wrangler secret put CF_ZONE_ID
pnpm wrangler secret put CF_DOMAIN        # e.g. tunnels.example.com
pnpm wrangler secret put POW_SECRET       # openssl rand -hex 32

cd ../gateway
pnpm wrangler deploy
pnpm wrangler secret put IP_HASH_SECRET   # openssl rand -hex 32
```

`IP_HASH_SECRET` belongs to the gateway and nowhere else: it is the only Worker that sees an address,
and the other two receive the hash.

Verify — the hostname is the gateway's, and health is answered there without reaching the node:

```bash
curl https://api.example.com/v1/health
curl -H "user-agent: nport/3.0.0 (linux; x86_64)" https://api.example.com/v1/meta
```

The second one crosses the service binding, so it is the check that the two Workers are actually wired
together. A 500 with `"code": "INTERNAL"` there and a healthy `/v1/health` means the binding is wrong.

### 3. Point clients at it

Two ways. The flag wins over the file:

```bash
nport 3000 -s myapp --backend https://api.example.com   # one-off
```

```toml
# ~/.nport/config.toml — every key is a default for the matching flag
backend = "https://api.example.com"
```

`NPORT_HOME` moves that file, which is the seam `pnpm smoke` uses.

**There is no `--set-backend` and no `NPORT_BACKEND_URL`.** This page described both for weeks; neither has ever existed (`schema/cli.json` is the generated list of what does). Editing the file is the persistent option, and `crates/cli/src/config.rs` is the authority on its keys — `subdomain`, `backend`, `registry`, `node`, `lang`, `port`, and nothing else. Unknown keys are a hard error rather than a silent ignore, so a typo tells you.

## Tuning

Set these as `vars` in `apps/node/wrangler.jsonc`, except `MIN_CLIENT_VERSION`, which is the gateway's — it applies the version gate. The public instance's values are chosen for a free service shared by strangers; a private instance can be far more relaxed.

| Var | Public default | Notes |
| --- | --- | --- |
| `LEASE_TTL_SECONDS` | `14400` | The lease ceiling — four hours. Raise it freely on a private instance |
| `HEARTBEAT_GRACE_SECONDS` | `120` | How long after a client goes quiet its lease is reaped |
| `MAX_ACTIVE_TUNNELS` | `190` | The **ceiling on** the global cap, not the cap → `503 CAPACITY_EXHAUSTED` |
| `ZONE_RECORD_LIMIT` | `200` | What your Cloudflare plan allows. See below — getting this wrong costs users, not you |
| `MAX_CONCURRENT_PER_SOURCE` | `3` | Per-source cap. Raise for a team instance |
| `MAX_CONCURRENT_PER_NETWORK` | `50` | Cap on everyone behind one ASN together (ADR-0079). Raise it, or a large ISP's users crowd each other out |
| `MAX_CREATES_PER_HOUR_PER_SOURCE` | `20` | |
| `POW_DIFFICULTY_BITS` | `20` | Starting difficulty. **The floor is 1, not 0** — see below |
| `POW_MAX_DIFFICULTY_BITS` | `26` | Ceiling the adaptive difficulty climbs to under load |
| `MIN_CLIENT_VERSION` | `"3.0.0"` | **In `apps/gateway`.** Raising it is how you tell users to upgrade |

**The global cap is `min(MAX_ACTIVE_TUNNELS, ZONE_RECORD_LIMIT − structural records − 10)`, and
`ZONE_RECORD_LIMIT` is the one you have to look up** (ADR-0052). Every active tunnel costs one `CNAME`
in your zone, and a zone's record allowance is a hard Cloudflare limit that the API does not expose:

| Your zone | Records |
| --- | --- |
| Free, created **on or after** 2024-09-01 UTC | **200** |
| Free, created before it | 1,000 |
| Pro, Business, Enterprise | 3,500 |

Check the creation date in the Cloudflare dashboard — it is the difference between ~190 concurrent
tunnels and ~990, and it is not something you can infer. The structural count (everything in the zone
that is *not* a tunnel record — your apex, `www`, `api`, verification records) is measured for you by
the reconciliation cron every five minutes, so you do not have to keep it up to date.

Setting `MAX_ACTIVE_TUNNELS` above what the zone allows does not raise capacity. It replaces a clean
`503 CAPACITY_EXHAUSTED` with a `PROVISION_FAILED` from Cloudflare, on an instance that is still
telling clients it has room. Past ~990 concurrent there is no single-account answer at all: the
account's own limit of 1,000 `cfd_tunnel` objects binds next, and more capacity means another node.

**Proof of work cannot be turned off.** `packages/worker-kit/src/pow.ts` sets `MIN_BITS = 1`, and `issueChallenge` throws a `RangeError` outside `1..32` — so a `0` here does not relax the instance, it makes every provision attempt fail. This page recommended `0` until 2026-08-07. One bit is nearly free to solve, so if what you want is "no meaningful gate", `1` is that; it is not the same as no gate, and the note under **Limits** about protecting a private instance still applies.

**Reserve your own infrastructure hostnames before going live**, and note that this is a code change rather than a var. There is no `RESERVED_EXTRA` — this page named one until 2026-08-07 and nothing ever read it. The list is `RESERVED_SUBDOMAINS` and `RESERVED_PREFIXES` in `packages/contract/src/subdomain.ts`, a build-time constant shared by the Worker and the Rust client (ADR-0045), so adding a name means editing it, running `pnpm codegen && cargo xtask codegen`, and redeploying.

The risk is real and unchanged by the mechanism: the built-in list protects `api`, `www`, `mail` and similar, but it does not know about your zone. If `app.example.com` is your production site and your zone is `example.com`, a tunnel can claim it — the reserved list is the only thing between a user and your DNS.

## Operating it

`docs/OPERATIONS.md` applies to your deployment too — particularly the token rotation procedure, the stuck-lease triage, and the edge-protocol-change playbook.

Two things worth doing early:

- **Enable Workers observability** and alert on `DNS_CONFLICT`, which should be near-zero. It firing means a teardown failed permanently or something outside NPort touched your DNS.
- **Set up the protocol canary** if you depend on this. A Cloudflare edge change breaks your clients exactly as it would break the public instance, and you will not hear about it from us.

## Becoming a public node

Optional, and only if you want strangers' tunnels on your Cloudflare account and your bill. Four vars in `apps/node/wrangler.jsonc` § vars, and one DNS record:

| Var | What it is |
| --- | --- |
| `NODE_ID` | your node's id in the directory: `[a-z0-9-]`, 3–32 characters, stable across deploys |
| `PUBLIC_URL` | where clients reach you — your **gateway's** hostname. **Must be under your `CF_DOMAIN`** |
| `REGISTRY_URL` | the directory. `https://api.nport.link` for the public one |
| `NODE_VERSION` | display-only, and never verified |

Then publish a TXT record proving you control the domain, which is what stands in for an account. **On
a self-hosted node this is yours to create**, in whatever manages your DNS; NPort's own deployments
create it in `infra/terraform` from the same `NODE_ID`, because leaving it manual is a step that gets
forgotten once and then looks like a bug in the registry — which is precisely how staging's first
federated deploy produced an empty directory and no error anywhere:

```text
_nport-node.<your domain>   TXT   "nport-node=<your NODE_ID>"
```

The registry resolves that record and lists you. `PUBLIC_URL` has to be under your domain because that record proves control of the domain and nothing else — a URL outside it would be a listing the proof does not cover.

**The registry never fetches you** (ADR-0049). Your node registers on its own cron, every five minutes, having first fetched its own `PUBLIC_URL/v1/health`. A *refusal* there — an unbound route, a missing DNS record — stops the registration, so a broken deployment ages out of the list. Silence does not: a check that times out has learned nothing about whether your users can reach you, and it registers anyway rather than delisting a node that is serving fine. Coming back is one proof of work on the next tick, from `down` and from delisted alike.

That inverts one thing worth knowing: **if you stop registering, you are gone.** Silence past the registry's `NODE_DOWN_AFTER_SECONDS` shows you as `down` to clients, and past `NODE_DELIST_AFTER_SECONDS` removes the row. There is nothing to deregister with — stopping is how you leave.

**What you are taking on**: strangers create tunnels in your zone, against your caps, on your bill — and `docs/ARCHITECTURE.md` §1 is explicit that a node operator *can* read and modify the traffic passing through the tunnels they issue. Being trusted not to is the whole arrangement. Do not do this on an account that matters to you.

## Adding a second node — the owner's runbook

For the person who owns **both** Cloudflare accounts. This is OPS-3 / gate G5, and it is deliberately
separate from *Becoming a public node* above: that section is written for a stranger deciding whether
to take on other people's traffic, and this one is a checklist for adding capacity to a network you
already run. ADR-0059 deleted the fork-and-workflow path, so every step here is by hand and that is
the intended shape.

**What you need before starting**

| | Why |
| --- | --- |
| A second Cloudflare account | node #2 exists to prove the network spans accounts — the whole point of G5 |
| A domain in that account | a node provisions one DNS record per tunnel in its own zone, and a tunnel's CNAME routes only inside the account that owns the tunnel (ADR-0031) |
| An API token from *that* account | scoped exactly as § 1 above describes, created inside account #2 |

**The steps**

1. **Register the zone** in account #2 and let it go active. Nothing below works while it is pending.
2. **Choose a `node_id`** — `[a-z0-9-]`, 3–32 characters, stable forever. Follow the existing
   convention: node #1 on staging is `nport-online-1`, so node #2 on its own domain is
   `<zone-with-dashes>-1`. It is the directory's primary key; renaming it later is a delist and a
   re-register, not a rename.
3. **Terraform the zone**, from `infra/terraform`, with a `terraform.tfvars` carrying account #2's
   `account_id`, its `zone_name`, and that `node_id`. This is what publishes the `_nport-node` TXT
   record proving the zone — the step that is easy to forget and whose absence looks like a registry
   bug rather than a missing record.
4. **Set the four vars** in `apps/node/wrangler.jsonc` for this deployment: `NODE_ID` (equal to the
   Terraform one — `pnpm deploy:check` fails if they drift), `PUBLIC_URL` (the gateway hostname under
   *this* zone), `REGISTRY_URL` (the existing directory — the master deployment's, not a new one), and
   `NODE_VERSION`.
5. **Deploy the two Workers** to account #2 exactly as § 2 does for the first: gateway, node, and
   **no registry**. The registry is master-deployments-only (`apps/registry/CLAUDE.md`) — a second one
   would be a second directory, which is the opposite of federation.
6. **Wait one cron tick** (five minutes). The node registers itself; the registry never fetches it.
7. **Verify from the outside**, not from the dashboard: `curl https://<registry>/v1/nodes` should list
   both ids. If node #2 is absent, the order to check is TXT record → `PUBLIC_URL/v1/health` answering
   → the id matching in both places.

**Then prove it is a real second node, which listing is not.** G5 is about failover, so the check that
matters is that a client discovers node #2 through the directory and tunnels through it while node #1
is up — and then that it still works when node #1 refuses. `crates/core/src/discovery.rs` decides
that: a node saying *it* cannot serve is a reason to move on, a node saying *you* may not is not
(`crates/CLAUDE.md` rule 10). A second node that only ever receives traffic when the first is dead has
not been tested for the case that actually happens.

## Limits

- **One zone per deployment.** Multi-tenant hosting across zones is not supported.
- No web UI. The site is marketing and docs, not a dashboard (ADR-0007).
- No accounts, so a private instance is protected by obscurity of the backend URL, not by authentication. **Anyone who learns the URL can create tunnels in your zone.** Proof of work does not change that — it prices bulk abuse, and at any difficulty a single determined caller gets through. Put Cloudflare Access in front of it if that matters.
- The DO migration path is forward-only (`docs/RELEASE.md`). Deploy upgrades in order; do not skip major versions.

## Upgrading

```bash
git pull && pnpm install
cd apps/node && pnpm wrangler deploy
cd ../gateway && pnpm wrangler deploy
```

Node first, gateway second — the same order as the first deploy, for the same reason.

Read the changelog for `api` and `protocol` scopes first. A `protocol` change may require your users to upgrade their CLI, and raising `MIN_CLIENT_VERSION` is how you tell them.
