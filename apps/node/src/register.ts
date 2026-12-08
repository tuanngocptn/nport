/**
 * Self-registration: telling the directory this node exists.
 *
 * Runs on the existing `scheduled` export alongside reconciliation, so a node re-announces itself
 * every cron tick. That is deliberately an **upsert on a schedule rather than a one-off on boot**: a
 * Worker has no boot, and a node that came back after an outage has to get itself relisted without
 * anyone intervening.
 *
 * **This is also the node's liveness signal** (ADR-0049). The registry no longer probes anybody; it
 * records `last_seen_at` from this call and delists whatever stops arriving. A node that stops
 * registering is a node that is gone — which is a stronger statement than a probe could make, because
 * the probe only ever proved the registry could reach the node, and this proves the node is running,
 * configured, and able to reach the registry.
 *
 * That inversion puts one obligation here: **prove the node is actually serving before claiming it
 * is.** A Worker whose cron fires is not necessarily a Worker anybody can reach — the DNS record
 * could be gone, the route unbound, the gateway undeployed — and a heartbeat sent regardless would
 * keep a dead node listed and hand clients a URL that answers nothing. `selfCheck` closes that.
 *
 * **A node with no `REGISTRY_URL` never registers**, and that is the private deployment
 * `docs/SELF_HOSTING.md` describes (ADR-0031) — reached by setting nothing at all, not by opting out.
 *
 * ## Why this is allowed to fail quietly
 *
 * Registration failing costs this node its *listing*, not its function: it keeps provisioning tunnels
 * for anyone who has its URL, and `--backend` skips discovery entirely. So every failure here is one
 * log line and a return, never a throw — a cron that threw would also abandon the reconciliation
 * sweep running beside it, which does have a job that matters.
 */

import { cleanNodeMessage, nodeIdFor } from "@nport/contract"

import type { Env } from "./types"

/** Set by `pnpm node:release` through `wrangler --define`; absent from a deploy made from git. */
declare const NPORT_BUILD: string | undefined

/** What this node's code is: the release it was built as, else the version its config claims. */
export function buildVersion(env: Pick<Env, "NODE_VERSION">): string | undefined {
  return typeof NPORT_BUILD === "string" ? NPORT_BUILD : env.NODE_VERSION?.trim() || undefined
}

/** The `Registry` instance that only solves challenges — never `"global"`, which holds the index. */
export const SOLVER_INSTANCE = "pow-solver"

/** How long the registry gets to answer. Short: this is a background nicety, not a request path. */
const REGISTRY_TIMEOUT_MS = 10_000

/**
 * Shorter than the registry timeout, because this one is a round trip to our own edge. A node whose
 * own front door takes five seconds to answer a static JSON body has something wrong with it that
 * registering would only hide.
 */
const SELF_CHECK_TIMEOUT_MS = 5_000

/**
 * What a node needs to know about itself before it can be listed.
 *
 * Resolved as a group, because a half-configured node is a different thing from a private one: a
 * `REGISTRY_URL` with no `PUBLIC_URL` is a mistake worth a log line, while neither set is the
 * documented private case and worth silence. The id is never configured: it is `nodeIdFor(CF_DOMAIN)`
 * (ADR-0096).
 */
interface NodeIdentity {
  readonly url: string
  readonly domain: string
  readonly version: string
  readonly registryUrl: string
}

type Resolution =
  | { readonly kind: "private" }
  | { readonly kind: "incomplete"; readonly missing: string[] }
  | { readonly kind: "ok"; readonly identity: NodeIdentity }

