import { readFileSync } from "node:fs"
import { fileURLToPath } from "node:url"

import { describe, expect, it } from "vitest"

import {
  COMPARE,
  FAQS,
  FEATURES,
  LINKS,
  STEPS,
  shippingCompareRows,
  shippingFaqs,
  shippingFeatures,
} from "./site"

/**
 * The marketing page must not claim something NPort does not do.
 *
 * This is the enforcement half of a decision `src/content/site.ts` explains: the approved design was
 * drawn for the finished product, and a straight transcription of its copy would advertise a desktop
 * app, a request inspector and request replay — none of which exist when this site ships, and the last
 * of which is on `docs/ROADMAP.md`'s Deferred list.
 *
 * The design's own README says the design is not the authority on behaviour. That rule now has a test
 * behind it rather than a reviewer's memory, which is the difference this repository keeps rediscovering.
 */

describe("the page renders only claims that are true", () => {
  it("ships no feature that is waiting on a later phase", () => {
    for (const feature of shippingFeatures()) {
      expect(feature.ships, feature.title).toBe("3.0")
    }
  })

  it("gives every shipping feature card a glyph", () => {
    for (const feature of shippingFeatures()) {
      expect(feature.icon, feature.title).toBeDefined()
    }
  })

  it("ships no comparison row that is waiting on a later phase", () => {
    // A table that names a competitor is the last place to be optimistic: an unshipped row here is a
    // claim about somebody else's product as well as our own.
    for (const row of shippingCompareRows()) {
      expect(row.ships, row.feature).toBe("3.0")
    }
  })

  it("keeps the withheld claims rather than deleting them", () => {
    // The point of tagging instead of cutting: Phase 4 should be a status flip, not archaeology. If this
    // ever reaches zero, someone has quietly dropped the design's copy instead of deferring it.
    const withheld = FEATURES.filter((feature) => feature.ships !== "3.0")
    expect(withheld.length).toBeGreaterThan(0)
  })

  it("answers no question about something that does not work yet", () => {
    // The FAQ is the one section whose copy is also structured data (`src/lib/seo.ts` builds `FAQPage`
    // from it), so an over-promise here is published twice.
    for (const entry of shippingFaqs()) {
      expect(entry.ships, entry.question).toBe("3.0")
    }
  })

  it("makes every withheld claim say why, and where that is decided", () => {
    // Without this, "phase-4" is an assertion with no evidence — and the next person to read the list
    // cannot tell a deliberate deferral from a guess.
    for (const item of [...FEATURES, ...COMPARE, ...FAQS]) {
      if (item.ships !== "3.0") {
        expect(item.because, "ships" in item ? JSON.stringify(item) : "").toBeTruthy()
        expect(item.because?.length ?? 0).toBeGreaterThan(20)
      }
    }
  })
})

describe("the copy itself", () => {
  it("still renders something in each section", () => {
    // A filter that accidentally excluded everything would leave an empty grid and an empty table, which
    // reads as a broken page rather than as a cautious one.
    expect(shippingFeatures().length).toBeGreaterThanOrEqual(4)
    expect(shippingCompareRows().length).toBeGreaterThanOrEqual(5)
    expect(shippingFaqs().length).toBeGreaterThanOrEqual(5)
    expect(STEPS).toHaveLength(3)
  })

  it("writes FAQ answers as prose, not markdown", () => {
    // These go into `FAQPage` JSON-LD verbatim (`src/lib/seo.ts`), and a crawler renders a backtick as a
    // backtick. The steps and features may use it because `inlineMarkdown` renders those.
    for (const entry of FAQS) {
      expect(entry.answer, entry.question).not.toContain("`")
    }
  })

  it("hardcodes no version number or year", () => {
    // Rule 8. A version in marketing copy is the thing that goes stale first, and a copyright year is
    // the classic one — both are derived or omitted, never typed.
    const prose = [
      ...FEATURES.map((f) => `${f.title} ${f.description}`),
      ...STEPS.map((s) => `${s.title} ${s.description}`),
      ...COMPARE.map((r) => `${r.feature} ${r.nport} ${r.ngrok}`),
      ...FAQS.map((f) => `${f.question} ${f.answer}`),
    ].join(" ")

    expect(prose).not.toMatch(/\bv?\d+\.\d+\.\d+\b/)
    expect(prose).not.toMatch(/\b20\d\d\b/)
  })

  it("points every external link at https", () => {
    // The components set `target="_blank" rel="noopener noreferrer"` per rule 10; this catches the other
    // half, which is that a link collected here is a real destination and not a placeholder.
    for (const [name, url] of Object.entries(LINKS)) {
      expect(url, name).toMatch(/^https:\/\//)
    }
  })
})

/**
 * **Every card the design draws has to be in this file** (defect 139).
 *
 * *The CLI, still there* was simply never transcribed, while two cards of our own were added — so
 * the array looked like the design's eight and was three edits away from it, with the file's own
 * docblock saying "eight" over ten entries. Nothing compared the two.
 *
 * The design is the authority on *what is there* (`docs/mockup/README.md`); `ships` is the authority
 * on what renders. So this asserts presence in `FEATURES`, never that a card is shown — a design card
 * whose claim is not true yet belongs here with a `because`, which is the arrangement the rest of
 * this file enforces.
 *
 * Reading `docs/mockup` from a test is `packages/design-tokens/tokens.test.ts`'s move: the authority
 * stays where it lives and the checker sees the same bytes. The file is still never imported, never
 * hand-edited, and excluded from lint and formatting.
 */
describe("the design's feature grid", () => {
  // Markup plus the top-of-file data its script renders from — `site-design.test.ts` explains why
  // the rendering code below the first `function` is deliberately excluded.
  const script = readFileSync(
    fileURLToPath(new URL("../../../../docs/mockup/site/app.js", import.meta.url)),
    "utf8",
  )
  const DESIGN = `${readFileSync(
    fileURLToPath(new URL("../../../../docs/mockup/site/index.html", import.meta.url)),
    "utf8",
  )}\n${script
    .slice(0, script.indexOf("\nfunction "))
    .split("\n")
    .filter((line) => !line.includes("=>"))
    .join("\n")}`

  /**
   * The `FEATURES` array's card titles, in the order the design lists them.
   *
   * **The shape changed with the 2026-08-18 re-export**: `features: [{ title:'…', body:'…' }]` in the
   * old `.dc.html` became `FEATURES = [['Title', 'description']]` in `site/app.js` — pairs, with the
   * title first and no key to match on. Anchored on `const FEATURES = [` and read positionally,
   * because that is now the only thing distinguishing a title from a description.
   */
  const drawn = (() => {
    const start = DESIGN.indexOf("const FEATURES = [")
    const end = DESIGN.indexOf("\n];", start)
    // `noUncheckedIndexedAccess` makes a capture group `string | undefined`, and `vitest` does not
    // type-check — only `next build` does, which is where this first failed.
    return [...DESIGN.slice(start, end).matchAll(/\[\s*'([^']+)'/g)]
      .map((match) => match[1])
      .filter((title): title is string => title !== undefined)
  })()

  it("is eight cards, so a parse that finds fewer is the parse being wrong", () => {
    expect(drawn).toHaveLength(8)
  })

  it("has every one of its cards in FEATURES", () => {
    const ours = new Set(FEATURES.map((feature) => feature.title))
    expect(drawn.filter((title) => !ours.has(title))).toEqual([])
  })
})
