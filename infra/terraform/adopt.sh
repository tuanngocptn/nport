#!/usr/bin/env bash
# Rebuilds this environment's Terraform state from what is live in Cloudflare (ADR-0120).
#
#   infra/terraform/adopt.sh
#
# For an empty state with the resources already there: the move off HCP, whose state could not be
# read while HCP was down, and any later loss of the state bucket. Each resource Terraform manages is
# imported if it exists and left for `terraform apply` to create if not, and one already in state is
# skipped, so running it twice changes nothing.
#
# Needs what the deploy's Terraform job has: AWS_ENDPOINT_URL_S3, AWS_ACCESS_KEY_ID,
# AWS_SECRET_ACCESS_KEY for the state, and TF_VAR_account_id, TF_VAR_zone_name,
# TF_VAR_CLOUDFLARE_API_TOKEN. Run `terraform init` first.
set -euo pipefail
cd "$(dirname "$0")"

account=${TF_VAR_account_id:?} zone=${TF_VAR_zone_name:?}
cf() {
  curl -fsS -H "Authorization: Bearer ${TF_VAR_CLOUDFLARE_API_TOKEN:?}" "https://api.cloudflare.com/client/v4$1" |
    python3 -c "import json,sys; r=json.load(sys.stdin)['result']; print($2)"
}

zone_id=$(cf "/zones?name=$zone&account.id=$account" "r[0]['id'] if r else ''")
[ -n "$zone_id" ] || { echo "no zone $zone in account $account"; exit 1; }
proof=$(cf "/zones/$zone_id/dns_records?type=TXT&name=_nport-node.$zone" "r[0]['id'] if r else ''")
ruleset=$(cf "/zones/$zone_id/rulesets" "next((x['id'] for x in r if x['phase']=='http_ratelimit' and x['kind']=='zone'),'')")
bucket=$(cf "/accounts/$account/r2/buckets" "'yes' if any(b['name']=='nport-apt' for b in r['buckets']) else ''")
domain=$(cf "/accounts/$account/r2/buckets/nport-apt/domains/custom" "'yes' if any(d['domain']=='apt.$zone' for d in r['domains']) else ''" 2>/dev/null || true)
apt_domain=apt.$zone

have=$(terraform state list 2>/dev/null || true)
adopt() {
  local address=$1 id=$2
  if grep -qxF "$address" <<<"$have"; then
    echo "already in state: $address"
  elif [ -z "$id" ]; then
    echo "not in Cloudflare, apply will create it: $address"
  else
    terraform import -input=false "$address" "$id" >/dev/null && echo "imported: $address"
  fi
}

adopt 'cloudflare_dns_record.node_proof[0]' "${proof:+$zone_id/$proof}"
for setting in always_use_https min_tls_version tls_1_3 ipv6; do
  adopt "cloudflare_zone_setting.$setting[0]" "$zone_id/$setting"
done
adopt 'cloudflare_ruleset.api_rate_limit[0]' "${ruleset:+zones/$zone_id/$ruleset}"
adopt 'cloudflare_r2_bucket.apt[0]' "${bucket:+$account/nport-apt/default}"

# The provider has no import for this one (5.23 to 5.30), so the existing domain is written into the
# state as the API describes it, and the next refresh reads the rest. shortcut: hand-built state
# entry, replace with an `adopt` line once the provider implements ImportState.
address='cloudflare_r2_custom_domain.apt[0]'
if grep -qxF "$address" <<<"$have"; then
  echo "already in state: $address"
elif [ -z "$domain" ]; then
  echo "not in Cloudflare, apply will create it: $address"
else
  state=$(mktemp)
  terraform state pull >"$state"
  cf "/accounts/$account/r2/buckets/nport-apt/domains/custom/$apt_domain" "__import__('json').dumps(r)" |
    python3 -c '
import json, sys
path, account = sys.argv[1], sys.argv[2]
live = json.load(sys.stdin)
state = json.load(open(path))
state["serial"] += 1
state["resources"].append({
    "mode": "managed", "type": "cloudflare_r2_custom_domain", "name": "apt",
    "provider": "provider[\"registry.terraform.io/cloudflare/cloudflare\"]",
    "instances": [{"index_key": 0, "schema_version": 0, "sensitive_attributes": [], "attributes": {
        "account_id": account, "bucket_name": "nport-apt", "jurisdiction": "default",
        "domain": live["domain"], "zone_id": live["zoneId"], "zone_name": live["zoneName"],
        "enabled": live["enabled"], "min_tls": live.get("minTLS"), "ciphers": live.get("ciphers"),
        "status": live["status"]}}]})
json.dump(state, open(path, "w"))
' "$state" "$account"
  terraform state push "$state" && echo "written into state: $address"
  rm -f "$state"
fi
