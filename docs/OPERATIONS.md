# Operations

Runbook for the production service. v2 ran for years with no runbook; this is the correction.

**Status: staging is live and the inventory below is real for it.** Production's backend is live on `gw.nport.link` since 2026-12-08 as a rehearsal before the launch (ADR-0108): gateway, node and registry, and the site on `nport.link` since the same day. 3.0.0 is released on every channel but npm (`docs/RELEASE.md` § npm: the first release), so released clients point at it; v2 still answers on `api.nport.link` until the cut-over. Values marked _TBD_ belong to Phase 3 and have no owner yet.

## Inventory

| Resource | Identifier | Managed by |
| --- | --- | --- |
| Cloudflare zone | `nport.link` | dashboard |
| Worker (front door) | `nport-gateway` → `gw.nport.link` | `apps/gateway/wrangler.jsonc` |
| Worker (node) | `nport-node` — **no route**, reached only by the gateway's binding | `apps/node/wrangler.jsonc` |
| Worker (registry) | `nport-registry` — **no route**, reached only by the gateway's binding | `apps/registry/wrangler.jsonc` |
| Worker (updater) | `nport-updater` — **not deployed here**: operators' accounts only, and `nport-updater-canary` in staging (ADR-0100) | `apps/updater/wrangler.jsonc` |
| Worker (site) | `nport-web` → `nport.link`, `www.nport.link`. **The zone's "Block AI bots" and managed robots.txt stay off**: either silently overrides `robots.txt` and hides the site from answer engines | `apps/web/wrangler.jsonc` |
| Durable Objects | `SubdomainLease`, `Registry`, `SourceQuota` (node) · `Directory` (registry) | each app's migrations |
| npm | `nport` + 6 `@tuanngocptn/cli-*` | `release-npm.yml`, called by `release-cli.yml` |
| crates.io | `nport`, `nport-core`, `nport-protocol` | `release-cli.yml` |
| Homebrew tap | `tuanngocptn/homebrew-tap` | `release-cli.yml` |
| Scoop bucket | _TBD_ | `release-cli.yml` |

**Only one Worker has a hostname**, and which one owns `gw.` matters during an incident: it is the **gateway**, not the node. A node with no route cannot be curled, so a symptom reported as "the API is down" is always the gateway or a binding behind it — `GET /v1/health` is answered by the gateway alone and `GET /v1/meta` is the first request that crosses a service binding, which is how you tell those two apart in one command each (ADR-0049).

Unlike v2, every custom domain is declared in `wrangler.jsonc` `routes` with `custom_domain: true` — not configured by hand in the dashboard. The repo is the source of truth.

### Staging

A **separate Cloudflare account** on a separate domain (ADR-0038), so nothing in it can reach the table above.

| Resource | Identifier | Managed by |
| --- | --- | --- |
| Cloudflare account | staging-only, distinct from production | — |
| Cloudflare zone | `nport.online` | added by hand; settings by `infra/terraform` |
| Worker (front door) | `nport-gateway` → `gw.nport.online` | `apps/gateway/wrangler.jsonc` § `env.staging` |
| Worker (node) | `nport-node` — no route | `apps/node/wrangler.jsonc` § `env.staging` |
| Worker (registry) | `nport-registry` — no route | `apps/registry/wrangler.jsonc` § `env.staging` |
| Workers (node canary) | `nport-node-canary`, `nport-gateway-canary`, `nport-updater-canary` — no routes; only the updater holds a real token (ADR-0098, ADR-0100) | `node-canary.yml` `mode=setup` |
| Worker (site) | `nport-web` → `nport.online`, `www.nport.online`; every response says `X-Robots-Tag: noindex` | `apps/web/wrangler.jsonc` § `env.staging`, `apps/web/next.config.ts` |
| Edge rate limit | ruleset on `gw.nport.online` | `infra/terraform` (same config as production) |
| Terraform state | R2 bucket `nport-tfstate`, `terraform.tfstate`, in the staging account | made by hand once; `docs/DEPLOYMENT.md` § State (ADR-0120) |
| Deploy | `deploy.yml`, called by `release.yml` | gate → terraform → workers → verify → smoke (ADR-0080) |
| CI | `ci.yml`, this repository | `docs/CI.md` |

