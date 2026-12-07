#!/usr/bin/env node
/**
 * `nport --mcp` against a **deployed** control plane, driven the way an AI client drives it (ADR-0105).
 *
 *   node scripts/smoke-mcp.mjs --backend https://api.nport.online --binary target/release/nport
 *
 * It runs on every OS in `nightly-tunnel.yml`, and it exists mostly for Windows, where nobody
 * develops. What it proves:
 *
 * 1. The handshake and the three tools work over real stdio.
 * 2. `open_tunnel` gives back a URL that serves this run's body, with the star/coffee line under it.
 * 3. **Each way of stopping releases the lease.** After `close_tunnel`, after the client closes
 *    stdin, and (POSIX only) after SIGTERM, the same name is claimed again. A lease left behind would
 *    answer `SUBDOMAIN_IN_USE` instead.
 *
 * **SIGTERM is skipped on Windows** and the run says so. Node's `kill()` there is TerminateProcess,
 * which nothing can catch, and MCP clients on Windows stop a server the same two ways: by closing
 * stdin, then killing it.
 *
 * **Quota.** Four creates on POSIX and three on Windows, each against the per-source hourly cap. The
 * name is `mcp-<random>` because `smoke-` is reserved (ADR-0036) and a fixed name would collide
 * between OSes running at the same time.
 */

import { spawn } from "node:child_process"
import { randomBytes } from "node:crypto"
import { mkdtempSync } from "node:fs"
import { createServer } from "node:http"
import { platform, tmpdir } from "node:os"
import { join } from "node:path"
import { createInterface } from "node:readline"

const BACKEND = argOf("backend") ?? "https://api.nport.online"
const BINARY =
  argOf("binary") ?? (platform() === "win32" ? "target/release/nport.exe" : "target/release/nport")
const IS_WINDOWS = platform() === "win32"
const BODY = `nport mcp smoke ${randomBytes(8).toString("hex")}\n`
const NAME = `mcp-${randomBytes(5).toString("hex")}`
const HOME = mkdtempSync(join(tmpdir(), "nport-mcp-"))

let failures = 0

function argOf(name) {
  const at = process.argv.indexOf(`--${name}`)
  return at === -1 ? undefined : process.argv[at + 1]
}

function check(condition, what, detail) {
  if (condition) console.log(`  ✓ ${what}`)
  else {
    console.error(`  ✗ ${what}`)
    if (detail !== undefined) console.error(`      ${detail}`)
    failures += 1
  }
  return condition
}

const sleep = (ms) => new Promise((resolve) => setTimeout(resolve, ms))

/** One `nport --mcp` process and a JSON-RPC client over its stdio. */
function startServer() {
  const child = spawn(BINARY, ["--mcp", "--backend", BACKEND], {
    env: { ...process.env, NPORT_HOME: HOME },
    stdio: ["pipe", "pipe", "pipe"],
  })
  const waiting = new Map()
  const stray = []
  let stderr = ""
  child.stderr.on("data", (chunk) => {
    stderr += chunk
  })
  createInterface({ input: child.stdout }).on("line", (line) => {
    let message
    try {
      message = JSON.parse(line)
    } catch {
      // Anything on stdout that is not JSON-RPC breaks every real client.
      stray.push(line)
      return
    }
    waiting.get(message.id)?.(message)
    waiting.delete(message.id)
  })
  const exited = new Promise((resolve) =>
    child.on("exit", (code, signal) => resolve({ code, signal })),
  )
  let next = 1

  return {
    child,
    exited,
    stray,
    stderr: () => stderr,
    /** Sends a request and resolves with its reply, or rejects after `ms`. */
    request(method, params, ms = 60_000) {
      const id = next++
      child.stdin.write(`${JSON.stringify({ jsonrpc: "2.0", id, method, params })}\n`)
      return new Promise((resolve, reject) => {
        const timer = setTimeout(() => reject(new Error(`${method} got no reply in ${ms} ms`)), ms)
        waiting.set(id, (message) => {
          clearTimeout(timer)
          resolve(message)
        })
      })
    },
    notify(method, params) {
      child.stdin.write(`${JSON.stringify({ jsonrpc: "2.0", method, params })}\n`)
    },
    async tool(name, args) {
      const reply = await this.request("tools/call", { name, arguments: args })
      const text = reply.result?.content?.[0]?.text ?? JSON.stringify(reply)
      return { ok: reply.result?.isError === false, text }
    },
  }
}

/** Resolves with how the process ended, or `null` if it is still running after `ms`. */
async function exitWithin(server, ms) {
  return Promise.race([server.exited, sleep(ms).then(() => null)])
}

