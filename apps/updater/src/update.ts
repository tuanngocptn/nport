/**
 * Installing a node release: the updater replaces the node's code, and its gateway's, with the
 * newest signed release (ADR-0097, moved into its own Worker by ADR-0100).
 *
 * Nodes run in other people's Cloudflare accounts (ADR-0076), and nobody can call into those
 * accounts, so the updater asks instead: every cron tick it reads the manifest on the `node-stable`
 * release and, when that names a newer version than the one it last installed, uploads it over both
 * Workers. Release to running is one cron tick, five minutes at most.
 *
 * ## What is trusted, and what is checked
 *
 * - **The signature, before anything is downloaded.** ed25519 over `signedMessage`, with NPort's
 *   update key (ADR-0082). The `nport-node-update` prefix means a desktop signature can never pass
 *   for a node one. The version is inside the signed message, so an old signed release cannot be
 *   replayed as a new one.
 * - **The hash, after.** The bundle is the bytes the signature names, or nothing is uploaded.
 * - **The scripts are an NPort node and its gateway.** The names come from vars with defaults.
 *   Before writing over a name, the updater checks the script has the node's `SUBDOMAIN_LEASE`
 *   Durable Object, and that the gateway's `NODE` service points at it. A wrong name then skips the
 *   update. Without that check, a wrong name would put NPort's code over someone's unrelated Worker.
 * - **The release fits this deployment as it stands.** Every binding the new code requires must
 *   already exist, and the Durable Object migrations must already be applied. A release that adds
 *   either needs a manual deploy (`docs/SELF_HOSTING.md` § Upgrading). Uploading it anyway would
 *   produce a node that answers `INTERNAL` to everything.
 *
 * Bindings, vars and secrets are kept as they are (`keep_bindings`), so an operator's configuration
 * survives every update. Routes and cron triggers are not part of a script upload.
 *
 * **Gateway first, node last**, the order a deploy from git uses. Nothing is recorded as installed
 * until both uploads succeed, so a tick that dies between them is redone whole by the next one.
 *
 * Never throws: an update that fails costs a stale node, and the next tick tries again.
 */

import { compareVersions } from "@nport/worker-kit"

import type { Env } from "./types"

/**
 * The one URL a node polls: a fixed prerelease holding only the manifest, as for the desktop.
 * `node-staging` is where every release lands first, and only NPort's canary reads it (ADR-0098).
 */
export const manifestUrl = (env: Pick<Env, "UPDATE_CHANNEL">): string =>
  `https://github.com/tuanngocptn/nport/releases/download/node-${env.UPDATE_CHANNEL === "staging" ? "staging" : "stable"}/latest.json`

/** NPort's update public key, the desktop's too (`crates/ui/src/update/manifest.rs`). */
export const UPDATE_PUBLIC_KEY = "0kAPoUIBqu9fICsQpjTY/xtqRGBVAvTf1aETlQCkccc="

/** Exactly what `scripts/node-release.mjs` signs. */
export const signedMessage = (version: string, sha256: string): string =>
  `nport-node-update\n${version}\n${sha256}\n`

interface Manifest {
  readonly version: string
  readonly url: string
  readonly sha256: string
  readonly signature: string
}

/** One Worker's code in a release, and what it needs from the deployment it lands in. */
interface WorkerBundle {
  readonly compatibility_date: string
  readonly compatibility_flags: readonly string[]
  /** Binding names the code refuses to run without: its `env.ts` REQUIRED_* lists. */
  readonly requires: readonly string[]
  /** The single ES module `wrangler deploy --dry-run` produced. */
  readonly source: string
}

interface Bundle {
  readonly version: string
  /** The node's last Durable Object migration tag in this release. */
  readonly migrationTag: string
  readonly node: WorkerBundle
  readonly gateway: WorkerBundle
}

/** One binding on a deployed Worker, as `GET .../workers/scripts/{name}/settings` reports it. */
interface ScriptBinding {
  readonly name: string
  readonly type: string
  readonly service?: string
}

/** The part of a Worker's settings the updater reads. Secrets appear by name and type, never value. */
interface ScriptSettings {
  readonly bindings?: readonly ScriptBinding[]
  readonly observability?: unknown
  readonly logpush?: boolean
  readonly tail_consumers?: unknown
}

