import { readdirSync, readFileSync } from "node:fs"
import { join } from "node:path"

import { ERRORS } from "@nport/contract"
import { describe, expect, it } from "vitest"

import { CHAIN } from "../components/sections/how-it-works"
import { CLI } from "../lib/cli-reference"
import { SITE_DESCRIPTION } from "../lib/seo"
import { DOC_PAGES } from "./docs"
import { homePath, LOCALES, t } from "./i18n"
import { HERO, STEPS, shippingCompareRows, shippingFaqs, shippingFeatures } from "./site"
import { TRANSLATIONS } from "./translations"

const SRC = join(__dirname, "..")

const sources = (dir: string) =>
  readdirSync(join(SRC, dir), { recursive: true, encoding: "utf8" })
    .filter((file) => /\.tsx?$/.test(file) && !file.endsWith(".test.ts"))
    .map((file) => join(SRC, dir, file))

/** Every `t(locale, "literal")` in the code the site renders. */
function literalKeys(): string[] {
  const files = [
    ...sources("components"),
    ...sources("app"),
    join(SRC, "lib", "seo.ts"),
    join(SRC, "mdx-components.tsx"),
  ]
  return files.flatMap((file) =>
    [...readFileSync(file, "utf8").matchAll(/\bt\(\s*\w+,\s*"((?:[^"\\]|\\.)*)"/g)].map(
      (match) => JSON.parse(`"${match[1]}"`) as string,
    ),
  )
}

/** Every sentence rendered from data: `site.ts`, the diagram, the docs nav, the error registry, the CLI. */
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
    ...DOC_PAGES.map((page) => page.label),
    ...Object.values(ERRORS).flatMap((e) => [e.message, e.cause, e.action]),
    ...[...CLI.positionals, ...CLI.flags].flatMap((a) => (a.help ? [a.help] : [])),
  ]
}

const USED = [...new Set([...literalKeys(), ...dataKeys()])].sort()
const placeholders = (text: string) => [...text.matchAll(/\{\w+\}/g)].map((m) => m[0]).sort()
/** Code spans are names — a flag, a field, a command — and a translation that edits one is wrong. */
const codeSpans = (text: string) => [...text.matchAll(/`[^`]+`/g)].map((m) => m[0]).sort()

describe("the site's translations", () => {
  it("finds the keys it checks, so a broken scan cannot pass by finding none", () => {
    expect(USED).toContain("How it works")
    expect(USED).toContain("Install with {manager}")
    expect(USED).toContain("What happened")
    expect(USED).toContain(ERRORS.SUBDOMAIN_IN_USE.message)
    expect(USED.length).toBeGreaterThan(200)
  })

  for (const locale of LOCALES.filter((l) => l !== "en")) {
    it(`${locale} translates every sentence the site shows, and nothing it does not`, () => {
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

    it(`${locale} keeps every {placeholder} and \`code\` span and leaves nothing blank`, () => {
      for (const [english, text] of Object.entries(TRANSLATIONS[locale])) {
        expect(text.trim(), english).not.toBe("")
        expect(placeholders(text), english).toEqual(placeholders(english))
        expect(codeSpans(text), english).toEqual(codeSpans(english))
      }
    })
  }

  it("keeps technical terms in English, in the tables and in the translated docs (ADR-0107)", () => {
    // The translations of them that were tried first and read worse than the word developers know.
    // Whole words only: "hầm" must not trip on "âm thầm" (silently).
    const jargon =
      /(?<!\p{L})(đường hầm|hầm|tên miền con|tên miền phụ|máy chủ|cổng|trạm|danh bạ|túnel|túneles|subdominio|nodo|nodos|puerto|servidor|petición|cabecera|plano de control)(?!\p{L})/iu
    const docs = LOCALES.filter((l) => l !== "en").flatMap((locale) =>
      readdirSync(join(SRC, "content", "docs", locale)).map((file) => ({
        where: `docs/${locale}/${file}`,
        text: readFileSync(join(SRC, "content", "docs", locale, file), "utf8"),
      })),
    )
    const tables = LOCALES.filter((l) => l !== "en").flatMap((locale) =>
      Object.entries(TRANSLATIONS[locale]).map(([english, text]) => ({
        where: `${locale}: ${english}`,
        text,
      })),
    )
    expect(docs.length).toBe(21)
    const found = [...docs, ...tables]
      .map(({ where, text }) => ({ where, hit: text.match(jargon)?.[0] }))
      .filter(({ hit }) => hit)
    expect(found).toEqual([])
  })

  it("never shows a user the word node: they read server (ADR-0109)", () => {
    // Code, backtick spans and link targets are names a user types (`--node`, `/errors/node-unreachable`),
    // not prose. `Node.js` is the runtime, not ours. "server (node)" is allowed: it is how the docs tie
    // the word a user reads to the `--node` flag and the code.
    const prose = (text: string) =>
      text
        .replace(/\bservers? (?:NPort )?\((?:nodes?)\)/gi, "")
        .replace(/```[\s\S]*?```/g, "")
        .replace(/`[^`]*`/g, "")
        .replace(/\]\([^)]*\)/g, "]")
    const word = /\b(nodes?|nodos?)\b(?!\.js)/i
    const docs = LOCALES.flatMap((locale) => {
      const dir = locale === "en" ? "" : locale
      return readdirSync(join(SRC, "content", "docs", dir))
        .filter((file) => file.endsWith(".mdx"))
        .map((file) => ({
          where: `docs/${dir}${dir && "/"}${file}`,
          text: readFileSync(join(SRC, "content", "docs", dir, file), "utf8"),
        }))
    })
    const tables = LOCALES.filter((l) => l !== "en").flatMap((locale) =>
      Object.entries(TRANSLATIONS[locale]).flatMap(([english, text]) => [
        { where: `en key: ${english}`, text: english },
        { where: `${locale}: ${english}`, text },
      ]),
    )
    expect(docs.length).toBe(28)
    const found = [...docs, ...tables]
      .map(({ where, text }) => ({ where, hit: prose(text).match(word)?.[0] }))
      .filter(({ hit }) => hit)
    expect([...new Set(found.map(({ where, hit }) => `${where} → ${hit}`))]).toEqual([])
  })

  it("puts English at / and every other language under its own tag", () => {
    expect(LOCALES.map(homePath)).toEqual(["/", "/vibe", "/vi", "/es"])
  })

  it("falls back to English for a key nobody translated, and fills placeholders", () => {
    expect(t("es", "a sentence with no translation")).toBe("a sentence with no translation")
    expect(t("en", "Install with {manager}", { manager: "npm" })).toBe("Install with npm")
  })
})
