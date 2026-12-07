/**
 * The updater (ADR-0097, ADR-0100): what it uploads, and every reason it refuses to.
 *
 * The refusals are the point. An update that goes wrong lands in somebody else's Cloudflare account
 * with nobody watching, so each guard in `src/update.ts` gets a test that shows it stops the upload.
 *
 * Signed with a key made here, passed in place of the real public key: the private half of that one
 * lives in a Keychain, not in a test.
 */

import { runInDurableObject, env as testEnv } from "cloudflare:test"
import { afterEach, beforeEach, describe, expect, it } from "vitest"

import type { Env } from "../src/types"
import { manifestUrl, signedMessage, update } from "../src/update"

// The pool types `env` as its own empty interface; these are this Worker's bindings.
const baseEnv = testEnv as unknown as Env
const env = (overrides: Partial<Env> = {}): Env => ({ ...baseEnv, ...overrides })

const UPDATE_MANIFEST_URL = manifestUrl({})
const BUNDLE_URL =
  "https://github.com/tuanngocptn/nport/releases/download/node-v3.1.0/node-3.1.0.json"
const CF = "https://api.cloudflare.com/client/v4/accounts/test-account/workers/scripts"

const bundle = (overrides: Record<string, unknown> = {}) => ({
  version: "3.1.0",
  migrationTag: "v2",
  node: {
    compatibility_date: "2026-08-01",
    compatibility_flags: ["global_fetch_strictly_public"],
    requires: ["POW_SECRET", "SUBDOMAIN_LEASE"],
    source: "export default {}",
  },
  gateway: {
    compatibility_date: "2026-08-01",
    compatibility_flags: [],
    requires: ["IP_HASH_SECRET", "NODE"],
    source: "export default {}",
  },
  ...overrides,
})

const nodeSettings = {
  bindings: [
    { name: "SUBDOMAIN_LEASE", type: "durable_object_namespace", class_name: "SubdomainLease" },
    { name: "POW_SECRET", type: "secret_text" },
    { name: "LEASE_TTL_SECONDS", type: "plain_text" },
  ],
  observability: { enabled: true },
}
const gatewaySettings = {
  bindings: [
    { name: "NODE", type: "service", service: "nport-node" },
    { name: "IP_HASH_SECRET", type: "secret_text" },
  ],
}

interface Upload {
  readonly script: string
  readonly metadata: Record<string, unknown>
  readonly source: string
}

let keys: CryptoKeyPair
let publicKey: string
let original: typeof fetch
let uploads: Upload[]
let calls: string[]

beforeEach(async () => {
  keys = (await crypto.subtle.generateKey({ name: "Ed25519" }, true, [
    "sign",
    "verify",
  ])) as CryptoKeyPair
  const raw = new Uint8Array((await crypto.subtle.exportKey("raw", keys.publicKey)) as ArrayBuffer)
  publicKey = btoa(String.fromCharCode(...raw))
  original = globalThis.fetch
  uploads = []
  calls = []
})

afterEach(() => {
  globalThis.fetch = original
})

/** One tick, with `3.0.0` recorded as installed unless the test says otherwise. */
const run = async (e: Env = env(), installed: string | undefined = "3.0.0", key = publicKey) =>
  (await update(e, installed, key)).outcome

const hex = (bytes: ArrayBuffer) =>
  Array.from(new Uint8Array(bytes), (b) => b.toString(16).padStart(2, "0")).join("")

/** GitHub and the Cloudflare Workers API, answering from what each test sets up. */
async function serve(
  options: {
    body?: unknown
    version?: string
    tamper?: boolean
    node?: unknown
    gateway?: unknown
    migrationTag?: string
  } = {},
) {
  const bytes = new TextEncoder().encode(JSON.stringify(options.body ?? bundle()))
  const sha256 = hex(await crypto.subtle.digest("SHA-256", bytes))
  const version = options.version ?? "3.1.0"
  const signature = new Uint8Array(
    await crypto.subtle.sign(
      { name: "Ed25519" },
      keys.privateKey,
      new TextEncoder().encode(signedMessage(version, sha256)),
    ),
  )
  const manifest = {
    version: options.tamper ? "3.2.0" : version,
    url: BUNDLE_URL,
    sha256,
    signature: btoa(String.fromCharCode(...signature)),
  }
  const ok = (result: unknown) => Response.json({ success: true, result, errors: [] })

  globalThis.fetch = (async (input: RequestInfo | URL, init?: RequestInit) => {
    const url = String(input instanceof Request ? input.url : input)
    calls.push(url)
    if (url === UPDATE_MANIFEST_URL) return Response.json(manifest)
    if (url === BUNDLE_URL) return new Response(bytes)
    if (url === `${CF}/nport-node/settings`) return ok(options.node ?? nodeSettings)
    if (url === `${CF}/nport-gateway/settings`) {
      return options.gateway === null
        ? Response.json({ success: false, result: null, errors: [] }, { status: 404 })
        : ok(options.gateway ?? gatewaySettings)
    }
    if (url.endsWith("/settings")) {
      return Response.json({ success: false, result: null, errors: [] }, { status: 404 })
    }
    if (url === CF) {
      return ok([{ id: "nport-node", migration_tag: options.migrationTag ?? "v2" }])
    }
    if (url.startsWith(`${CF}/`) && init?.method === "PUT") {
      const form = init.body as FormData
      uploads.push({
        script: url.slice(CF.length + 1),
        metadata: JSON.parse(await (form.get("metadata") as Blob).text()),
        source: await (form.get("index.js") as Blob).text(),
      })
      return ok({})
    }
    throw new Error(`unexpected fetch ${url}`)
  }) as typeof fetch
}

