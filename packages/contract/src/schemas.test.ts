import { describe, expect, it } from "vitest"
import {
  challengeResponseSchema,
  createTunnelResponseSchema,
  heartbeatResponseSchema,
  metaResponseSchema,
  tunnelStatusResponseSchema,
} from "./schemas"

// ADR-0110: 0 on the wire means "no time limit" for lease expiry and the tunnel duration, and
// nowhere else. These tests pin both halves: the widening reaches exactly those fields.

const UUID = "123e4567-e89b-42d3-a456-426614174000"

const createResponse = (expiresAt: number) => ({
  subdomain: "myapp",
  url: "https://myapp.nport.link",
  tunnelId: UUID,
  tunnelToken: "t",
  ownerToken: "o",
  expiresAt,
})

const leaseExpiryCases = {
  create_response: (n: number) => createTunnelResponseSchema.safeParse(createResponse(n)),
  heartbeat_response: (n: number) => heartbeatResponseSchema.safeParse({ expiresAt: n }),
  status_response: (n: number) =>
    tunnelStatusResponseSchema.safeParse({ subdomain: "myapp", active: true, expiresAt: n }),
}

describe("lease expiry on the wire", () => {
  for (const [name, parse] of Object.entries(leaseExpiryCases)) {
    it(`${name}_accepts_expires_at_zero_as_no_time_limit`, () => {
      expect(parse(0).success).toBe(true)
    })
    it(`${name}_accepts_a_real_timestamp`, () => {
      expect(parse(1_800_000_000_000).success).toBe(true)
    })
    it(`${name}_rejects_a_negative_expires_at`, () => {
      expect(parse(-1).success).toBe(false)
    })
    it(`${name}_rejects_a_non_integer_expires_at`, () => {
      expect(parse(1.5).success).toBe(false)
    })
  }

  it("status_response_still_allows_expires_at_to_be_absent", () => {
    expect(
      tunnelStatusResponseSchema.safeParse({ subdomain: "myapp", active: false }).success,
    ).toBe(true)
  })

  it("challenge_response_still_rejects_expires_at_zero", () => {
    const parse = (expiresAt: number) =>
      challengeResponseSchema.safeParse({ challenge: "c", difficulty: 8, expiresAt })
    expect(parse(1_800_000_000_000).success).toBe(true)
    expect(parse(0).success).toBe(false)
  })
})

describe("meta tunnelDurationMs", () => {
  const meta = (tunnelDurationMs: number) =>
    metaResponseSchema.safeParse({
      minClientVersion: "3.0.0",
      tunnelDurationMs,
      heartbeatIntervalMs: 30_000,
      powDifficulty: 8,
      maxConcurrentPerSource: 3,
      maxCreatesPerHourPerSource: 10,
    })

  it("accepts_zero_as_no_time_limit", () => {
    expect(meta(0).success).toBe(true)
  })
  it("accepts_four_hours", () => {
    expect(meta(14_400_000).success).toBe(true)
  })
  it("rejects_a_negative_duration", () => {
    expect(meta(-1).success).toBe(false)
  })
  it("rejects_a_non_integer_duration", () => {
    expect(meta(1.5).success).toBe(false)
  })
})
