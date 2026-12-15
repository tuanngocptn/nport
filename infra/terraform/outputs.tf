# Consumed by the deploy workflow, so nobody has to copy an identifier out of a dashboard and get
# one character wrong.

output "zone_id" {
  description = "The zone every tunnel is provisioned under. Also reaches the Worker as CF_ZONE_ID."
  value       = one(data.cloudflare_zone.this[*].zone_id)
}

output "zone_name" {
  description = "The apex domain. Also reaches the Worker as CF_DOMAIN."
  value       = var.zone_name
}

output "gateway_hostname" {
  description = "The control plane's hostname. The deploy workflow's health check uses it."
  value       = local.gateway_hostname
}

output "api_rate_limit" {
  description = "The edge rate limit as applied, for the runbook to quote rather than restate."
  value       = "${var.api_rate_limit_requests} requests / ${var.api_rate_limit_period}s per IP per colo, blocked for ${var.api_rate_limit_timeout}s"
}
