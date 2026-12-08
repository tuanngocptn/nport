/**
 * The error registry — **the authority**.
 *
 * `docs/ERRORS.md` is generated from this file. So is the website's `/errors/[code]` page and
 * the Rust mirror in `crates/contract`. Never hand-edit those; edit here and run `pnpm codegen`.
 *
 * Why a registry at all, rather than errors thrown where they happen: four consumers need to
 * agree on the same set — the Hono error handler (to pick a status), the Rust CLI (to pick a
 * translated message and a hint), the website, and the GitHub issue templates. v2 had none of
 * this. It returned HTTP 500 for everything and the CLI matched substrings like
 * `'currently in use'` and `'[1013]'`, which is ADR-0018's central mistake.
 *
 * **Clients branch on `code`. Messages are free to change and are translated per locale.**
 */

/** Where an error originates, which decides whether it has an HTTP status at all. */
export type ErrorOrigin = "server" | "client"

export interface ErrorDefinition {
  /**
   * `server` errors cross the network and carry an HTTP status. `client` errors are raised
   * locally by `apps/cli` and `crates/core` and never do — they share the registry so that
   * every failure a user can see has a stable code, a translation key, and a docs anchor.
   */
  readonly origin: ErrorOrigin
  /** HTTP status. Always present for `server`, always `null` for `client`. */
  readonly status: number | null
  /**
   * Whether retrying the *same* request can succeed.
   *
   * Not a hint — the CLI uses it to decide whether to retry at all, so a wrong value here
   * either hammers a permanent failure or gives up on a transient one.
   */
  readonly retryable: boolean
  /** Default English message. Translated in `apps/cli`; never assembled from fragments. */
  readonly message: string
  /** One line on what went wrong, for the generated docs. */
  readonly cause: string
  /** What the user should actually do about it. */
  readonly action: string
  /** Keys this code may set in `error.details`. Documented so clients can rely on them. */
  readonly details?: readonly string[]
}

/**
 * Every error NPort can return or raise.
 *
 * Adding one is cheap; adding one whose only difference from an existing code is wording is a
 * mistake. A code is a contract clients branch on — a message is not.
 */
