# Every credential CI uses, held in HCP Terraform instead of GitHub (ADR-0091).
#
# One workspace per environment, `nport-<environment>-secrets`, in **remote** execution mode: the
# values are sensitive workspace variables, and a run copies them into the `secrets` output, which is
# what `scripts/ci/hcp-secrets.sh` reads from the state. Change a value in HCP, then start a run, or CI
# keeps reading the old one.
#
# The variable names are the names the workflows use. Adding one here is the decision to give CI a
# new credential, the way adding to `ALLOWED` in crates/xtask/src/verify_docs.rs used to be.

terraform {
  required_version = ">= 1.6"
  # The organization is fixed; `TF_WORKSPACE` picks the environment.
  cloud {
    organization = "NportLink"
  }
}

# Both environments: the deploy (docs/DEPLOYMENT.md §2).
variable "CLOUDFLARE_ACCOUNT_ID" {
  type      = string
  default   = null
  sensitive = true
}
variable "CLOUDFLARE_API_TOKEN" {
  type      = string
  default   = null
  sensitive = true
}
variable "WORKER_CF_API_TOKEN" {
  type      = string
  default   = null
  sensitive = true
}

# Staging only: the node canary's own token, Workers Scripts: Edit and nothing else (ADR-0098).
variable "CANARY_CF_API_TOKEN" {
  type      = string
  default   = null
  sensitive = true
}

# Production only: publishing the CLI (ADR-0086, docs/RELEASE.md § CLI channels).
variable "HOMEBREW_TAP_DEPLOY_KEY" {
  type      = string
  default   = null
  sensitive = true
}
variable "FULL_PAT" {
  type      = string
  default   = null
  sensitive = true
}
variable "APT_GPG_PRIVATE_KEY" {
  type      = string
  default   = null
  sensitive = true
}
variable "APT_R2_ACCESS_KEY_ID" {
  type      = string
  default   = null
  sensitive = true
}
variable "APT_R2_SECRET_ACCESS_KEY" {
  type      = string
  default   = null
  sensitive = true
}

output "secrets" {
  sensitive = true
  value = { for name, value in {
    CLOUDFLARE_ACCOUNT_ID    = var.CLOUDFLARE_ACCOUNT_ID
    CLOUDFLARE_API_TOKEN     = var.CLOUDFLARE_API_TOKEN
    WORKER_CF_API_TOKEN      = var.WORKER_CF_API_TOKEN
    CANARY_CF_API_TOKEN      = var.CANARY_CF_API_TOKEN
    HOMEBREW_TAP_DEPLOY_KEY  = var.HOMEBREW_TAP_DEPLOY_KEY
    FULL_PAT                 = var.FULL_PAT
    APT_GPG_PRIVATE_KEY      = var.APT_GPG_PRIVATE_KEY
    APT_R2_ACCESS_KEY_ID     = var.APT_R2_ACCESS_KEY_ID
    APT_R2_SECRET_ACCESS_KEY = var.APT_R2_SECRET_ACCESS_KEY
  } : name => value if value != null }
}
