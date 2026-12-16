import { describe, expect, it, vi } from "vitest"

import { DIRECTORY, directoryResponse } from "./directory"

const body = {
  nodes: [
    {
      id: "hk1",
      url: "https://gw.nport.link",
      domain: "nport.link",
      version: "3.0.5",
      status: "up",
      lastSeenAt: 1_767_225_600_000,
      activeTunnels: 41,
      maxActiveTunnels: 190,
    },
    {
      id: "fra1",
      url: "https://gw.example.test",
      domain: "example.test",
      version: "3.0.5",
      status: "down",
      lastSeenAt: 1_767_225_000_000,
    },
  ],
  network: { nodesOnline: 1, activeTunnels: 41, maxActiveTunnels: 190 },
  refreshAfterMs: 300_000,
}

const json = (value: unknown, init?: ResponseInit) => Response.json(value, init)
const loading = (response: Response) => vi.fn<typeof fetch>(async () => response)

describe("the directory the demo reads", () => {
  it("requests the production directory", async () => {
    const load = loading(json(body))
    await directoryResponse(load)
    expect(load).toHaveBeenCalledTimes(1)
    expect(load.mock.calls[0]?.[0]).toBe(DIRECTORY)
    expect(DIRECTORY).toBe("https://gw.nport.link/v1/nodes")
  })

  it("serves a valid directory as it was parsed, cached for a minute", async () => {
    const response = await directoryResponse(loading(json(body)))
    expect(response.status).toBe(200)
    expect(response.headers.get("cache-control")).toBe("public, max-age=60")
    expect(response.headers.get("content-type")).toContain("application/json")
    expect(await response.json()).toEqual(body)
  })

  it("drops fields the contract does not name", async () => {
    const extra = { ...body, secret: "x", nodes: [{ ...body.nodes[0], internal: "y" }] }
    const served = await (await directoryResponse(loading(json(extra)))).json()
    expect(JSON.stringify(served)).not.toMatch(/secret|internal/)
  })

  const unavailable = async (response: Response) => {
    expect(response.status).toBe(502)
    expect(response.headers.get("cache-control")).toBe("no-store")
    expect(await response.text()).toBe("")
  }

  it("answers 502 uncached when the upstream is not ok", async () => {
    await unavailable(await directoryResponse(loading(json(body, { status: 503 }))))
  })

  it("answers 502 uncached when the fetch throws", async () => {
    const load = vi.fn<typeof fetch>(async () => {
      throw new TypeError("network down")
    })
    await unavailable(await directoryResponse(load))
  })

  it("answers 502 uncached when the body is not JSON", async () => {
    await unavailable(await directoryResponse(loading(new Response("<html>oops</html>"))))
  })

  it("answers 502 uncached when the body fails the contract", async () => {
    for (const bad of [
      { nodes: [] },
      { ...body, refreshAfterMs: 0 },
      { ...body, nodes: [{ ...body.nodes[0], status: "healthy" }] },
      [],
      null,
    ]) {
      await unavailable(await directoryResponse(loading(json(bad))))
    }
  })
})
