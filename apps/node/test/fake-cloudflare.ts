/**
 * A fake Cloudflare API, good enough to drive the provisioning saga.
 *
 * ## Why a global `fetch` patch
 *
 * `@cloudflare/vitest-pool-workers` 0.20 exports no `fetchMock`, and the Worker under test — Durable
 * Objects included — runs in the **same isolate as the test file**, which the pool's own types state
 * plainly: "any global mocks will apply to it too". So replacing `globalThis.fetch` is the supported
 * seam, and it reaches inside the Durable Object, which no per-request mock could.
 *
 * ## Why a stateful fake rather than canned replies
 *
 * The saga's whole purpose is that state is consistent after a failure. A stub returning fixed
 * responses cannot answer "is there still a tunnel", so it cannot tell a compensated failure from an
 * orphan — the one thing these tests exist to check. This fake keeps tunnels and DNS records in maps
 * and answers lookups from them, so a test asserts on what Cloudflare would be left holding.
 *
 * Failures are injected per operation, which is how the compensation paths get exercised without
 * needing a real outage.
 */

export type Operation =
  | "create-tunnel"
  | "configure-tunnel"
  | "tunnel-token"
  | "find-tunnel"
  | "clear-connections"
  | "delete-tunnel"
  | "find-dns"
  | "count-dns"
  | "create-dns"
  | "delete-dns"
  | "zone-plan"

interface FakeTunnel {
  id: string
  name: string
  created_at: string
}

interface FakeDnsRecord {
  id: string
  name: string
  type: string
  content: string
}

export interface FailureSpec {
  /** HTTP status to answer with. */
  readonly status: number
  /** Cloudflare error codes, e.g. `[81053]`. */
  readonly codes?: readonly number[]
  /** Fail this many times, then behave normally. Omit to fail every time. */
  readonly times?: number
}

export class FakeCloudflare {
  /** What `GET /zones/:id` answers as `plan.legacy_id`. */
  plan = "free"
  readonly tunnels = new Map<string, FakeTunnel>()
  readonly dns = new Map<string, FakeDnsRecord>()
  /** Every operation, in order. Asserting on this is how "nothing was left behind" is checked. */
  readonly calls: Operation[] = []
  /** Ingress rules by tunnel id, so a test can assert which hostname the edge was told about. */
  readonly ingress = new Map<string, { hostname?: string; service?: string }[]>()

  /**
   * Whether a create answers with the token inline, the way v2's legacy path did.
   *
   * `false` — the default — is the **documented** shape: the create response carries no token and
   * `GET .../token` is where it comes from. Which of the two the live API actually does is unknown
   * (`CloudflareClient.createTunnel`), so the default models the schema and this switch covers the
   * other branch. Neither may be left untested: whichever one production turns out to take, the
   * suite would otherwise be exercising the path that never runs.
   */
  tokenOnCreate = false

  #failures = new Map<Operation, { spec: FailureSpec; remaining: number }>()
  #delays = new Map<Operation, number>()
  #nextId = 1
  #original: typeof fetch | undefined

  /** Makes the next `times` (or all) attempts at `operation` fail. */
  fail(operation: Operation, spec: FailureSpec): void {
    this.#failures.set(operation, { spec, remaining: spec.times ?? Number.POSITIVE_INFINITY })
  }

  /** Stops injecting failures. Needed to assert that a name is reclaimable after a failed saga. */
  recover(): void {
    this.#failures.clear()
  }

  /**
   * Makes `operation` take `ms` before answering.
   *
   * The only way to test what happens *during* a saga. A slow Cloudflare is not hypothetical — the
   * client retries each call up to three times with backoff, so an incident where every request hangs
   * puts a saga well past the watchdog window.
   */
  slow(operation: Operation, ms: number): void {
    this.#delays.set(operation, ms)
  }

  /**
   * A tunnel that already exists, for the reconciliation paths.
   *
   * `ageMs` backdates it, because the sweep refuses to touch anything younger than its minimum orphan
   * age — which is the guard that stops it racing a live saga.
   */
  seedTunnel(name: string, ageMs = 0): FakeTunnel {
    const id = `tunnel-${this.#nextId++}`
    const tunnel = { id, name, created_at: new Date(Date.now() - ageMs).toISOString() }
    this.tunnels.set(id, tunnel)
    return tunnel
  }

