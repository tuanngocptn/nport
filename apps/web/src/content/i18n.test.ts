import { readdirSync, readFileSync } from "node:fs"
import { join } from "node:path"

import { describe, expect, it } from "vitest"

import { CHAIN } from "../components/sections/how-it-works"
import { SITE_DESCRIPTION } from "../lib/seo"
import { homePath, LOCALES, t } from "./i18n"
import { HERO, STEPS, shippingCompareRows, shippingFaqs, shippingFeatures } from "./site"
import { TRANSLATIONS } from "./translations"

const SRC = join(__dirname, "..")

/** Every `t(locale, "literal")` in the code the home page renders. */
function literalKeys(): string[] {
  const files = [
    ...readdirSync(join(SRC, "components"), { recursive: true, encoding: "utf8" })
      .filter((file) => /\.tsx?$/.test(file) && !file.endsWith(".test.ts"))
      .map((file) => join(SRC, "components", file)),
    join(SRC, "lib", "seo.ts"),
  ]
  return files.flatMap((file) =>
    [...readFileSync(file, "utf8").matchAll(/\bt\(\s*\w+,\s*"((?:[^"\\]|\\.)*)"/g)].map(
      (match) => JSON.parse(`"${match[1]}"`) as string,
    ),
  )
}

/** Every sentence the page renders from `site.ts` and the request-path diagram. */
function dataKeys(): string[] {
  return [
    ...HERO.headline,
    HERO.supporting,
    HERO.platforms,
    SITE_DESCRIPTION,
    ...shippingFeatures().flatMap((f) => [f.title, f.description]),
    ...STEPS.flatMap((s) => [s.title, s.description]),
    ...shippingCompareRows().flatMap((r) => [r.feature, r.nport, r.ngrok]),
    ...shippingFaqs().flatMap((f) => [f.question, f.answer]),
    ...CHAIN.flatMap((hop) => [hop.title, hop.note]),
  ]
}

const USED = [...new Set([...literalKeys(), ...dataKeys()])].sort()
const placeholders = (text: string) => [...text.matchAll(/\{\w+\}/g)].map((m) => m[0]).sort()

describe("the site's translations", () => {
  it("finds the keys it checks, so a broken scan cannot pass by finding none", () => {
    expect(USED).toContain("How it works")
    expect(USED).toContain("Install with {manager}")
    expect(USED.length).toBeGreaterThan(80)
  })

  for (const locale of LOCALES.filter((l) => l !== "en")) {
    it(`${locale} translates every sentence the home page shows, and nothing it does not`, () => {
      const keys = Object.keys(TRANSLATIONS[locale]).sort()
      expect(
        USED.filter((key) => !keys.includes(key)),
        "missing",
      ).toEqual([])
      expect(
        keys.filter((key) => !USED.includes(key)),
        "unused",
      ).toEqual([])
    })

    it(`${locale} keeps every {placeholder} and leaves nothing blank`, () => {
      for (const [english, text] of Object.entries(TRANSLATIONS[locale])) {
        expect(text.trim(), english).not.toBe("")
        expect(placeholders(text), english).toEqual(placeholders(english))
      }
    })
  }

  it("puts English at / and every other language under its own tag", () => {
    expect(LOCALES.map(homePath)).toEqual(["/", "/vibe", "/vi", "/es"])
  })

  it("falls back to English for a key nobody translated, and fills placeholders", () => {
    expect(t("es", "a sentence with no translation")).toBe("a sentence with no translation")
    expect(t("en", "Install with {manager}", { manager: "npm" })).toBe("Install with npm")
  })
})