Staging runs a **1-hour lease** and a **16-bit proof-of-work floor** against production's 4 hours and 20 bits: it exists to be exercised, so a forgotten test tunnel expires within the hour and an end-to-end run does not spend seconds per create. `docs/DEPLOYMENT.md` is the one-time setup. The Terraform is one configuration for both environments; only the account and the zone differ, and each account holds its own state.

## Secrets

### Worker runtime (three HMAC keys and one token in Infisical, the rest identifiers — ADR-0043, ADR-0120)

**Which Worker holds which is part of the design, not an accident** (ADR-0049). The gateway terminates
every public request and can provision nothing; the node holds every Cloudflare credential and has no
hostname.

| Secret | Worker | Scope | Rotatable without downtime |
| --- | --- | --- | --- |
| `CF_API_TOKEN` | `nport-node` | `Cloudflare Tunnel Write` + `DNS Write`. **Made by hand** as `nport-worker`, delivered as `WORKER_CF_API_TOKEN` | yes, in the dashboard |
| `CF_ACCOUNT_ID` | `nport-node` | identifier, not a secret, but kept out of the repo | n/a |
| `CF_ZONE_ID` | `nport-node` | identifier | n/a |
| `CF_DOMAIN` | `nport-node` | e.g. `nport.link` | n/a |
| `POW_SECRET` | `nport-node` | HMAC key for tunnel-create challenges | yes, with overlap |
| `POW_SECRET` | `nport-registry` | HMAC key for node-registration challenges. **A different value**, `REGISTRY_POW_SECRET` against the node's `NODE_POW_SECRET` — sharing one would make a node's challenge redeemable at the registry, and `pnpm deploy:check` fails if they ever come from one name | yes, with overlap |
| `IP_HASH_SECRET` | `nport-gateway` | HMAC key for source hashing. **The gateway's alone** — it is the only Worker that ever sees an address | yes, rotating by design |

`CF_API_TOKEN` must be a **scoped, account-owned** token — Manage Account → Account API Tokens, not My Profile (ADR-0043). v2 supported the legacy Global API Key as a fallback, which grants full account control; v3 does not.