/** Reads the identity out of `env`, distinguishing "not federated" from "misconfigured". */
export function resolveIdentity(env: Env): Resolution {
  const registryUrl = env.REGISTRY_URL?.trim()
  const url = env.PUBLIC_URL?.trim()

  // The private case: nothing about federation is set, so there is nothing to do and nothing wrong.
  if (!registryUrl && !url) {
    return { kind: "private" }
  }

  const missing: string[] = []
  if (!registryUrl) missing.push("REGISTRY_URL")
  if (!url) missing.push("PUBLIC_URL")
  // `CF_DOMAIN` is required for the Worker to function at all, so it is never missing here — but the
  // registry needs it as the domain being claimed, and reading it explicitly is what makes the
  // relationship visible: the node registers the zone it actually provisions into.
  if (!env.CF_DOMAIN) missing.push("CF_DOMAIN")

  if (missing.length > 0) {
    return { kind: "incomplete", missing }
  }

  return {
    kind: "ok",
    identity: {
      // Non-null asserted by the checks above; TypeScript cannot see through the pushes.
      url: url as string,
      domain: String(env.CF_DOMAIN),
      // Display-only in the contract, so an unset value is a cosmetic gap rather than a reason to
      // refuse to register.
      // The build's own version once the updater installed a release (ADR-0100); the var is only what was deployed.
      version: buildVersion(env) ?? "unknown",
      registryUrl: registryUrl as string,
    },
  }
}

/**
 * Registers or refreshes this node with the directory.
 *
 * Four steps, and each one can fail without consequence beyond a missing listing: check the node's own
 * public URL, fetch a challenge, solve it, post the registration. The solve is the only expensive part
 * — about 1.2 seconds of CPU at the registry's 20-bit floor, measured in `workerd` at ~870k
 * hashes/sec — and it runs in a Durable Object (`Registry.solve`), never in this Worker: a free-plan
 * Worker invocation, cron or `waitUntil`, gets 10 ms of CPU, and staging's node was killed
 * `exceededCpu` mid-solve on every tick it did not get lucky (defect 208).
 */
export async function registerWithRegistry(env: Env, fetcher: typeof fetch = fetch): Promise<void> {
  const resolved = resolveIdentity(env)

  if (resolved.kind === "private") {
    return
  }
  if (resolved.kind === "incomplete") {
    // Worth a line: somebody meant to federate this node and left a var out. Never the values —
    // `PUBLIC_URL` is not a secret, but keeping the log to names is the habit rule 12 asks for.
    console.error("node registration skipped: incomplete identity", { missing: resolved.missing })
    return
  }

  const { identity } = resolved
  const id = await nodeIdFor(identity.domain)

  try {
    // **Only a refusal stops a registration; an unanswered check does not.** See `selfCheck`.
    if ((await selfCheck(identity.url, fetcher)) === "refused") {
      return
    }
  } catch (error) {
    console.error("node registration failed", { nodeId: id, error: String(error) })
    return
  }

  // One at a time, each failing alone: a directory that is down costs that listing and no other.
  for (const registryUrl of [identity.registryUrl, ...extraRegistries(env)]) {
    await registerAt(registryUrl, identity, id, env, fetcher)
  }
}

/** `EXTRA_REGISTRY_URLS`, split. A bounded list: each entry costs ~3 subrequests and a solve. */
export function extraRegistries(env: Pick<Env, "EXTRA_REGISTRY_URLS">): string[] {
  return (env.EXTRA_REGISTRY_URLS ?? "")
    .split(",")
    .map((url) => url.trim())
    .filter(Boolean)
    .slice(0, MAX_EXTRA_REGISTRIES)
}

const MAX_EXTRA_REGISTRIES = 3

