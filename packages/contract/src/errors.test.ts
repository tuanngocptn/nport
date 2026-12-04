import { readFileSync } from "node:fs"
import { dirname, join } from "node:path"
import { fileURLToPath } from "node:url"

import { describe, expect, it } from "vitest"

import { docsUrl, ERROR_CODES, ERRORS, errorSlug, httpStatus, isErrorCode } from "./errors"
import type { RouteDefinition } from "./routes"
import { ROUTES, SHARED_ROUTES } from "./routes"
import { validateSubdomainShape } from "./subdomain"

// Widened to the interface deliberately: `as const satisfies` narrows ROUTES to a union of
// literal shapes, so `route.response` does not exist on the DELETE member. The tests care about
// the contract, not about each literal.
const routes: readonly RouteDefinition[] = ROUTES

const REPO = join(dirname(fileURLToPath(import.meta.url)), "..", "..", "..")

describe("the registry itself", () => {
  it("gives every server code an HTTP status and every client code none", () => {
    // The distinction is load-bearing: the Hono error handler calls httpStatus() on anything
    // that reaches it, and a client code with a status would silently become a response.
    for (const [code, definition] of Object.entries(ERRORS)) {
      if (definition.origin === "server") {
        expect(definition.status, code).toBeTypeOf("number")
      } else {
        expect(definition.status, code).toBeNull()
      }
    }
  })

  it("uses only statuses the API documents", () => {
    const allowed = new Set([400, 403, 404, 409, 410, 426, 428, 429, 500, 502, 503])
    for (const [code, definition] of Object.entries(ERRORS)) {
      if (definition.status !== null) {
        expect(allowed.has(definition.status), `${code} uses ${definition.status}`).toBe(true)
      }
    }
  })

  it("never marks a 4xx client-fault code retryable", () => {
    // Retryability drives an automatic retry in the CLI. Retrying a 403 or a 409 cannot
    // succeed, so a wrong value here means hammering a permanent failure.
    for (const [code, definition] of Object.entries(ERRORS)) {
      if (definition.status === 403 || definition.status === 409 || definition.status === 410) {
        expect(definition.retryable, `${code} is retryable but cannot succeed on retry`).toBe(false)
      }
    }
  })

  it("marks every 429 and 503 retryable", () => {
    for (const [code, definition] of Object.entries(ERRORS)) {
      if (definition.status === 429 || definition.status === 503) {
        expect(definition.retryable, code).toBe(true)
      }
    }
  })

  it("gives every code a message, a cause, and an action", () => {
    for (const [code, definition] of Object.entries(ERRORS)) {
      expect(definition.message.length, code).toBeGreaterThan(0)
      expect(definition.cause.length, code).toBeGreaterThan(0)
      expect(definition.action.length, code).toBeGreaterThan(0)
      // The message is shown to a user and translated; it should read as a sentence, not as a
      // fragment or an identifier.
      expect(definition.message, code).toMatch(/^[A-Z"']/)
    }
  })

  it("names codes in SCREAMING_SNAKE_CASE", () => {
    for (const code of ERROR_CODES) {
      expect(code).toMatch(/^[A-Z][A-Z0-9_]*$/)
    }
  })

  it("has no two codes with the same message", () => {
    // A code whose only difference from another is wording is not a distinct contract.
    const seen = new Map<string, string>()
    for (const [code, definition] of Object.entries(ERRORS)) {
      const previous = seen.get(definition.message)
      expect(previous, `${code} duplicates ${previous}'s message`).toBeUndefined()
      seen.set(definition.message, code)
    }
  })
})

describe("slugs and URLs", () => {
  it("derives a URL-safe slug", () => {
    expect(errorSlug("SUBDOMAIN_IN_USE")).toBe("subdomain-in-use")
    expect(errorSlug("INTERNAL")).toBe("internal")
  })

  it("produces a unique slug per code", () => {
    // Slugs are website routes. A collision means one of two error pages is unreachable.
    const slugs = ERROR_CODES.map(errorSlug)
    expect(new Set(slugs).size).toBe(slugs.length)
  })

  it("builds a docs URL that needs no escaping", () => {
    for (const code of ERROR_CODES) {
      const url = docsUrl(code)
      expect(url).toBe(encodeURI(url))
    }
  })

  it("honours a custom origin, for self-hosting", () => {
    expect(docsUrl("INTERNAL", "https://example.test")).toBe("https://example.test/errors/internal")
  })
})

describe("isErrorCode", () => {
  it("accepts every registered code", () => {
    for (const code of ERROR_CODES) {
      expect(isErrorCode(code), code).toBe(true)
    }
  })

  it("rejects an unknown string", () => {
    expect(isErrorCode("NOPE")).toBe(false)
    expect(isErrorCode("")).toBe(false)
  })

  it("rejects inherited Object properties", () => {
    // `code in ERRORS` would return true for these, which is why the implementation uses
    // Object.hasOwn. A client that trusted `"toString"` as a code would branch on nonsense.
    expect(isErrorCode("toString")).toBe(false)
    expect(isErrorCode("constructor")).toBe(false)
    expect(isErrorCode("__proto__")).toBe(false)
  })
})

describe("httpStatus", () => {
  it("returns the registered status", () => {
    expect(httpStatus("SUBDOMAIN_IN_USE")).toBe(409)
  })

  it("throws for a client-side code rather than inventing a status", () => {
    // Unreachable through the type, but both crates/contract and the Worker call this with
    // values that crossed a serialization boundary where the guarantee no longer holds.
    // @ts-expect-error deliberately passing a client code
    expect(() => httpStatus("LOCAL_PORT_CLOSED")).toThrow(/no HTTP status/)
  })
})

describe("routes agree with the registry", () => {
  it("references only real codes", () => {
    for (const route of ROUTES) {
      for (const code of route.errors) {
        expect(isErrorCode(code), `${route.method} ${route.path} → ${code}`).toBe(true)
      }
    }
  })

  it("references only server codes", () => {
    // A client-side code cannot be an HTTP response, so listing one on a route would put an
    // impossible status into the generated OpenAPI document.
    for (const route of ROUTES) {
      for (const code of route.errors) {
        expect(ERRORS[code].origin, `${route.method} ${route.path} → ${code}`).toBe("server")
      }
    }
  })

  it("lists no code twice on one route", () => {
    for (const route of ROUTES) {
      expect(new Set(route.errors).size, `${route.method} ${route.path}`).toBe(route.errors.length)
    }
  })

  it("marks exactly the one route a blind retry can damage", () => {
    // `POST /v1/tunnels`: a blind retry can produce a *second tunnel*, so the retry guidance in
    // `docs/API.md` rests on this being non-idempotent.
    const unsafe = [...ROUTES, ...SHARED_ROUTES].filter((route) => !route.idempotent)
    expect(unsafe.map((route) => `${route.method} ${route.path}`)).toEqual(["POST /v1/tunnels"])
  })

  it("requires an owner token on exactly the routes that act on a lease you must own", () => {
    const guarded = [...ROUTES, ...SHARED_ROUTES]
      .filter((route) => route.requiresOwnerToken)
      .map((route) => `${route.method} ${route.path}`)
    expect(guarded.sort()).toEqual([
      "DELETE /v1/tunnels/{subdomain}",
      "POST /v1/tunnels/{subdomain}/heartbeat",
    ])
  })

  it("gives every route a body or an explicitly bodiless success status", () => {
    // 204 for "done, nothing to say": a route with no response schema must say so with a status
    // that means it.
    const BODILESS = [204]
    for (const route of routes) {
      if (route.response === undefined) {
        expect(BODILESS, `${route.method} ${route.path}`).toContain(route.successStatus)
      }
    }
  })
})

describe("generated artifacts round-trip", () => {
  // G1.5's gate criterion: every code in docs/ERRORS.md maps back to the registry, and vice
  // versa. Reading the generated file rather than trusting codegen is the point — a generator
  // that drops a row is exactly what this catches.
  const errorsDoc = readFileSync(join(REPO, "docs", "ERRORS.md"), "utf8")

  it("documents every code exactly once", () => {
    for (const code of ERROR_CODES) {
      const rows = errorsDoc.split("\n").filter((line) => line.startsWith(`| \`${code}\` |`))
      expect(rows.length, `${code} appears in ${rows.length} table rows`).toBe(1)
    }
  })

  it("documents no code that is not in the registry", () => {
    const documented = [...errorsDoc.matchAll(/^\| `([A-Z][A-Z0-9_]*)` \|/gm)].map(
      (match) => match[1] as string,
    )
    for (const code of documented) {
      expect(isErrorCode(code), `${code} is documented but not registered`).toBe(true)
    }
    expect(documented.length).toBe(ERROR_CODES.length)
  })

  it("carries the generated banner, so nobody edits it by hand", () => {
    expect(errorsDoc).toContain("@generated")
  })

  it("keeps the OpenAPI document in step with the routes", () => {
    const openapi = JSON.parse(
      readFileSync(join(REPO, "schema", "nport-node.openapi.json"), "utf8"),
    ) as { paths: Record<string, Record<string, unknown>> }

    for (const route of ROUTES) {
      const operation = openapi.paths[route.path]?.[route.method.toLowerCase()]
      expect(
        operation,
        `${route.method} ${route.path} missing from the OpenAPI document`,
      ).toBeDefined()
    }
  })
})

/**
 * **Every CLI flag an action recommends has to exist** (defect 132).
 *
 * `EDGE_CONNECT_FAILED` said *"Often a firewall blocking UDP 7844. Suggest `--transport http2`"*.
 * There is no `--transport` flag and never has been — the h2 fallback is unwritten, and
 * `crates/protocol/src/connect.rs` says so — so `nport` answers `error: unexpected argument`. That
 * action is published at `/errors/edge-connect-failed`, emitted into `docs/ERRORS.md`, and is exactly
 * where the CLI sends someone whose network blocks UDP, which is the likeliest way to reach the code
 * at all.
 *
 * **Checked against `schema/cli.json`**, which `cargo xtask codegen` writes from the binary's own
 * parser — the same file `apps/web` renders at `/docs/cli`. Comparing prose against prose would have
 * agreed with itself; this compares it against the thing that actually parses arguments.
 */
describe("actions only name flags the CLI has", () => {
  // `flags`, not `options` — the key `cargo xtask codegen` actually writes. Guessing it cost a
  // failing suite, which is the cheap version of the mistake this test exists to catch.
  const cli = JSON.parse(readFileSync(join(REPO, "schema", "cli.json"), "utf8")) as {
    flags: { long: string | null }[]
  }
  const real = new Set(cli.flags.map((flag) => flag.long).filter(Boolean))

  it.each(ERROR_CODES)("%s", (code) => {
    // Long flags only. A bare `-p` is too easy to confuse with a hyphenated word mid-sentence, and
    // every flag this registry has ever recommended is a long one.
    const mentioned = ERRORS[code].action.match(/--[a-z][a-z-]*/g) ?? []
    for (const flag of mentioned) {
      expect(
        real.has(flag.slice(2)),
        `${code}'s action recommends \`${flag}\`, which nport does not accept`,
      ).toBe(true)
    }
  })
})

/**
 * **`INVALID_SUBDOMAIN`'s advice must not describe names the validator rejects** (defect 133).
 *
 * It read *"Choose a name of 3–63 characters using `a-z`, `0-9`, and `-`"*. `my-app-` satisfies that
 * exactly and `validateSubdomainShape` refuses it — the validator even splits
 * `leading-or-trailing-hyphen` into its own reason, its comment says, "so the reason is specific",
 * while the sentence a user reads named neither that rule nor the `xx--` one.
 *
 * **Checked by running the validator, not by matching words.** Every example below is a name the old
 * description permitted; each one is fed to the real function, and the action has to have changed
 * enough that a reader would not have written it. The second half is unavoidably a word check, and
 * is the weaker of the two — but the first half is what makes it more than a spelling test: if the
 * validator ever *starts* accepting these, the assertion fails and the copy is re-examined rather
 * than silently becoming too strict.
 */
describe("INVALID_SUBDOMAIN's action describes the real rule", () => {
  it.each(["-myapp", "myapp-", "ab--cd"])(
    "%s is rejected, so the advice must exclude it",
    (name) => {
      expect(validateSubdomainShape(name).ok).toBe(false)
    },
  )

  it("names the boundary rule and points at the reason", () => {
    const action = ERRORS.INVALID_SUBDOMAIN.action
    expect(action).toContain("starting and ending")
    // The mechanism that covers every rule this sentence cannot fit — including `xx--`.
    expect(action).toContain("details.reason")
  })
})

/**
 * **The two edge errors must not swap their ports** (defect 134).
 *
 * Discovery is a DNS SRV lookup with a DNS-over-TLS fallback to `1.1.1.1:853`; `EDGE_PORT` — 7844 —
 * is read *out of* the SRV record for the connection that comes after it. So 7844 belongs to
 * `EDGE_CONNECT_FAILED` and nowhere else, and `EDGE_DISCOVERY_FAILED` named it anyway, sending
 * someone with a working resolver and a blocked 853 to inspect a port nothing had touched.
 *
 * **Two assertions, not one.** Checking only that discovery omits 7844 would pass if the number
 * vanished from both, leaving the connect error with no port at all — which is the more useful of
 * the two sentences. Pinning both sides is what makes this a check on *where* the number lives
 * rather than on whether it appears.
 */
describe("the edge errors name the right port", () => {
  it("connect names 7844, which is the port it dials", () => {
    expect(ERRORS.EDGE_CONNECT_FAILED.action).toContain("7844")
  })

  it("discovery does not, because it never reaches it", () => {
    expect(ERRORS.EDGE_DISCOVERY_FAILED.action).not.toContain("7844")
  })
})
