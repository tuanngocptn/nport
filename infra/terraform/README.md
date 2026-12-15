# Infrastructure

Terraform for the Cloudflare resources that `wrangler` cannot express.

**One configuration, every environment.** Staging and production get identical infrastructure in
separate Cloudflare accounts (ADR-0038). Two directories would let them drift the first time
somebody changed one and not the other, and the drift would be invisible until a production apply.
What differs is the inputs, none of which live in the repository: the deploy passes `account_id`,
`zone_name` and the provider token as `TF_VAR_*`, from Infisical and its own `zone` input
(`docs/DEPLOYMENT.md` § Secrets).

## The boundary

Three tools touch Cloudflare and each owns a different thing. Crossing the lines is how a deploy
starts fighting an apply.

| Owner | Resources | Why not one of the others |
| --- | --- | --- |
| **Terraform** (`infra/terraform/`) | zone settings, the edge rate-limit ruleset, the apt repository's R2 bucket and its `apt.<zone>` domain (ADR-0086) | Wrangler cannot express them at all; no Worker binds the bucket |
| **Wrangler** (`apps/*/wrangler.jsonc`) | Worker scripts, routes, custom domains, DO migrations, `vars` | `custom_domain: true` creates the DNS record; a Terraform record for the same name would fight every deploy. The repo is the source of truth for both hostnames (`docs/OPERATIONS.md` § Inventory) |
| **The control plane, at runtime** | one CNAME per live tunnel | There are as many as there are tunnels and none are known at plan time |
| **Infisical**, through the deploy | the Workers' runtime secrets | Made by hand and synced with `wrangler secret bulk` (ADR-0120, `scripts/ci/worker-secrets.mjs`). `CF_API_TOKEN` among them: a configuration that can mint a Cloudflare token needs a CI credential that can mint any of them (ADR-0043) |
| **The deploy workflow**, by raw API call | the account's workers.dev subdomain | A Workers account prerequisite with no provider v5 resource; `cloudflare_workers_script_subdomain` is per-script and needs the script to exist, which is the thing being blocked |

Terraform only ever destroys what its own state created, so the runtime tunnel records are safe by
construction. That is not a reason to relax: **never add a broad `cloudflare_dns_record` import or a
`for_each` over existing records to this stack.** The zone is deliberately a `data` source rather
than a resource, so `terraform destroy` cannot take the zone with it.

## State

`terraform.tfstate` in the R2 bucket `nport-tfstate` of the environment's own account, locked with
a lock file beside it (ADR-0120). The backend block names no account: the deploy points it at one
with `AWS_ENDPOINT_URL_S3`, so one configuration serves every environment. Terraform runs on the
runner. The bucket and its token are made by hand, once per account (`docs/DEPLOYMENT.md` § State).

`adopt.sh` imports whatever exists in Cloudflare and is missing from the state, and the deploy runs
it before every apply, so a lost state heals on the next deploy. **A resource added here needs a line
in it**, or the next lost state fails on "already exists".

## Setting one up

`docs/DEPLOYMENT.md` is the step-by-step. **Every credential is human-made** — two Cloudflare tokens,
the state bucket's token and the Workers' HMAC keys. The account and zone need a person because delegation happens at
your registrar; everything else the pipeline handles.

## What CI does with this

`.github/workflows/deploy.yml` holds the whole pipeline — gate → terraform → the Workers →
verify — and takes two inputs, `environment` and `zone`. The `Release` workflow calls it; a future production caller is a
nine-line caller; the production caller will be another. A fix to a deploy step therefore reaches
both by construction, which is the same argument as the single Terraform root.

The verify job runs `scripts/verify-deployment.mjs`, which compares the live `/v1/meta` against the
committed `wrangler.jsonc` for that environment rather than against numbers written in the workflow
— so it needs no per-environment expectations, and a deploy that silently lost its `vars` fails
instead of returning 200 all day.