  /** Pre-existing DNS record, for the conflict paths. */
  seedDns(name: string, type: string, content: string): FakeDnsRecord {
    const record = { id: `rec-${this.#nextId++}`, name, type, content }
    this.dns.set(name, record)
    return record
  }

  install(): void {
    this.#original = globalThis.fetch
    globalThis.fetch = ((input: RequestInfo | URL, init?: RequestInit) =>
      this.#handle(input, init)) as typeof fetch
  }

  restore(): void {
    if (this.#original !== undefined) {
      globalThis.fetch = this.#original
    }
  }

  async #handle(input: RequestInfo | URL, init?: RequestInit): Promise<Response> {
    const url = new URL(
      typeof input === "string" ? input : input instanceof URL ? input.href : input.url,
    )
    const method = (init?.method ?? "GET").toUpperCase()

    if (url.hostname !== "api.cloudflare.com") {
      // Anything else is a bug in the code under test, and letting it reach the network would make
      // the suite depend on someone else's uptime.
      throw new Error(`unexpected outbound request to ${url.hostname}`)
    }

    const operation = classify(url, method)
    this.calls.push(operation)

    const delay = this.#delays.get(operation)
    if (delay !== undefined) {
      await new Promise((resolve) => setTimeout(resolve, delay))
    }

    const failure = this.#failures.get(operation)
    if (failure !== undefined && failure.remaining > 0) {
      failure.remaining -= 1
      return json(failure.spec.status, {
        success: false,
        result: null,
        errors: (failure.spec.codes ?? [1000]).map((code) => ({ code, message: "injected" })),
      })
    }

    return this.#dispatch(operation, url, init)
  }

  async #dispatch(operation: Operation, url: URL, init?: RequestInit): Promise<Response> {
    const payload =
      init?.body === null || init?.body === undefined ? {} : JSON.parse(String(init.body))

