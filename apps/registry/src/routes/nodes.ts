import { zValidator } from "@hono/zod-validator"
import {
  isValidNodeId,
  MAX_NODE_DOMAIN_LENGTH,
  type Node,
  nodeIdFor,
  registerNodeRequestSchema,
} from "@nport/contract"
import { ApiError, verifyChallenge } from "@nport/worker-kit"
import { Hono } from "hono"
import type { Env, Variables } from "../types"
import { domainProofSatisfied, verifyNodeUrl } from "../upstream"

/**
 * `GET /v1/nodes` and `POST /v1/nodes` — the whole directory.
 *
 * `docs/API.md` § The registry API for the lifecycle. Two properties shape this file:
 *
 * **The list is advisory.** A client caches it and a registry that is down does not stop a tunnel
 * being created, which is what lets a single directory not be a single point of failure (ADR-0031).
 * So nothing here is on a tunnel's critical path, and `GET` is deliberately boring.
 *
 * **Registration is gated but not authenticated.** There is no account and no shared secret —
 * invariant 1 applies here too. What stands in for identity is proof of work and a DNS TXT record
 * proving control of the claimed domain. The third gate used to be a liveness probe from here; it is
 * now the node's own check of its public URL before it calls (ADR-0049), which exercises DNS, the
 * route, the gateway and the node from outside — strictly closer to what a client experiences than a
 * fetch from inside this Worker was.
 *
 * **`POST /v1/nodes` is also the heartbeat.** There is no separate endpoint and there should not be: a
 * registration already carries everything a heartbeat would, already proves what a heartbeat would
 * have to re-prove, and a node calling one and not the other would be a state this file had to
 * reconcile.
 */
/**
 * The network's headroom, from the directory's own rows.
 *
 * **Every node that is not `down` counts, toward all three numbers** — `up` and `degraded` alike.
 * `degraded` means *overdue for a refresh*, not gone: its tunnels are still live and its ceiling is
 * still real. Counting only `up` would shrink the network on paper the moment a node reported late
 * and grow it back when it caught up, which is a meter that moves for reasons the user cannot see.
 * `docs/mockup`'s own capacity meter filters `status !== 'down'`, and this now matches it.
 *
 * A node that *is* `down` is excluded, because it is presumed gone and including its ceiling would
 * advertise capacity nobody can claim — precisely the number a user would be shown as available.
 *
 * `activeTunnels` and `maxActiveTunnels` are optional on a node: absent means *it did not say*, not
 * zero (ADR-0046). Treating absent as zero would under-report headroom and, for `activeTunnels`,
 * over-report it. Both are skipped rather than defaulted, so the sum describes the nodes that
 * answered and no others.
 */
function summarize(nodes: readonly Node[]) {
  let nodesOnline = 0
  let activeTunnels = 0
  let maxActiveTunnels = 0

  for (const node of nodes) {
    if (node.status === "down") continue
    nodesOnline += 1
    activeTunnels += node.activeTunnels ?? 0
    maxActiveTunnels += node.maxActiveTunnels ?? 0
  }

  return { nodesOnline, activeTunnels, maxActiveTunnels }
}

