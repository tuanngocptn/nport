#!/usr/bin/env node
/**
 * Reads the ingress configuration Cloudflare holds for a tunnel — the one thing defect 205 needs and
 * cannot get from outside.
 *
 *   node scripts/inspect-tunnel-config.mjs --zone nport.online
 *   node scripts/inspect-tunnel-config.mjs --zone nport.online --host nport-abc123.nport.online
 *
 * ## Why this exists rather than a fix
 *
 * Defect 205: tunnels provisioned in quick succession come up dead — routable never, while the
 * connector reports four QUIC connections up. Six hypotheses about it have been wrong. Two survive,
 * and **both are questions about state only Cloudflare can answer**:
 *
 *   1. does ADR-0071's `putTunnelConfiguration` write actually land, or does the API accept a PUT
 *      against a tunnel that is not yet consistent and lose it?
 *   2. is the rule there but arrived *after* the connector registered, leaving the edge holding an
 *      empty ingress for that tunnel?
 *
 * A dead tunnel and a live one are indistinguishable from the client. This prints the difference:
 * run it against a hostname that never served and one that did, and compare.
 *
 * **Deliberately not a fix, and deliberately not in the provisioning path.** The obvious change —
 * read back the configuration after writing it — adds a Cloudflare call to every provision, and the
 * one measured signal in this defect is that *rate* correlates with failure. Adding API pressure to
 * a fault that worsens with API pressure, on a hypothesis nobody has confirmed, is how a diagnosis
 * becomes a second defect. Confirm first, with this; then decide.
 *
 * ## Credentials
 *
 * `CLOUDFLARE_API_TOKEN` and `CLOUDFLARE_ACCOUNT_ID`, the same pair `wrangler deploy` uses.
 * **Read-only** — it lists and gets, and never writes or deletes, so it
 * needs nothing `docs/ARCHITECTURE.md` §7 would want an ownership proof for.
 */
const API = "https://api.cloudflare.com/client/v4"

const args = process.argv.slice(2)
const flag = (name) => {
  const at = args.indexOf(`--${name}`)
  return at === -1 ? undefined : args[at + 1]
}

const zoneName = flag("zone")
const host = flag("host")
const limit = Number(flag("limit") ?? "10")

if (!zoneName) {
  console.error("usage: inspect-tunnel-config.mjs --zone <name> [--host <fqdn>] [--limit <n>]")
  process.exit(2)
}

const token = process.env.CLOUDFLARE_API_TOKEN
const account = process.env.CLOUDFLARE_ACCOUNT_ID
if (!token || !account) {
  console.error(
    "inspect-tunnel-config: CLOUDFLARE_API_TOKEN and CLOUDFLARE_ACCOUNT_ID are required",
  )
  process.exit(1)
}

/** Throws on a Cloudflare envelope that reports failure, so a 200-with-errors is not a success. */
async function cf(path) {
  const response = await fetch(`${API}${path}`, {
    headers: { authorization: `Bearer ${token}`, "content-type": "application/json" },
  })
  const body = await response.json()
  if (!body.success) {
    const detail = (body.errors ?? []).map((e) => `${e.code}: ${e.message}`).join("; ")
    throw new Error(`GET ${path} — ${detail || response.status}`)
  }
  return body.result
}

const zones = await cf(`/zones?name=${encodeURIComponent(zoneName)}`)
const zone = zones[0]
if (!zone) {
  console.error(`inspect-tunnel-config: no zone named ${zoneName}`)
  process.exit(1)
}

/**
 * The CNAMEs a tunnel provisions, newest first.
 *
 * Matched on the `cfargotunnel.com` target rather than on the name, because the name is whatever
 * subdomain somebody claimed and the target is what makes it a tunnel record.
 */
const records = (await cf(`/zones/${zone.id}/dns_records?type=CNAME&per_page=200`))
  .filter((record) => String(record.content).endsWith(".cfargotunnel.com"))
  .filter((record) => (host ? record.name === host : true))
  .sort((a, b) => String(b.created_on).localeCompare(String(a.created_on)))
  .slice(0, limit)

if (records.length === 0) {
  console.log(`no tunnel CNAMEs in ${zoneName}${host ? ` for ${host}` : ""}`)
  process.exit(0)
}

console.log(`${records.length} tunnel record(s) in ${zoneName}\n`)

for (const record of records) {
  // `<tunnel-id>.cfargotunnel.com` — the id is the label, and it is what the configurations endpoint
  // is keyed by.
  const tunnelId = String(record.content).replace(/\.cfargotunnel\.com$/, "")
  let verdict
  try {
    const config = await cf(`/accounts/${account}/cfd_tunnel/${tunnelId}/configurations`)
    const ingress = config?.config?.ingress ?? []
    const named = ingress.filter((rule) => typeof rule.hostname === "string")
    if (named.length === 0) {
      // The shape defect 205 predicts if the write is accepted and lost: a tunnel with only the
      // catch-all, so the edge has no rule for the hostname and answers 522.
      verdict = `NO HOSTNAME RULE — ingress is ${JSON.stringify(ingress)}`
    } else if (named.some((rule) => rule.hostname === record.name)) {
      verdict = `ok — ${named.map((r) => r.hostname).join(", ")}`
    } else {
      verdict = `WRONG HOSTNAME — rule names ${named.map((r) => r.hostname).join(", ")}`
    }
  } catch (error) {
    verdict = `configuration unreadable — ${error instanceof Error ? error.message : error}`
  }

  console.log(`  ${record.name}`)
  console.log(`    tunnel  ${tunnelId}`)
  console.log(`    created ${record.created_on}`)
  console.log(`    ingress ${verdict}\n`)
}
