/**
 * The global cap, and the difference between a number a human typed and a number the node can honour.
 *
 * Every active tunnel costs one DNS record, and a zone's record allowance is a hard, plan-dependent
 * Cloudflare limit — 200 on the Free plan for a zone created on or after 2024-09-01 UTC. So
 * a hand-typed `MAX_ACTIVE_TUNNELS` could not be the cap (it is gone now, ADR-0094): when it is the larger of the two, the node
 * accepts creates it cannot complete. `createDnsRecord` answers a non-retryable 400, the saga
 * compensates correctly, and the caller is handed `PROVISION_FAILED` by a node that was still
 * advertising free slots — and that phantom headroom propagates through `GET /v1/meta` and the node's
 * own registration to every client choosing where to go.
 *
 * These tests exist because that shipped: production declared 1000 against a zone that allows 200.
 * Nothing failed loudly, because nothing had ever reached the ceiling.
 */

import {
  createExecutionContext,
  createScheduledController,
  reset,
  SELF,
  env as testEnv,
  waitOnExecutionContext,
} from "cloudflare:test"
import { afterEach, beforeEach, describe, expect, it } from "vitest"
import { cnameTargetFor } from "../src/cloudflare/client"
import worker from "../src/index"
import type { Env } from "../src/types"
import { FakeCloudflare } from "./fake-cloudflare"
import { asGateway } from "./gateway"

const env = testEnv as unknown as Env

let cloudflare: FakeCloudflare

beforeEach(() => {
  cloudflare = new FakeCloudflare()
  cloudflare.install()
})

afterEach(async () => {
  cloudflare.restore()
  await reset()
})

/**
 * A fresh `Registry`, never the `"global"` singleton the Worker uses.
 *
 * `isolatedStorage` does not exist in vitest-pool-workers 0.20 and is silently ignored, so Durable
 * Object state leaks between tests (`apps/node/CLAUDE.md` § Gotchas). Every assertion here is about a
 * measurement that either has or has not been taken, which a leaked `measurement` row would invert.
 */
let objects = 0
function freshRegistry() {
  objects += 1
  return env.REGISTRY.get(env.REGISTRY.idFromName(`capacity-${objects}`))
}

async function sweep(): Promise<void> {
  const controller = createScheduledController({ scheduledTime: new Date(), cron: "*/5 * * * *" })
  const context = createExecutionContext()
  await worker.scheduled(controller, env as never, context)
  await waitOnExecutionContext(context)
}

describe("the derived cap", () => {
  it("is the configured record budget, less the reserve, while the zone is unmeasured", async () => {
    // A fresh object or a cron that has not run yet: no structural records are assumed, so creates
    // are not refused on the strength of no data. Overstates by at most the zone's fixed records.
    const registry = freshRegistry()

    expect((await registry.capacity()).enforcedMaxTunnels).toBe(Number(env.ZONE_RECORD_LIMIT))
  })

  it("clamps to what the zone's records leave room for", async () => {
    const registry = freshRegistry()
    // 50 records in a zone with no leases: all 50 are structural, so they are gone for good.
    await registry.observeZoneRecords(50)

    expect((await registry.capacity()).enforcedMaxTunnels).toBe(Number(env.ZONE_RECORD_LIMIT) - 50)
  })

  it("subtracts only the records that are not tunnels", async () => {
    // The stored figure is the *structural* remainder, not the raw total, and this is why: a tunnel's
    // own record must not count against the budget for tunnels, or the cap would fall by one every
    // time somebody opened a tunnel and the node would throttle itself to a standstill.
    const registry = freshRegistry()
    await registry.record("live-one", Date.now() + 60_000)
    await registry.record("live-two", Date.now() + 60_000)

    // Four records in the zone, two of which are those leases.
    await registry.observeZoneRecords(4)

    expect((await registry.capacity()).enforcedMaxTunnels).toBe(Number(env.ZONE_RECORD_LIMIT) - 2)
  })

  it("floors at zero rather than going negative", async () => {
    // A zone already past its own allowance. Zero means "no room", which is true; a negative number
    // would compare as less than every count and mean the same thing by accident rather than on
    // purpose.
    const registry = freshRegistry()
    await registry.observeZoneRecords(Number(env.ZONE_RECORD_LIMIT) + 40)

    expect((await registry.capacity()).enforcedMaxTunnels).toBe(0)
  })

  it("refuses a create against the derived cap, not the configured one", async () => {
    // The behaviour the whole change exists for. Configured says there is room; the zone says there
    // is not; the node has to believe the zone, because Cloudflare will.
    const registry = freshRegistry()
    await registry.observeZoneRecords(Number(env.ZONE_RECORD_LIMIT) - 1)

    expect(await registry.hasCapacity()).toBe(true)
    await registry.record("the-only-slot", Date.now() + 60_000)
    expect(await registry.hasCapacity()).toBe(false)
  })

  it("takes the record budget from the zone's plan once it is known", async () => {
    // 200 on Free, 1000 on anything paid, whatever `ZONE_RECORD_LIMIT` says.
    const free = freshRegistry()
    await free.observeZoneRecords(0)
    await free.observeZonePlan("free")
    expect((await free.capacity()).enforcedMaxTunnels).toBe(200)

    const pro = freshRegistry()
    await pro.observeZoneRecords(0)
    await pro.observeZonePlan("pro")
    expect((await pro.capacity()).enforcedMaxTunnels).toBe(1000)
  })

  it("ignores a count that is not a count", async () => {
    // `countDnsRecords` returns `null` rather than a number it does not trust, but the Durable Object
    // is a separate trust boundary and a caller could be a future cron with a different bug.
    const registry = freshRegistry()
    await registry.observeZoneRecords(-1)
    await registry.observeZoneRecords(Number.NaN)

    expect((await registry.capacity()).enforcedMaxTunnels).toBe(Number(env.ZONE_RECORD_LIMIT))
  })
})

