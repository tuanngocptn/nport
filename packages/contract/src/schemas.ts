/**
 * Request and response schemas — **the authority for every field in the API**.
 *
 * `docs/API.md` deliberately documents no field types: it covers lifecycle, semantics, and
 * intent, and points here for the shapes. v2's `docs/API.md` restated every field in prose and
 * drifted immediately, documenting `subdomain` and `tunnelId` as required for DELETE when both
 * were optional in the code.
 *
 * `apps/node` validates with these exact objects via `@hono/zod-validator`, and `pnpm codegen`
 * turns them into `schema/nport-node.openapi.json` and then `crates/contract`. One definition,
 * so runtime validation and generated types cannot disagree (ADR-0009).
 */

import { z } from "zod"

import { ERROR_CODES } from "./errors"
import {
  MAX_ABUSE_CONTACT_LENGTH,
  MAX_NODE_DOMAIN_LENGTH,
  MAX_NODE_MESSAGE_LENGTH,
  MAX_NODE_URL_LENGTH,
  MAX_NODE_VERSION_LENGTH,
  NODE_ID_MAX_LENGTH,
  NODE_MESSAGE_PATTERN,
} from "./node"
import { MAX_INPUT_LENGTH, MAX_LENGTH, MIN_LENGTH } from "./subdomain"

/**
 * A requested subdomain, as the user typed it.
 *
 * **Not validated here beyond a length sanity check.** Normalization has to run first — `MyApp`
 * and `myapp.nport.link` are legal input for the same claim — and a zod `regex` would reject
 * both. `apps/node` calls `checkSubdomain` after parsing and raises `INVALID_SUBDOMAIN` with a
 * `reason`, which is a far better error than "string does not match pattern".
 *
 * The bound here exists only to stop a megabyte of text reaching the normalizer. `.nport.link`
 * is 11 characters, and someone may paste it twice.
 */
export const requestedSubdomainSchema = z
  .string()
  .min(1)
  .max(MAX_INPUT_LENGTH)
  .describe("Desired subdomain. Normalized server-side; omit to have one generated.")

/**
 * Bounds on the credential-shaped inputs, for the same reason `requestedSubdomainSchema` has one.
 *
 * Every one of these is hashed before anything about it is trusted — the challenge is HMAC-verified,
 * the nonce is fed to SHA-256 with it, and an `ownerToken` is SHA-256'd and compared. So an unbounded
 * one is a request that costs the sender bandwidth and the server proportional CPU, ahead of any check
 * that could reject it. The values themselves are small and fixed by their own construction:
 *
 * - a challenge is `base64url(payload).base64url(hmac)`, about 120 characters;
 * - a nonce is a decimal integer, at most 10 digits for the 32-bit maximum difficulty;
 * - an `ownerToken` is 32 bytes of base64url, exactly 43 characters.
 *
 * The numbers below are two to five times each of those: room for the shapes to change, none for a
 * megabyte. They are a resource bound, not a format check — the format is enforced by verifying.
 */
export const MAX_CHALLENGE_LENGTH = 512
export const MAX_NONCE_LENGTH = 64
export const MAX_OWNER_TOKEN_LENGTH = 128

/** A 256-bit bearer proof, as the client presents it. Compared by hash, never stored in the clear. */
export const ownerTokenSchema = z
  .string()
  .min(1)
  .max(MAX_OWNER_TOKEN_LENGTH)
  .describe("The `ownerToken` returned when the tunnel was created.")

/** A normalized, validated subdomain, as it appears in responses. */
export const subdomainSchema = z
  .string()
  .min(MIN_LENGTH)
  .max(MAX_LENGTH)
  .describe("The normalized subdomain that was claimed.")

/** Milliseconds since the Unix epoch. */
export const timestampSchema = z
  .number()
  .int()
  .positive()
  .describe("Milliseconds since the Unix epoch, UTC.")

/**
 * When a lease ends, or `0` when the node sets no ceiling (ADR-0110). Not `null`: `contract-v1` is
 * frozen, and every client already reads a number here. A lease with no ceiling still ends when its
 * heartbeats stop.
 */
export const leaseExpirySchema = z
  .number()
  .int()
  .nonnegative()
  .describe("Milliseconds since the Unix epoch, UTC, or 0 for no time limit.")

/**
 * Client identity, required on every request.
 *
 * Not authentication — there are no accounts (ADR-0007). It exists so the minimum-version gate
 * can work, which matters more here than in most APIs: NPort owns the connector protocol now, so
 * when Cloudflare's edge changes, old clients break in ways only a new binary can fix, and this
 * is the only channel for telling them so.
 */
