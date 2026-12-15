#!/usr/bin/env bash
# Reads CI credentials out of Infisical, signing in with this job's GitHub OIDC token (ADR-0120).
#
#   scripts/ci/secrets.sh <staging|production> NAME…
#
# No stored secret is involved: Infisical trusts the token GitHub mints for this job, and each
# environment's machine identity accepts only the subjects its OIDC binding names (docs/DEPLOYMENT.md
# § Secrets). The job needs `permissions: id-token: write`.
#
# In Actions each value is masked, then written as a step output of the same name, so a step reads
# it as `steps.<id>.outputs.NAME` and nothing else in the job sees it. Outside Actions, set
# INFISICAL_TOKEN (`infisical login`, then `export INFISICAL_TOKEN=$(infisical user get token --plain)`)
# and it prints only each name's length and a hash prefix, which is how to check a value landed
# without showing it.
set -euo pipefail

environment=${1:?usage: secrets.sh <staging|production> NAME...}
shift

# Not secrets: they name things, and grant nothing without a token GitHub signed for this repository.
# One project per environment, because each identity may read only its own and the free plan has no
# per-environment roles.
api=https://app.infisical.com/api
case $environment in
  staging) project=2b269fd4-0008-4d4c-b746-49eca8f3048b identity=376ba133-d7f7-43ac-a741-64287aee32c8 slug=staging ;;
  production) project=b1c22be7-7027-4ca2-899d-49cdff9ac82d identity=50555422-93dd-4e79-8cce-cc340b47005e slug=prod ;;
  *)
    echo "::error::unknown environment $environment"
    exit 1
    ;;
esac

json() { python3 -c "import json,sys; print(json.load(sys.stdin)$1)"; }

token=${INFISICAL_TOKEN:-}
if [ -z "$token" ]; then
  : "${ACTIONS_ID_TOKEN_REQUEST_URL:?no OIDC token: give the job permissions: id-token: write}"
  jwt=$(curl -fsS -H "Authorization: Bearer $ACTIONS_ID_TOKEN_REQUEST_TOKEN" \
    "$ACTIONS_ID_TOKEN_REQUEST_URL&audience=infisical" | json "['value']")
  token=$(curl -fsS -X POST "$api/v1/auth/oidc-auth/login" -H "Content-Type: application/json" \
    --data "{\"identityId\":\"$identity\",\"jwt\":\"$jwt\"}" | json "['accessToken']") || {
    echo "::error::Infisical refused this job's OIDC token for $environment: is this job allowed by the identity's subject binding?"
    exit 1
  }
fi

curl -fsS -H "Authorization: Bearer $token" \
  "$api/v3/secrets/raw?workspaceId=$project&environment=$slug&secretPath=/" | python3 -c '
import hashlib, json, os, secrets, sys
environment, names = sys.argv[1], sys.argv[2:]
values = {s["secretKey"]: s["secretValue"] for s in json.load(sys.stdin)["secrets"]}
missing = [n for n in names if not values.get(n)]
for n in missing:
    print(f"::error::Infisical nport-{environment} has no {n}: add it there")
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
' "$environment" "$@"