/** One registration against one directory. Logs and returns on every failure. */
async function registerAt(
  registryUrl: string,
  identity: NodeIdentity,
  id: string,
  env: Env,
  fetcher: typeof fetch,
): Promise<void> {
  try {
    const challenge = await fetchChallenge(registryUrl, env, fetcher)
    if (!challenge) {
      return
    }

    // In a Durable Object: this Worker's 10 ms free-plan CPU cannot hold the solve (`Registry.solve`).
    const solver = env.REGISTRY.get(env.REGISTRY.idFromName(SOLVER_INSTANCE))
    const nonce = await solver.solve(challenge.challenge, challenge.difficulty)

    const response = await fetcher(registryEndpoint(registryUrl, "/v1/nodes"), {
      method: "POST",
      headers: {
        "content-type": "application/json",
        // The registry gates on a client version like every other NPort surface, and a node is not
        // exempt: a build too old to be trusted with the current contract is as unwelcome as an old
        // CLI. Same User-Agent shape the CLI sends.
        "user-agent": `nport/${nodeUserAgentVersion(env)} (worker; node)`,
      },
      body: JSON.stringify({
        id,
        url: identity.url,
        domain: identity.domain,
        version: identity.version,
        ...operatorDetails(env),
        challenge: challenge.challenge,
        nonce,
        ...(await claimedCapacity(env)),
        ...claimedLimits(env),
      }),
      signal: AbortSignal.timeout(REGISTRY_TIMEOUT_MS),
    })

    if (!response.ok) {
      // **The `reason` is the diagnosis; the code is not.** Every refusal here is
      // `REGISTRATION_REFUSED`, and which check failed lives in `details.reason` —
      // `proof-missing` if the TXT record is absent, `id-taken` if someone else holds the id,
      // `invalid-url` if the URL is not under the proved domain. This logged only the code for a
      // while, and the docblock above it claimed the reason "names which check failed" while the
      // code fetched and discarded it, so a refused node said `403 REGISTRATION_REFUSED` and
      // nothing else. Still a code and a reason rather than the whole body, so an upstream that
      // answers HTML cannot fill the log.
      const refusal = await refusalDetail(response)
      console.error("node registration refused", {
        nodeId: id,
        registryUrl,
        status: response.status,
        ...refusal,
      })
      return
    }

    console.log("node registered", { nodeId: id, registryUrl })
  } catch (error) {
    // A registry that is down, a timeout, a DNS failure. All of them mean "not listed this tick", and
    // the next tick tries again — which is the whole reason this is a schedule rather than a one-off.
    console.error("node registration failed", { nodeId: id, registryUrl, error: String(error) })
  }
}

/**
 * Fetches this node's own public URL and reports what it learned — which is not always an answer.
 *
 * **Three outcomes, not two, and that distinction is the whole point** (`docs/ROADMAP.md` defect 41).
 *
 * - `reachable` — the URL answered. Register.
 * - `refused` — the edge answered and said no: a 4xx or 5xx. That is real evidence that a client
 *   would fail too, so do not register.
 * - `unknown` — nothing answered: a timeout, a DNS failure, a dropped subrequest. **This proves
 *   nothing**, and registering anyway is the right response.
 *
 * The last one is the correction. This used to be a boolean and `unknown` fell in with `refused`, so
 * a node that could not complete a request *to itself* removed itself from the directory — while
 * serving traffic perfectly well to everyone else. That is what happened to node #1 on staging: it
 * dropped out of `GET /v1/nodes` within ten minutes of every registration, with `GET /v1/meta`
 * answering the whole time.
 *
 * **A node cannot honestly test its own public URL from inside itself.** On a master deployment
 * `PUBLIC_URL` is the gateway's hostname on the same zone, so this fetch leaves the Worker and comes
 * straight back into the account. Whether that round trip completes says as much about Cloudflare's
 * internal routing as about whether a stranger could reach the same URL — and when the two disagree,
 * the stranger's experience is the one that matters. Failing closed on evidence you do not have is
 * how a healthy node deletes itself.
 *
 * What survives is the case the gate was actually written for: a node whose DNS record is gone or
 * whose route is unbound gets a *status* back from Cloudflare's edge, not silence, and that still
 * stops the registration.
 *
 * `GET /v1/health` remains the right target — the gateway answers it directly, so a 200 proves DNS
 * resolves, the route is bound, and the gateway is serving.
 */