export type UpdateOutcome =
  | "misconfigured"
  | "current"
  | "rejected"
  | "not-nport"
  | "needs-manual-deploy"
  | "updated"
  | "failed"

/**
 * Checks for a release newer than `installed` and installs it. Every outcome is logged here; none
 * throws. With nothing installed yet, the channel's release is installed whatever the node runs, so
 * a node deployed from git converges on the release.
 */
export async function update(
  env: Env,
  installed: string | undefined,
  publicKey: string = UPDATE_PUBLIC_KEY,
): Promise<{ outcome: UpdateOutcome; version?: string }> {
  const { CF_API_TOKEN: token, CF_ACCOUNT_ID: account } = env
  if (!token || !account) {
    console.error("node update: CF_API_TOKEN and CF_ACCOUNT_ID must be set (docs/SELF_HOSTING.md)")
    return { outcome: "misconfigured" }
  }
  const running = installed ?? "0.0.0"

  try {
    const manifest = parseManifest(await (await fetch(manifestUrl(env))).json())
    if (!manifest) {
      console.error("node update: unreadable manifest")
      return { outcome: "rejected" }
    }
    if (compareVersions(manifest.version, running) <= 0) return { outcome: "current" }

    // Verified before downloading anything, so a forged manifest costs one small fetch.
    if (!(await verify(manifest, publicKey))) {
      console.error("node update: bad signature", { version: manifest.version })
      return { outcome: "rejected" }
    }
    const bytes = await (await fetch(manifest.url)).arrayBuffer()
    if ((await sha256Hex(bytes)) !== manifest.sha256) {
      console.error("node update: bundle does not match its signed hash", {
        version: manifest.version,
      })
      return { outcome: "rejected" }
    }
    // Typed by the hash check above: these are the exact bytes the release script wrote.
    const bundle = JSON.parse(new TextDecoder().decode(bytes)) as Bundle
    if (bundle.version !== manifest.version) {
      console.error("node update: bundle version differs from the manifest")
      return { outcome: "rejected" }
    }

    const nodeName = env.NODE_SCRIPT_NAME?.trim() || "nport-node"
    const gatewayName = env.GATEWAY_SCRIPT_NAME?.trim() || "nport-gateway"
    const workers = workersApi(token, account)
    const [node, gateway, scripts] = await Promise.all([
      workers<ScriptSettings>(`/${encodeURIComponent(nodeName)}/settings`),
      workers<ScriptSettings>(`/${encodeURIComponent(gatewayName)}/settings`),
      workers<{ id: string; migration_tag?: string }[]>(""),
    ])

    const isNode = node?.bindings?.some(
      (b) => b.type === "durable_object_namespace" && b.name === "SUBDOMAIN_LEASE",
    )
    const isGateway = gateway?.bindings?.some(
      (b) => b.type === "service" && b.name === "NODE" && b.service === nodeName,
    )
    if (!node || !gateway || !isNode || !isGateway) {
      console.error("node update: scripts are not this node and its gateway", {
        nodeName,
        gatewayName,
        hint: "set NODE_SCRIPT_NAME and GATEWAY_SCRIPT_NAME to the deployed names",
      })
      return { outcome: "not-nport" }
    }

    const missing = [
      ...missingFrom(bundle.node.requires, node).map((name) => `node:${name}`),
      ...missingFrom(bundle.gateway.requires, gateway).map((name) => `gateway:${name}`),
    ]
    const tag = (scripts ?? []).find((script) => script.id === nodeName)?.migration_tag
    if (missing.length > 0 || tag !== bundle.migrationTag) {
      console.error("node update: release needs a manual deploy", {
        version: manifest.version,
        missing,
        migrationTag: { deployed: tag, release: bundle.migrationTag },
      })
      return { outcome: "needs-manual-deploy" }
    }

    await workers(`/${encodeURIComponent(gatewayName)}`, uploadForm(bundle.gateway, gateway))
    await workers(`/${encodeURIComponent(nodeName)}`, uploadForm(bundle.node, node))
    console.log("node updated", { from: running, to: manifest.version })
    return { outcome: "updated", version: manifest.version }
  } catch (error) {
    if (error instanceof WorkersApiError && error.status === 403) {
      console.error("node update: the API token lacks Workers Scripts: Edit")
    } else {
      console.error("node update failed", { error: String(error) })
    }
    return { outcome: "failed" }
  }
}