The three HMAC keys and `CF_API_TOKEN` are made by hand and kept in Infisical; the other three values are identifiers the deploy already has (`CF_ZONE_ID` is the Terraform job's `zone_id` output). Two Workers require a secret called `POW_SECRET` whose values must not match, so `scripts/ci/worker-secrets.mjs` maps each Worker's secret names to the job variable each is read from; each deploy job reads its own set and pipes it into one `wrangler secret bulk` call, so a partial application is not a state any Worker can be left in. Nothing in Terraform creates a Cloudflare token on purpose: a configuration that can requires a CI credential that can create *any* Cloudflare token (ADR-0043).

**The Terraform state holds no secret any more.** The HMAC keys left it with ADR-0120; it holds identifiers and resource ids. Its bucket token is still a credential to protect, because whoever holds it can rewrite what Terraform believes exists.

### CI (Infisical, ADR-0120)

Every credential CI uses is in Infisical; the names, the environments and the OIDC identities that read them are in `docs/DEPLOYMENT.md` § Secrets, and the rules that keep a fork's code away from them are in `docs/CI.md` § The rule that keeps the credentials. Of the Worker secrets passing through Actions on their way to `wrangler secret bulk`, `WORKER_CF_API_TOKEN` is the one with Cloudflare authority: **the node's** own credential, made by hand. It goes to `nport-node` and nowhere else: the gateway terminates every public request and deliberately cannot provision (ADR-0049).

The consequence, stated rather than buried: a compromised runner can deploy arbitrary Worker code, change zone settings, and read `WORKER_CF_API_TOKEN` — so it can provision tunnels. It cannot *create* a Cloudflare credential, because nothing in the pipeline holds that permission (ADR-0043). Separate accounts (ADR-0038) bound the rest.

**Rotation** is in `docs/DEPLOYMENT.md` § Rotating a secret: a new value in Infisical, then a deploy. `CF_API_TOKEN` is the one that must be rolled in the dashboard first.

### Two names that must never be set on a deployed Worker

`FAKE_CLOUDFLARE` and a lowered `MIN_CLIENT_VERSION` exist only in `apps/node/.dev.vars`, which `wrangler dev` reads and `wrangler deploy` does not upload (`docs/CONTRIBUTING.md`). Neither can reach production by accident. **`wrangler secret put FAKE_CLOUDFLARE` would be the accident** — a control plane answering `201 Created` while provisioning nothing, handing out URLs for tunnels that do not exist. The code refuses to activate the fake when `CF_API_TOKEN` looks real, so the blast radius of a mistake is bounded, but that guard is a backstop and not a licence to test it.

If `POST /v1/tunnels` starts succeeding with no matching tunnel in the Cloudflare dashboard, check for these two before anything else.

### Rotating `CF_API_TOKEN` with no downtime

1. Create a new token with identical scopes.
2. Update `WORKER_CF_API_TOKEN` in Infisical, so the next deploy does not put the old one back, then `wrangler secret put CF_API_TOKEN` — takes effect on the next isolate start, within seconds.
3. Verify: create and delete a test tunnel, confirm 200s and no `UPSTREAM_CLOUDFLARE_ERROR` in logs.
4. Revoke the old token.

Both tokens are valid during steps 2–4, so there is no gap. Rotate `POW_SECRET` the same way, but accept challenges signed with either key for one challenge-validity window before revoking — otherwise every in-flight challenge fails.

## Cloudflare setup

For a fresh deployment (also the basis of `docs/SELF_HOSTING.md`):

1. Zone for the apex domain, nameservers delegated.
2. The `nport-worker` token: `Cloudflare Tunnel Write` and `DNS Write`, and nothing else.
3. `wrangler deploy` in `apps/node`; DO migrations apply automatically on first deploy.
4. `terraform apply` for the zone's settings, then the runtime secrets with `wrangler secret bulk`: the three HMAC keys, `CF_API_TOKEN` and the zone's identifiers (`scripts/ci/worker-secrets.mjs` lists them per Worker; ADR-0043, ADR-0120).
5. Confirm `gw.<domain>` resolves to `nport-gateway` and `GET /v1/health` returns 200. **That proves the front door only** — the gateway answers health itself and never forwards it, so follow it with `GET /v1/meta`, which is the first request that crosses a service binding. A healthy `/v1/health` beside an `INTERNAL` on `/v1/meta` means a binding did not resolve, not that the node is down (ADR-0049).
6. `_nport-node.<domain>` TXT record — `infra/terraform` applies it, content `nport-node=<node id>`, the id being the first 8 hex characters of the domain's SHA-256 (ADR-0096).
   The registry resolves it on **every** registration, so deleting it delists the node within
   `NODE_DELIST_AFTER_SECONDS` rather than at the next deploy. That is the intended way to withdraw a
   node from the directory.
7. **`nport-api` was deleted from staging on 2026-08-09**, and the reasoning is worth keeping for
   the next rename. It was the pre-rename node script (ADR-0049): no route, holding dead
   `SubdomainLease` / `Registry` / `SourceQuota` objects, which deletion destroys — so it was the
   operator's call rather than a deploy step. What made it safe is that **reconciliation is
   account-wide**: `apps/node/src/reconcile.ts` lists the *account's* tunnels and reaps any named
   `nport-*` with no live lease, so anything the old script left behind falls to `nport-node`'s sweep
   with the CNAME ownership proof intact (invariant 8). Deleting the Worker turned its leases into
   orphans that the surviving one cleans up, which is the outcome, not a leak.
8. Zone rate-limiting rule on `gw.<domain>` — `infra/terraform` applies it: 600 requests / 60 s per IP per colo, blocked for 10 minutes. Deliberately well above the **gateway's** own 60/min per-source limiter, which it sits outside rather than replaces. The node and the registry have no limiter of their own; applying one twice would charge a caller against two counters for one request.
9. Zone IPv6 is **off** — `infra/terraform` applies `cloudflare_zone_setting.ipv6` (ADR-0079), so no AAAA is published and a client cannot hop /64s to look like many sources.
10. Verify `gw` (the gateway's own label), `api` and the rest of the reserved list cannot be claimed.

## Verifying the Cloudflare API surface

Every path, query parameter and response field `apps/node/src/cloudflare/client.ts` uses was checked against Cloudflare's published schema on **2026-08-05**, before any deploy. Two of them were wrong, and one of those would have broken every provision — so this is worth repeating whenever that file changes, and it needs no credentials:

```bash
curl -sL -o /tmp/cf-openapi.json \
  https://raw.githubusercontent.com/cloudflare/api-schemas/main/openapi.json
jq -r '.paths | keys[]' /tmp/cf-openapi.json | grep cfd_tunnel
```

Cross-check anything surprising against `cloudflare/cloudflare-go`, which is generated from the same source: `shared.CloudflareTunnel` is the struct a create and a list both return, and a field absent there is a field the schema does not promise.

**Two divergences are known and deliberate**, both recorded where the code makes the choice:

- **The create response's `token`.** Not in the schema, not in the SDK, and read by v2 in production for years. Both shapes are accepted — ADR-0032.
- **`DELETE /zones/{id}/dns_records/{id}` documents a 200 body with no `success` field.** Every call here requires `success === true`, so taken literally this would fail every DNS delete and strand every lease in `RELEASING`. It is a documentation gap: v2 ran the identical call, with the identical check, in production. **Do not "fix" this against the schema** — the schema is the weaker evidence of the two, and the first live teardown is what confirms it.

The reverse lesson is also worth keeping. The tunnels list sends **no `total_pages`** — the DNS list does, and reading it off the wrong endpoint left the reconciliation sweep pinned to page 1 forever. Where the schema and a fake disagree, the fake is what needs changing.

## Playbooks

### Edge protocol change — the one that matters

Symptom: `protocol-canary.yml` fails, or `EDGE_PROTOCOL_ERROR` / `EDGE_REGISTRATION_REFUSED` spikes in issue reports. Blast radius: **every installed client**, and users cannot fix it themselves.

1. Confirm it is the edge, not us — nothing shipped, and the canary was green before.
2. Reproduce with `cargo test -- --ignored`, capture the failing frame.
3. Diff current cloudflared against the pinned commit in `docs/PROTOCOL.md` §1. A version-byte bump or a feature-list change is the likely cause (risks P4, P5).
4. **Mitigate first, fix second.** Try `--transport http2`; if that works, the QUIC path alone broke and you have a workaround to publish immediately.
5. Post a pinned issue and a note on the site with the workaround.
6. Fix, add a golden fixture for the new shape, update the pinned commit and §17, release as a patch.
7. If the protocol has changed in a way we cannot follow, ship the `CloudflaredConnector` fallback (ADR-0017).

Have the ladder ready before you need it — that is the whole point of ADR-0017.

### Cloudflare API outage

`UPSTREAM_CLOUDFLARE_ERROR` rate climbs; creates fail, existing tunnels keep working (they do not touch the API). Confirm on Cloudflare's status page, post a notice, let retries with backoff handle it. Do not disable validation or the saga to "get creates through" — that is how orphans are made.

### Quota exhaustion

`CAPACITY_EXHAUSTED` (global cap) or Worker/DO limits. Check whether it is genuine growth or abuse via the source-hash distribution.

**There is no tunnel-count setting** (ADR-0094): the cap is the zone's real record budget, read from its plan (ADR-0052). Read the cron's log line — `reconciliation complete` carries `zoneRecords` and `peakActive` — and compare `zoneRecords` against `ZONE_RECORD_LIMIT`. If the zone is what is full, the answer is a Pro plan (200 → 3,500 records) or another node, not a larger number in `wrangler.jsonc`. `peakActive` is the figure that says which.

**A `PROVISION_FAILED` spike with `/v1/meta` still reporting free slots means the two numbers disagree** — the zone is full and the node has not measured it. Check that the cron is firing at all; an unmeasured zone is assumed to hold no structural records, so it overstates by those.

Abuse: see below.

### Mass abuse

Signals: create rate far above baseline, concentrated ASNs, subdomains matching phishing patterns, short-lived tunnels churning names.

Levers in escalation order: raise PoW difficulty (fastest, no deploy if it is a var); lower per-source concurrent and hourly caps; tighten the zone rate-limiting rule; add patterns to the reserved deny list; block ASNs at the zone.

### Stuck lease / force-release

A user reports a subdomain they cannot claim and nobody appears to be using.

1. `GET /v1/tunnels/<subdomain>` — if `ACTIVE` with a recent heartbeat, someone genuinely holds it. Nothing to do.
2. If no lease exists but creates return `DNS_CONFLICT`, there is an orphan DNS record.
3. Inspect the record. **Verify it is a CNAME to `<tunnel-id>.cfargotunnel.com` before touching it** (invariant 8). If it points anywhere else, escalate — do not delete.
4. Confirm the tunnel is not `healthy` in the dashboard.
5. Delete the DNS record, then the tunnel.
6. Record why in the issue. A recurring `DNS_CONFLICT` means a compensation path is broken — fix that, not the symptom.

Reconciliation deliberately will not do step 5 automatically. Automating a delete you cannot prove ownership of is exactly how v2's takeover bug worked.

### Rolling back a release

See `docs/RELEASE.md` — differs per artifact.

## Dashboards and alerts

Workers observability is enabled on every Worker.

**All three share one hostname**, so a log query scoped to `gw.<domain>` sees the gateway and not the services behind it. A forwarded request appears in two Workers' logs under the same `x-nport-request-id`, which is what that header is for — the gateway prefers Cloudflare's `cf-ray`, so the id a user quotes matches Cloudflare's own logs as well.

Alerts to configure: canary failure (**page**), API 5xx rate above baseline, `UPSTREAM_CLOUDFLARE_ERROR` rate, `CAPACITY_EXHAUSTED` occurring at all, `DNS_CONFLICT` occurring at all (it should be near-zero), DO alarm failures, smoke-test failure, and **`node registration refused` or `node self-check failed` on any node's cron** — registration swallows its failures by design, so those log lines are the only thing that says a node is quietly dropping out of the directory.

**The contradiction worth watching for: a node listed `down` whose own `GET /v1/meta` answers.** Each side looks healthy alone — the registry is correctly ageing an entry nobody renewed, and the node is correctly serving traffic — and only holding both up at once shows the fault. That is defect 41's shape, and it went unnoticed for hours. `scripts/verify-deployment.mjs` now fails the deploy on it for the deployment's own node; nothing yet watches it continuously.

Watch weekly: active tunnels, creates/hour, create→active success rate, lease-expiry vs explicit-delete ratio, PoW rejection rate, client version distribution (informs `MIN_CLIENT_VERSION`).

## Log hygiene

Never logged: tunnel tokens, `ownerToken` values, raw client IPs (only `HMAC(ip, secret)`), request or response bodies.

Always logged on error: `requestId`, error code, subdomain, saga step, upstream status. Users quote `requestId` from the error envelope, so it must be greppable.
