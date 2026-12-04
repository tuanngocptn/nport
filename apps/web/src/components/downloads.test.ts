import { describe, expect, it } from "vitest"

import { appFor, CHOICES } from "./downloads"

describe("the hero's download", () => {
  it("picks the visitor's platform and, when the browser says, their chip", () => {
    expect(appFor("MacIntel").id).toBe("macos-aarch64")
    expect(appFor("macOS", false).id).toBe("macos-x86_64")
    expect(appFor("Win32").id).toBe("windows-x86_64")
    expect(appFor("Windows", true).id).toBe("windows-aarch64")
    expect(appFor("Linux x86_64").id).toBe("linux-x86_64")
    expect(appFor("Linux", true).id).toBe("linux-aarch64")
  })

  it("offers six app builds and four CLIs, Homebrew on Linux too, and never npm", () => {
    expect(CHOICES.filter((c) => c.href)).toHaveLength(6)
    expect(CHOICES.filter((c) => c.command).map((c) => c.command)).toEqual([
      "brew install tuanngocptn/tap/nport",
      "winget install Tuanngocptn.NPort",
      "sudo apt install nport",
      "brew install tuanngocptn/tap/nport",
    ])
    expect(JSON.stringify(CHOICES)).not.toMatch(/npm|npx/)
  })

  it("copies apt's repository setup with the install, since apt alone knows no nport", () => {
    const apt = CHOICES.find((c) => c.id === "cli-linux-apt")
    expect(apt?.copy?.startsWith("sudo install -d /etc/apt/keyrings\n")).toBe(true)
    expect(apt?.copy?.endsWith("\nsudo apt install nport")).toBe(true)
  })
})