describe("update", () => {
  it("uploads the gateway then the node, keeping every binding type they have", async () => {
    await serve()
    expect(await run()).toBe("updated")

    expect(uploads.map((u) => u.script)).toEqual(["nport-gateway", "nport-node"])
    const [gateway, node] = uploads
    expect(gateway?.metadata.keep_bindings).toEqual(["service", "secret_text"])
    expect(node?.metadata).toMatchObject({
      main_module: "index.js",
      compatibility_date: "2026-08-01",
      compatibility_flags: ["global_fetch_strictly_public"],
      keep_bindings: ["durable_object_namespace", "secret_text", "plain_text"],
      observability: { enabled: true },
    })
    expect(node?.source).toBe("export default {}")
  })

  it("does nothing without its credentials", async () => {
    await serve()
    expect(await run(env({ CF_API_TOKEN: "" }))).toBe("misconfigured")
    expect(calls).toEqual([])
  })

  it("installs the channel's release when it has installed nothing yet", async () => {
    await serve()
    expect(await update(env(), undefined, publicKey)).toEqual({
      outcome: "updated",
      version: "3.1.0",
    })
  })

  it("compares against the version its object recorded, not the node's", async () => {
    await serve()
    const updater = env().UPDATER.get(env().UPDATER.idFromName("recorded"))
    await runInDurableObject(updater, (_instance, state) => state.storage.put("installed", "3.1.0"))
    expect(await updater.run()).toBe("current")
    expect(calls).toEqual([UPDATE_MANIFEST_URL])
  })

  it("stops after the manifest when the node is already on that version", async () => {
    await serve({ version: "3.0.0" })
    expect(await run()).toBe("current")
    expect(calls).toEqual([UPDATE_MANIFEST_URL])
  })

  it("never downgrades a node that is ahead of the channel", async () => {
    await serve()
    expect(await run(env(), "3.2.0")).toBe("current")
  })

  it("refuses a manifest whose signature does not cover its version, before downloading", async () => {
    await serve({ tamper: true })
    expect(await run()).toBe("rejected")
    expect(calls).toEqual([UPDATE_MANIFEST_URL])
  })

  it("refuses a manifest signed by any other key", async () => {
    await serve()
    expect((await update(env(), "3.0.0")).outcome).toBe("rejected")
    expect(uploads).toEqual([])
  })

  it("refuses a candidate version even when it is signed", async () => {
    await serve({ version: "3.1.0-rc.1" })
    expect(await run()).toBe("rejected")
  })

  it("refuses a bundle that names a different version than the manifest", async () => {
    await serve({ body: bundle({ version: "3.0.5" }) })
    expect(await run()).toBe("rejected")
    expect(uploads).toEqual([])
  })

  it("never writes over a script that is not an NPort node", async () => {
    await serve({ node: { bindings: [{ name: "KV", type: "kv_namespace" }] } })
    expect(await run()).toBe("not-nport")
    expect(uploads).toEqual([])
  })

  it("never writes over a gateway that is missing or bound to another node", async () => {
    await serve({ gateway: null })
    expect(await run()).toBe("not-nport")
    await serve({ gateway: { bindings: [{ name: "NODE", type: "service", service: "other" }] } })
    expect(await run()).toBe("not-nport")
    expect(uploads).toEqual([])
  })

  it("leaves a release that needs a new binding to a manual deploy", async () => {
    const needsMore = bundle()
    needsMore.node.requires.push("NEW_SECRET")
    await serve({ body: needsMore })
    expect(await run()).toBe("needs-manual-deploy")
    expect(uploads).toEqual([])
  })

  it("leaves a release with a new Durable Object migration to a manual deploy", async () => {
    await serve({ migrationTag: "v1" })
    expect(await run()).toBe("needs-manual-deploy")
    expect(uploads).toEqual([])
  })

  it("reads node-staging only when told to, and node-stable otherwise", () => {
    expect(manifestUrl({})).toMatch(/\/node-stable\/latest\.json$/)
    expect(manifestUrl({ UPDATE_CHANNEL: "staging" })).toMatch(/\/node-staging\/latest\.json$/)
    expect(manifestUrl({ UPDATE_CHANNEL: "nonsense" })).toMatch(/\/node-stable\/latest\.json$/)
  })

  it("uses the script names an operator configured", async () => {
    await serve()
    expect(await run(env({ NODE_SCRIPT_NAME: "mine", GATEWAY_SCRIPT_NAME: "front" }))).toBe(
      "not-nport",
    )
    expect(calls).toContain(`${CF}/mine/settings`)
  })
})