export const ERRORS = {
  // ── 400 · the request itself is wrong ────────────────────────────────────────────
  INVALID_REQUEST: {
    origin: "server",
    status: 400,
    retryable: false,
    message: "The request body is not valid.",
    cause: "The body is not valid JSON, or does not match the schema",
    action: "Upgrade the client. If an official build sends this, it is a bug",
  },
  INVALID_SUBDOMAIN: {
    origin: "server",
    status: 400,
    retryable: false,
    message: "That subdomain is not allowed.",
    cause: "The name breaks one of the subdomain rules",
    // **The old text described a set that includes names this rejects** (defect 133): `my-app-` is
    // 3–63 characters of `a-z`, `0-9` and `-`, and `validateSubdomainShape` refuses it. That
    // validator has a dedicated `leading-or-trailing-hyphen` reason — split out, its own comment
    // says, "so the reason is specific" — and the sentence the user actually reads named neither it
    // nor the `xx--` rule. Guidance shown at the moment of rejection has to cover the likeliest
    // cause of that rejection, and `details.reason` is what says which rule it was.
    action:
      "Use 3–63 characters from `a-z`, `0-9` and `-`, starting and ending with a letter or digit. `details.reason` names the rule the name broke",
    details: ["reason"],
  },
  POW_INVALID: {
    origin: "server",
    status: 400,
    retryable: false,
    message: "The proof-of-work solution is not valid.",
    cause: "The nonce does not solve the challenge, or the challenge's HMAC does not match",
    action:
      "Fetch a new challenge and solve it again. If this keeps happening, the client has a bug",
  },
  CHALLENGE_EXPIRED: {
    origin: "server",
    status: 400,
    retryable: true,
    message: "The proof-of-work challenge has expired.",
    cause: "The challenge's validity window has passed",
    action: "Fetch a new challenge",
  },

  // ── 403 · not permitted ──────────────────────────────────────────────────────────
  SUBDOMAIN_RESERVED: {
    origin: "server",
    status: 403,
    retryable: false,
    message: "That subdomain is reserved.",
    cause: "The name is on the reserved list",
    action: "Choose another name",
  },
  INVALID_OWNER_TOKEN: {
    origin: "server",
    status: 403,
    retryable: false,
    message: "That owner token does not match this tunnel.",
    cause: "The request had no owner token for this tunnel, or had the wrong one",
    action:
      "Only the client that created a tunnel can change or close it. Use that client, or wait for the tunnel to expire",
  },
  /**
   * Raised by the **registry**, not by a node — the only code in the set a tunnel user cannot
   * reach. It answers `POST /v1/nodes`, which nothing but a node operator ever calls.
   */
  REGISTRATION_REFUSED: {
    origin: "server",
    status: 403,
    retryable: false,
    message: "The server list refused to add your server.",
    cause:
      "Your server's domain proof is missing or wrong, or the server list could not reach your server's `/v1/meta`",
    action:
      "Publish the `_nport-node` TXT record that proves you control your server's domain. `docs/SELF_HOSTING.md` in the NPort repository shows how. `details.reason` says which check failed",
    details: ["reason"],
  },

  // ── 404 / 409 / 410 · state ──────────────────────────────────────────────────────
  TUNNEL_NOT_FOUND: {
    origin: "server",
    status: 404,
    retryable: false,
    message: "No tunnel exists for that subdomain.",
    cause: "No tunnel with that name exists",
    action: "Nothing to do. It may have expired already",
  },
  SUBDOMAIN_IN_USE: {
    origin: "server",
    status: 409,
    retryable: false,
    message: "That subdomain is in use.",
    cause: "Someone else has a tunnel on that name right now",
    action:
      "Choose another name, or wait until it is free. `details.expiresAt` says when the current tunnel's lease ends",
    details: ["expiresAt"],
  },
  DNS_CONFLICT: {
    origin: "server",
    status: 409,
    retryable: false,
    message: "Another DNS record already uses that subdomain.",
    cause:
      "The name already has a DNS record that NPort did not create. NPort never overwrites a record it cannot prove is its own",
    action: "Choose another name. If you run this NPort server, remove the conflicting record",
  },
  LEASE_EXPIRED: {
    origin: "server",
    status: 410,
    retryable: false,
    message: "That tunnel's lease has expired.",
    cause: "The tunnel existed, but its lease ran out",
    action: "Start a new tunnel",
  },

  // ── 426 / 428 · the client is wrong ──────────────────────────────────────────────
  CLIENT_TOO_OLD: {
    origin: "server",
    status: 426,
    retryable: false,
    message: "This version of NPort is no longer supported.",
    cause: "Your nport is older than the oldest version this server accepts",
    action:
      "Run `nport --update`. It updates a copy you downloaded, or prints the Homebrew, apt, winget or npm command for a copy one of them installed. `details.minimumVersion` is the oldest version accepted",
    details: ["minimumVersion"],
  },
  POW_REQUIRED: {
    origin: "server",
    status: 428,
    retryable: false,
    message: "This request needs a solved proof-of-work challenge.",
    cause: "A tunnel was requested without solving the server's proof-of-work challenge",
    action:
      "This is a bug in the client, not something you did. Upgrade nport. If you call the API yourself, fetch `/v1/challenge` first",
  },

  // ── 429 · too much ───────────────────────────────────────────────────────────────
  RATE_LIMITED: {
    origin: "server",
    status: 429,
    retryable: true,
    message: "You are sending requests too fast.",
    cause: "Too many requests from your address in a short time",
    action: "Wait, then try again. The `Retry-After` header says how long",
    details: ["retryAfter"],
  },
  CONCURRENCY_LIMIT: {
    origin: "server",
    status: 429,
    retryable: true,
    message: "You already have the maximum number of open tunnels.",
    cause: "Each address may have only so many tunnels open at once, and yours is at the limit",
    action: "Close one of your open tunnels. Waiting will not help",
    details: ["limit"],
  },
  CREATE_QUOTA_EXCEEDED: {
    origin: "server",
    status: 429,
    retryable: true,
    message: "You have created too many tunnels this hour.",
    cause: "Too many tunnels created from your address in the last hour",
    // `Retry-After` is derived from `resetAt` by `apps/node`, so a client that honours the header needs
    // to read nothing; `resetAt` is there for one that wants to show a countdown to a real instant.
    action:
      "Wait, then try again. `Retry-After` says how long, and `details.resetAt` says when the hourly count resets",
    details: ["resetAt"],
  },

  // ── 5xx · our problem ────────────────────────────────────────────────────────────
  PROVISION_FAILED: {
    origin: "server",
    status: 500,
    retryable: true,
    message: "The tunnel could not be created. Nothing was left behind.",
    cause: "Setup failed partway through, and NPort removed everything it had already created",
    action: "Try again. If it keeps failing, report it with the `requestId`",
  },
  INTERNAL: {
    origin: "server",
    status: 500,
    retryable: true,
    message: "Something went wrong on our side.",
    cause: "The server hit an unexpected error. Its details are not shown, on purpose",
    action: "Try again. If it keeps happening, report it with the `requestId`",
  },
  UPSTREAM_CLOUDFLARE_ERROR: {
    origin: "server",
    status: 502,
    retryable: true,
    message: "A request to Cloudflare failed.",
    cause: "A request NPort made to Cloudflare's API failed or timed out",
    action: "Try again in a moment. If it keeps failing, report it with the `requestId`",
  },
  CAPACITY_EXHAUSTED: {
    origin: "server",
    status: 503,
    retryable: true,
    message: "This NPort server is full. Try again shortly.",
    cause: "This NPort server already has as many tunnels open as it can hold",
    action: "Not something you did. Wait, then try again. The `Retry-After` header says how long",
    // The API has always sent this; the registry did not say so, and the registry is the authority a
    // client reads. `apps/node` turns it into the `Retry-After` header too.
    details: ["retryAfter"],
  },

  // ── Client-side · never cross the network ────────────────────────────────────────
  LOCAL_PORT_CLOSED: {
    origin: "client",
    status: null,
    retryable: false,
    message: "Nothing is listening on that port.",
    cause: "No local server is accepting connections on the port you gave",
    action:
      "Start your local server first. The port is checked before a tunnel is created, so none was wasted",
    details: ["port"],
  },
  LOCAL_PORT_INVALID: {
    origin: "client",
    status: null,
    retryable: false,
    message: "That is not a valid port number.",
    cause: "The port is not in `1..=65535`",
    action: "Pass a port between 1 and 65535",
  },
  BACKEND_INVALID: {
    origin: "client",
    status: null,
    retryable: false,
    message: "That backend address could not be understood.",
    cause:
      "`--backend` or `--registry` is not an `http`/`https` URL. Usually the scheme is missing",
    action: "Fix the address. Nothing was sent, so retrying it unchanged fails the same way",
  },
  CONFIG_UNREADABLE: {
    origin: "client",
    status: null,
    retryable: false,
    message: "Your configuration file could not be read.",
    cause: "`~/.nport/config.toml` exists but cannot be parsed",
    action: "Fix the file or delete it. Its path is in `details`",
    details: ["path"],
  },
  CONFIG_UNWRITABLE: {
    origin: "client",
    status: null,
    retryable: false,
    message: "Your configuration file could not be written.",
    cause: "nport cannot write to the config directory",
    action: "Check permissions on `~/.nport`",
    details: ["path"],
  },
  /**
   * `nport --update` could not replace the binary (ADR-0101). Only a copy installed by download
   * updates itself; Homebrew, apt and winget copies are told their own command and never get here.
   */
  UPDATE_FAILED: {
    origin: "client",
    status: null,
    retryable: true,
    message: "The nport CLI could not update itself.",
    cause:
      "The newest release could not be fetched, did not match its signature, or could not replace the installed binary",
    action:
      "Try again later, or download the newest release yourself. The binary you have was not changed",
  },
  /**
   * Discovery ran and produced nothing usable. Distinct from `NODE_UNREACHABLE`, which is about
   * one node: this one says the *whole* list was exhausted, so failing over has nowhere left to go.
   */
  NO_NODE_AVAILABLE: {
    origin: "client",
    status: null,
    retryable: true,
    message: "No NPort server is available right now.",
    cause: "Discovery found no listed server that answered and had capacity",
    action: "Try again shortly, or pass `--backend <url>` to use an NPort server directly",
  },
  NODE_UNREACHABLE: {
    origin: "client",
    status: null,
    retryable: true,
    message: "That NPort server did not answer.",
    cause: "The client's check of the server's `GET /v1/meta` failed or timed out",
    action:
      "Usually temporary: nport moves on to the next server. It only fails when `--node` pinned this server",
    details: ["nodeId"],
  },
  EDGE_DISCOVERY_FAILED: {
    origin: "client",
    status: null,
    retryable: true,
    message: "Could not find a Cloudflare edge address.",
    cause: "No edge address resolved",
    // **7844 is not reached during discovery** (defect 134). This step is a DNS SRV lookup for
    // `_v2-origintunneld._tcp.argotunnel.com.`, with a DNS-over-TLS fallback to `1.1.1.1:853` when
    // the system resolver is broken. `EDGE_PORT` — 7844 — is read *out of* the SRV record for the
    // connection that comes next, which is `EDGE_CONNECT_FAILED`'s territory and where that number
    // belongs. Naming it here sends someone with a working resolver and a blocked 853 to inspect a
    // port nothing has touched yet.
    action:
      "Check that DNS works on this machine. The DNS-over-TLS fallback needs outbound TCP to 1.1.1.1:853. The edge's own port is not used until this step succeeds",
  },
  EDGE_CONNECT_FAILED: {
    origin: "client",
    status: null,
    retryable: true,
    message: "Could not connect to the Cloudflare edge.",
    cause: "All edge addresses refused or timed out",
    // **`--transport http2` does not exist, and never has** (defect 132). The h2 fallback is
    // unwritten — `crates/protocol/src/connect.rs` says so in as many words — and `nport` answers
    // `error: unexpected argument '--transport' found`. This action is published at
    // `/errors/edge-connect-failed`, emitted into `docs/ERRORS.md`, and is where the CLI sends a user
    // whose firewall blocks UDP, which is the single likeliest way to reach this code. An action has
    // to be something the reader can actually do.
    action:
      "Allow outbound UDP to port 7844. There is no TCP fallback yet, so nport cannot work on a network that blocks it",
  },
  EDGE_REGISTRATION_REFUSED: {
    origin: "client",
    status: null,
    retryable: true,
    message: "The Cloudflare edge refused this connection.",
    cause: "Cloudflare's edge refused to register the tunnel connection",
    action:
      "If the edge saw a duplicate connection, nport retries on its own. Otherwise the tunnel's token has most likely expired, so start nport again",
    details: ["cause"],
  },
  EDGE_PROTOCOL_ERROR: {
    origin: "client",
    status: null,
    retryable: false,
    message: "NPort could not understand the Cloudflare edge's response.",
    cause: "nport received a message from Cloudflare's edge that it could not read",
    action:
      "Cloudflare has probably changed its protocol. Upgrade NPort, and report it if that does not help",
  },
  TUNNEL_LOST: {
    origin: "client",
    status: null,
    retryable: false,
    message: "The tunnel lost its connection and could not reconnect.",
    cause: "Every edge connection dropped, and nport ran out of reconnect attempts",
    action: "Check your network. The CLI exits with a non-zero status",
  },
  LOCAL_REQUEST_FAILED: {
    origin: "client",
    status: null,
    retryable: false,
    message: "Your local server refused or reset the request.",
    cause: "The local server refused or reset a proxied request",
    action: "The tunnel is working. Check your local app",
  },
  SHUTDOWN_TIMEOUT: {
    origin: "client",
    status: null,
    retryable: false,
    message: "Shutdown took longer than expected.",
    cause: "Shutting down cleanly took longer than its deadline",
    action: "Nothing to do. The lease still expires on the server",
  },
} as const satisfies Record<string, ErrorDefinition>

