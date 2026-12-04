#!/usr/bin/env node
/**
 * The desktop app, end to end, against a deployed control plane (docs/DESKTOP_PORT.md D4).
 *
 * Runs `crates/ui/tests/e2e.rs` — the real `App` on the real backend, driven through the AccessKit
 * tree — which starts a tunnel from the New Tunnel screen and sends a visitor through it over HTTPS.
 *
 * **Staging, not the local stack, because only Cloudflare's real edge carries traffic.** The local
 * stack fakes Cloudflare, and the edge refuses the fake's token. `pnpm desktop:e2e -- <backend>`
 * points it elsewhere; each run claims one real tunnel there and releases it on quit.
 */

import { spawn } from "node:child_process"
import { dirname, join } from "node:path"
import { fileURLToPath } from "node:url"

const ROOT = join(dirname(fileURLToPath(import.meta.url)), "..")
const BACKEND = process.argv[2] ?? "https://api.nport.online"

const meta = await fetch(`${BACKEND}/v1/meta`, {
  headers: { "user-agent": "nport/3.0.0-dev (desktop-e2e; test)" },
})
if (!meta.ok) {
  console.error(`${BACKEND}/v1/meta answered ${meta.status}`)
  process.exit(1)
}
const { domain } = await meta.json()

const test = spawn(
  "cargo",
  [
    "test",
    "-q",
    "-p",
    "nport-ui",
    "--test",
    "e2e",
    "--",
    "--ignored",
    "--test-threads=1",
    "--nocapture",
  ],
  {
    cwd: ROOT,
    stdio: "inherit",
    env: {
      ...process.env,
      NPORT_E2E_BACKEND: BACKEND,
      NPORT_E2E_DOMAIN: domain,
      NPORT_E2E_SUBDOMAIN: `desk${process.pid.toString(36)}`,
    },
  },
)
process.exit(await new Promise((resolve) => test.on("exit", (code) => resolve(code ?? 1))))
