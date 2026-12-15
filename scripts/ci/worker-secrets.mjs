#!/usr/bin/env node
/**
 * Each Worker's runtime secrets, and the job environment variable each one is read from (ADR-0120).
 *
 *   node scripts/ci/worker-secrets.mjs <worker> > secrets.json   # the file `wrangler secret bulk` takes
 *
 * The deploy job puts the values in its environment from Infisical (`scripts/ci/secrets.sh`) and from
 * the Terraform job's outputs. `pnpm deploy:check` compares this table with each Worker's `env.ts`,
 * so a secret the code requires and the deploy does not set fails the gate, not every request.
 */

import { fileURLToPath } from "node:url"

export const WORKER_SECRETS = {
  "nport-node": {
    // Never the registry's: one key for both would make a node's challenge redeemable at the
    // registry (ADR-0049). `pnpm deploy:check` fails if the two ever read the same variable.
    POW_SECRET: "NODE_POW_SECRET",
    // The only Cloudflare credential a Worker holds, made by hand (ADR-0043). Only the node gets it:
    // the gateway terminates every public request and must not be able to provision.
    CF_API_TOKEN: "WORKER_CF_API_TOKEN",
    CF_ACCOUNT_ID: "CLOUDFLARE_ACCOUNT_ID",
    CF_ZONE_ID: "ZONE_ID",
    CF_DOMAIN: "ZONE",
  },
  "nport-registry": { POW_SECRET: "REGISTRY_POW_SECRET" },
  // No Cloudflare credential: the gateway is the largest attack surface in a deployment (ADR-0049).
  "nport-gateway": { IP_HASH_SECRET: "IP_HASH_SECRET" },
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const worker = process.argv[2]
  const names = WORKER_SECRETS[worker]
  if (names === undefined) throw new Error(`unknown Worker ${worker}`)
  const missing = Object.values(names).filter((variable) => !process.env[variable])
  if (missing.length > 0) throw new Error(`${worker}: not set in this job: ${missing.join(", ")}`)
  const bundle = Object.fromEntries(
    Object.entries(names).map(([secret, variable]) => [secret, process.env[variable]]),
  )
  console.error(`secrets to sync: ${Object.keys(bundle).sort().join(", ")}`)
  process.stdout.write(JSON.stringify(bundle))
}