export const clientKindSchema = z.enum(["cli", "desktop"]).describe("Which client is calling.")

// ── GET /v1/challenge ──────────────────────────────────────────────────────────────

export const challengeResponseSchema = z
  .object({
    challenge: z
      .string()
      .describe("Opaque, HMAC-signed, self-validating. Nothing is stored server-side."),
    difficulty: z
      .number()
      .int()
      .min(1)
      .max(32)
      .describe("Required leading zero bits. Raised under load."),
    expiresAt: timestampSchema.describe("After this, solving it is pointless."),
  })
  .describe("A stateless proof-of-work challenge.")

// ── POST /v1/tunnels ───────────────────────────────────────────────────────────────

export const createTunnelRequestSchema = z
  .object({
    subdomain: requestedSubdomainSchema.optional(),
    // Bounded for the same reason `requestedSubdomainSchema` is, and it was missed here: both are
    // hashed before anything about them is trusted, so an unbounded one is a request that costs the
    // sender bandwidth and the server CPU. A challenge is ~120 characters and a nonce is a decimal
    // integer; these leave room for both to grow without leaving room for a megabyte.
    challenge: z
      .string()
      .max(MAX_CHALLENGE_LENGTH)
      .describe("The `challenge` value from `GET /v1/challenge`."),
    nonce: z
      .string()
      .max(MAX_NONCE_LENGTH)
      .describe("A solution satisfying the challenge's difficulty."),
    client: clientKindSchema,
  })
  .describe("Claim a subdomain and provision a tunnel.")

export const createTunnelResponseSchema = z
  .object({
    subdomain: subdomainSchema,
    url: z
      .string()
      .url()
      .describe("The public HTTPS URL. Ready within a few seconds, not instantly."),
    tunnelId: z.string().uuid().describe("Cloudflare's tunnel UUID."),
    /**
     * Returned once and never retrievable. Note the deliberate absence of any endpoint that
     * hands it back: an API that can re-issue a credential to an anonymous caller has no
     * ownership model at all.
     */
    tunnelToken: z
      .string()
      .describe("Connector credential. Returned ONCE. Never logged, never in argv."),
    ownerToken: z
      .string()
      .describe("256-bit bearer proof for this lease. Returned ONCE; only its SHA-256 is stored."),
    expiresAt: leaseExpirySchema.describe(
      "Server-authoritative. The client only displays it. 0 means no time limit.",
    ),
  })
  .describe("A claimed tunnel. Any token in it is shown exactly once.")

// ── POST /v1/tunnels/:subdomain/heartbeat ──────────────────────────────────────────

export const heartbeatRequestSchema = z
  .object({
    ownerToken: ownerTokenSchema.describe("Proves this caller created the lease."),
  })
  .describe("Renew a lease.")

export const heartbeatResponseSchema = z
  .object({
    expiresAt: leaseExpirySchema.describe(
      "Authoritative. Clients correct their countdown from this rather than counting locally. 0 means no time limit.",
    ),
  })
  .describe("The lease's current expiry.")

// ── DELETE /v1/tunnels/:subdomain ──────────────────────────────────────────────────

export const deleteTunnelRequestSchema = z
  .object({
    ownerToken: ownerTokenSchema,
  })
  .describe("Release a lease and tear the tunnel down. Idempotent.")

// ── GET /v1/tunnels/:subdomain ─────────────────────────────────────────────────────

export const tunnelStatusResponseSchema = z
  .object({
    subdomain: subdomainSchema,
    /** No secrets, no tunnel ID, no owner hash — this endpoint is unauthenticated. */
    active: z.boolean(),
    expiresAt: leaseExpirySchema.optional(),
  })
  .describe("Public status. Deliberately carries nothing an attacker could use.")

// ── GET /v1/meta ───────────────────────────────────────────────────────────────────

/**
 * The operator's message (`MAX_NODE_MESSAGE_LENGTH`), one definition for its three places: what a node
 * publishes, what it registers, and what the directory lists. Optional everywhere, because a node on
 * an older build does not send it and `contract-v1` is frozen.
 */
function nodeMessageSchema(description: string) {
  return z
    .string()
    .min(1)
    .max(MAX_NODE_MESSAGE_LENGTH)
    .regex(NODE_MESSAGE_PATTERN)
    .optional()
    .describe(description)
}

