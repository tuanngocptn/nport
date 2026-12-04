import { describe, expect, it } from "vitest"

import { assetFor, RELEASES } from "./download"

const URL_ = `${RELEASES}/download/desktop-v3.1.0/NPort-3.1.0-macos-arm64.zip`
const manifest = { version: "3.1.0", platforms: { "macos-aarch64": { url: URL_ } } }

describe("the desktop download redirect", () => {
  it("names the asset the manifest lists for the target", () => {
    expect(assetFor(manifest, "macos-aarch64")).toBe(URL_)
  })

  it("names nothing for a target, or a manifest, it does not have", () => {
    expect(assetFor(manifest, "linux-x86_64")).toBeUndefined()
    expect(assetFor(manifest, "__proto__")).toBeUndefined()
    expect(assetFor(null, "macos-aarch64")).toBeUndefined()
    expect(assetFor({ platforms: "x" }, "macos-aarch64")).toBeUndefined()
  })

  it("never redirects outside this repository's releases", () => {
    const evil = { platforms: { "macos-aarch64": { url: "https://evil.example/NPort.zip" } } }
    expect(assetFor(evil, "macos-aarch64")).toBeUndefined()
  })
})
