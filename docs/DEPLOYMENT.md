---
applies_to:
  - infra/terraform/**
  - .github/workflows/deploy*.yml
  - apps/*/wrangler.jsonc
---

# Deployment

Standing up an environment from nothing, in order, with the reason each step cannot be skipped or
automated. Read `infra/terraform/README.md` first if you want the shape before the steps — this file
is the walkthrough, that one is the map.

The example throughout is **staging on `nport.online`**. Production is the same sequence with a
different account and zone (ADR-0038); nothing here is staging-specific except the two values.

## What is automated and what is not

**You make the credentials and put them in Infisical. The pipeline does everything else.** Of the
Workers' runtime secrets, three are HMAC keys you generate, one is the Cloudflare token you make in
step 2b (ADR-0043), and the rest are identifiers the deploy already has (ADR-0120). GitHub holds
none of them.

| Manual | Why it cannot be automated |
| --- | --- |
| Cloudflare account, zone, nameserver delegation | Terraform *reads* the zone; delegation happens at your registrar |
| A Cloudflare API token for CI | The credential Terraform and wrangler act with — nothing can mint its own |
| A Cloudflare API token for the Worker | Deliberately not automated: if the pipeline could mint this, CI would hold the authority to mint anything (ADR-0043) |
| The `nport-tfstate` bucket and its R2 token | Where the state lives; Terraform cannot create the bucket it needs to start (step 3) |
| The Infisical project and its two machine identities | Where every CI credential lives; a job signs in with its GitHub OIDC token before anything runs (step 4) |

---

## 1. Cloudflare account and zone

Create the account for this environment, add the zone, and delegate its nameservers at your
registrar. Wait for the zone to go **Active** — Terraform's zone lookup fails while it is pending,
with an error about no zone matching the filter.

Staging and production are **separate accounts**, not two zones on one account (ADR-0038). They share
no token, no tunnel quota, and no blast radius; that separation is what makes it acceptable to give
Actions a deploy credential at all.

## 2. Two Cloudflare API tokens

The CI token sits in Infisical and is used for a few minutes per deploy. The Worker's token sits *inside the
running control plane*, which is account-free by design and therefore answers unauthenticated
requests from anyone on the internet. That is why they are not the same token: any leak from the
control plane should cost one tunnel, not the authority to deploy code and rewrite the zone.

**Both are account-owned.** Dashboard → **Manage Account → Account API Tokens**, not My Profile. An
account token outlives the person who created it and cannot carry a user-scoped permission at all,
which forecloses the wrong-scope mistake entirely. Nothing in this pipeline calls a `/user/…`
endpoint (ADR-0043), so nothing here needs a user token.

**Names carry no environment.** `nport-ci` and `nport-worker` in *both* accounts, exactly as the
Workers are `nport-gateway`, `nport-node` and `nport-registry` in both (ADR-0038). The account is the isolation; a suffix
would only make one environment read differently from the other.

### How this form works

Three things about the account-token form decide whether you can find a permission at all:

- **Each group has a `Read` / `Edit` toggle** on the right. Every permission below wants **`Edit`**,
  which implies read.
- **The resource selector at the top of a policy decides which groups are listed.** On
  **Entire Account** you see only account-scoped groups — searching "Zone" there returns DNS Firewall
  and Registrar Domains, and no Zone Settings, because zone permissions are not account permissions.
- **So each token needs two policies**, one per scope, via **+ Add policy**. This is the same
  account/zone split the older form expressed as two resource pickers; it is just laid out as two
  policies instead.

Use the search box rather than the category tree — the categories get reorganised, and a group is
not always where you would guess. Never touch **Select all 273 permissions**.

### 2a. `nport-ci`

The token Terraform and `wrangler deploy` act with.

1. **Create Token**, and set **Token name** to `nport-ci`.
2. Leave **Permission policies** on **Custom**. The first policy's resource is **Entire Account**;
   search for and set to **Edit**:

   | Permission group | Why |
   | --- | --- |
   | Workers Scripts | `wrangler deploy` uploads every Worker: the three backend ones and the site |
   | Workers R2 Storage | Terraform creates the apt repository's bucket and its custom domain (`infra/terraform/apt.tf`, ADR-0086). Added with that file, before its first apply |