async function waitForBody(url, deadlineMs = 120_000) {
  const until = Date.now() + deadlineMs
  let last = "no attempt"
  while (Date.now() < until) {
    try {
      const response = await fetch(url, { headers: { "cache-control": "no-cache" } })
      const text = await response.text()
      if (response.ok && text === BODY) return true
      last = `HTTP ${response.status}`
    } catch (error) {
      last = `${error}${error?.cause ? ` (${error.cause})` : ""}`
    }
    await sleep(3_000)
  }
  console.error(`      last: ${last}`)
  return false
}

/** Opens `NAME` in `server`; true when the claim succeeded, which proves the previous holder let go. */
async function claim(server, port, why) {
  const opened = await server.tool("open_tunnel", { port, subdomain: NAME })
  check(opened.ok, `${NAME} claimed ${why}`, opened.text)
  return opened
}

const origin = createServer((_, response) => {
  response.writeHead(200, { "content-type": "text/plain" })
  response.end(BODY)
})
await new Promise((resolve) => origin.listen(0, "127.0.0.1", resolve))
const PORT = origin.address().port
const live = []

try {
  console.log(`nport --mcp against ${BACKEND} on ${platform()}, name ${NAME}`)

  // ── 1. handshake, tools, a tunnel that serves ──────────────────────────────────────────
  const first = startServer()
  live.push(first)
  const init = await first.request("initialize", {
    protocolVersion: "2025-06-18",
    capabilities: {},
    clientInfo: { name: "smoke-mcp", version: "0" },
  })
  check(
    init.result?.serverInfo?.name === "nport",
    "initialize answers as nport",
    JSON.stringify(init),
  )
  first.notify("notifications/initialized", {})
  const listed = await first.request("tools/list", {})
  const names = (listed.result?.tools ?? []).map((tool) => tool.name).join(",")
  check(names === "open_tunnel,list_tunnels,close_tunnel", "three tools", names)

  const opened = await first.tool("open_tunnel", { port: PORT, subdomain: NAME })
  check(opened.ok, "open_tunnel succeeds", opened.text)
  const url = opened.text.match(/https:\/\/\S+/)?.[0]
  check(url?.includes(NAME), "the result carries the URL", opened.text)
  check(
    /github\.com\/tuanngocptn\/nport/.test(opened.text) && /buymeacoffee/.test(opened.text),
    "and the star/coffee line",
  )
  if (url) check(await waitForBody(url), `${url} serves this run's body`)

  const ping = await first.request("ping", {}, 5_000).catch((error) => ({ error }))
  check(ping.result !== undefined, "ping answers", JSON.stringify(ping))
  const list = await first.tool("list_tunnels", {})
  check(list.ok && list.text.includes(NAME), "list_tunnels shows it", list.text)

  // ── 2. close_tunnel releases ──────────────────────────────────────────────────────────
  const closed = await first.tool("close_tunnel", { url: NAME })
  check(closed.ok, "close_tunnel by name", closed.text)
  await claim(first, PORT, "again after close_tunnel")

  // ── 3. closing stdin releases and exits ───────────────────────────────────────────────
  first.child.stdin.end()
  const eof = await exitWithin(first, 30_000)
  check(eof?.code === 0, "closing stdin exits 0 within 30 s", JSON.stringify(eof))
  check(first.stray.length === 0, "nothing but JSON-RPC on stdout", first.stray.join(" | "))
  live.shift()

  const second = startServer()
  live.push(second)
  await claim(second, PORT, "by a new process after stdin closed")

  // ── 4. SIGTERM releases and exits (POSIX) ─────────────────────────────────────────────
  if (IS_WINDOWS) {
    console.log("  - SIGTERM skipped: Windows has no catchable signal to send a child process")
    second.child.stdin.end()
    check((await exitWithin(second, 30_000))?.code === 0, "second process exits on stdin close")
    live.shift()
  } else {
    second.child.kill("SIGTERM")
    const term = await exitWithin(second, 30_000)
    check(term !== null, "SIGTERM exits within 30 s, with stdin still open", JSON.stringify(term))
    live.shift()
    const third = startServer()
    live.push(third)
    await claim(third, PORT, "by a new process after SIGTERM")
    third.child.stdin.end()
    check((await exitWithin(third, 30_000))?.code === 0, "third process exits on stdin close")
    live.shift()
  }
} catch (error) {
  check(false, "the run finished", error?.stack ?? String(error))
} finally {
  for (const server of live) {
    if (server.stderr()) console.error(`  nport stderr:\n${server.stderr()}`)
    server.child.kill()
  }
  origin.close()
}

console.log(failures === 0 ? "\nmcp smoke: all checks passed" : `\nmcp smoke: ${failures} failed`)
process.exit(failures === 0 ? 0 : 1)