class WorkersApiError extends Error {
  constructor(readonly status: number) {
    super(`Workers API answered ${status}`)
  }
}

/**
 * `GET` (or, given a form, `PUT`) under the account's `/workers/scripts`. A 404 is `null`: no Worker
 * by that name. Cloudflare's error text is logged, never thrown, like `apps/node`'s client.
 */
function workersApi(token: string, account: string) {
  return async <T>(path: string, form?: FormData): Promise<T | null> => {
    const response = await fetch(
      `https://api.cloudflare.com/client/v4/accounts/${account}/workers/scripts${path}`,
      {
        method: form ? "PUT" : "GET",
        headers: { authorization: `Bearer ${token}` },
        body: form ?? null,
      },
    )
    if (response.status === 404) return null
    if (!response.ok) {
      console.error("node update: Workers API", { path, status: response.status })
      throw new WorkersApiError(response.status)
    }
    // Cloudflare's envelope; only `result` is read.
    return ((await response.json()) as { result: T }).result
  }
}

/** Released versions only: a candidate or snapshot never reaches someone else's account. */
function parseManifest(body: unknown): Manifest | null {
  if (typeof body !== "object" || body === null) return null
  const { version, url, sha256, signature } = body as Record<string, unknown>
  if (typeof version !== "string" || !/^\d+\.\d+\.\d+$/.test(version)) return null
  if (typeof url !== "string" || !url.startsWith("https://")) return null
  if (typeof sha256 !== "string" || !/^[0-9a-f]{64}$/.test(sha256)) return null
  if (typeof signature !== "string") return null
  return { version, url, sha256, signature }
}

async function verify(manifest: Manifest, publicKey: string): Promise<boolean> {
  try {
    const key = await crypto.subtle.importKey(
      "raw",
      base64Bytes(publicKey),
      { name: "Ed25519" },
      false,
      ["verify"],
    )
    return await crypto.subtle.verify(
      { name: "Ed25519" },
      key,
      base64Bytes(manifest.signature),
      new TextEncoder().encode(signedMessage(manifest.version, manifest.sha256)),
    )
  } catch {
    // Not base64, or not a key: either way, not a signature the updater accepts.
    return false
  }
}

function base64Bytes(text: string): Uint8Array {
  return Uint8Array.from(atob(text), (char) => char.charCodeAt(0))
}

async function sha256Hex(bytes: ArrayBuffer): Promise<string> {
  const digest = new Uint8Array(await crypto.subtle.digest("SHA-256", bytes))
  return Array.from(digest, (byte) => byte.toString(16).padStart(2, "0")).join("")
}

function missingFrom(requires: readonly string[], settings: ScriptSettings): string[] {
  const present = new Set((settings.bindings ?? []).map((binding) => binding.name))
  return requires.filter((name) => !present.has(name))
}

/**
 * The multipart body wrangler sends, minus everything a deploy from git would set and this must not.
 *
 * `keep_bindings` lists every binding type the script has now, so vars, secrets, Durable Objects,
 * services and rate limiters all carry over untouched. Observability, logpush and tail consumers are
 * script settings an upload can reset, so they are sent back as they were read.
 */
function uploadForm(worker: WorkerBundle, current: ScriptSettings): FormData {
  const metadata = {
    main_module: "index.js",
    compatibility_date: worker.compatibility_date,
    compatibility_flags: worker.compatibility_flags,
    keep_bindings: [...new Set((current.bindings ?? []).map((binding) => binding.type))],
    ...(current.observability !== undefined && { observability: current.observability }),
    ...(current.logpush !== undefined && { logpush: current.logpush }),
    ...(current.tail_consumers !== undefined && { tail_consumers: current.tail_consumers }),
  }
  const form = new FormData()
  form.set("metadata", new Blob([JSON.stringify(metadata)], { type: "application/json" }))
  form.set(
    "index.js",
    new File([worker.source], "index.js", { type: "application/javascript+module" }),
  )
  return form
}