describe("peak concurrency", () => {
  it("records the high-water mark, and does not forget it when leases end", async () => {
    // Nobody currently knows whether this node's real peak is twelve or a hundred and ninety, and
    // that number is what decides whether any further capacity work is worth doing. A gauge that fell
    // back with the live count would answer a question nobody is asking.
    const registry = freshRegistry()
    const expires = Date.now() + 60_000

    await registry.record("one", expires)
    await registry.record("two", expires)
    await registry.record("three", expires)
    expect(await registry.peakActive()).toBe(3)

    await registry.forget("three")
    await registry.forget("two")
    await registry.record("four", expires)

    expect(await registry.peakActive()).toBe(3)
  })

  it("is zero before anything has been claimed", async () => {
    expect(await freshRegistry().peakActive()).toBe(0)
  })
})

describe("the reconciliation cron measures the zone", () => {
  it("counts the zone's records without listing them", async () => {
    // `per_page=1` is the whole point: the count comes from `result_info`, so measuring a zone costs
    // one subrequest whatever size the zone is. `find-dns` and `count-dns` are separate operations in
    // the fake precisely so this shows up in the call list instead of hiding inside a listing.
    await sweep()

    expect(cloudflare.calls).toContain("count-dns")
  })

  it("publishes the plan's number but refuses where the zone's records leave off", async () => {
    for (let record = 0; record < 12; record += 1) {
      cloudflare.seedDns(`structural-${record}.nport.test`, "CNAME", "somewhere.example.com")
    }

    await sweep()

    const body = (await (
      await SELF.fetch("https://api.nport.link/v1/meta", { headers: asGateway() })
    ).json()) as Record<string, number>

    // Reported as-is: exactly 200 on Free (ADR-0094).
    expect(body.maxActiveTunnels).toBe(200)
    const registry = env.REGISTRY.get(env.REGISTRY.idFromName("global"))
    expect((await registry.capacity()).enforcedMaxTunnels).toBe(200 - 12)
    // The zone's own records count as in use: `12 of 200`, not `0 of 200`.
    expect(body.activeTunnels).toBe(12)
  })

  it("has no configured ceiling, so a paid zone reports its whole budget", async () => {
    const registry = freshRegistry()
    await registry.observeZoneRecords(0)
    await registry.observeZonePlan("pro")
    expect((await registry.capacity()).enforcedMaxTunnels).toBe(1000)
  })

  it("reads the zone's plan and publishes the cap it allows", async () => {
    cloudflare.plan = "pro"

    await sweep()

    expect(cloudflare.calls).toContain("zone-plan")
    const registry = env.REGISTRY.get(env.REGISTRY.idFromName("global"))
    expect((await registry.capacity()).maxActiveTunnels).toBe(1000)
    expect((await registry.capacity()).enforcedMaxTunnels).toBe(1000)
  })

  it("still reaps orphans when the count fails", async () => {
    // Reconciliation is the safety net for orphans. Measuring the zone is a passenger on the same
    // cron and must never be able to ground it — an unmeasured zone falls back to the configured cap,
    // which is exactly where the node stood before any of this existed.
    const tunnel = cloudflare.seedTunnel("nport-abandoned", 3_600_000)
    cloudflare.seedDns(`abandoned.${env.CF_DOMAIN}`, "CNAME", cnameTargetFor(tunnel.id))
    cloudflare.fail("count-dns", { status: 500 })

    await sweep()

    expect(cloudflare.tunnels.size).toBe(0)
    expect(cloudflare.dns.size).toBe(0)
  })
})