export function createNodesRoute(fetcher: typeof fetch = fetch) {
  return new Hono<{ Bindings: Env; Variables: Variables }>()
    .get("/", async (context) => {
      const directory = context.env.DIRECTORY.get(context.env.DIRECTORY.idFromName("global"))
      const nodes = await directory.list()

      return context.json(
        {
          nodes,
          // **Summed here, where the data lives** (REL-10). Every client that wanted network headroom
          // used to fetch this list, filter the nodes that are up and add two optional fields — four
          // chances to disagree with the next client, and the reason `apps/desktop`'s meter shows the
          // wrong quantity today (UI-18).
          network: summarize(nodes),
          // Published rather than hardcoded, for ADR-0037's reason: the registry can slow every client
          // down without a release.
          refreshAfterMs: Number(context.env.NODE_LIST_REFRESH_MS),
        },
        200,
        // Short and public. The list changes only when a node registers or a probe changes a status,
        // both on the order of minutes — and a cached copy is exactly what the design wants clients to
        // be using. Deliberately not `no-store`: unlike a challenge, this response is not per-caller
        // and holds nothing secret.
        { "cache-control": "public, max-age=60" },
      )
    })
    .post("/", zValidator("json", registerNodeRequestSchema, invalid), async (context) => {
      const body = context.req.valid("json")
      const env = context.env
      const now = Date.now()

      // ── Local checks first. None of these cost a subrequest, so a malformed registration is
      // refused before it can make us resolve a name or fetch a URL.
      if (!isValidNodeId(body.id)) {
        throw new ApiError("REGISTRATION_REFUSED", { reason: "invalid-node-id" })
      }
      if (!looksLikeDomain(body.domain)) {
        throw new ApiError("REGISTRATION_REFUSED", { reason: "invalid-domain" })
      }
      // The id must be the domain's own (ADR-0096, ADR-0117). A node always sends it, but a
      // hand-written registration could otherwise claim a freed id from another domain and inherit
      // every client that pinned it.
      if (body.id !== (await nodeIdFor(body.domain))) {
        throw new ApiError("REGISTRATION_REFUSED", { reason: "invalid-node-id" })
      }
      const url = verifyNodeUrl(body.url, body.domain)
      if (!url.ok) {
        // `not-under-domain` is the interesting one: see `verifyNodeUrl` for why the URL must live
        // under the domain being proved, rather than anywhere the caller likes.
        throw new ApiError("REGISTRATION_REFUSED", { reason: "invalid-url", detail: url.reason })
      }

      // ── Proof of work, before anything on the network. Verifying is one HMAC and one hash; a caller
      // who has not paid gets no subrequests spent on them.
      const solved = await verifyChallenge(env.POW_SECRET, body.challenge, body.nonce, now)
      if (!solved.ok) {
        throw new ApiError(solved.reason === "expired" ? "CHALLENGE_EXPIRED" : "POW_INVALID")
      }

      const directory = env.DIRECTORY.get(env.DIRECTORY.idFromName("global"))

      // An id may be **refreshed** by whoever proves the same domain, and claimed by nobody else.
      // Without this, publishing a TXT record for your own domain would let you take over any id in
      // the directory — the takeover shape invariant 8 guards against one layer down.
      const owner = await directory.domainFor(body.id)
      if (owner !== null && owner !== body.domain) {
        throw new ApiError("REGISTRATION_REFUSED", { reason: "id-taken" })
      }

      // The challenge is spent here, together with the capacity check, in one hop and with no `await`
      // between them — so two concurrent redemptions of one challenge cannot both succeed.
      const admitted = await directory.admitRegistration(
        challengeMac(body.challenge),
        now + CHALLENGE_LEDGER_TTL_MS,
        body.id,
        Number(env.MAX_NODES),
      )
      if (!admitted.ok) {
        if (admitted.reason === "capacity") {
          // Our limit, not the caller's fault, and retryable — which is why it is checked before the
          // ledger, so a 503 does not burn a solved challenge.
          throw new ApiError("CAPACITY_EXHAUSTED", { retryAfter: 3600 })
        }
        throw new ApiError("POW_INVALID")
      }

      // ── The one subrequest. Re-verified on **every** registration, not just the first: the proof is
      // what ties a node id to a domain, and a domain that changes hands must not keep its listing.
      if (!(await domainProofSatisfied(body.domain, body.id, fetcher))) {
        throw new ApiError("REGISTRATION_REFUSED", { reason: "proof-missing" })
      }

      const entry: Node = {
        id: body.id,
        url: body.url,
        domain: body.domain,
        ...(body.abuseContact === undefined ? {} : { abuseContact: body.abuseContact }),
        ...(body.message === undefined ? {} : { message: body.message }),
        version: body.version,
        // **`up` because it just called, and it does not get to claim otherwise.** `status` is not in
        // `registerNodeRequestSchema` at all: a node reporting itself `down` would be asking to stay
        // listed and unselected, which is what not registering already achieves. The sweep is the only
        // other thing that writes this column, and it only ever writes `down`.
        status: "up",
        // **Claimed, not observed** (ADR-0049 reverses ADR-0046). Both fields are optional, so a node
        // that reports nothing is listed without capacity and ranked blind rather than refused.
        ...(body.activeTunnels === undefined ? {} : { activeTunnels: body.activeTunnels }),
        ...(body.maxActiveTunnels === undefined ? {} : { maxActiveTunnels: body.maxActiveTunnels }),
        ...(body.tunnelDurationMs === undefined ? {} : { tunnelDurationMs: body.tunnelDurationMs }),
        ...(body.maxConcurrentPerSource === undefined
          ? {}
          : { maxConcurrentPerSource: body.maxConcurrentPerSource }),
        ...(body.maxCreatesPerHourPerSource === undefined
          ? {}
          : { maxCreatesPerHourPerSource: body.maxCreatesPerHourPerSource }),
        lastSeenAt: now,
      }
      await directory.upsert(entry)

      // 201 for a refresh as well as a first registration. The alternative — 200 for an update — would
      // make a caller branch on which it was, and a node self-registering on boot neither knows nor
      // cares whether the directory remembered it.
      return context.json({ node: entry }, 201)
    })
}

