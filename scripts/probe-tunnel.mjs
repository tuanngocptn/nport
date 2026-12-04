#!/usr/bin/env node
/**
 * Holds one tunnel open and records what every single request through it does — defect 205.
 *
 *   node scripts/probe-tunnel.mjs --attempts 6 --requests 30
 *
 * ## Why this exists rather than another hypothesis
 *
 * `measure-tunnel.mjs` answers *"what fraction of tunnels work"*. It cannot answer *"what does a
 * broken one actually do"*, because it fires a burst and moves on. CI caught the shape that matters —
 * the first request served a byte-identical body and the very next one failed — and nothing local has
 * reproduced it: twelve sequential, thirty concurrent and six consecutive tunnels all served
 * everything.
 *
 * So this keeps starting tunnels until one misbehaves, then stops starting them and interrogates that
 * one: every request numbered, timed, and reported with its status, in sequence, on a tunnel nobody is
 * tearing down. A tunnel that fails 40 polls and then gets deleted teaches nothing; the same tunnel
 * held open and asked thirty questions is the difference between a symptom and a pattern.
 *
 * **Read the numbering, not the total.** The question is whether failures start after request 1, come
 * in runs, alternate, or land at random — each implicates something different, and only the first is
 * what CI happened to catch.
 *
 * Deliberately not a test and not in CI: it claims real leases and runs for minutes.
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
const ATTEMPTS = Number(flag("attempts", "6"))
const REQUESTS = Number(flag("requests", "30"))

const sleep = (ms) => new Promise((resolve) => setTimeout(resolve, ms))
const children = []
process.on("exit", () => {
  for (const child of children) child.kill("SIGKILL")
})

async function origin() {
  const body = `probe ${randomBytes(6).toString("hex")}\n`
  const server = createServer((_request, response) => {
    response.writeHead(200, { "content-type": "text/plain" })
    response.end(body)
  })
  await new Promise((resolve) => server.listen(0, "127.0.0.1", resolve))
  return { server, port: server.address().port, body }
}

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
    if (url && [...output.matchAll(/connection up/g)].length === 4) {
      return { child, url, transcript: () => output }
    }
    await sleep(1_000)
  }
  throw new Error("the CLI never came up")
}

/** One request, described. `cf-ray` identifies the edge that answered, which may be the variable. */
async function probe(url, body) {
  const began = Date.now()
  try {
    const response = await fetch(url, { headers: { "cache-control": "no-cache" } })
    const text = response.ok ? await response.text() : ""
    return {
      status: response.status,
      ms: Date.now() - began,
      ray: (response.headers.get("cf-ray") ?? "").split("-")[1] ?? "",
      correct: response.ok ? text === body : null,
    }
  } catch (error) {
    return { status: "ERR", ms: Date.now() - began, ray: "", detail: String(error.cause ?? error) }
  }
}

for (let attempt = 1; attempt <= ATTEMPTS; attempt += 1) {
  const local = await origin()
  let started
  try {
    started = await tunnel(local.port)
  } catch {
    console.log(`attempt ${attempt}: the CLI never came up`)
    await new Promise((resolve) => local.server.close(resolve))
    continue
  }

  // One request decides whether this tunnel is worth interrogating. Waiting longer would smuggle the
  // propagation delay back in, which is the mistake `measure-tunnel.mjs` made first time round.
  await sleep(10_000)
  const first = await probe(started.url, local.body)

  if (first.status === 200 && first.correct) {
    // A healthy tunnel is not what this script is for; check it is still healthy and move on.
    const second = await probe(started.url, local.body)
    console.log(
      `attempt ${attempt}: healthy (1st ${first.status}, 2nd ${second.status}) — ${started.url}`,
    )
    started.child.kill("SIGINT")
    await new Promise((resolve) => local.server.close(resolve))
    await sleep(4_000)
    continue
  }

  console.log(`\nattempt ${attempt}: MISBEHAVING — holding ${started.url} open\n`)
  console.log(`  #  status  ms     colo   body`)
  console.log(
    `  ${String(1).padStart(2)}  ${String(first.status).padEnd(6)}  ${String(first.ms).padEnd(5)}  ${first.ray.padEnd(5)}  ${first.correct === null ? "-" : first.correct}`,
  )

  for (let n = 2; n <= REQUESTS; n += 1) {
    await sleep(2_000)
    const result = await probe(started.url, local.body)
    console.log(
      `  ${String(n).padStart(2)}  ${String(result.status).padEnd(6)}  ${String(result.ms).padEnd(5)}  ${result.ray.padEnd(5)}  ${result.correct === null ? "-" : result.correct}${result.detail ? `  ${result.detail}` : ""}`,
    )
  }

  console.log("\n--- CLI transcript ---")
  console.log(started.transcript())
  started.child.kill("SIGINT")
  await new Promise((resolve) => local.server.close(resolve))
  process.exit(0)
}

console.log("\nno misbehaving tunnel in this run — every one served its first two requests")
process.exit(0)