export const metaResponseSchema = z
  .object({
    minClientVersion: z.string().describe("Below this, requests get 426 CLIENT_TOO_OLD."),
    tunnelDurationMs: z
      .number()
      .int()
      .nonnegative()
      .describe("How long one tunnel lives. 0 means no time limit (ADR-0110)."),
    heartbeatIntervalMs: z.number().int().positive(),
    powDifficulty: z.number().int().min(1).max(32),
    maxConcurrentPerSource: z.number().int().positive(),
    maxCreatesPerHourPerSource: z.number().int().positive(),
    /**
     * The domain this node issues tunnels on, so a client can show a URL before there is one.
     *
     * **The registry already models this per node** (`nodeSchema.domain`) and `/v1/meta` did not, which
     * left a hole: the directory can tell you the suffix of every node *except* the one you are
     * pointed at. The desktop app's New Tunnel form draws `name` + `.suffix` as one field, and with
     * nothing to fill the second half it shipped without it — the suffix cannot be guessed from the
     * backend URL, because the gateway is `gw.nport.link` while tunnels are `*.nport.link`, and a
     * self-hoster's two hostnames need not be related at all.
     *
     * Optional for the same reason the pair below is: `contract-v1` is frozen, a required field would
     * make an older node's `/v1/meta` fail to parse, and discovery would delist it for being out of
     * date. Absent means "this node did not say", which is a display concern only — nothing selects
     * on it, and the authoritative URL is still the one the lease comes back with.
     *
     * No leading dot. It is a domain, and the client joins it.
     */
    domain: z
      .string()
      .min(1)
      .optional()
      .describe("The domain this node issues tunnels on, e.g. `nport.link`. Display only."),
    /** Optional for the same reason `domain` is. A client shows it beside the URL. */
    message: nodeMessageSchema(
      "A line from the operator for the people using this server: a greeting, a thanks, an ad. Display only.",
    ),
    /**
     * Current usage, so discovery can pick a node with room (ADR-0031).
     *
     * **Both optional, and that is not laziness.** This endpoint is read by `crates/core::discovery`
     * across *third-party* nodes, which may be running an older build — and `contract-v1` is frozen,
     * so a required field would make an older node's `/v1/meta` fail to parse and delist it for
     * being out of date rather than for being full. Absent means "capacity unknown", which discovery
     * treats as usable: a node that does not say is not a node that says no.
     */
    activeTunnels: z
      .number()
      .int()
      .nonnegative()
      .optional()
      .describe(
        "DNS records in use on this node's zone: live tunnels plus the zone's other records, so `maxActiveTunnels − activeTunnels` is the headroom.",
      ),
    maxActiveTunnels: z
      .number()
      .int()
      .positive()
      .optional()
      .describe(
        "This node's tunnel budget from its zone's Cloudflare plan: 200 on Free, 1000 on a paid plan. With `activeTunnels`, the headroom a client selects on. Creates are refused a few short of it, where the zone's other DNS records begin.",
      ),
  })
  .describe(
    "Limits, discovered rather than hardcoded, so they can be tuned without a client release.",
  )

// ── The registry · GET /v1/nodes, POST /v1/nodes ───────────────────────────────────

/**
 * How a node is doing, derived from **how recently it last registered** (ADR-0049).
 *
 * Health only. Whether a node is *full* is a separate question answered by `activeTunnels` against
 * `maxActiveTunnels`, and conflating them would leave a client unable to tell "try later" from "try
 * elsewhere" — the design draws that distinction too, disabling full and offline nodes for different
 * reasons (`docs/FEATURES.md` §3).
 *
 * The three values kept their names through the move from probing to heartbeats, because they describe
 * what a *client* should do and that has not changed. What changed is who observes it: the registry no
 * longer fetches anything, it ages what it was told.
 */
export const nodeStatusSchema = z
  .enum(["up", "degraded", "down"])
  .describe(
    "up: registered recently. degraded: overdue for a refresh. down: silent long enough to be presumed gone.",
  )

/**
 * One entry in the directory.
 *
 * **Every field is now claimed by the node** (ADR-0049). This used to say the opposite, and the reason
 * it gave is still true: a node asserting `activeTunnels: 0` is selected first by every client, which
 * is a free denial of service against whoever runs it. That risk is accepted rather than solved,
 * because the probe that used to check it was never much of a defence — a node can answer `/v1/meta`
 * with whatever it likes — and because ADR-0031 already accepts that a node operator can read and
 * modify the traffic they carry. A directory of parties trusted with traffic is not made safer by
 * distrusting them about a counter.
 *
 * What the registry does still verify on every registration: proof of work, that the URL is under the
 * claimed domain, and a DNS TXT record proving control of that domain.
 *
 * **Latency is absent on purpose.** A client may show it (`docs/FEATURES.md` §3), but it has to be
 * client-measured: the registry's distance to a node says nothing about the user's, and a number
 * measured in one datacentre and shown to someone on another continent is worse than no number.
 *
 * **Plan tier is absent too**, which the design does show. It is an unverifiable claim about someone
 * else's Cloudflare account, and the fact a client actually selects on is headroom — which the two
 * capacity fields give directly. ADR-0046.
 */
