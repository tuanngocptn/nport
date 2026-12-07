/**
 * `operator.toml` → the three wrangler configs a node operator deploys (`scripts/operator.mjs`).
 *
 * Pure: reads text, returns objects. Everything that touches the network or wrangler lives in the
 * script, so this half can be tested without either.
 */

import { createHash } from "node:crypto"
import { join } from "node:path"

import { loadWranglerConfig, ROOT } from "./wrangler-config.mjs"

/**
 * Parses the flat `key = value` subset of TOML that `operator.toml` uses: strings, booleans,
 * comments. shortcut: no tables, arrays or numbers; use a real TOML parser if the file ever needs them.
 */
export function parseToml(text) {
  const out = {}
  for (const [index, raw] of text.split("\n").entries()) {
    const line = raw.trim()
    if (line === "" || line.startsWith("#")) continue
    const match = /^([A-Za-z_][\w-]*)\s*=\s*("(?:[^"\\]|\\.)*"|true|false)\s*(?:#.*)?$/.exec(line)
    if (!match)
      throw new Error(`operator.toml line ${index + 1}: expected key = "value", true or false`)
    const [, key, value] = match
    out[key] = value === "true" ? true : value === "false" ? false : JSON.parse(value)
  }
  return out
}

const HEX32 = /^[0-9a-f]{32}$/
const LABEL = /^[a-z0-9](?:[a-z0-9-]{0,61}[a-z0-9])?$/
const DOMAIN = /^(?:[a-z0-9](?:[a-z0-9-]{0,61}[a-z0-9])?\.)+[a-z]{2,}$/

/** Checks every field and fills the defaults. Throws one message listing everything wrong. */
export function validate(raw) {
  const config = {
    domain: String(raw.domain ?? "")
      .trim()
      .toLowerCase(),
    account_id: String(raw.account_id ?? "").trim(),
    zone_id: String(raw.zone_id ?? "").trim(),
    gateway: String(raw.gateway ?? "gw")
      .trim()
      .toLowerCase(),
    // Listing is an opt-in someone wrote down (docs/SELF_HOSTING.md): omitted means private.
    public: raw.public ?? false,
    registry: String(raw.registry ?? "").trim(),
    updater: raw.updater ?? true,
    // What the directory shows, and names nobody may claim on this node. All optional.
    name: String(raw.name ?? "").trim(),
    region: String(raw.region ?? "").trim(),
    abuse_contact: String(raw.abuse_contact ?? "").trim(),
    reserved: String(raw.reserved ?? "")
      .split(",")
      .map((name) => name.trim().toLowerCase())
      .filter(Boolean),
  }
  const problems = []
  if (!DOMAIN.test(config.domain))
    problems.push('domain: a domain on Cloudflare, like "example.com"')
  if (!HEX32.test(config.account_id))
    problems.push("account_id: 32 hex characters, from the zone's Overview page")
  if (!HEX32.test(config.zone_id))
    problems.push("zone_id: 32 hex characters, from the zone's Overview page")
  if (!LABEL.test(config.gateway)) problems.push('gateway: one hostname label, like "gw"')
  // The key was `api` until ADR-0108; ignoring it would quietly move an operator's gateway.
  if (raw.api !== undefined)
    problems.push(`api: renamed to gateway, so write gateway = "${raw.api}"`)
  if (typeof config.public !== "boolean") problems.push("public: true or false")
  if (typeof config.updater !== "boolean") problems.push("updater: true or false")
  if (config.public && !/^https:\/\/[^/]+$/.test(config.registry)) {
    problems.push(
      'registry: the server list\'s https URL with no path, like "https://gw.nport.link"',
    )
  }
  // The registry's bounds (`packages/contract/src/node.ts`): past them it refuses the registration.
  if (config.name.length > 40) problems.push("name: at most 40 characters")
  if (config.region.length > 32) problems.push('region: at most 32 characters, like "apac"')
  if (config.abuse_contact.length > 254) problems.push("abuse_contact: at most 254 characters")
  const badReserved = config.reserved.filter((name) => !LABEL.test(name))
  if (badReserved.length > 0)
    problems.push(`reserved: hostname labels separated by commas, not ${badReserved.join(", ")}`)
  if (problems.length > 0)
    throw new Error(`operator.toml needs fixing:\n  - ${problems.join("\n  - ")}`)
  return config
}

/**
 * Why `domain` should be the zone itself, or `null` when it is. Cloudflare's free Universal SSL
 * certificate covers the zone and one level below it, so with `domain` a subdomain of the zone
 * every tunnel URL and the gateway are two levels down and get no certificate.
 */
export function certificateProblem(domain, zoneName) {
  if (domain === zoneName.toLowerCase()) return null
  return `domain "${domain}" is below the zone "${zoneName}", so tunnel URLs like myapp.${domain} are two levels deep and Cloudflare's free certificate does not cover them. Use domain = "${zoneName}" unless the zone has Advanced Certificate Manager`
}

/** The node id the registry expects: `nodeIdFor` in `packages/contract/src/node.ts` (ADR-0096). */
export function nodeIdFor(domain) {
  return createHash("sha256").update(domain.toLowerCase()).digest("hex").slice(0, 8)
}

/** Where clients reach this node: the gateway's custom domain. */
export function publicUrl(config) {
  return `https://${config.gateway}.${config.domain}`
}

/**
 * The repo's own `wrangler.jsonc` for an app, re-aimed at the operator's account.
 *
 * Starts from the committed file so limits, Durable Objects and migrations stay exactly what a release
 * expects; only identity changes. `env` goes because it describes our staging, and `main` becomes
 * absolute because the generated file lives in `.wrangler/`, not beside the source.
 */
function base(app, config) {
  const {
    env: _ours,
    $schema: _schema,
    ...wrangler
  } = loadWranglerConfig(`apps/${app}/wrangler.jsonc`)
  return {
    ...wrangler,
    main: join(ROOT, "apps", app, wrangler.main),
    account_id: config.account_id,
  }
}

/** The three configs, keyed by app directory, in deploy order: the gateway binds to the node. */
export function wranglerConfigs(config) {
  const node = base("node", config)
  const vars = { ...node.vars }
  // REGISTRY_URL is the switch: unset, the node never registers and stays private (src/register.ts).
  delete vars.PUBLIC_URL
  delete vars.REGISTRY_URL
  if (config.public) {
    vars.PUBLIC_URL = publicUrl(config)
    vars.REGISTRY_URL = config.registry
  }
  const extra = {
    NODE_NAME: config.name,
    NODE_REGION: config.region,
    ABUSE_CONTACT: config.abuse_contact,
    RESERVED_SUBDOMAINS: config.reserved.join(","),
  }
  // Always written, empty included: the committed top-level values describe our node, not theirs.
  Object.assign(vars, extra)
  const gateway = base("gateway", config)
  const configs = {
    node: { ...node, vars },
    gateway: {
      ...gateway,
      routes: [{ pattern: `${config.gateway}.${config.domain}`, custom_domain: true }],
      // No REGISTRY: an operator runs a node, not a directory (apps/gateway/CLAUDE.md rule 5).
      services: gateway.services.filter((service) => service.binding === "NODE"),
    },
  }
  if (config.updater) configs.updater = base("updater", config)
  return configs
}
