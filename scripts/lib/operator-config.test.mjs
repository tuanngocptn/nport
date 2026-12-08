import assert from "node:assert/strict"
import { test } from "node:test"

import {
  certificateProblem,
  nodeIdFor,
  parseToml,
  validate,
  wranglerConfigs,
} from "./operator-config.mjs"

const GOOD = {
  domain: "Example.com",
  account_id: "0123456789abcdef0123456789abcdef",
  zone_id: "fedcba9876543210fedcba9876543210",
  registry: "https://gw.nport.online",
  public: true,
}

test("reads strings, booleans and comments", () => {
  const parsed = parseToml('# c\ndomain = "a.b" # trailing\npublic = false\n\nupdater = true\n')
  assert.deepEqual(parsed, { domain: "a.b", public: false, updater: true })
})

test("refuses a line it cannot read rather than guessing", () => {
  assert.throws(() => parseToml("domain = a.b"), /line 1/)
})

test("fills defaults and lowercases the domain", () => {
  const config = validate(GOOD)
  assert.equal(config.domain, "example.com")
  assert.equal(config.gateway, "gw")
  assert.equal(config.updater, true)
  assert.equal(validate({ ...GOOD, public: undefined }).public, false, "listing is never a default")
})

test("names every problem at once", () => {
  assert.throws(
    () => validate({ domain: "nope", account_id: "x", zone_id: "", public: true }),
    (error) =>
      ["domain", "account_id", "zone_id", "registry"].every((f) => error.message.includes(f)),
  )
})

test("a private node needs no registry", () => {
  assert.doesNotThrow(() => validate({ ...GOOD, registry: "", public: false }))
})

test("the node id matches the contract's (nport.link is a0635adf, ADR-0096)", () => {
  assert.equal(nodeIdFor("nport.link"), "a0635adf")
  assert.equal(nodeIdFor("NPORT.link"), "a0635adf")
})

test("a public node points at its own gateway and the directory", () => {
  const { node, gateway, updater } = wranglerConfigs(validate(GOOD))
  assert.equal(node.vars.PUBLIC_URL, "https://gw.example.com")
  assert.equal(node.vars.REGISTRY_URL, "https://gw.nport.online")
  assert.deepEqual(gateway.routes, [{ pattern: "gw.example.com", custom_domain: true }])
  assert.deepEqual(
    gateway.services.map((s) => s.binding),
    ["NODE"],
  )
  for (const config of [node, gateway, updater]) {
    assert.equal(config.account_id, GOOD.account_id)
    assert.equal(config.env, undefined, "our staging block must not reach an operator")
    assert.ok(
      config.main.startsWith("/"),
      "main is absolute so the generated file can live anywhere",
    )
  }
  // Untouched: no route on the node, ever (apps/node/CLAUDE.md).
  assert.equal(node.routes, undefined)
  assert.equal(node.workers_dev, false)
})

test("a private node never registers, and no updater means no updater config", () => {
  const configs = wranglerConfigs(validate({ ...GOOD, public: false, updater: false }))
  assert.equal(configs.node.vars.REGISTRY_URL, undefined)
  assert.equal(configs.node.vars.PUBLIC_URL, undefined)
  assert.equal(configs.updater, undefined)
})

test("a domain below its zone is flagged, because the free certificate stops one level down", () => {
  assert.equal(certificateProblem("example.com", "example.com"), null)
  assert.equal(certificateProblem("example.com", "Example.com"), null)
  assert.match(
    certificateProblem("tunnels.example.com", "example.com"),
    /Use domain = "example.com"/,
  )
})

test("the old api key is refused with its new name, not silently ignored", () => {
  assert.throws(
    () => validate({ ...GOOD, api: "tunnel" }),
    /api: renamed to gateway, so write gateway = "tunnel"/,
  )
})