3. **+ Add policy**, and change the new policy's resource from Entire Account to the zone —
   `nport.online`. Search for and set to **Edit**:

   | Permission group | Why |
   | --- | --- |
   | Zone Settings | the TLS floor and always-HTTPS |
   | DNS | `custom_domain: true` writes the hostname record |
   | Workers Routes | `wrangler deploy` reconciles the zone's routes even when every route is a custom domain |
   | Zone WAF | the edge rate-limit ruleset |

4. **Token expiration:** `No expiration`. An expiring deploy credential fails at the least convenient
   moment, and nothing warns first.
5. **Client IP address filtering:** leave empty. The deploy jobs run on GitHub-hosted runners
   (ADR-0080) and GitHub's runner addresses are not fixed.
6. **Review token** → confirm it is those five and nothing else → create → copy it. Cloudflare shows
   it once.
7. Save as **`CLOUDFLARE_API_TOKEN`** in Infisical (step 4).

**Note what is not here: `Cloudflare Tunnel`.** Nothing this pipeline runs creates a tunnel — only
the Worker does, with its own token. If you find yourself adding it to make something pass, stop: it
means something in CI is reaching for authority the deploy is not meant to have (ADR-0043).

### 2b. `nport-worker`

The token the control plane uses at runtime, and nothing else uses at all.

1. **Create Token**, and set **Token name** to `nport-worker`.
2. First policy, resource **Entire Account**, set to **Edit**:

   | Permission group | Why |
   | --- | --- |
   | **`Argo Tunnel (Legacy)`** | create and delete the tunnel behind each subdomain |

   **There is no group called "Cloudflare Tunnel".** Searching for that phrase finds this row only
   because the words appear in its *description* — "Grants access to view Cloudflare Tunnels".
   Cloudflare renamed the group to `Cloudflare Tunnel Write` in the API and left the dashboard label
   as the old product name, so the two never look like the same thing. This is the one the control
   plane needs; `Connectivity Directory`, which the same search returns, is not.

3. **+ Add policy**, resource the zone `nport.online`, set to **Edit**:

   | Permission group | Why |
   | --- | --- |
   | `DNS` | write and remove the `<tunnel>.cfargotunnel.com` CNAME |

   A saved policy displays as `DNS Read, DNS Write` — `Edit` grants both, so that is what a correct
   one looks like afterwards.

4. **Token expiration:** `No expiration`. Expiry here fails only *new* tunnels while existing ones
   keep working — which reads as a Cloudflare outage rather than as a credential that ran out.
5. **Client IP address filtering:** leave empty. The requests come from a Worker.
6. **Review token** → confirm it is those two → create → copy.
7. Save as **`WORKER_CF_API_TOKEN`** in Infisical (step 4).

Those two are the entire Cloudflare surface `apps/node` touches — three calls to provision a tunnel,
four to tear one down (`apps/node/CLAUDE.md`). It never deploys anything and never reads a token.

---

Every permission above is here because something failed without it, except R2, which was added
ahead of its first apply. Nothing in this project uses KV or Workers AI, and R2 holds only the apt
repository. If a deploy fails with a 403 naming a permission not in these tables, add it here rather
than widening a token on a guess.

One consequence of account-owned tokens: they cannot enumerate which accounts they belong to, so
`wrangler` has to be told. Every job that runs it already passes `CLOUDFLARE_ACCOUNT_ID`, which is
why this costs nothing in CI — but it is why an account token looks broken in a local shell where
that variable is unset.

## 3. State

Terraform's state is `terraform.tfstate` in an R2 bucket called `nport-tfstate`, **in the
environment's own account**: staging's state in the staging account, production's in production's
(ADR-0120). Terraform cannot create the bucket it starts from, so it is made by hand, once per
account:

1. **R2 → Create bucket**, named `nport-tfstate`. R2 has to be enabled on the account first.
2. **R2 → Manage API tokens → Create Account API token**, permission **Object Read & Write**, applied
   to that one bucket. Nothing else: this token can read and overwrite the state and nothing more.
3. Save its access key id and secret as **`TFSTATE_R2_ACCESS_KEY_ID`** and
   **`TFSTATE_R2_SECRET_ACCESS_KEY`** in Infisical (step 4).

