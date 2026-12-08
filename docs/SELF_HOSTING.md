# Self-hosting

Run your own control plane on your own domain. Clients point at it with `--backend`.

Reasons to: you want your own domain instead of `*.nport.link`; you need tunnels without the public instance's time limit; your organisation cannot send subdomain names to a third party; or you want a private instance with no abuse controls in the way.

**Status: followable.** `apps/node` is feature-complete and deployed (`docs/ROADMAP.md` §2a), so the steps below describe software that exists. What has *not* happened is somebody other than us following them end to end on a fresh account — and every var name and flag on this page was wrong until 2026-08-07 (defect 39), so treat a discrepancy as this page's bug and report it.

## What you get and what you own

Self-hosting replaces **only the control plane**. The data plane is still Cloudflare's edge, so you still get global anycast, TLS, and DDoS protection. NPort's connector talks to Cloudflare directly either way (`docs/ARCHITECTURE.md` §3b).

**One route, two endings.** Follow § Setup and you have a private node. Add three vars and a TXT
record (§ Becoming a public node) and it is listed in the public directory, which anyone may join by
proving their domain (ADR-0076). The fork-and-workflow shortcut ADR-0059 deleted stays deleted; listing
is those few lines, done by hand.

## How it fits together

```
your node (gateway + node)  ──POST /v1/nodes every 5 min──▶  registry   (the directory)
client  ──GET /v1/nodes──▶  registry                          picks a node from the list
client  ──POST /v1/tunnels, heartbeat, DELETE──▶  your node   directly, never through the registry
visitor ──▶  Cloudflare's edge  ──▶  the client's connector    neither the node nor the registry
```

- **The node announces itself.** Its cron checks its own `PUBLIC_URL/v1/health`, then registers, and
  that registration is also its heartbeat. The registry never fetches a node (ADR-0049).
- **The registry is a directory with a door.** It stores each node's id, URL, version, capacity and
  last-seen time, and admits a node only with a proof of work and the `_nport-node` TXT record on its
  domain. A node that stops registering shows as `down` and then drops off the list.
- **Clients talk to your node directly.** They read the list (and cache it, so a registry outage does
  not stop tunnels), measure up to four nodes, and send every tunnel request to the one they pick.
- **Visitor traffic touches neither.** It goes from Cloudflare's edge to the user's own connector. Your
  node only creates the Cloudflare tunnel and its DNS record, and removes them when the lease ends.

**You deploy two Workers, not one** (ADR-0049), plus an optional third. `apps/gateway` owns your hostname and applies the cross-cutting concerns; `apps/node` provisions tunnels and has no hostname at all; `apps/updater` installs each NPort release over those two (§ Upgrading). You do **not** deploy `apps/registry` — that is the public directory, one deployment in the world, and its code never needs to reach your account.

You become responsible for: your Cloudflare bill, your own abuse controls and caps, your API token's security, and keeping the deployment current when the protocol changes (`docs/OPERATIONS.md`).

**Your deployment is a private node, and it stays private by default.** Under ADR-0031 a deployment of gateway + node is a **node**, and nodes may list themselves in a public directory so that any client can discover them. Yours will not: listing requires `REGISTRY_URL`, and leaving it unset — which is what happens if you follow this guide and do nothing extra — means the node never registers, never appears in `GET /v1/nodes`, and is reachable only by someone who knows its URL and passes it with `--backend`. There is no opt-out to remember, because there is no opt-in you did not make.

## Prerequisites

- A domain on Cloudflare with nameservers delegated, registered there or moved from another registrar. Use the zone itself (`example.com`, tunnels at `<name>.example.com`), not a subdomain of it: Universal SSL covers one level below the zone, so `<name>.tunnels.example.com` gets no certificate unless the zone has Advanced Certificate Manager. `pnpm operator` warns when `domain` is below its zone.
- A Cloudflare account. **The free plan is sufficient to run a node**: Workers, Durable Objects with
  SQLite, and DNS all have free tiers, and NPort's own staging runs entirely on one.
- Node 24, pnpm 10, and `wrangler`.

## Setup

### 1. API token

Create one scoped token with exactly three permissions, all set to **Edit**:

| Permission group | Policy resource |
| --- | --- |
| Cloudflare Tunnel | Entire Account |
| Workers Scripts | Entire Account |
| DNS | your zone |

