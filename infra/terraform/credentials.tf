# Every credential CI uses, held in HCP Terraform instead of GitHub (ADR-0091, ADR-0099).
#
# They are sensitive variables of the environment's one workspace, `nport-<environment>`, and a run
# copies them into the `secrets` output, which is what `scripts/ci/hcp-secrets.sh` reads from the
# state. Change a value in HCP, then start a run, or CI keeps reading the old one.
#
# The variable names are the names the workflows use. Adding one here is the decision to give CI a
# new credential, the way adding to `ALLOWED` in crates/xtask/src/verify_docs.rs used to be.

# Both environments: the deploy (docs/DEPLOYMENT.md §2). The provider acts with this one too.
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
variable "NPM_TOKEN" {
  type      = string
  default   = null
  sensitive = true
}

output "secrets" {
  sensitive = true
  value = { for name, value in {
    CLOUDFLARE_ACCOUNT_ID    = var.account_id
    CLOUDFLARE_API_TOKEN     = var.CLOUDFLARE_API_TOKEN
    WORKER_CF_API_TOKEN      = var.WORKER_CF_API_TOKEN
    CANARY_CF_API_TOKEN      = var.CANARY_CF_API_TOKEN
    HOMEBREW_TAP_DEPLOY_KEY  = var.HOMEBREW_TAP_DEPLOY_KEY
    FULL_PAT                 = var.FULL_PAT
    APT_GPG_PRIVATE_KEY      = var.APT_GPG_PRIVATE_KEY
    APT_R2_ACCESS_KEY_ID     = var.APT_R2_ACCESS_KEY_ID
    APT_R2_SECRET_ACCESS_KEY = var.APT_R2_SECRET_ACCESS_KEY
    NPM_TOKEN                = var.NPM_TOKEN
  } : name => value if value != null }
}