The backend block in `infra/terraform/versions.tf` is the same for both environments. The deploy
points it at the account with `AWS_ENDPOINT_URL_S3`, built from `CLOUDFLARE_ACCOUNT_ID`, and locks
with a lock file beside the state (`use_lockfile`). Terraform runs on the GitHub runner with every
input as a `TF_VAR_*`: `account_id` from `CLOUDFLARE_ACCOUNT_ID`, `zone_name` from the deploy's `zone`
input, the provider token from `CLOUDFLARE_API_TOKEN`. The Actions log is the only run history.

**A lost or empty state heals itself.** Before every apply the deploy runs `infra/terraform/adopt.sh`,
which imports each resource that exists in Cloudflare and is missing from the state, so the apply
does not fail on "already exists". On a whole state it changes nothing.

## 4. Secrets

Every credential CI uses lives in **Infisical** (`app.infisical.com`), org "Nport Link", project
`nport-link`, environments `staging` and `prod` (ADR-0120). The repository holds no GitHub secret.

A job signs in with its own GitHub OIDC token through `scripts/ci/secrets.sh <staging|production>
NAME…`, which needs `permissions: id-token: write` on the job. One machine identity, `github-ci`,
uses **OIDC Auth**: discovery URL and issuer `https://token.actions.githubusercontent.com`, audience
`infisical`, claim `repository` = `tuanngocptn/nport`, and one subject glob,
`repo:tuanngocptn/nport:{environment:staging,environment:production,ref:refs/tags/cli-v*,ref:refs/heads/main}`.
Infisical matches the subject as a single picomatch glob and does not split it on commas, so the
alternatives go in braces. It lets in:

| Allowed subject | Who that is |
| --- | --- |
| `repo:tuanngocptn/nport:environment:staging` | jobs in the `staging` GitHub Environment |
| `repo:tuanngocptn/nport:environment:production` | jobs in the `production` Environment (the production deploy, `apt-repo.yml`) |
| `repo:tuanngocptn/nport:ref:refs/tags/cli-v*` | `release-cli.yml` and the workflows it calls, on their tag |
| `repo:tuanngocptn/nport:ref:refs/heads/main` | `release-npm.yml` run by hand on `main` |

The identity is a Viewer of the project, so it reads both environments: Infisical's free plan has no
per-environment roles. That is the reach `TF_API_TOKEN` had before, and a pull request never gets a
token (`verify-docs`). The project and identity ids in `secrets.sh` are not secrets: they grant
nothing without a token GitHub signed for this repository. A job that reads staging credentials must
declare `environment: staging`, because that is the subject staging jobs are let in by.

| Name | Environment | Value |
| --- | --- | --- |
| `CLOUDFLARE_ACCOUNT_ID` | both | this account's id |
| `CLOUDFLARE_API_TOKEN` | both | step 2a — `nport-ci` |
| `WORKER_CF_API_TOKEN` | both | step 2b — `nport-worker` |
| `TFSTATE_R2_ACCESS_KEY_ID`, `TFSTATE_R2_SECRET_ACCESS_KEY` | both | step 3 |
| `NODE_POW_SECRET`, `REGISTRY_POW_SECRET`, `IP_HASH_SECRET` | both | the Workers' HMAC keys: 64 random characters each, three different values (`openssl rand -hex 32`). The node's and the registry's must differ (ADR-0049) |
| `CANARY_CF_API_TOKEN` | staging | `docs/RELEASE.md` § Operators' nodes |
| `HOMEBREW_TAP_DEPLOY_KEY`, `FULL_PAT`, `APT_GPG_PRIVATE_KEY`, `APT_R2_ACCESS_KEY_ID`, `APT_R2_SECRET_ACCESS_KEY`, `NPM_TOKEN` | production | the CLI's publishing credentials, `docs/RELEASE.md` § CLI channels |

**Changing a credential is editing it in Infisical.** The next job that reads it gets the new value;
a Worker's runtime secrets reach it on the next deploy. To check what CI will see without showing a
value, `infisical login` once, then

```bash
INFISICAL_TOKEN=$(infisical user get token --plain) scripts/ci/secrets.sh staging NAME…
```

prints each one's length and a hash prefix.

The GitHub **Environment** is also where **required reviewers** go if a deploy should pause for a
human — the mechanism for production, rather than a separate workflow.

## 5. Deploy

```bash
git push
```

That is the whole step. The pipeline applies the infrastructure, deploys the three Workers — node
and registry in parallel, then the gateway — syncs each one's own
secrets and verifies the result.