`pnpm operator` gives it to the node and to the updater (ADR-0112). **Workers Scripts** is the
updater's (ADR-0100, § Upgrading): with it NPort releases run on your account without you doing
anything, and **whoever holds NPort's update key can then run code in your account.** Skip the
updater and leave that permission out. An operator who wants the two apart still can:
`NPORT_NODE_TOKEN` and `NPORT_UPDATER_TOKEN` override `NPORT_TOKEN` for one Worker each.

They sit in **different policies**, because a policy's resource selector decides which groups it
offers: an Entire Account policy lists no zone permissions at all. Add the account one, then
**+ Add policy** for the zone. (In the API these are the groups `Cloudflare Tunnel Write` and
`DNS Write` — `Write` is what the `Edit` toggle sets.)

Make it under **Manage Account → Account API Tokens**, not My Profile. An account-owned token
outlives the person who created it and cannot hold a user-scoped permission, and the control plane
never calls a `/user/…` endpoint. The one thing it costs: an account token cannot discover which
account it belongs to, so `CF_ACCOUNT_ID` below is not optional.

**Do not use the Global API Key.** It grants full account control, and unlike v2, v3 does not accept it.

Tunnel and DNS are the permissions this project's own deployment gives the Worker
(`docs/DEPLOYMENT.md` § 2b). If one list changes, the other is wrong. **Only `apps/node` gets the token**; the gateway holds no Cloudflare
credential, which is the point of putting it in front — it terminates every public request and cannot
provision anything.

### 2. Configure and deploy

```bash
git clone https://github.com/tuanngocptn/nport.git
cd nport && corepack enable && pnpm install
```

**Then one file and one command.** `pnpm operator` does everything below this paragraph for you, with
wrangler and nothing else — no GitHub Actions, no Terraform:

```bash
cp operator.example.toml operator.toml     # domain, account_id, zone_id; public = true to be listed
pnpm --dir apps/node exec wrangler login   # once, as that account
NPORT_TOKEN=… pnpm operator     # the token from § 1
```

It deploys node → gateway → updater from the repo's own `wrangler.jsonc` files re-aimed at your
account, generates `POW_SECRET` and `IP_HASH_SECRET`, publishes the `_nport-node` TXT record when
`public = true`, and waits until `/v1/health` and `/v1/meta` answer. `operator.toml` is gitignored and
is the only file you edit; the configs it produces land in `.wrangler/operator/`. Run it again after a
change; the generated secrets are kept, and the tokens are needed again only to rotate them.
`pnpm operator --dry-run` builds all three Workers and uploads nothing.

**By hand**, which is what that command does and what to read when it fails:

In `apps/node/wrangler.jsonc`: set `name` to your own Worker name and leave `durable_objects` and
`migrations` untouched. **Do not add `routes`, and leave `workers_dev: false`** — that Worker is meant
to be unreachable except through the gateway, and it trusts the identity the gateway forwards *because*
nothing else can reach it. Give it a hostname and any caller could choose their own source identity and
walk past every per-source cap you have set.

In `apps/gateway/wrangler.jsonc`: set `name`, set `routes` to your hostname, and remove the `REGISTRY`
entry from `services` — you are not running a directory, and a binding to a Worker that does not exist
fails the deploy.