/** Every code in the registry. Derived, so it can never fall out of step with `ERRORS`. */
export type ErrorCode = keyof typeof ERRORS

/** Codes that cross the network and therefore have an HTTP status. */
export type ServerErrorCode = {
  [K in ErrorCode]: (typeof ERRORS)[K]["origin"] extends "server" ? K : never
}[ErrorCode]

export const ERROR_CODES = Object.keys(ERRORS) as ErrorCode[]

/** Whether a string is a known code. The narrowing is what lets a client branch safely. */
export function isErrorCode(value: string): value is ErrorCode {
  return Object.hasOwn(ERRORS, value)
}

/**
 * The documentation URL for a code.
 *
 * Single definition on purpose: the CLI prints it, the API puts it in every envelope, and the
 * website routes on it. Three hand-written lowercase-and-hyphenate implementations is three
 * chances to produce a 404 in an error message, which is the worst possible moment for one.
 */
export function docsUrl(code: ErrorCode, origin = "https://nport.link"): string {
  return `${origin}/errors/${errorSlug(code)}`
}

/** `SUBDOMAIN_IN_USE` → `subdomain-in-use`. */
export function errorSlug(code: ErrorCode): string {
  return code.toLowerCase().replaceAll("_", "-")
}

/** The HTTP status for a server code. */
export function httpStatus(code: ServerErrorCode): number {
  const status = ERRORS[code].status
  if (status === null) {
    // Unreachable via the type, but `crates/contract` and the Worker both call this with values
    // that crossed a serialization boundary, where the type guarantee no longer holds.
    throw new Error(`${code} is a client-side error and has no HTTP status`)
  }
  return status
}