**Terraform also publishes the node's domain proof**, the `_nport-node` TXT record the registry
resolves before it will list a node (ADR-0031). Its content is the node id, which
Terraform and the node both derive from the zone name (ADR-0096), so the record and the Worker cannot
name different nodes. Nothing published it before 2026-08-07, which is
why staging's first federated deploy came up entirely green with an empty directory: registration is
refused `proof-missing` and swallowed by design.

### Running the plan locally first, if you want to read it

Optional, and worth it the first time — the plan is where a wrong token scope or a pending zone
shows up, and reading it beats reading a failed job.

```bash
cd infra/terraform
export AWS_ENDPOINT_URL_S3=https://<account id>.r2.cloudflarestorage.com
export AWS_ACCESS_KEY_ID=… AWS_SECRET_ACCESS_KEY=…    # the state token, step 3
export TF_VAR_account_id=<account id> TF_VAR_zone_name=nport.online
export TF_VAR_CLOUDFLARE_API_TOKEN=…                   # nport-ci, step 2a

terraform init
terraform plan
```

On an empty state, expect eight resources: four zone settings, the rate-limit ruleset, the
`_nport-node` TXT record, and the apt bucket with its domain. If the plan is empty, the state
already exists.

**Switching environments locally is switching all five variables**, then `terraform init
-reconfigure`. The endpoint is what selects which state you are holding, so a staging endpoint with
production's token simply fails to authenticate.

## 6. What the pipeline does

Run the **Release** workflow in the private repository and choose what to build:

| Mode | From `3.0.0-rc.2` | What it means |
| --- | --- | --- |
| `test` | `3.0.0-test.g7d1d37c` | put **whatever is on `main` right now** on staging, named after the commit |
| `next-build` | `3.0.0-rc.3` | another candidate on the line in progress |
| `patch` / `minor` / `major` | `3.0.1-rc.1` / `3.1.0-rc.1` / `4.0.0-rc.1` | start a new line at candidate 1 |
| `release` | `3.0.0` | cut the clean version the candidates were for |

It writes the version into every carrier `scripts/next-version.mjs` lists (`docs/RELEASE.md`),
commits, tags `v<version>`, and dispatches the deploy for **that tag** rather than for `main` — which
may already have moved.

### `test` answers a different question from the others

The four release modes answer *"what is next in the version line?"*. `test` answers *"what is on
staging, exactly?"* — so it is named after the commit it was built from, and

```bash
curl -H 'User-Agent: nport/3.0.0' https://gw.nport.online/v1/nodes
```

answers it: the node's `version` field reads `3.0.0-test.g7d1d37c`, and those seven characters after
the `g` are what you pass to `git show`. **The gateway's `/v1/health` does not carry a version** and is
not the endpoint for this — it answers `{"status":"ok"}` and nothing more.

That only became true with defect 180. `NODE_VERSION` was hand-set and outside the version writer, so
the first snapshot deploy tagged `gb75f5c1` and reported `3.0.0-dev`, which is the whole feature
missing behind a green deploy.

**The `g` is `git describe`'s and it is load-bearing, not decoration** (defect 179). A short hash is
hex, so it is all digits about 3.7% of the time — and semver §9 forbids a leading zero on a *numeric*
identifier, which makes `3.0.0-test.0123456` a string no parser accepts, once in every 269 commits.
The prefix makes every snapshot identifier alphanumeric, so it is always legal and always compared by
one rule (§11.4.3 sorts numeric identifiers below alphanumeric ones). `v1.2.3-4-gabc1234` is the shape
`git describe` already emits, so it reads as "git commit abc1234" to anyone who has seen one.

**It does not touch `main`.** The version write is still committed, because the tag has to carry it —
the deploy checks out the tag and builds it, so a tag whose `Cargo.toml` said `3.0.0-dev` would produce an
artifact that misreports its own version. But that commit lives on the tag alone and is never pushed
to the branch. Press it as often as you like: no version churn, no commits on `main`, and `main` keeps
saying `3.0.0-dev` until somebody presses a real button.

Three consequences worth knowing before you rely on it:

- **A snapshot is not a candidate and cannot be promoted.** `release` refuses one by name — it is a
  picture of one commit, not a version anybody signed off. Promote by pressing `next-build` on `main`.
