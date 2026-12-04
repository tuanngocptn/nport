import { issueChallenge } from "@nport/worker-kit"
import { Hono } from "hono"
import type { Env, Variables } from "../types"

/**
 * `GET /v1/challenge` — issue a proof-of-work challenge.
 *
 * Still stateless in the sense that matters: no challenge is stored, so there is no table of
 * outstanding challenges to fill and issuing cannot be exhausted (`docs/API.md`). What it now costs is
 * **one Durable Object read**, to ask the caller's own `SourceQuota` what difficulty they should pay.
 *
 * That read is per-source, which is what makes it safe to put on the cheapest endpoint: hammering it
 * loads only the attacker's own object and raises only the attacker's own price, while a first-time
 * caller pays the `POW_DIFFICULTY_BITS` floor of roughly 100 ms. ADR-0028 records the trade.
 *
 * **A second read, of the node's `Registry`, prices in how full the node is** (ADR-0079): past half
 * full every tenth of capacity adds a bit, so a flood spread across many sources gets slower for all
 * of them as it nears the cap, instead of being free right up to the `503`.
 *
 * The difficulty is committed to inside the challenge's MAC, so a client that edits it invalidates the
 * challenge — the escalation cannot be negotiated away.
 */
export const challengeRoute = new Hono<{ Bindings: Env; Variables: Variables }>().get(
  "/",
  async (context) => {
    const env = context.env
    const floor = Number(env.POW_DIFFICULTY_BITS)
    const ceiling = Number(env.POW_MAX_DIFFICULTY_BITS)

    const quota = env.SOURCE_QUOTA.get(env.SOURCE_QUOTA.idFromName(context.get("sourceHash")))
    const registry = env.REGISTRY.get(env.REGISTRY.idFromName("global"))
    const [own, load] = await Promise.all([
      quota.difficulty(floor, ceiling),
      registry.capacity(Number(env.MAX_ACTIVE_TUNNELS)),
    ])
    const bits = Math.min(ceiling, own + loadBits(load.activeTunnels, load.maxActiveTunnels))

    const issued = await issueChallenge(env.POW_SECRET, bits, Date.now())

    return context.json(
      {
        challenge: issued.challenge,
        difficulty: issued.difficulty,
        expiresAt: issued.expiresAt,
      },
      200,
      // A challenge is single-use and time-bounded; a cached one is worthless at best and
      // replayable at worst. It is also per-source now, so a shared cache would hand one caller's
      // difficulty to another.
      { "cache-control": "no-store" },
    )
  },
)

/** Extra bits for a node `active / max` full: none up to half, then one per further tenth. */
export function loadBits(active: number, max: number): number {
  if (max <= 0) return 0
  return Math.max(0, Math.floor((active * 10) / max) - 5)
}
