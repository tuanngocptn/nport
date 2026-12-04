import { SELF } from "cloudflare:test"
import { describe, expect, it } from "vitest"

/**
 * **v2 is retired, and a 2.x client must be told so in a shape it can print.**
 *
 * The 2.x CLI reads `response.data.error` and calls `.includes` on it. The `/v1` envelope puts an object
 * there, which crashed every old client with `t.includes is not a function` — found by pointing a real
 * nport 2.1.6 and 2.2.0 at `pnpm dev`. So these assert the exact body, string and all.
 */

const RETIRED = {
  success: false,
  error: "NPort v2 has been retired. Update to v3: npm install -g nport@latest",
}

describe("a 2.x client", () => {
  it("is told to upgrade when it creates a tunnel", async () => {
    // Exactly what v2's API client sends (branch main-v2): axios, JSON, no NPort headers.
    const response = await SELF.fetch("https://api.nport.link/", {
      method: "POST",
      headers: { "content-type": "application/json", "user-agent": "axios/1.13.2" },
      body: JSON.stringify({ subdomain: "myapp" }),
    })
    expect(response.status).toBe(426)
    expect(await response.json()).toEqual(RETIRED)
  })

  it("is told the same when it deletes one on Ctrl+C", async () => {
    const response = await SELF.fetch("https://api.nport.link/", {
      method: "DELETE",
      headers: { "content-type": "application/json" },
      body: JSON.stringify({ subdomain: "myapp", tunnelId: "t" }),
    })
    expect(response.status).toBe(426)
    expect(await response.json()).toEqual(RETIRED)
  })

  it("leaves the browser redirect at the root alone", async () => {
    const response = await SELF.fetch("https://api.nport.link/", { redirect: "manual" })
    expect(response.status).toBe(301)
  })
})