    switch (operation) {
      case "configure-tunnel": {
        // Stored rather than discarded: the whole point of defect 199 is *which* hostname the rule
        // names, and a fake that returned 200 without keeping it could not tell a correct call from
        // a call with the wrong hostname in it.
        const parsed = payload as { config?: { ingress?: { hostname?: string }[] } }
        const id = url.pathname.split("/").at(-2) ?? ""
        this.ingress.set(id, parsed.config?.ingress ?? [])
        return json(200, { success: true, errors: [], messages: [], result: parsed.config })
      }
      case "create-tunnel": {
        const id = `tunnel-${this.#nextId++}`
        const name = String(payload.name)
        this.tunnels.set(id, { id, name, created_at: new Date().toISOString() })
        // The shared tunnel object Cloudflare's schema documents, which has no token in it. A token
        // shaped like the real thing when one is included, so nothing depends on its contents.
        const result: Record<string, string> = { id, name }
        if (this.tokenOnCreate) {
          result.token = tokenFor(id)
        }
        return json(200, { success: true, result })
      }
      case "tunnel-token": {
        // `result` is a bare string here, unlike every other endpoint. Answers for any id, including
        // one that was never created: the client's job is to reject an unusable token, not to police
        // which tunnel it belongs to.
        const id = url.pathname.split("/").at(-2) ?? ""
        return json(200, { success: true, result: tokenFor(id) })
      }
      case "find-tunnel": {
        const name = url.searchParams.get("name")
        const all = [...this.tunnels.values()]
        if (name !== null) {
          return json(200, { success: true, result: all.filter((tunnel) => tunnel.name === name) })
        }
        // No `name` means a paginated list — the reconciliation path.
        //
        // **`result_info` carries no `total_pages`, because the real endpoint's does not.** The
        // tunnels list reports `count`, `page`, `per_page` and `total_count` only; `total_pages`
        // belongs to the DNS list. Inventing it here is what hid the sweep never leaving page 1
        // (`CloudflareClient.listTunnels`) — a fake that is more generous than the API it stands in
        // for does not test the code, it agrees with it.
        const perPage = Number(url.searchParams.get("per_page") ?? "50")
        const page = Number(url.searchParams.get("page") ?? "1")
        const start = (page - 1) * perPage
        return json(200, {
          success: true,
          result: all.slice(start, start + perPage),
          result_info: { page, per_page: perPage, count: all.length, total_count: all.length },
        })
      }
      case "clear-connections":
        return json(200, { success: true, result: null })
      case "delete-tunnel": {
        const id = url.pathname.split("/").pop() ?? ""
        this.tunnels.delete(id)
        return json(200, { success: true, result: null })
      }
      case "find-dns": {
        const name = url.searchParams.get("name")
        const record = name === null ? undefined : this.dns.get(name)
        return json(200, { success: true, result: record === undefined ? [] : [record] })
      }
      case "count-dns": {
        // **One record in `result`, the whole count in `result_info`.** That asymmetry is the point of
        // the call — `per_page=1` exists so the count does not cost a full listing — and a fake that
        // returned everything would let a caller read the length instead and still pass.
        //
        // Unlike the tunnels list, `result_info` here is the real endpoint's documented shape, so
        // `total_count` is safe to answer with. See `CloudflareEnvelope.result_info` for why that
        // sentence needs writing down.
        const all = [...this.dns.values()]
        return json(200, {
          success: true,
          result: all.slice(0, 1),
          result_info: {
            page: 1,
            per_page: 1,
            count: Math.min(1, all.length),
            total_count: all.length,
          },
        })
      }
      case "zone-plan":
        return json(200, { success: true, result: { plan: { legacy_id: this.plan } } })
      case "create-dns": {
        const name = String(payload.name)
        if (this.dns.has(name)) {
          return json(400, {
            success: false,
            result: null,
            errors: [{ code: 81053, message: "record already exists" }],
          })
        }
        const record = {
          id: `rec-${this.#nextId++}`,
          name,
          type: String(payload.type),
          content: String(payload.content),
        }
        this.dns.set(name, record)
        return json(200, { success: true, result: record })
      }
      case "delete-dns": {
        const id = url.pathname.split("/").pop() ?? ""
        for (const [name, record] of this.dns) {
          if (record.id === id) {
            this.dns.delete(name)
          }
        }
        return json(200, { success: true, result: null })
      }
    }
  }
}

/**
 * Which operation a request is.
 *
 * Takes the whole URL rather than the pathname because the two DNS reads share one: `find-dns`
 * queries by `name`, `count-dns` asks for `per_page=1` and reads `result_info` alone. Collapsing them
 * would make the sweep's extra subrequest invisible in `calls`, and `calls` is how the subrequest
 * budget in `apps/node/CLAUDE.md` rule 15 is actually enforced rather than merely written down.
 */
function classify(url: URL, method: string): Operation {
  const pathname = url.pathname
  if (pathname.includes("/cfd_tunnel")) {
    if (pathname.endsWith("/connections")) return "clear-connections"
    if (pathname.endsWith("/token")) return "tunnel-token"
    // Before the bare-POST case below: a configuration is a PUT, but keeping it above the method
    // checks means the path decides, which is how every other branch here reads.
    if (pathname.endsWith("/configurations")) return "configure-tunnel"
    if (method === "POST") return "create-tunnel"
    if (method === "GET") return "find-tunnel"
    return "delete-tunnel"
  }
  if (pathname.includes("/dns_records")) {
    if (method === "POST") return "create-dns"
    if (method === "GET") return url.searchParams.has("name") ? "find-dns" : "count-dns"
    return "delete-dns"
  }
  if (method === "GET" && /^\/client\/v4\/zones\/[^/]+$/.test(pathname)) return "zone-plan"
  throw new Error(`fake cloudflare: unrecognised ${method} ${pathname}`)
}

/** One token per tunnel id, so both delivery shapes hand out the same value for the same tunnel. */
function tokenFor(tunnelId: string): string {
  return `token-for-${tunnelId}`
}

function json(status: number, body: unknown): Response {
  return new Response(JSON.stringify(body), {
    status,
    headers: { "content-type": "application/json" },
  })
}
