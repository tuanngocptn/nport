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
 * whole numbers, comments. shortcut: no tables, arrays or floats; use a real TOML parser if the file
 * ever needs them.
 */
export function parseToml(text) {
  const out = {}
  for (const [index, raw] of text.split("\n").entries()) {
    const line = raw.trim()
    if (line === "" || line.startsWith("#")) continue
    const match =
      /^([A-Za-z_][\w-]*)\s*=\s*("(?:[^"\\]|\\.)*"|true|false|-?(?:0|[1-9]\d*))\s*(?:#.*)?$/.exec(
        line,
      )
    if (!match)
      throw new Error(
        `operator.toml line ${index + 1}: expected key = "value", a whole number, true or false`,
      )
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
    // Where abuse reports go, and names nobody may claim on this node. Both optional.
    abuse_contact: String(raw.abuse_contact ?? "").trim(),
    // A second server in an account that already has one names itself here (ADR-0116). Optional.
    instance: String(raw.instance ?? "")
      .trim()
      .toLowerCase(),
    // A line for the people using this server, shown beside its domain. Optional.
    message: String(raw.message ?? "").trim(),
    reserved: String(raw.reserved ?? "")
      .split(",")
      .map((name) => name.trim().toLowerCase())
      .filter(Boolean),
    // Limits. An operator's server is more relaxed than the public one in apps/node/wrangler.jsonc.
    tunnel_hours: raw.tunnel_hours ?? 0,
    tunnels_per_ip: raw.tunnels_per_ip ?? 50,
    creates_per_hour: raw.creates_per_hour ?? 250,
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
  if (config.instance && !/^[a-z0-9]{1,20}$/.test(config.instance))
    problems.push('instance: letters and digits only, like "node"')
  if (typeof config.public !== "boolean") problems.push("public: true or false")
  if (typeof config.updater !== "boolean") problems.push("updater: true or false")
  if (config.public && !/^https:\/\/[^/]+$/.test(config.registry)) {
    problems.push(
      'registry: the server list\'s https URL with no path, like "https://gw.nport.link"',
    )
  }
  // The registry's bounds (`packages/contract/src/node.ts`): past them it refuses the registration.
  if (config.abuse_contact.length > 254) problems.push("abuse_contact: at most 254 characters")
  // The node cuts a longer one at 140 (`cleanNodeMessage`); saying so here beats a silent cut.
  if (config.message.length > 140) problems.push("message: at most 140 characters, one line")
  const badReserved = config.reserved.filter((name) => !LABEL.test(name))
  if (badReserved.length > 0)
    problems.push(`reserved: hostname labels separated by commas, not ${badReserved.join(", ")}`)
  const whole = (value, min) => Number.isSafeInteger(value) && value >= min
  if (!whole(config.tunnel_hours, 0))
    problems.push("tunnel_hours: a whole number of hours, or 0 for no time limit")
  if (!whole(config.tunnels_per_ip, 1)) problems.push("tunnels_per_ip: a whole number, at least 1")
  if (!whole(config.creates_per_hour, 1))
    problems.push("creates_per_hour: a whole number, at least 1")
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

/**
 * The three configs, keyed by app directory, in deploy order: the gateway binds to the node.
 *
 * With `instance`, every Worker, the tunnel prefix and the gateway's rate-limit namespace get their
 * own name, so a second server can share an account with a first (ADR-0116). The prefixes cannot
 * collide: `nport-` is the default and an instance's is `nport<letters and digits>-`, so neither
 * ever starts another.
 */
export function wranglerConfigs(config) {
  const named = (app) => {
    const wrangler = base(app, config)
    return config.instance ? { ...wrangler, name: `${wrangler.name}-${config.instance}` } : wrangler
  }
  const node = named("node")
  const vars = { ...node.vars }
  // REGISTRY_URL is the switch: unset, the node never registers and stays private (src/register.ts).
  delete vars.PUBLIC_URL
  delete vars.REGISTRY_URL
  if (config.public) {
    vars.PUBLIC_URL = publicUrl(config)
    vars.REGISTRY_URL = config.registry
  }
  const extra = {
    ABUSE_CONTACT: config.abuse_contact,
    NODE_MESSAGE: config.message,
    RESERVED_SUBDOMAINS: config.reserved.join(","),
  }
  // Always written, empty included: the committed top-level values describe our node, not theirs.
  Object.assign(vars, extra)
  vars.LEASE_TTL_SECONDS = config.tunnel_hours * 3600
  vars.MAX_CONCURRENT_PER_SOURCE = config.tunnels_per_ip
  vars.MAX_CREATES_PER_HOUR_PER_SOURCE = config.creates_per_hour
  if (config.instance) vars.TUNNEL_PREFIX = `nport${config.instance}-`
  const gateway = named("gateway")
  const configs = {
    node: { ...node, vars },
    gateway: {
      ...gateway,
      routes: [{ pattern: `${config.gateway}.${config.domain}`, custom_domain: true }],
      // No REGISTRY: an operator runs a node, not a directory (apps/gateway/CLAUDE.md rule 5).
      services: gateway.services
        .filter((service) => service.binding === "NODE")
        .map((service) => ({ ...service, service: node.name })),
      // A namespace is per account: a second gateway sharing the first's would share its buckets.
      ...(config.instance && {
        ratelimits: gateway.ratelimits.map((limit) => ({
          ...limit,
          namespace_id: String(2000 + (Number.parseInt(nodeIdFor(config.instance), 16) % 1000)),
        })),
      }),
    },
  }
  if (config.updater) {
    const updater = named("updater")
    configs.updater = config.instance
      ? {
          ...updater,
          vars: {
            ...updater.vars,
            NODE_SCRIPT_NAME: node.name,
            GATEWAY_SCRIPT_NAME: gateway.name,
          },
        }
      : updater
  }
  return configs
}