**The gateway's hostname is yours to choose** (ADR-0095). It does not have to be `gw.<domain>` —
`tunnel.example.com` works the same, which matters when `gw` is already taken on your zone. It must
be one label directly under the zone, and it is written in two places that must agree: the gateway's
`routes` and the node's `PUBLIC_URL` (`pnpm deploy:check` fails if they do not), plus
`gateway_subdomain` (default `gw`, NPort's own) if you use the Terraform in `infra/`. The node reserves that label, so no user can
claim it as a tunnel. Tunnels themselves are always `*.<your zone>`. The examples below use `gw`.

**Deploy the node first.** The gateway's `services` binding must resolve at deploy time.

```bash
cd apps/node
pnpm wrangler deploy          # DO migrations apply on first deploy
pnpm wrangler secret put CF_API_TOKEN
pnpm wrangler secret put CF_ACCOUNT_ID
pnpm wrangler secret put CF_ZONE_ID
pnpm wrangler secret put CF_DOMAIN        # e.g. example.com, the zone itself
pnpm wrangler secret put POW_SECRET       # openssl rand -hex 32

cd ../gateway
pnpm wrangler deploy
pnpm wrangler secret put IP_HASH_SECRET   # openssl rand -hex 32
```

Then the updater, last, so its first tick finds the other two. It installs the current release over
them straight away, so deploying from `main` or from a tag converges on the same code:

```bash
cd ../updater
pnpm wrangler deploy
pnpm wrangler secret put CF_API_TOKEN     # the same token, with Workers Scripts: Edit
pnpm wrangler secret put CF_ACCOUNT_ID
```

`IP_HASH_SECRET` belongs to the gateway and nowhere else: it is the only Worker that sees an address,
and the node receives the hash.

Verify — the hostname is the gateway's, and health is answered there without reaching the node:

```bash
curl https://gw.example.com/v1/health
curl -H "user-agent: nport/3.0.0 (linux; x86_64)" https://gw.example.com/v1/meta
```

The second one crosses the service binding, so it is the check that the two Workers are actually wired
together. A 500 with `"code": "INTERNAL"` there and a healthy `/v1/health` means the binding is wrong.

### 3. Point clients at it

Two ways. The flag wins over the file:

```bash
nport 3000 -s myapp --backend https://gw.example.com   # one-off
```

```toml
# ~/.nport/config.toml — every key is a default for the matching flag
backend = "https://gw.example.com"
```

`NPORT_HOME` moves that file, which is the seam `pnpm smoke` uses.

**There is no `--set-backend` and no `NPORT_BACKEND_URL`.** This page described both for weeks; neither has ever existed (`schema/cli.json` is the generated list of what does). Editing the file is the persistent option, and `crates/cli/src/config.rs` is the authority on its keys — `subdomain`, `backend`, `registry`, `node`, `lang`, `port`, and nothing else. Unknown keys are a hard error rather than a silent ignore, so a typo tells you.

## Tuning

With `pnpm operator`, set the first three limits in `operator.toml` instead (`tunnel_hours`, `tunnels_per_ip`, `creates_per_hour`): it writes them into the node's `vars` on every deploy, and editing the committed file would conflict with every `git pull`. Left out, they are `0`, `50` and `250`: an operator's server has no time limit and looser caps than the public one, whose values are the table below. Otherwise set these as `vars` in `apps/node/wrangler.jsonc`, except `MIN_CLIENT_VERSION`, which is the gateway's — it applies the version gate. The public instance's values are chosen for a free service shared by strangers; a private instance can be far more relaxed.

| Var | Public default | Notes |
| --- | --- | --- |
| `LEASE_TTL_SECONDS` | `14400` | The lease ceiling — four hours. Raise it freely on a private instance. `0` is no ceiling (ADR-0110); the heartbeat grace still reaps a lease whose client went away |
| `HEARTBEAT_GRACE_SECONDS` | `120` | How long after a client goes quiet its lease is reaped |
| `ZONE_RECORD_LIMIT` | `200` | Fallback only: the node reads the zone's plan every five minutes and uses 200 (Free) or 1000 (paid) |
| `MAX_CONCURRENT_PER_SOURCE` | `3` | Per-source cap. Raise for a team instance |
| `MAX_CREATES_PER_HOUR_PER_SOURCE` | `20` | |
| `POW_DIFFICULTY_BITS` | `20` | Starting difficulty. **The floor is 1, not 0** — see below |
| `POW_MAX_DIFFICULTY_BITS` | `26` | Ceiling the adaptive difficulty climbs to under load |
| `MIN_CLIENT_VERSION` | `"3.0.0"` | **In `apps/gateway`.** Raising it is how you tell users to upgrade |

**The global cap is `record limit − structural records`, with no setting to change it (ADR-0094), and
the record limit comes from your zone's plan** (ADR-0052). Every active tunnel costs one `CNAME` in
your zone, and a zone's record allowance is a hard Cloudflare limit. The reconciliation cron reads the
zone's plan and uses **200 on Free and 1000 on any paid plan** — 1000 rather than Pro's 3,500
because the account's limit of 1,000 tunnels binds first. `ZONE_RECORD_LIMIT` is only used until that
first read, or if it fails. The real allowances, for reference:

| Your zone | Records |
| --- | --- |
| Free, created **on or after** 2024-09-01 UTC | **200** |
| Free, created before it | 1,000 |
| Pro, Business, Enterprise | 3,500 |

A Free zone created before 2024-09-01 is read as 200 too, which costs capacity but never a failed
create. The structural count (everything in the zone
that is *not* a tunnel record — your apex, `www`, `api`, verification records) is measured for you by
the reconciliation cron every five minutes, so you do not have to keep it up to date.

Past ~990 concurrent there is no single-account answer at all: the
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

Optional, and only if you want strangers' tunnels on your Cloudflare account and your bill. With
`pnpm operator` it is `public = true` in `operator.toml`, and the rest of this section is what that
line does. By hand, it is three vars in `apps/node/wrangler.jsonc` § vars, and one DNS record:

| Var | What it is |
| --- | --- |
| `PUBLIC_URL` | where clients reach you — your **gateway's** hostname, any one label under your `CF_DOMAIN`. Must match the gateway's `routes` |
| `REGISTRY_URL` | the directory. `https://gw.nport.link` for the public one, once production is live — until then it answers no `/v1/nodes` |
| `NODE_VERSION` | display-only, and never verified |
| `ABUSE_CONTACT` | optional, never verified (ADR-0104). The server list shows the domain as the name and carries no region (ADR-0111) |
| `NODE_MESSAGE` | optional, never verified (ADR-0114): one line, at most 140 characters, that clients show beside your domain. `message` in `operator.toml` |

`RESERVED_SUBDOMAINS` (comma-separated) works on a private node too: those names are refused on top of
the contract's list, as `SUBDOMAIN_RESERVED`.

Then publish a TXT record proving you control the domain, which is what stands in for an account. **On
a self-hosted node this is yours to create**, in whatever manages your DNS; NPort's own deployments
create it in `infra/terraform`, because leaving it manual is a step that gets
forgotten once and then looks like a bug in the registry — which is precisely how staging's first
federated deploy produced an empty directory and no error anywhere:

```text
_nport-node.<your domain>   TXT   "nport-node=<your node id>"
```

**Your node id is not something you choose**: it is the first 8 hex characters of the SHA-256 of
your domain, like a short commit hash (`nodeIdFor` in `packages/contract/src/node.ts`, ADR-0096).
`nport.link` is `a0635adf`; `printf %s example.com | shasum -a 256 | cut -c1-8` prints yours. The registry refuses any other id for your domain (ADR-0117).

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
2. **Terraform the zone**, from `infra/terraform`, with a `terraform.tfvars` carrying account #2's
   `account_id` and its `zone_name`. The node id comes from the zone name (ADR-0096). This is what publishes the `_nport-node` TXT
   record proving the zone — the step that is easy to forget and whose absence looks like a registry
   bug rather than a missing record.
3. **Set the three vars** in `apps/node/wrangler.jsonc` for this deployment: `PUBLIC_URL` (the gateway hostname under
   *this* zone), `REGISTRY_URL` (the existing directory — the master deployment's, not a new one), and
   `NODE_VERSION`.
4. **Deploy the two Workers** to account #2 exactly as § 2 does for the first: gateway, node, and
   **no registry**. The registry is master-deployments-only (`apps/registry/CLAUDE.md`) — a second one
   would be a second directory, which is the opposite of federation.
5. **Wait one cron tick** (five minutes). The node registers itself; the registry never fetches it.
6. **Verify from the outside**, not from the dashboard: `curl https://<registry>/v1/nodes` should list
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

**The updater does it.** Every five minutes it checks NPort's `node-stable` release. When there is a
newer version, it verifies the signature and uploads the new gateway and node over your two Workers.
Your vars, secrets and Durable Objects stay as they are. It is a Worker of its own, so a release that
broke your node is repaired by the next one, with nothing for you to do. `wrangler tail nport-updater`
says `node updated`, or why it did not update:

| Log line | What to do |
| --- | --- |
| `the API token lacks Workers Scripts: Edit` | Give the token that permission (§ 1) |
| `CF_API_TOKEN and CF_ACCOUNT_ID must be set` | Set both on the updater (§ 2) |
| `scripts are not this node and its gateway` | You renamed the Workers: set `NODE_SCRIPT_NAME` and `GATEWAY_SCRIPT_NAME` in `apps/updater/wrangler.jsonc` § vars |
| `release needs a manual deploy` | The release adds a binding or a Durable Object migration. Upgrade by hand, below |

To stop updates, `pnpm wrangler delete` in `apps/updater`. **The updater never updates itself**, so
a release that changes it says so in its notes and needs `pnpm wrangler deploy` there.

**By hand**, when a release needs it or you run no updater:

```bash
git pull && pnpm install
cd apps/node && pnpm wrangler deploy
cd ../gateway && pnpm wrangler deploy
```

Node first, gateway second — the same order as the first deploy, for the same reason. After that the
updater takes over again.

Read the changelog for `node` and `protocol` scopes first. A `protocol` change may require your users to upgrade their CLI, and raising `MIN_CLIENT_VERSION` is how you tell them.