export const nodeSchema = z
  .object({
    id: z
      .string()
      .describe("Stable, operator-chosen. Appears in `--node` and in `details.nodeId`."),
    url: z
      .string()
      .url()
      .describe("The node's control-plane base URL, e.g. `https://gw.nport.link`."),
    domain: z
      .string()
      .describe(
        "The domain this node issues tunnels on. One domain per node — a zone cannot span accounts.",
      ),
    abuseContact: z
      .string()
      .optional()
      .describe("Where to report abuse on this node: an email or URL, as the operator gave it."),
    message: nodeMessageSchema(
      "The operator's line for the people using this node, as `GET /v1/meta` publishes it.",
    ),
    version: z.string().describe("The node's build version, as it declared at registration."),
    status: nodeStatusSchema,
    activeTunnels: z
      .number()
      .int()
      .nonnegative()
      .optional()
      .describe("As the node reported at its last registration. Absent means unknown, not zero."),
    maxActiveTunnels: z.number().int().positive().optional(),
    tunnelDurationMs: z
      .number()
      .int()
      .nonnegative()
      .optional()
      .describe(
        "How long one tunnel lives on this node, 0 for no time limit (ADR-0110). As the node reported it; absent means unknown.",
      ),
    maxConcurrentPerSource: z
      .number()
      .int()
      .positive()
      .optional()
      .describe(
        "How many tunnels one source may hold at once on this node. As the node reported it.",
      ),
    maxCreatesPerHourPerSource: z
      .number()
      .int()
      .positive()
      .optional()
      .describe(
        "How many tunnels one source may create per hour on this node. As the node reported it.",
      ),
    lastSeenAt: timestampSchema.describe(
      "When this node last registered. The only liveness signal there is — a node that stops calling is presumed gone.",
    ),
  })
  .describe("A node in the directory, as it last described itself.")

/**
 * The network's headroom, summed by the registry rather than by each client (REL-10).
 *
 * **This exists so a client does not need the node list to show a number.** the old frontend's design system (DESIGN.md) §1
 * requires the UI to show *two* different quantities — a person's own slots and a node's capacity —
 * and never to label one as the other. The second is network-wide, and computing it used to mean
 * fetching every node, filtering the ones that are up, and summing two optional fields, in every
 * client that wanted it. That is four chances to disagree with the next client, and it is why
 * `apps/desktop`'s meter shows the wrong quantity today (UI-18).
 *
 * The registry already knows all of this. Summing it once, where the data lives, is the whole change.
 */
export const networkCapacitySchema = z
  .object({
    /**
     * Nodes that are **not `down`** — so `up` and `degraded` both count.
     *
     * **Named for what it counts rather than for one status**, because the totals below are summed
     * over exactly this set and a reader must not have to guess whether the three agree. It was
     * `nodesUp` and counted only `up`, which disagreed with `docs/mockup`'s own meter — the design
     * filters `status !== 'down'`, and it is right: `degraded` means *overdue for a refresh*, not
     * gone. Its tunnels are still live and its ceiling is still real, so dropping it would shrink the
     * network on paper the moment a node reported late and grow it again when it caught up.
     */
    nodesOnline: z.number().int().nonnegative(),
    /**
     * Tunnels active across those nodes.
     *
     * **A node that is `down` is excluded from this and from `maxActiveTunnels`**, because it is
     * presumed gone — including its ceiling would advertise capacity nobody can claim.
     */
    activeTunnels: z.number().int().nonnegative(),
    /** Their ceilings, summed. Zero when nothing is online, which a UI must render as unavailable. */
    maxActiveTunnels: z.number().int().nonnegative(),
  })
  .describe("Network-wide headroom, summed across the nodes that are up.")

export const nodeListResponseSchema = z
  .object({
    nodes: z.array(nodeSchema),
    /**
     * The same numbers the `nodes` array carries, already summed.
     *
     * **Optional, like every field added after a client shipped** — a client meeting a registry that
     * predates REL-10 gets `undefined` and must fall back or show unknown, never zero.
     */
    network: networkCapacitySchema.optional(),
    /**
     * How long a client should reuse its cached copy.
     *
     * Published rather than hardcoded for the same reason `heartbeatIntervalMs` is (ADR-0037): the
     * registry can then slow every client down without a release. **The client caches to
     * `~/.nport/nodes.json` and the list is advisory** — a registry that is down costs nothing,
     * which is what lets a single directory not be a single point of failure (ADR-0031).
     */
    refreshAfterMs: z.number().int().positive(),
  })
  .describe(
    "The directory. Includes down and full nodes, so a client can show them as unavailable.",
  )