- **Pressing it twice on an unchanged `main` is refused**, because the tag already exists. That reads
  as *staging already has this commit*, and the workflow says so rather than failing on the tag step.
- **Snapshots do not sort by time.** Semver compares pre-release identifiers alphanumerically, so
  `test.a1b2c3d` and `test.f9e8d7c` have an order that means nothing. What *is* reliable is that every
  snapshot sorts below its release, so `MIN_CLIENT_VERSION` refuses one exactly as it refuses an `rc`.
  Never write anything that picks "the newest snapshot"; ask git. `release.yml` then calls `deploy.yml`, which runs:

1. **gate** — lint, typecheck, tests, `pnpm deploy:check`, and a wrangler dry run. Nothing here
   touches an account, so a failure has changed nothing.
2. **terraform** — claims the account's workers.dev subdomain if it has none, then fmt, init,
   validate, `adopt.sh` (§ State), apply. The apply prints its plan in the job log before it acts;
   that log is the only record of it.

   The subdomain is a Workers *account* prerequisite, not infrastructure: Cloudflare refuses to
   upload any script to an account that has never had one, and the dashboard normally creates it as
   a side effect of being visited. Provider v5 has no resource for it, so the job calls the API
   directly — read first, PUT only if absent. Every Worker sets `workers_dev: false`, so nothing is
   ever served there; this only satisfies the upload check.
3. **node** and **registry** in parallel, then **gateway** — `wrangler deploy`, then
   each Worker's secrets are pushed with `wrangler secret bulk` in one call. The ordering
   constraint is below.
4. **verify** — `scripts/verify-deployment.mjs` compares the live `/v1/meta` against the committed
   `wrangler.jsonc` for this environment.

Step 4 is the one that matters. A 200 proves *a* Worker is running. `verify-deployment.mjs` proves
the *configured* Worker is running, which is the failure wrangler's `notInheritable` `vars` actually
produce.

The secrets are synced **after** the deploy because `wrangler secret bulk` targets a Worker that
already exists. In the gap the Worker is live without them and fails closed — `missingBindings` in
`apps/node/src/env.ts` refuses the request rather than provisioning with a missing key.

**Three backend Workers deploy in dependency order** (ADR-0049): node and registry in parallel,
then the gateway. Cloudflare rejects a deploy whose binding names a script that does not exist, so the
gateway cannot go first — and it is the only one with a hostname, so until it lands the deployment
answers nothing at all. That is the right failure order: a gateway pointing at Workers that exist
beats a hostname pointing at bindings that do not.

`pnpm deploy:check` fails when an `apps/*/wrangler.jsonc` has no job that deploys it, and when a
binding's `script_name` names a Worker whose job is absent from the binder's `needs:` — a Worker with
a config and no job once failed every deploy for eleven days (defect 196).

Each Worker receives only the secrets its own `REQUIRED_SECRETS` lists: its job reads them from
Infisical and the Terraform job's `zone_id` output, and `scripts/ci/worker-secrets.mjs` names where
each one comes from. `pnpm deploy:check` fails the gate if any Worker requires one the deploy does not
carry, or carries one it does not require.

## 7. Confirm

```bash
curl -s https://gw.nport.online/v1/health
curl -s https://gw.nport.online/v1/meta
node scripts/verify-deployment.mjs --host gw.nport.online --env staging
```

A custom domain can take a minute to route after its first deploy; the verify script retries for
that reason.

---

## Adding production

No new Terraform and no new pipeline. `.github/workflows/deploy-production.yml` is a caller beside
`deploy.yml`, run by hand with two inputs: `tag`, a `v3.x.y` that already ran on staging, and
`site`, off by default. Off, the site job is skipped and `nport.link` keeps serving the old site
(step 6). The smoke job (`Prove a tunnel`) runs on staging only; step 9 does that by hand.

**Promotion takes a tag, not a bump.** The version was decided when the release was cut; production
deploys the artifact staging already proved rather than rebuilding one. That is the whole reason
`Release` tags at all — a continuous deploy leaves nothing named to promote.

