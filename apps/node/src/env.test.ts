import { describe, expect, it } from "vitest"

import { gatewayLabel, missingBindings } from "./env"

const COMPLETE = {
  POW_SECRET: "s",
  IP_HASH_SECRET: "h",
  CF_API_TOKEN: "t",
  CF_ACCOUNT_ID: "a",
  CF_ZONE_ID: "z",
  CF_DOMAIN: "nport.test",
  LEASE_TTL_SECONDS: 14400,
  HEARTBEAT_GRACE_SECONDS: 120,
  ZONE_RECORD_LIMIT: 200,
  MIN_CLIENT_VERSION: "3.0.0",
  POW_DIFFICULTY_BITS: 20,
  POW_MAX_DIFFICULTY_BITS: 26,
  MAX_CONCURRENT_PER_SOURCE: 3,
  MAX_CREATES_PER_HOUR_PER_SOURCE: 20,
  // Object bindings. Presence is all that is checked, so a marker suffices.
  SUBDOMAIN_LEASE: {},
  REGISTRY: {},
  SOURCE_QUOTA: {},
  RATE_LIMITER: {},
} as unknown as Parameters<typeof missingBindings>[0]

describe("missingBindings", () => {
  it("reports nothing for a complete environment", () => {
    expect(missingBindings({ ...COMPLETE })).toEqual([])
  })

  it("catches an absent secret", () => {
    const { POW_SECRET: _omitted, ...rest } = COMPLETE
    expect(missingBindings(rest)).toContain("POW_SECRET")
  })

  it("treats an empty secret as missing", () => {
    // A secret rotated to empty is the failure mode that produced the WebCrypto DataError, and
    // it is indistinguishable from unset in practice.
    expect(missingBindings({ ...COMPLETE, POW_SECRET: "" })).toContain("POW_SECRET")
  })

  it("catches a numeric var that does not parse", () => {
    // `Number("")` is 0, so an empty LEASE_TTL_SECONDS would otherwise mean a zero-second lease —
    // a tunnel that expires the instant it is created.
    expect(missingBindings({ ...COMPLETE, LEASE_TTL_SECONDS: "" as never })).toContain(
      "LEASE_TTL_SECONDS",
    )
    expect(missingBindings({ ...COMPLETE, POW_DIFFICULTY_BITS: "abc" as never })).toContain(
      "POW_DIFFICULTY_BITS",
    )
  })

  it("accepts a numeric var supplied as a string, which is how Workers deliver them", () => {
    expect(missingBindings({ ...COMPLETE, LEASE_TTL_SECONDS: "14400" as never })).toEqual([])
  })

  it("does not require MIN_CLIENT_VERSION to be numeric", () => {
    expect(missingBindings({ ...COMPLETE, MIN_CLIENT_VERSION: "3.0.0-beta.1" })).toEqual([])
  })

  it("catches an absent Cloudflare credential", () => {
    // Required on every gated route, not only the provisioning one: a deployment that answers
    // `/v1/meta` happily while being unable to provision anything is the worst kind of half-working.
    const { CF_API_TOKEN: _omitted, ...rest } = COMPLETE
    expect(missingBindings(rest)).toContain("CF_API_TOKEN")
  })

  it("catches an absent object binding, not just the string ones", () => {
    // A `wrangler.jsonc` that does not declare a class the code exports fails at the first line that
    // touches the namespace, with `Cannot read properties of undefined` and no clue which one.
    const { SOURCE_QUOTA: _omitted, ...rest } = COMPLETE as Record<string, unknown>
    expect(missingBindings(rest as Parameters<typeof missingBindings>[0])).toContain("SOURCE_QUOTA")
  })

  it("accepts a tunnel prefix of its own, and refuses one that could match every tunnel", () => {
    expect(missingBindings({ ...COMPLETE, TUNNEL_PREFIX: "nportnode-" })).toEqual([])
    for (const bad of ["-", "nport", "Nport-", "nport--", "1nport-", "nport.x-"]) {
      expect(missingBindings({ ...COMPLETE, TUNNEL_PREFIX: bad })).toEqual(["TUNNEL_PREFIX"])
    }
  })

  it("lists every missing binding, not just the first", () => {
    // An operator fixing one at a time is a slow way to learn there were eighteen.
    expect(missingBindings({}).length).toBe(16)
  })
})

describe("gatewayLabel", () => {
  const at = (url: string | undefined) => gatewayLabel({ CF_DOMAIN: "abc.com", PUBLIC_URL: url })

  it("is the label directly under the zone", () => {
    expect(at("https://tunnel.abc.com")).toBe("tunnel")
    expect(at("https://TUNNEL.abc.com/")).toBe("tunnel")
  })

  it("is nothing when the gateway is not one label under the zone", () => {
    expect(at(undefined)).toBeUndefined()
    expect(at("")).toBeUndefined()
    expect(at("https://abc.com")).toBeUndefined()
    expect(at("https://a.b.abc.com")).toBeUndefined()
    expect(at("https://tunnel.notabc.com")).toBeUndefined()
  })
})