type SelfCheck = "reachable" | "refused" | "unknown"

async function selfCheck(publicUrl: string, fetcher: typeof fetch): Promise<SelfCheck> {
  const target = registryEndpoint(publicUrl, "/v1/health")
  const started = Date.now()
  try {
    const response = await fetcher(target, {
      // No NPort headers: health is exempt from the client gate precisely so an uptime monitor can
      // reach it, and this is one. Sending a User-Agent the gate would accept would mean this check
      // passing on a deployment where a real monitor's would fail.
      signal: AbortSignal.timeout(SELF_CHECK_TIMEOUT_MS),
    })
    if (!response.ok) {
      console.error("node self-check refused; not registering", {
        target,
        status: response.status,
        elapsedMs: Date.now() - started,
      })
      return "refused"
    }
    return "reachable"
  } catch (error) {
    // Registering anyway. A node that cannot reach *itself* has learned nothing about whether anyone
    // else can, and the registry ages out a node that has genuinely gone away regardless.
    console.error("node self-check unanswered; registering anyway", {
      target,
      error: String(error),
      elapsedMs: Date.now() - started,
      timedOut: Date.now() - started >= SELF_CHECK_TIMEOUT_MS - 250,
    })
    return "unknown"
  }
}

/**
 * What this node claims about its own headroom, or `{}` if it cannot say.
 *
 * **Claimed rather than measured across the wire** (ADR-0049 supersedes ADR-0046's probe). The
 * registry used to read these off `GET /v1/meta` itself; a node reporting its own numbers is one hop
 * instead of N and is necessarily fresher, at the cost of the registry not verifying them.
 *
 * **What is claimed is now itself measured**, which is the part that changed. `maxActiveTunnels` is
 * the zone plan's budget, 200 or 1000, read from Cloudflare rather than typed (ADR-0094). The node
 * itself refuses creates a few short of it, where the zone's other DNS records begin, so a client
 * that believes the number gets a clean `CAPACITY_EXHAUSTED` rather than a `PROVISION_FAILED`.
 *
 * Both fields are optional in the contract, so a `Registry` DO that will not answer costs a listing
 * without capacity rather than no listing at all — the node is still selectable, just ranked blind.
 */
async function claimedCapacity(
  env: Env,
): Promise<{ activeTunnels?: number; maxActiveTunnels?: number }> {
  try {
    const registry = env.REGISTRY.get(env.REGISTRY.idFromName("global"))
    const { activeTunnels, maxActiveTunnels } = await registry.capacity()
    return {
      activeTunnels,
      ...(Number.isFinite(maxActiveTunnels) ? { maxActiveTunnels } : {}),
    }
  } catch (error) {
    console.error("node capacity unavailable; registering without it", { error: String(error) })
    return {}
  }
}

/** The per-source limits this node enforces, as `GET /v1/meta` publishes them. Omits what is unset. */
export function claimedLimits(env: Env): {
  tunnelDurationMs?: number
  maxConcurrentPerSource?: number
  maxCreatesPerHourPerSource?: number
} {
  const limits = {
    tunnelDurationMs: Number(env.LEASE_TTL_SECONDS) * 1000,
    maxConcurrentPerSource: Number(env.MAX_CONCURRENT_PER_SOURCE),
    maxCreatesPerHourPerSource: Number(env.MAX_CREATES_PER_HOUR_PER_SOURCE),
  }
  return Object.fromEntries(
    Object.entries(limits).filter(
      // A duration of 0 is no time limit (ADR-0110) and is sent; a cap of 0 is a misconfiguration.
      ([name, value]) =>
        Number.isInteger(value) && (value > 0 || (name === "tunnelDurationMs" && value === 0)),
    ),
  )
}

