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

  it("prefers the installer to the update archive", () => {
    const dmg = `${RELEASES}/download/desktop-v3.1.0/NPort-3.1.0-macos-arm64.dmg`
    const both = { platforms: { "macos-aarch64": { url: URL_, installer: dmg } } }
    expect(assetFor(both, "macos-aarch64")).toBe(dmg)
  })

  it("falls back to the archive when the installer is not ours", () => {
    const odd = {
      platforms: { "macos-aarch64": { url: URL_, installer: "https://evil.example/x.dmg" } },
    }
    expect(assetFor(odd, "macos-aarch64")).toBe(URL_)
  })

  it("never redirects outside this repository's releases", () => {
    const evil = { platforms: { "macos-aarch64": { url: "https://evil.example/NPort.zip" } } }
    expect(assetFor(evil, "macos-aarch64")).toBeUndefined()
  })
})