export const registerNodeRequestSchema = z
  .object({
    id: z.string().min(1).max(NODE_ID_MAX_LENGTH),
    url: z.string().url().max(MAX_NODE_URL_LENGTH),
    domain: z.string().min(1).max(MAX_NODE_DOMAIN_LENGTH),
    abuseContact: z.string().min(1).max(MAX_ABUSE_CONTACT_LENGTH).optional(),
    message: nodeMessageSchema("The operator's line for the people using this node."),
    version: z.string().min(1).max(MAX_NODE_VERSION_LENGTH),
    // Same gate as a tunnel create, reusing the same solver and the same ledger. Bounded here for
    // ADR-0034's reason: both are hashed before anything about them is trusted.
    challenge: z.string().max(MAX_CHALLENGE_LENGTH),
    nonce: z.string().max(MAX_NONCE_LENGTH),
    /**
     * The node's own view of its capacity (ADR-0049).
     *
     * Optional for the same reason `MetaResponse`'s pair is: this is read across third-party nodes on
     * older builds, and `contract-v1` is frozen. Absent means unknown, which discovery treats as
     * usable — a node that does not say is not a node that says no.
     */
    activeTunnels: z.number().int().nonnegative().optional(),
    maxActiveTunnels: z.number().int().positive().optional(),
    /** The node's own limits, as `GET /v1/meta` publishes them. Optional for the same reason. */
    // 0 is no time limit (ADR-0110), which is not the same as absent: unknown.
    tunnelDurationMs: z.number().int().nonnegative().optional(),
    maxConcurrentPerSource: z.number().int().positive().optional(),
    maxCreatesPerHourPerSource: z.number().int().positive().optional(),
  })
  .describe(
    "Register or refresh a node. Doubles as the liveness heartbeat, and carries the node's capacity claim.",
  )

export const registerNodeResponseSchema = z
  .object({
    node: nodeSchema,
  })
  .describe("The entry as stored, so a node can confirm what the directory now believes about it.")

// ── Errors ─────────────────────────────────────────────────────────────────────────

/**
 * `GET /v1/health`'s body.
 *
 * One field, and it is deliberately not a summary of anything downstream. A health check that reported
 * on Cloudflare's API or on a service binding would turn their outage into ours and page the wrong
 * person — `apps/node/src/routes/health.ts` states the same rule from the other side.
 */
export const healthResponseSchema = z
  .object({
    status: z.literal("ok"),
  })
  .strict()

export const errorCodeSchema = z
  .enum(ERROR_CODES as [string, ...string[]])
  .describe("Stable code. Branch on this, never on `message`.")

export const errorResponseSchema = z
  .object({
    error: z.object({
      code: errorCodeSchema,
      message: z.string().describe("Human-readable. May change freely; do not match on it."),
      details: z.record(z.string(), z.unknown()).optional().describe("Code-specific."),
      requestId: z.string().describe("Quote this in a bug report."),
      docsUrl: z.string().url(),
    }),
  })
  .describe("The single error envelope for every failure. ADR-0018.")

export type ChallengeResponse = z.infer<typeof challengeResponseSchema>
export type CreateTunnelRequest = z.infer<typeof createTunnelRequestSchema>
export type CreateTunnelResponse = z.infer<typeof createTunnelResponseSchema>
export type HeartbeatRequest = z.infer<typeof heartbeatRequestSchema>
export type HeartbeatResponse = z.infer<typeof heartbeatResponseSchema>
export type DeleteTunnelRequest = z.infer<typeof deleteTunnelRequestSchema>
export type TunnelStatusResponse = z.infer<typeof tunnelStatusResponseSchema>
export type MetaResponse = z.infer<typeof metaResponseSchema>
export type ErrorResponse = z.infer<typeof errorResponseSchema>
export type NodeStatus = z.infer<typeof nodeStatusSchema>
export type Node = z.infer<typeof nodeSchema>
export type NodeListResponse = z.infer<typeof nodeListResponseSchema>
export type RegisterNodeRequest = z.infer<typeof registerNodeRequestSchema>
export type RegisterNodeResponse = z.infer<typeof registerNodeResponseSchema>
