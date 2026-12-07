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
      name: " Ngoc's VPS ",
      region: "apac",
      abuse_contact: "abuse@example.com",
      reserved: "Shop, mail2",
    }),
  )
  assert.equal(node.vars.NODE_NAME, "Ngoc's VPS")
  assert.equal(node.vars.NODE_REGION, "apac")
  assert.equal(node.vars.ABUSE_CONTACT, "abuse@example.com")
  assert.equal(node.vars.RESERVED_SUBDOMAINS, "shop,mail2")
  const bare = wranglerConfigs(validate(GOOD)).node.vars
  // Empty is unset to the node (src/register.ts), and overwrites whatever our committed file says.
  assert.equal(bare.NODE_NAME, "")
  assert.equal(bare.RESERVED_SUBDOMAINS, "")
})

test("refuses a reserved name that is not a label, and a name too long to register", () => {
  assert.throws(
    () => validate({ ...GOOD, reserved: "shop, bad name", name: "x".repeat(41) }),
    (error) => error.message.includes("bad name") && error.message.includes("name: at most 40"),
  )
})
