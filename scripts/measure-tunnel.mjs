#!/usr/bin/env node
/**
 * Measures how often a live tunnel actually serves — defect 205.
 *
 *   node scripts/measure-tunnel.mjs --backend https://api.nport.online --rounds 4 --requests 20
 *
 * ## Why this exists
 *
 * `smoke:live` answers *"did this one tunnel work"*, which is the right question for a deploy gate and
 * the wrong one for a fault that appears in one run and not the next. Defect 205 was filed twice on
 * hypotheses that a single run seemed to support and controlled tests then disproved — a runner/laptop
 * difference that does not exist, and a Worker route that does not exist. **The thing missing was
 * a rate**, so this produces one.
 *
 * Per round it starts a fresh tunnel, records the colos its four connections land on, fires a burst of
 * requests, and prints the status distribution. Several rounds give the shape: whether failures cluster
 * in one tunnel or spread evenly, and whether they correlate with the colos.
 *
 * **Deliberately not a test and not in CI.** It claims a real lease per round and counts against
 * `maxConcurrentPerSource`, so it is a tool somebody runs while investigating, like
 * `reconcile-routes.mjs --dry-run`. It exits 0 whatever it measures: a measurement that fails the
 * build is a gate, and gating on this is `smoke:live`'s job.
 */
import { spawn } from "node:child_process"
import { randomBytes } from "node:crypto"
import { createServer } from "node:http"

const args = process.argv.slice(2)
const flag = (name, fallback) => {
  const at = args.indexOf(`--${name}`)
  return at === -1 ? fallback : args[at + 1]
}

const BACKEND = flag("backend", "https://api.nport.online")
const BINARY = flag("binary", "./target/release/nport")
const ROUNDS = Number(flag("rounds", "3"))
const REQUESTS = Number(flag("requests", "20"))
/**
 * Seconds to leave between rounds.
 *
 * **A variable, because it may be the variable.** Every run at the 4 s default has had round 1 serve
 * and later rounds fail, while a probe that left ~33 s between tunnels served six for six. Whether
 * that is provisioning-in-quick-succession or simply the passage of time is exactly what this flag is
 * for, and guessing between the two is how this defect collected five wrong readings.
 */
const GAP_MS = Number(flag("gap", "4")) * 1_000

const children = []
const sleep = (ms) => new Promise((resolve) => setTimeout(resolve, ms))

process.on("exit", () => {
  for (const child of children) child.kill("SIGKILL")
})

/** A local origin whose body is unique per round, so a stale tunnel cannot answer for this one. */
async function origin() {
  const body = `measure ${randomBytes(6).toString("hex")}\n`
  const server = createServer((_request, response) => {
    response.writeHead(200, { "content-type": "text/plain" })
    response.end(body)
  })
  await new Promise((resolve) => server.listen(0, "127.0.0.1", resolve))
  return { server, port: server.address().port, body }
}

/** Starts the CLI and resolves once it has printed a URL and all four connections. */
async function tunnel(port) {
  const child = spawn(BINARY, [String(port), "--backend", BACKEND], {
    stdio: ["ignore", "pipe", "pipe"],
  })
  children.push(child)

  let output = ""
  for (const stream of [child.stdout, child.stderr]) {
    stream.setEncoding("utf8")
    stream.on("data", (chunk) => {
      output += chunk
    })
  }

  const deadline = Date.now() + 90_000
  while (Date.now() < deadline) {
    const url = /https:\/\/[a-z0-9-]+\.[a-z0-9.-]+/.exec(output)?.[0]
    const colos = [...output.matchAll(/connection up \d+ \(([a-z0-9]+)\)/g)].map((m) => m[1])
    if (url && colos.length === 4) return { child, url, colos }
    await sleep(1_000)
  }
  throw new Error(`the CLI never came up:\n${output}`)
}

/** How long a tunnel is given to become routable before the round is called a failure. */
const READY_TIMEOUT_MS = 120_000