Plus steps 1–4 against the production account, and an `env.production` block in every
`wrangler.jsonc` that `deploy.yml` deploys. They exist and repeat the top level, which already is
production's config, with one difference: `MIN_CLIENT_VERSION` is `0.0.0` in the gateway, node and
registry until the launch, because every client before it is a pre-release and the gate sorts
`3.0.0-rc.1` below `3.0.0`. `pnpm deploy:check` refuses a block whose `vars` do not match the top
level in shape, which is the mistake worth catching there.

### The checklist, in order

Written on 2026-12-07, when production's credential store (HCP's `nport-production` then, Infisical's
`nport-link` `prod` since ADR-0120) held only the CLI's release credentials and the
**[P] - Nport** account had no account token at all.

1. **Production before the launch is a rehearsal, and v2 is left as it is.** v3 production goes up
   on `gw.nport.link` ahead of the launch on 2026-12-18, only to prove it works: no CLI release
   points at it and npm's `latest` is still v2, so its only tunnels are our own tests (ADR-0108).
   v2 keeps `api.nport.link` in the same account and zone, tunnels from both under `*.nport.link`.
   The owner chose on 2026-12-07 not to patch v2's server (`server/src/index.ts` on `main-v2`) for
   this, which is safe only while v3 carries nothing but tests:
   - its 30-minute cron deletes every tunnel in the account that is down, inactive or degraded, with
     no name filter, so a test tunnel caught mid-reconnect (`degraded`) can vanish;
   - its create path deletes whatever record already holds the requested name, so a v2 user who
     picks a name a test tunnel holds takes that URL over.

   Both reach real users the moment v3 is launched, so the cut-over (step 10) follows the launch
   (step 8) on the same day.

   **The zone is nearly full.** On 2026-12-07 it held 182 of the Free plan's 200 records, with 94
   live v2 tunnels. Production's first run adds three (`gw`, the `_nport-node` TXT, `apt`), and every
   tunnel is one more, shared with v2's users: rehearse with a handful at a time. A full zone fails
   v3 with `CAPACITY_EXHAUSTED` and v2's users with no message at all.

   Setting production's `CLOUDFLARE_ACCOUNT_ID` before the sunset is fine. The zone
   settings Terraform applies were checked against live v2 on 2026-12-07: IPv6 goes off (v2 and its
   visitors already reach it over IPv4), the TLS floor goes from 1.0 to 1.2 (v2's client is Node,
   TLS 1.2+), always-HTTPS goes on (v2 prints `https://` URLs), TLS 1.3 was already on. The
   rate-limit rule matches `gw.nport.link` only; the `_nport-node` TXT record, the `nport-apt` bucket
   and `apt.nport.link` are new names.
2. **v2's credentials.** Its GitHub secrets and its CI token (`nport-github-actions`, a user token)
   went on 2026-12-07 (`docs/RELEASE.md` § v2 sunset). **One user token stays until the cut-over:**
   `[PRO] Nport Link` (DNS + Cloudflare Tunnel) is the running v2 backend's own credential, in use
   every minute. Delete it on the cut-over (step 10), not before.
3. **Step 2 in [P], account tokens only:** `nport-ci` and `nport-worker`, with exactly the
   permissions listed there, the zone policies on `nport.link`. Never a user token. Done 2026-12-07.
4. **Steps 3 and 4 for production:** the state bucket and its token, `CLOUDFLARE_ACCOUNT_ID`,
   `CLOUDFLARE_API_TOKEN`, `WORKER_CF_API_TOKEN`, the HMAC keys and the release credentials. The
   Cloudflare three were set 2026-12-07, the rest moved with ADR-0120. On that day the zone had no `http_ratelimit` ruleset, so the rule is created rather
   than conflicting with one, and the settings read as in step 1. Run the
   caller and read the Terraform job's plan: Cloudflare objects created, nothing destroyed. On the Free plan it fails
   on the rate-limit period, see § When it fails.
5. **apt:** once that deploy has made the bucket, an R2 token with Object Read & Write on `nport-apt`,
   stored as `APT_R2_ACCESS_KEY_ID` and `APT_R2_SECRET_ACCESS_KEY` (`docs/RELEASE.md` § CLI channels). **Before the first production desktop release**, check `curl -fsSI
   https://apt.nport.link/dists/stable/InRelease` answers 200: the desktop `.deb` adds this repository
   to every machine it is installed on (ADR-0113), so publishing it first makes every `apt update` on
   those machines fail.