test("what the operator says about the node reaches the node's vars", () => {
  const { node } = wranglerConfigs(
    validate({
      ...GOOD,
      abuse_contact: "abuse@example.com",
      message: " Chúc anh em code vui ",
      reserved: "Shop, mail2",
    }),
  )
  assert.equal(node.vars.ABUSE_CONTACT, "abuse@example.com")
  assert.equal(node.vars.NODE_MESSAGE, "Chúc anh em code vui")
  assert.equal(node.vars.RESERVED_SUBDOMAINS, "shop,mail2")
  const bare = wranglerConfigs(validate(GOOD)).node.vars
  // Empty is unset to the node (src/register.ts), and overwrites whatever our committed file says.
  assert.equal(bare.ABUSE_CONTACT, "")
  assert.equal(bare.NODE_MESSAGE, "")
  assert.equal(bare.RESERVED_SUBDOMAINS, "")
})

test("refuses a reserved name that is not a label, and a contact too long to register", () => {
  assert.throws(
    () =>
      validate({
        ...GOOD,
        reserved: "shop, bad name",
        abuse_contact: "x".repeat(255),
        message: "x".repeat(141),
      }),
    (error) =>
      error.message.includes("bad name") &&
      error.message.includes("abuse_contact: at most 254") &&
      error.message.includes("message: at most 140"),
  )
})

test("the domain describes the server, so a name or region is never sent (ADR-0111)", () => {
  const { vars } = wranglerConfigs(validate({ ...GOOD, name: "My server", region: "apac" })).node
  assert.equal("NODE_NAME" in vars, false)
  assert.equal("NODE_REGION" in vars, false)
})

test("limits reach the node's vars, and 0 hours means no time limit", () => {
  const parsed = parseToml("tunnel_hours = 0\ntunnels_per_ip = 10\ncreates_per_hour = 100\n")
  const { vars } = wranglerConfigs(validate({ ...GOOD, ...parsed })).node
  assert.equal(vars.LEASE_TTL_SECONDS, 0)
  assert.equal(vars.MAX_CONCURRENT_PER_SOURCE, 10)
  assert.equal(vars.MAX_CREATES_PER_HOUR_PER_SOURCE, 100)
  assert.equal(
    wranglerConfigs(validate({ ...GOOD, tunnel_hours: 24 })).node.vars.LEASE_TTL_SECONDS,
    86400,
  )
  // Unset is an operator's default, not the public server's.
  const bare = wranglerConfigs(validate(GOOD)).node.vars
  assert.equal(bare.LEASE_TTL_SECONDS, 0)
  assert.equal(bare.MAX_CONCURRENT_PER_SOURCE, 50)
  assert.equal(bare.MAX_CREATES_PER_HOUR_PER_SOURCE, 250)
})

test("refuses a limit that is not a whole number in range", () => {
  assert.throws(
    () => validate({ ...GOOD, tunnel_hours: -1, tunnels_per_ip: 0, creates_per_hour: "20" }),
    (error) =>
      ["tunnel_hours", "tunnels_per_ip", "creates_per_hour"].every((f) =>
        error.message.includes(f),
      ),
  )
})

test("a second server in the account gets its own Workers, tunnel prefix and rate limits", () => {
  const first = wranglerConfigs(validate(GOOD))
  const second = wranglerConfigs(validate({ ...GOOD, instance: "Node", gateway: "node" }))
  assert.equal(second.node.name, "nport-node-node")
  assert.equal(second.gateway.name, "nport-gateway-node")
  assert.equal(second.updater.name, "nport-updater-node")
  assert.deepEqual(second.gateway.services, [{ binding: "NODE", service: "nport-node-node" }])
  assert.equal(second.updater.vars.NODE_SCRIPT_NAME, "nport-node-node")
  assert.equal(second.updater.vars.GATEWAY_SCRIPT_NAME, "nport-gateway-node")
  assert.equal(second.node.vars.TUNNEL_PREFIX, "nportnode-")
  assert.notEqual(
    second.gateway.ratelimits[0].namespace_id,
    first.gateway.ratelimits[0].namespace_id,
  )
  // Without an instance nothing changes, so existing servers redeploy onto the same Workers.
  assert.equal(first.node.name, "nport-node")
  assert.equal(first.node.vars.TUNNEL_PREFIX, undefined)
  assert.equal(first.updater.vars?.NODE_SCRIPT_NAME, undefined)
})

test("refuses an instance that is not letters and digits", () => {
  assert.throws(() => validate({ ...GOOD, instance: "a-b" }), /instance/)
})