/**
 * Polls until the tunnel serves once, and returns how long that took — or `null` if it never did.
 *
 * Separating this from the burst is the whole point: *"how long until it works"* and *"does it work
 * reliably once it does"* are different questions, and collapsing them is what made the first version
 * of this script report a propagation delay as a dead tunnel.
 */
async function waitUntilRoutable(url) {
  const began = Date.now()
  while (Date.now() - began < READY_TIMEOUT_MS) {
    try {
      const response = await fetch(url, { headers: { "cache-control": "no-cache" } })
      if (response.ok) return Math.round((Date.now() - began) / 1000)
    } catch {
      // keep polling; the reason is reported by the burst if it persists
    }
    await sleep(3_000)
  }
  return null
}

/** Fires `count` requests at once and returns the status codes, in completion order. */
async function burst(url, count, body) {
  const results = await Promise.all(
    Array.from({ length: count }, async () => {
      try {
        const response = await fetch(url, { headers: { "cache-control": "no-cache" } })
        // A 200 carrying somebody else's body is a wrong answer, not a right one — it would mean the
        // hostname reached a different tunnel. Counted separately so it cannot hide inside "200".
        if (response.ok) return (await response.text()) === body ? 200 : "200-wrong-body"
        return response.status
      } catch (error) {
        return `fetch-failed(${error instanceof Error ? (error.cause ?? error.message) : error})`
      }
    }),
  )
  return results
}

const totals = new Map()
console.log(`measure-tunnel against ${BACKEND}: ${ROUNDS} rounds × ${REQUESTS} concurrent\n`)

for (let round = 1; round <= ROUNDS; round += 1) {
  const local = await origin()
  let started
  try {
    started = await tunnel(local.port)
  } catch (error) {
    console.log(`round ${round}: ${String(error)}`)
    await new Promise((resolve) => local.server.close(resolve))
    continue
  }

  // **Wait until it is routable, then measure — do not sample at a fixed offset.** A fixed 8 s wait is
  // what the first version did, and it produced "three of four tunnels never serve", which is false:
  // a tunnel becomes routable 6–16 s after the URL is printed, so the snapshot was measuring
  // propagation and reporting it as failure. That is the fourth wrong reading this defect has had, and
  // the first one produced by the instrument built to stop them.
  const readyAfter = await waitUntilRoutable(started.url)
  if (readyAfter === null) {
    console.log(
      `round ${round}: never became routable within ${Math.round(READY_TIMEOUT_MS / 1000)}s`,
    )
    console.log(`         colos ${started.colos.join(", ")}   ${started.url}`)
    totals.set("never-routable", (totals.get("never-routable") ?? 0) + 1)
    started.child.kill("SIGINT")
    await new Promise((resolve) => local.server.close(resolve))
    await sleep(GAP_MS)
    continue
  }

  const statuses = await burst(started.url, REQUESTS, local.body)
  const tally = new Map()
  for (const status of statuses) {
    tally.set(status, (tally.get(status) ?? 0) + 1)
    totals.set(status, (totals.get(status) ?? 0) + 1)
  }

  const shown = [...tally.entries()].map(([status, n]) => `${status}×${n}`).join("  ")
  console.log(`round ${round}: routable after ${readyAfter}s, then ${shown}`)
  console.log(`         colos ${started.colos.join(", ")}   ${started.url}`)

  started.child.kill("SIGINT")
  await new Promise((resolve) => local.server.close(resolve))
  // Long enough for the lease to be released before the next round claims one, so a run of rounds
  // does not walk into `maxConcurrentPerSource`. `--gap` widens it; see GAP_MS.
  await sleep(GAP_MS)
}

const all = [...totals.entries()].sort((a, b) => b[1] - a[1])
const served = totals.get(200) ?? 0
const attempted = all.reduce((sum, [, n]) => sum + n, 0)
console.log(`\ntotal: ${served}/${attempted} served`)
for (const [status, n] of all) console.log(`  ${status}: ${n}`)