6. **The repository side:** `env.production` in every `wrangler.jsonc` and the caller above, both
   done 2026-12-07. The `production` GitHub Environment has a required reviewer (step 4), and
   because every job in `deploy.yml` declares the Environment, a run asks once per stage:
   Terraform, node and registry, gateway, verify. Run the caller with `site` off until the launch: `nport.link` and `www` are the old
   site's, which v2's users read, and they are not Workers custom domains yet.
7. **The canary stays in staging.** `nport-updater-canary` over `nport-node-canary` and
   `nport-gateway-canary` lives only in the staging account, and `CANARY_CF_API_TOKEN` only in
   Infisical's `staging`. Production gets no updater, no canary and no such token (ADR-0098, ADR-0100);
   `deploy.yml` already deploys no updater, so the caller above inherits that. What production does
   take from it: the canary is set up (`docs/RELEASE.md` § Operators' nodes) and the tag you promote
   has passed `node-canary.yml` `mode=verify`, so our own production node never runs code that
   operators' nodes have not already installed by themselves.
8. **The launch: the first CLI release, on 2026-12-18.** **Done early on 2026-12-08 for everything
   but npm and the floor:** `Release` `mode=release` tagged `v3.0.0`, `cli-v3.0.0` went out to GitHub
   Releases, Homebrew and apt, desktop `3.0.0` through `pnpm desktop:release`, and the site moved to
   `nport.link`. What is left for the day is `MIN_CLIENT_VERSION` and `NPM_PUBLISH`.
   **Raising the floor delists `nport.online`** (ADR-0115): staging registers with production's
   directory as `nport/0.0.0`, and a `3.0.0` floor refuses it. Decide how a node is gated before
   raising it, or accept losing the second node. Before it, set `MIN_CLIENT_VERSION` back to
   `3.0.0` in the `env.production` blocks of the gateway, node and registry, and run the caller (the site is already on `nport.link`; the old Pages project `nport-site` is
   kept with no domain until after the launch). The `rc` comes first
   (`docs/RELEASE.md` § npm: the first release, steps 1–3). Run `Release` with `mode=release` (it
   writes `3.0.0` everywhere; § CLI release → Pre-flight), push `cli-v3.0.0` on its commit and wait
   for `release-cli.yml` to finish, npm included (`npm view nport dist-tags` says `latest: 3.0.0`).
   Production must already be up and proved, since a v3 client talks to `gw.nport.link`. Step 10
   follows the same day: before it the two share a zone with real users on both (step 1), after it
   every v2 client prints `npm install -g nport@latest`, so `latest` must already be v3.
9. **Prove it:** run the caller on that tag, then check `https://gw.nport.link`, a real tunnel, and
   `/v1/nodes` listing the production node. The rehearsal did all three on 2026-12-08 with
   `v3.0.0-test.g0b4961a` (Terraform applied the eight planned additions and nothing else; `pnpm
   smoke:live --backend https://gw.nport.link` passed from a Mac; node `a0635adf` listed `up`, with
   169 of 200 records in use). On the launch day it is the same check on the released tag. Then `pnpm cli:release` on the release Mac
   (`docs/RELEASE.md` § CLI release), which creates `cli-stable` (**done 2026-12-08** for 3.0.0); until it exists, released copies
   never mention an update and `nport --update` answers `UPDATE_FAILED` with HTTP 404 (ADR-0101).
   Then submit winget's first version by hand, `komac new Tuanngocptn.NPort` (§ CLI channels): the
   job only updates a package that exists, so it failed on this release (**submitted 2026-12-08**,
   microsoft/winget-pkgs#499583, by hand-written manifests and `komac submit`: `komac new` needs a
   terminal). Then install through every
   channel on a clean machine (§ Verify). Last, `npm deprecate` v2 and the README (§ npm: the first
   release, steps 6–7).
10. **The cut-over, on the sunset day** (the date in `v2-notice.json`, `docs/RELEASE.md` § v2 sunset).
    Add `{ "pattern": "api.nport.link", "custom_domain": true }` to the gateway's routes, **after**
    `gw.nport.link` (`pnpm deploy:check` compares the first route with the node's `PUBLIC_URL`), and
    run the caller. The name moves from v2's Worker to the gateway, which answers every 2.x client
    with `426` and the upgrade line. Then delete v2's Worker and the `[PRO] Nport Link` token (step 2).
11. **Prove self-update on the second CLI release**, which is the first one there is something to
    update *to*. Untested so far beyond unit tests:
    - a downloaded binary of the previous version runs `nport --update` and comes back as the new
      one, on macOS, Linux and Windows (Windows renames a running `.exe`; nothing else does);
    - a winget copy on a real Windows machine is recognised as winget's and told
      `winget upgrade Tuanngocptn.NPort`, not `nport --update`;
    - a Homebrew and an apt copy each print their own command after a tunnel starts.

## Adding a node

**None of this page.** A node is a different shape — gateway and node, no registry — and it
had its own workflow until 2026-08-14. `deploy-node.yml` was the self-service path for a stranger to list a node in our directory, and it is deleted with the invitation it served (ADR-0059). A second node is deployed by hand now, following `docs/SELF_HOSTING.md`.
procedure.

That page applies to *our* second node as much as to a stranger's. The only thing it assumes is what
this one does: a domain of its own, because a Cloudflare zone lives in exactly one account.

## Rotating a secret

Put a new value in Infisical (step 4 says how to make one), then deploy: the
deploy pushes each Worker its secrets. A new `NODE_POW_SECRET` or `REGISTRY_POW_SECRET` fails any
challenge issued before it, and a new `IP_HASH_SECRET` resets every per-source counter.

`WORKER_CF_API_TOKEN` is rolled in the dashboard first. Cloudflare rolls a token in place, so the old
value stops working the moment you roll it — update Infisical and deploy straight after, or the
control plane provisions nothing until the next deploy.

## When it fails

| Symptom | Cause |
| --- | --- |
| Plan: no zone matches the filter | Zone still pending, or the account id belongs to a different account |
| `terraform init` cannot reach the backend, or answers 403 | The state token is missing, belongs to another account, or is not scoped to `nport-tfstate`; or the bucket was never made (step 3) |
| Apply fails on a resource that "already exists" | A resource was added to the configuration without a line in `infra/terraform/adopt.sh`, so a lost state could not adopt it |
| `Infisical <environment> has no NAME` | The secret is missing from that Infisical environment (step 4) |
| `Infisical refused this job's OIDC token` | The job's subject is not one its identity allows: a job with no `environment:`, or a ref the production identity does not list (step 4) |
| `no OIDC token: give the job permissions: id-token: write` | The job, or the workflow calling it, does not grant `id-token: write` |
| Deploy green, `POST /v1/tunnels` returns `PROVISION_FAILED` | `nport-worker` cannot create tunnels: its **Entire Account** policy is missing `Argo Tunnel (Legacy)` → Edit — the row is not called "Cloudflare Tunnel". The Worker log names it — `cloudflare api error {operation: create-tunnel, status: 403, errors: ["[10000] Authentication error"]}` |
| Deploy green, teardown leaves the lease in `RELEASING` | Same token, other half: the **zone** policy is missing `DNS` → Edit |
| "not entitled to use the period N" / "…mitigation timeout different from N" | The zone's plan pins both. Free allows 10 for each, the defaults of `api_rate_limit_period` and `api_rate_limit_timeout` in `infra/terraform/variables.tf` |
| Plan asks for `zone_name` or `CLOUDFLARE_API_TOKEN` | A `TF_VAR_*` is unset; the Terraform job sets them, a local run needs them exported (§ Running the plan locally first) |
| `wrangler deploy` fails on `/zones/…/workers/routes` with `code: 10000` | The token has no **Zone → Workers Routes**. "Authentication error" here means a missing permission, not a bad token |
| `wrangler deploy` fails with `code: 10063` | The account has no workers.dev subdomain and the step that claims one did not run or could not — see its output |
| "workers.dev subdomain already taken" | The namespace is global. Set any free name once in the dashboard; nothing is served there, so the name does not matter |
| Deploy green, every request 500s | The secret sync did not run or did not carry every secret the Worker's `env.ts` requires; `wrangler secret list --env staging` |
| `verify-deployment` reports a mismatch | The `env` block's `vars` are incomplete — wrangler does not inherit them |

The two `nport-worker` rows are caught by no earlier step. That token is not used until a tunnel is
actually provisioned, so the pipeline is green with a token that does not work. `wrangler tail --env
staging` is how you see the real Cloudflare error; the API never returns it (`docs/API.md`).
