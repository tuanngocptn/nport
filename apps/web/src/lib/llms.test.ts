import { ERROR_CODES, errorSlug } from "@nport/contract"
import { describe, expect, it } from "vitest"

import { COMPARE, FAQS, FEATURES } from "../content/site"
import { llmsFullTxt, llmsTxt } from "./llms"
import { SITE_URL } from "./seo"

const DOCS = [{ href: "/docs/cli", title: "CLI reference", description: "Every flag." }]
const text = llmsTxt(DOCS)

describe("/llms.txt", () => {
  it("opens with the H1 and blockquote summary llmstxt.org requires", () => {
    expect(text.startsWith("# NPort\n\n> ")).toBe(true)
  })

  it("claims nothing the page does not render (rule 2)", () => {
    const held = [
      ...FEATURES.filter((f) => f.ships !== "3.0").map((f) => f.title),
      ...FAQS.filter((f) => f.ships !== "3.0").map((f) => f.question),
      ...COMPARE.filter((r) => r.ships !== "3.0").map((r) => r.feature),
    ]
    expect(held.length).toBeGreaterThan(0)
    for (const claim of held) expect(text).not.toContain(claim)
  })

  it("links every error code to its page, absolutely", () => {
    for (const code of ERROR_CODES) {
      expect(text).toContain(`[${code}](${SITE_URL}/errors/${errorSlug(code)})`)
    }
  })

  it("lists the docs it is given, with absolute URLs", () => {
    expect(text).toContain(`- [CLI reference](${SITE_URL}/docs/cli): Every flag.`)
  })
})

describe("/llms-full.txt", () => {
  const source = `export const meta = {
  title: "CLI reference",
  description: "Every flag.",
}

# CLI reference

See [Install](/docs/install).

<CliTable />
`
  const full = llmsFullTxt(DOCS, [source])

  it("starts with the summary and ends with the page as Markdown", () => {
    expect(full.startsWith(text)).toBe(true)
    expect(full).toContain("# CLI reference")
    expect(full).not.toContain("export const meta")
  })

  it("renders the CLI table and makes links absolute", () => {
    expect(full).not.toContain("<CliTable />")
    expect(full).toContain("--subdomain")
    expect(full).toContain(`[Install](${SITE_URL}/docs/install)`)
  })
})
