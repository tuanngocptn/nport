#!/usr/bin/env bash
# Reads CI credentials out of an HCP Terraform workspace (ADR-0091, ADR-0099, infra/terraform/credentials.tf).
#
#   TF_API_TOKEN=… scripts/ci/hcp-secrets.sh <workspace> NAME…
#
# In Actions each value is masked, then written as a step output of the same name, so a step reads
# it as `steps.<id>.outputs.NAME` and nothing else in the job sees it. Outside Actions it prints only
# each name's length and a hash prefix, which is how to check a value landed without showing it.
set -euo pipefail

workspace=${1:?usage: hcp-secrets.sh <workspace> NAME...}
shift
: "${TF_API_TOKEN:?TF_API_TOKEN is not set: the repository secret docs/DEPLOYMENT.md §4 names}"
api=https://app.terraform.io/api/v2
auth="Authorization: Bearer $TF_API_TOKEN"

field() { python3 -c "import json,sys; print(json.load(sys.stdin)$1)" 2>/dev/null; }
id=$(curl -fsS -H "$auth" "$api/organizations/NportLink/workspaces/$workspace" | field "['data']['id']") || {
  echo "::error::cannot read workspace $workspace: does it exist, and is TF_API_TOKEN a NportLink token?"
  exit 1
}
url=$(curl -fsS -H "$auth" "$api/workspaces/$id/current-state-version" |
  field "['data']['attributes']['hosted-state-download-url']") || {
  echo "::error::$workspace has no state. Set its variables in HCP and start a run (infra/terraform/credentials.tf)"
  exit 1
}

curl -fsSL -H "$auth" "$url" | python3 -c '
import hashlib, json, os, secrets, sys
workspace, names = sys.argv[1], sys.argv[2:]
values = json.load(sys.stdin).get("outputs", {}).get("secrets", {}).get("value", {})
missing = [n for n in names if not values.get(n)]
for n in missing:
    # credentials.tf builds this one from the plain account_id variable, not a variable of its name.
    hint = "set the variable account_id" if n == "CLOUDFLARE_ACCOUNT_ID" else f"add {n} as a sensitive variable"
    print(f"::error::{workspace} has no {n}: {hint} in HCP, then start a run")
if missing:
    sys.exit(1)
out = os.environ.get("GITHUB_OUTPUT")
if not out:
    for n in names:
        print(f"{n}: {len(values[n])} chars, sha256 {hashlib.sha256(values[n].encode()).hexdigest()[:12]}")
    sys.exit(0)
with open(out, "a") as f:
    for n in names:
        for line in values[n].splitlines():
            if line.strip():
                print(f"::add-mask::{line}")
        delimiter = secrets.token_hex(16)
        f.write(f"{n}<<{delimiter}\n{values[n]}\n{delimiter}\n")
' "$workspace" "$@"