/**
 * The route as the Worker mounts it.
 *
 * The factory above takes its `fetch` explicitly so tests can hand it `test/fake-upstream.ts` and no
 * test can reach a real resolver or a stranger's server. A module-level mutable fetcher would have
 * been fewer characters and is forbidden for a good reason — an isolate is shared across callers, so
 * module scope is not per-request (`apps/registry/CLAUDE.md`).
 */
export const nodesRoute = createNodesRoute()

/**
 * How long a spent challenge is remembered.
 *
 * Matches the challenge's own validity window: once a challenge cannot be redeemed anyway, the ledger
 * row is dead weight. `apps/node` keeps the same shape for the same reason (ADR-0027).
 */
const CHALLENGE_LEDGER_TTL_MS = 120_000

/**
 * The ledger key: a challenge's MAC, not the whole challenge.
 *
 * The MAC is the part that makes a challenge unforgeable, so it identifies one uniquely — and it is
 * fixed-length, which keeps the row small. Falls back to the whole string if the shape is unexpected,
 * which cannot happen for a challenge that just verified.
 */
function challengeMac(challenge: string): string {
  return challenge.split(".")[1] ?? challenge
}

/**
 * A cheap sanity check that a string is a domain rather than a URL, a path, or a sentence.
 *
 * Deliberately **not** a full validator. What actually protects the registry is `verifyNodeUrl` and
 * the TXT lookup: a domain that is not real resolves to nothing and the registration is refused. This
 * exists so obvious junk never reaches a DNS query, and so an operator who pastes
 * `https://nport.dev/` gets `invalid-domain` instead of a confusing `proof-missing`.
 */
function looksLikeDomain(domain: string): boolean {
  if (domain.length === 0 || domain.length > MAX_NODE_DOMAIN_LENGTH) return false
  if (domain.includes("/") || domain.includes(":") || domain.includes(" ")) return false
  if (domain.startsWith(".") || domain.endsWith(".")) return false
  // At least one dot: a single label is never a registrable domain, and `_nport-node.localhost`
  // is not a proof anyone can publish.
  return domain.includes(".") && /^[a-z0-9.-]+$/.test(domain)
}

/** A schema failure is `INVALID_REQUEST`, with the code from the registry rather than zod's prose. */
function invalid(result: { success: boolean }): Response | undefined {
  if (!result.success) {
    throw new ApiError("INVALID_REQUEST")
  }
  return undefined
}
