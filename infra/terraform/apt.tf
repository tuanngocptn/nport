# The apt repository for the CLI (ADR-0086): apt.<zone>, served straight from an R2 bucket.
#
# `.github/workflows/release-cli.yml` fills it with the S3 API on every CLI release. Only production's
# is published to; staging gets an identical, empty one, because this configuration is the same for
# both by construction (ADR-0038) and an unused bucket costs nothing.

resource "cloudflare_r2_bucket" "apt" {
  count      = local.cloudflare ? 1 : 0
  account_id = var.account_id
  name       = "nport-apt"
}

# Public read through a custom domain, never the r2.dev URL: the domain is what users put in their
# sources list, so it has to outlive any change to how the bucket is exposed.
resource "cloudflare_r2_custom_domain" "apt" {
  count       = local.cloudflare ? 1 : 0
  account_id  = var.account_id
  bucket_name = cloudflare_r2_bucket.apt[0].name
  domain      = "apt.${var.zone_name}"
  zone_id     = data.cloudflare_zone.this[0].zone_id
  enabled     = true
  min_tls     = "1.2"
}