/** What the operator says about this node, cleaned, omitting what is unset (the contract rejects ""). */
export function operatorDetails(env: Env): { abuseContact?: string; message?: string } {
  const abuseContact = env.ABUSE_CONTACT?.trim()
  const message = cleanNodeMessage(env.NODE_MESSAGE)
  return { ...(abuseContact ? { abuseContact } : {}), ...(message ? { message } : {}) }
}

interface IssuedChallenge {
  readonly challenge: string
  readonly difficulty: number
}

/**
 * Joins a registry path onto `REGISTRY_URL`, **keeping any path the URL already has**.
 *
 * `new URL("/v1/nodes", base)` looks right and is wrong: a leading slash makes the path absolute, so
 * it replaces the base's path entirely. Point `REGISTRY_URL` at `https://host/registry` and the node
 * would POST to `https://host/v1/nodes` — and since every failure in this file is swallowed by design,
 * it would do so silently, for ever. `crates/core`'s client has always handled prefixes (`crates/core/src/api.rs`
 * `Backend::parse`); this side had not.
 */
function registryEndpoint(registryUrl: string, path: string): string {
  const base = registryUrl.endsWith("/") ? registryUrl : `${registryUrl}/`
  return new URL(path.replace(/^\//, ""), base).toString()
}

/** Fetches a challenge from the registry, or `null` if it did not answer with one. */
async function fetchChallenge(
  registryUrl: string,
  env: Env,
  fetcher: typeof fetch,
): Promise<IssuedChallenge | null> {
  const response = await fetcher(registryEndpoint(registryUrl, "/v1/nodes/challenge"), {
    headers: {
      accept: "application/json",
      "user-agent": `nport/${nodeUserAgentVersion(env)} (worker; node)`,
    },
    signal: AbortSignal.timeout(REGISTRY_TIMEOUT_MS),
  })
  if (!response.ok) {
    console.error("registry refused a challenge", { status: response.status })
    return null
  }

  const body = (await response.json()) as Partial<IssuedChallenge>
  if (typeof body.challenge !== "string" || typeof body.difficulty !== "number") {
    console.error("registry answered with an unrecognised challenge")
    return null
  }
  // A difficulty this node cannot afford is better refused here than discovered by spending a minute
  // of cron CPU on it. 24 bits is ~19 s at the measured rate; anything beyond that is a registry
  // asking for more than a background job should pay.
  if (!Number.isInteger(body.difficulty) || body.difficulty < 1 || body.difficulty > 24) {
    console.error("registry asked for an unaffordable difficulty", { difficulty: body.difficulty })
    return null
  }
  return { challenge: body.challenge, difficulty: body.difficulty }
}

/**
 * The version this node identifies itself as to the registry's client gate.
 *
 * Deliberately **not** `NODE_VERSION`: that field is free text a human sets for display, and the gate
 * parses `nport/<major.minor.patch>`. Sending an unparseable value there would get the node refused
 * as an unrecognised client, which is a confusing way to fail. `MIN_CLIENT_VERSION` is a real semver
 * this node already trusts, and a node is never older than the floor it enforces.
 */
function nodeUserAgentVersion(env: Env): string {
  return String(env.MIN_CLIENT_VERSION)
}

/** The registry's error code and the reason behind it, or `{}` if the body was not an envelope. */
async function refusalDetail(
  response: Response,
): Promise<{ code?: string; reason?: string; detail?: string }> {
  try {
    const body = (await response.json()) as {
      error?: { code?: string; details?: { reason?: unknown; detail?: unknown } }
    }
    const details = body.error?.details
    return {
      ...(body.error?.code === undefined ? {} : { code: body.error.code }),
      ...(typeof details?.reason === "string" ? { reason: details.reason } : {}),
      // `invalid-url` carries a second level — `not-under-domain`, `not-https`, `unparseable` —
      // and which of those it is changes what an operator has to fix.
      ...(typeof details?.detail === "string" ? { detail: details.detail } : {}),
    }
  } catch {
    return {}
  }
}
