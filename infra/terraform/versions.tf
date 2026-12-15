# Terraform and provider pins.
#
# **One configuration, both environments.** Staging and production run the same infrastructure in
# separate Cloudflare accounts (ADR-0038); the only things that differ are the inputs — the account,
# the zone, and which state file the backend writes. Two directories would drift the first time
# somebody changed one and not the other, and the drift would be invisible until a production apply.
#
# Pinned exactly, for the same reason `rust-toolchain.toml` pins a stable version rather than
# `stable` (`docs/conventions/rust.md`): a provider that moves under a deploy is noise nobody needs
# mid-incident. The Cloudflare provider went through a generated rewrite at v5 with different
# resource shapes, so a floating major would not merely churn — it would fail to plan.

terraform {
  required_version = ">= 1.11"

  required_providers {
    cloudflare = {
      source  = "cloudflare/cloudflare"
      version = "~> 5.23"
    }
  }

  # State in an R2 bucket of the environment's own account, `nport-tfstate` (ADR-0120). It moved
  # off HCP Terraform when HCP went down for days and took every deploy and release with it: the
  # state and every CI credential lived there, and nothing could run without it.
  #
  # The bucket is made once by hand (docs/DEPLOYMENT.md § State), which is the bootstrap step HCP
  # avoided (ADR-0042). The endpoint is the only part that differs per environment, so the deploy
  # passes it as AWS_ENDPOINT_URL_S3 with the bucket's token as AWS_ACCESS_KEY_ID and
  # AWS_SECRET_ACCESS_KEY, and this block stays identical for staging and production.
  #
  # The run happens on the runner now, not on HCP: the deploy passes every input as TF_VAR_*.
  backend "s3" {
    bucket                      = "nport-tfstate"
    key                         = "terraform.tfstate"
    region                      = "auto"
    use_lockfile                = true
    use_path_style              = true
    skip_credentials_validation = true
    skip_metadata_api_check     = true
    skip_region_validation      = true
    skip_requesting_account_id  = true
    skip_s3_checksum            = true
  }
}

# The token comes from Infisical as TF_VAR_CLOUDFLARE_API_TOKEN, never a `.tfvars` file, which
# would be one `git add -A` away from the repository.
provider "cloudflare" {
  api_token = var.CLOUDFLARE_API_TOKEN
}
