import { readdirSync, readFileSync } from "node:fs"
import { join } from "node:path"
import { fileURLToPath } from "node:url"

import { describe, expect, it } from "vitest"

/**
 * The five weights `.claude/DESIGN.md` §3 specifies (UI-20, defect 67).
 *
 * This parses the checked-in CSS rather than rendering anything — there is no DOM and no Tailwind
 * build in this package, so the property under test is "the token sheet says X", not "a component
 * computes X". `apps/web/e2e/typography.spec.ts` is what proves a declared value reaches a computed
 * style; this proves only the declaration.
 *
 * **Two files, on purpose, and the split is the thing being pinned.** `fonts.css` holds the numbers,
 * beside the citation explaining them. `tokens.css`'s `@theme` block points Tailwind at them and
 * states no number of its own — the same indirection as `--color-green: var(--np-green)`, and the
 * reason this sheet has exactly one definition per fact. The weights briefly did restate the numbers
 * as literals; that is what these tests exist to stop coming back.
 */

const tokens = readFileSync(fileURLToPath(new URL("./tokens.css", import.meta.url)), "utf8")
const fonts = readFileSync(fileURLToPath(new URL("./fonts.css", import.meta.url)), "utf8")
const handoff = readFileSync(
  fileURLToPath(new URL("../../docs/mockup/shared/tokens.css", import.meta.url)),
  "utf8",
)

/** What `@theme` maps `--font-weight-<name>` to, verbatim — `var(--np-w-medium)`, not `510`. */
function themeMapping(name: string): string | undefined {
  return tokens.match(new RegExp(`--font-weight-${name}:\\s*([^;]+);`))?.[1]
}

/** The number `fonts.css` declares for `--np-w-<name>`. */
function rawWeight(name: string): string | undefined {
  return fonts.match(new RegExp(`--np-w-${name}:\\s*([0-9]+);`))?.[1]
}

const WEIGHTS = [
  ["medium", "510"],
  ["semibold", "590"],
  ["title", "600"],
  ["link", "450"],
  ["numeric", "500"],
] as const

describe("font-weight tokens", () => {
  it.each(WEIGHTS)("fonts.css declares --np-w-%s as %s", (name, expected) => {
    expect(rawWeight(name)).toBe(expected)
  })

  it.each(WEIGHTS)("@theme points --font-weight-%s at the raw token, not a copy of it", (name) => {
    expect(themeMapping(name)).toBe(`var(--np-w-${name})`)
  })

  /**
   * The regression these two exist to catch: somebody "fixing" 510 and 590 back to Tailwind's stock
   * 500 and 600 because they look like typos beside them. They are not. §3 names these exact numbers
   * *as* medium and semibold — "510 (medium) and 590 (semibold), not 500/600 — these hit SF Pro's
   * true optical weights" — and `medium`/`semibold` are deliberately **overridden** here rather than
   * added beside Tailwind's, so a correction to round numbers silently makes every `font-medium` and
   * `font-semibold` already written in both apps wrong again.
   */
  it("does not let medium drift back to Tailwind's stock 500", () => {
    expect(rawWeight("medium")).toBe("510")
    expect(rawWeight("medium")).not.toBe("500")
  })

  it("does not let semibold drift back to Tailwind's stock 600", () => {
    expect(rawWeight("semibold")).toBe("590")
    expect(rawWeight("semibold")).not.toBe("600")
  })

  /**
   * `title`, `link` and `numeric` are the three the design draws and §3's prose does not name — the
   * mistake that made UI-20 look like a two-value task. Pinned so a future tidy-up cannot drop them
   * as unused: `link` in particular has exactly one consumer, and looks like dead weight until you
   * count its fourteen uses in `docs/mockup/site/index.html`.
   */
  it("keeps the three weights §3's prose does not mention", () => {
    expect(rawWeight("title")).toBe("600")
    expect(rawWeight("link")).toBe("450")
    expect(rawWeight("numeric")).toBe("500")
  })

  it("declares all five inside @theme, not the :root custom-property half", () => {
    // `--font-weight-*` has to be reachable by Tailwind's utility generator, which only reads
    // `@theme`. Declaring it under `:root` instead compiles fine and generates **no utility at all** —
    // which is precisely how §3's weights sat in `fonts.css` unused for the life of the project.
    //
    // Matches the literal rule rather than the word: the file's docblock discusses `@theme` several
    // times before the block itself, so a plain `indexOf("@theme")` finds prose.
    const themeStart = tokens.indexOf("\n@theme {")
    const themeEnd = tokens.indexOf("\n}", themeStart)
    expect(themeStart).toBeGreaterThan(-1)

    for (const [name] of WEIGHTS) {
      const index = tokens.indexOf(`--font-weight-${name}:`)
      expect(index, `--font-weight-${name} not found`).toBeGreaterThan(themeStart)
      expect(index).toBeLessThan(themeEnd)
    }
  })

  /** The numbers belong to `fonts.css`; `tokens.css` should contain none of its own. */
  it("keeps every weight number out of tokens.css", () => {
    for (const [, value] of WEIGHTS) {
      expect(tokens).not.toMatch(new RegExp(`--font-weight-[a-z]+:\\s*${value};`))
    }
  })
})

/**
 * The transcription, against the file it was transcribed from.
 *
 * `tokens.css` opens by saying it is "Transcribed from `docs/mockup/shared/tokens.css`", and
 * until now nothing checked that. It turns out to be faithful — every one of the 61 shared tokens
 * matches numerically — but that was luck plus care, not a guarantee, and the guarantee is cheap.
 *
 * **This reads the mockup; it does not lint it.** `docs/mockup/README.md` excludes that directory
 * from Biome, lefthook and `verify-docs`, and the reason it gives is that its own findings are not
 * actionable — "nothing here is source". Reading it as the authority is the opposite direction and is
 * what the whole repo already does. The README's own rule 45 says to check two things after every
 * re-export; a token that changed silently in an export is a third, and a person is unlikely to spot
 * it by eye across 61 values.
 *
 * **The two files it reads are now one export, and this used to say they were not** (defect 75, and
 * corrected 2026-08-19). The old text read *"it pins against an artifact one export behind the
 * design"*, because `handoff/` was written 2026-08-04 and the `.dc.html` files 2026-08-05 — two
 * artifacts with a day between them, and transcribing from the lossy one cost defects 82 and 147.
 *
 * Commit `6d24477` collapsed that: it deleted both `.dc.html` files and re-exported
 * `shared/tokens.css` alongside `desktop/index.html` in the same change. So there is one export, the
 * lag is gone, and the sentence warning about it outlived the thing it warned about. What this proves
 * is unchanged — the transcription matches the export on disk — but it is no longer *behind* anything,
 * so a mismatch here means our sheet drifted rather than that the reference was stale.
 *
 * **Formatting is normalised, values are not.** Biome rewrites `.07` to `0.07` and `rgba(0,0,0,.5)`
 * to spaced form, so a literal comparison would fail on all 31 colour tokens for no reason. Stripping
 * whitespace and padding bare leading dots compares what the design actually specifies.
 */
function normalise(value: string): string {
  return (
    value
      // Every decimal through `parseFloat`, which settles both spellings at once: `.5` becomes `0.5`
      // and `0.70` becomes `0.7`. **Before** the whitespace strip, not after — collapsing spaces first
      // turns `inset 0 .5px` into `inset0.5px` and ours into `inset00.5px`, and no amount of
      // dot-padding recovers the boundary that the strip destroyed. That was this function's first
      // version, and it reported twelve differences that did not exist.
      .replace(/\d*\.\d+/g, (number) => String(Number.parseFloat(number)))
      .replace(/\s+/g, "")
      .toLowerCase()
  )
}

function npTokens(css: string): Map<string, string[]> {
  const found = new Map<string, string[]>()
  // **Comments first** (2026-08-18). This sheet explains several values by quoting the declaration
  // it is talking about — `--np-hover-row-spec: none` is deliberate … — and the pattern below cannot
  // tell prose from CSS. The light theme came back with two values for that token, the real one and
  // the one inside the sentence about it, and the diff blamed the handoff.
  for (const match of css
    .replace(/\/\*[\s\S]*?\*\//g, "")
    .matchAll(/(--np-[a-z0-9-]+)\s*:\s*([^;]+);/g)) {
    const name = match[1] as string
    found.set(name, [...(found.get(name) ?? []), normalise(match[2] as string)])
  }
  return found
}

describe("the transcription from the design handoff", () => {
  /**
   * The 4px spacing scale, deliberately not transcribed. Tailwind v4's `--spacing` is already
   * `.25rem`, so `p-1` through `p-26` yield exactly these eleven values without a token — copying
   * them in would give every spacing fact two definitions, which is the thing this sheet's
   * indirection exists to avoid.
   */
  const NOT_TRANSCRIBED = /^--np-s-\d+$/

  it("carries every token the handoff defines, with the same values", () => {
    const source = npTokens(handoff)
    const ours = npTokens(tokens + fonts)

    const wrong: string[] = []
    for (const [name, values] of source) {
      if (NOT_TRANSCRIBED.test(name)) continue
      const mine = ours.get(name)
      if (mine === undefined) {
        wrong.push(`${name} is missing`)
        // **Compared with `sameValue`, not string equality** (2026-08-18). The re-export writes
        // `#ffffff` where this sheet writes `#fff`, and pads alphas to two places; both were reported
        // as drift. Normalising is what the hover block above already does, and doing it in one place
        // and not the other is how the same colour gets "corrected" twice.
      } else if (
        mine.length !== values.length ||
        mine.some((v, i) => !sameValue(v, values[i] ?? ""))
      ) {
        wrong.push(`${name}: handoff ${values.join(", ")} — ours ${mine.join(", ")}`)
      }
    }

    expect(wrong).toEqual([])
  })

  it("skips only the spacing scale, so a new omission cannot hide behind the exemption", () => {
    const skipped = [...npTokens(handoff).keys()].filter((name) => NOT_TRANSCRIBED.test(name))
    expect(skipped).toHaveLength(11)
  })
})

/**
 * §5's hover system (UI-25), which the sheet carried none of until the design was read against it.
 *
 * **Ten, not the eight §5's prose names** — `--np-hover-dash` and `--np-hover-dash-fill` style the
 * dashed "Start another tunnel" slot and appear only in the mockup's own `:root` block, which is the
 * undercount §3 made about the weights (defect 67). Both themes are pinned because the design does
 * not invert: light's fills are a grey wash rather than a white one, and `--np-hover-row-spec` is
 * literally `none` there — a value that is easy to read as an omission and delete.
 */
const HOVER: Record<string, [dark: string, light: string]> = {
  fill: ["rgba(255, 255, 255, 0.18)", "rgba(120, 120, 128, 0.26)"],
  strong: ["rgba(255, 255, 255, 0.2)", "rgba(120, 120, 128, 0.32)"],
  row: ["rgba(255, 255, 255, 0.08)", "rgba(0, 0, 0, 0.05)"],
  spec: ["inset 0 0.5px 0 rgba(255, 255, 255, 0.32)", "inset 0 0.5px 0 rgba(255, 255, 255, 0.6)"],
  "row-spec": ["inset 0 0.5px 0 rgba(255, 255, 255, 0.2)", "none"],
  text: ["rgba(255, 255, 255, 0.98)", "rgba(0, 0, 0, 0.92)"],
  dash: ["rgba(255, 255, 255, 0.36)", "rgba(0, 0, 0, 0.32)"],
  "dash-fill": ["rgba(255, 255, 255, 0.08)", "rgba(0, 0, 0, 0.04)"],
  danger: ["rgba(255, 69, 58, 0.24)", "rgba(255, 69, 58, 0.16)"],
  "danger-text": ["#ff9a90", "#c8281c"],
}

/** The `[data-theme="light"]` block, which is where a light override has to be to take effect. */
const lightBlock = tokens.slice(
  tokens.indexOf('\n[data-theme="light"] {'),
  tokens.indexOf("\n}", tokens.indexOf('\n[data-theme="light"] {')),
)
const darkBlock = tokens.slice(
  tokens.indexOf("\n:root {"),
  tokens.indexOf("\n}", tokens.indexOf("\n:root {")),
)

/**
 * §5's *selected* state, the other half of that section and the half nothing carried (defect 102).
 *
 * Both surfaces that have a selection — the sidebar nav and the Inspector's rows — rendered
 * `--np-chip`, a neutral grey, where the design fills them with green glass under a specular edge
 * and a green ring. **§5 prints only the dark pair**, the same undercount it made about the dashed
 * slot's hover, so the light values here come from the mockup's `selTint`/`selSpec` and exist
 * nowhere else: light is a *lighter* green under a *much* stronger white specular, because .26 green
 * over a white panel reads weaker than the same green over a dark one.
 */
const SELECTED: Record<string, [dark: string, light: string]> = {
  selected: ["rgba(48, 209, 88, 0.26)", "rgba(48, 209, 88, 0.22)"],
  "selected-spec": [
    "inset 0 0.5px 0 rgba(255, 255, 255, 0.32), inset 0 0 0 0.5px rgba(48, 209, 88, 0.4)",
    "inset 0 0.5px 0 rgba(255, 255, 255, 0.8), inset 0 0 0 0.5px rgba(48, 209, 88, 0.42)",
  ],
}

/**
 * Whitespace-insensitive, because the formatter owns line breaks and these two values are long
 * enough to be wrapped: `--np-selected-spec` is two shadow layers and Biome puts them on their own line.
 * The hover assertions above can afford to match literally only because their values are short —
 * pinning the wrapped form here would make the test fail on a formatter change rather than on a
 * design change, which is the opposite of what it is for.
 */
const flat = (css: string) => css.replace(/\s+/g, " ")

/**
 * The switch's two colours (defect 103), which are the design's clearest statement that a token
 * being theme-aware is a *choice* rather than a default.
 *
 * `--np-on-accent` is declared once, outside both theme blocks, because the mockup writes `#fff` on
 * the knob with no branch — and `--np-track` is declared twice, because the mockup *does* branch the
 * track. Getting these the wrong way round is what defect 66 did to the filled buttons and what this
 * defect did to the knob: an ink that inverted with the theme, black on green in light.
 */
describe("the switch's colours", () => {
  /**
   * The sheet has two blocks, `:root` and `[data-theme="light"]`, and `:root` *is* the dark theme —
   * there is no third neutral block to put a value in. So "theme-independent" means declared in
   * `:root` and **never overridden in light**, which is the assertion that actually holds and the
   * one that fails if someone adds a light override for the knob.
   */
  it("declares the knob's white once and never overrides it in light", () => {
    expect(darkBlock).toContain("--np-on-accent: #fff;")
    expect(lightBlock).not.toContain("--np-on-accent")
  })

  it("gives the off track the system grey the design gives it, per theme", () => {
    expect(darkBlock).toContain("--np-track: rgba(120, 120, 128, 0.34);")
    expect(lightBlock).toContain("--np-track: rgba(120, 120, 128, 0.22);")
  })

  /**
   * `--np-idle` is ours rather than the design's, and it stays — seven other elements use it. The
   * point of a separate track token is that the switch stops borrowing a neutral that was never
   * measured against the mockup for *this* control.
   */
  it("does not reuse --np-idle, which is a different colour in both themes", () => {
    expect(darkBlock).toContain("--np-idle: rgba(255, 255, 255, 0.12);")
    expect(lightBlock).toContain("--np-idle: rgba(0, 0, 0, 0.14);")
  })
})

describe("§5's selected tokens", () => {
  it.each(Object.entries(SELECTED))("--np-%s is declared in both themes", (name, [dark, light]) => {
    expect(flat(darkBlock)).toContain(`--np-${name}: ${dark};`)
    expect(flat(lightBlock)).toContain(`--np-${name}: ${light};`)
  })

  it("maps to a fill utility and a shadow utility, as the pair is applied together", () => {
    expect(tokens).toContain("--color-selected: var(--np-selected);")
    expect(tokens).toContain("--shadow-selected-spec: var(--np-selected-spec);")
  })

  /**
   * The light theme is not the dark one with the alphas swapped, and this is the assertion that
   * would fail if someone "simplified" the two blocks into one. Both differ in *both* channels.
   */
  it("is a different green and a different specular in light, not a reused one", () => {
    const [darkFill, lightFill] = SELECTED.selected as [string, string]
    const [darkSpec, lightSpec] = SELECTED["selected-spec"] as [string, string]
    expect(lightFill).not.toBe(darkFill)
    expect(lightSpec).not.toBe(darkSpec)
  })
})

/**
 * The twenty values the handoff does not have, read from the design instead.
 *
 * **`HOVER` above is a hand-copy, and until now nothing checked it against anything** (defect 166).
 * The other 92 tokens are diffed against `handoff/shared/tokens.css`; these ten — twenty, across the
 * two themes — appear in no handoff at all. They are declared in `docs/mockup/desktop/index.html`'s own
 * `:root` and `[data-theme="light"]` blocks, so the table was transcribed from `.claude/DESIGN.md`
 * §5 instead: the document that omitted two of them (defect 83) and printed only the dark column
 * (defect 102). A hand-copy of a document with that history is the weakest link in the token sheet.
 *
 * They were all correct. Nothing held them there.
 *
 * ## The design defines these ten twice, and the copy that does not render disagrees
 *
 * **Read the `[data-theme="light"]` CSS block, never the `glass.hover*` assignments** (defect 167).
 * `docs/mockup/desktop/index.html` sets both, and they part company on exactly one value:
 *
 * ```text
 * CSS   --np-hover-strong  light  rgba(120,120,128,.32)   ← what renders
 * JS    glass.hoverStrong  light  rgba(120,120,128,.3)    ← dead
 * ```
 *
 * The CSS wins because every element binds `var(--np-hover-strong)`; `{{ glass.hover* }}` appears
 * **zero** times in the file, so those ten assignments are written once and read never. Our `.32` is
 * right.
 *
 * The trap is that reading the design's JavaScript is a *reasonable* thing to do — the `titles` and
 * `subs` maps live there and are the authority for the toolbar, which is how defect 157 was found. So
 * a later reader can arrive at `glass.hoverStrong`, compare it to this file, and "correct" a value
 * that was already correct. That is what this block is for.
 */
const designHovers = (theme: "dark" | "light"): Map<string, string> => {
  // The hover block moved into the package's shared token sheet when the design was re-exported
  // (2026-08-18); it used to live in the desktop `.dc.html`'s own `:root`.
  const design = readFileSync(
    fileURLToPath(new URL("../../docs/mockup/shared/tokens.css", import.meta.url)),
    "utf8",
  )
  // **The hover block, not the first block that happens to match the selector** (2026-08-18). The
  // re-exported sheet declares `[data-theme="light"]` twice — once for glass surfaces near the top,
  // once for hovers further down — and an `indexOf` from zero finds the surfaces one, which has no
  // `--np-hover-*` in it at all. The dark selector `:root, [data-theme="dark"]` appears once and only
  // in the hover section, so it anchors both: light is the next light block *after* it.
  const darkAt = design.indexOf(':root, [data-theme="dark"] {')
  if (darkAt === -1) throw new Error("the design has no hover block")
  const selector = theme === "dark" ? ':root, [data-theme="dark"]' : '[data-theme="light"]'
  const at = theme === "dark" ? darkAt : design.indexOf(`${selector} {`, darkAt)
  if (at === -1) throw new Error(`the design has no ${selector} block`)
  const body = design.slice(at, design.indexOf("}", at))

  const found = new Map<string, string>()
  for (const [, name, value] of body.matchAll(/--np-hover-([a-z-]+)\s*:\s*([^;]+);/g)) {
    // Whitespace only: `rgba(255,255,255,.18)` in the design, `rgba(255, 255, 255, 0.18)` here.
    // Values are compared after normalising both, never by rewriting one of them.
    found.set(name ?? "", (value ?? "").trim())
  }
  return found
}

/**
 * `.18` and `0.18` are the same number; `#FF9A90` and `#ff9a90` are the same colour.
 *
 * **Order matters here, and the first version got it wrong.** Stripping whitespace before dropping
 * the leading zero turns `inset 0 0.5px` into `inset00.5px`, which then contains a `0.5` that was
 * never written — so the two shadow tokens compared unequal against a design they match. Collapse
 * space first, and only drop a zero that is not preceded by a digit.
 */
const sameValue = (a: string, b: string) => {
  const normalise = (value: string) =>
    value
      .trim()
      .replace(/\s+/g, " ")
      .replace(/,\s+/g, ",")
      .replace(/(^|[^\d.])0\.(\d)/g, "$1.$2")
      // **Trailing zeros too** (2026-08-18). The re-exported sheet pads its alphas to two places —
      // `rgba(255,255,255,.20)` where this file writes `0.2` — and the leading-zero rule above turned
      // ours into `.2` while leaving theirs `.20`. Same number, reported as a token that had drifted.
      .replace(/(\.\d*[1-9])0+/g, "$1")
      .toLowerCase()
      // `#ffffff` in the re-exported sheet, `#fff` here. Expanded rather than contracted, because
      // three-digit shorthand cannot express every six-digit colour and the reverse always can.
      .replace(/#([0-9a-f])([0-9a-f])([0-9a-f])\b/g, "#$1$1$2$2$3$3")
  return normalise(a) === normalise(b)
}

describe("§5's hover tokens against the design", () => {
  const dark = designHovers("dark")
  const light = designHovers("light")

  /**
   * **The guard against the mistake that found this.** A scraper whose light-block pattern misses
   * silently returns the dark values, and then reports every light token as wrong — ten false
   * disagreements, which is what happened while auditing this by hand. If the two blocks ever come
   * back identical, the extraction broke rather than the design changing.
   */
  it("reads two blocks that actually differ", () => {
    expect(dark.size).toBe(10)
    expect(light.size).toBe(10)
    expect(light.get("row-spec")).toBe("none")
    expect(dark.get("row-spec")).not.toBe(light.get("row-spec"))
  })

  it.each(Object.entries(HOVER))(
    "--np-hover-%s matches the design in both themes",
    (name, [ourDark, ourLight]) => {
      const theirDark = dark.get(name)
      const theirLight = light.get(name)
      expect(theirDark, `the design declares no dark --np-hover-${name}`).toBeDefined()
      expect(theirLight, `the design declares no light --np-hover-${name}`).toBeDefined()
      expect(sameValue(ourDark, theirDark ?? "")).toBe(true)
      expect(sameValue(ourLight, theirLight ?? "")).toBe(true)
    },
  )

  it("transcribes every hover token the design declares, and invents none", () => {
    expect([...dark.keys()].sort()).toEqual(Object.keys(HOVER).sort())
  })
})

describe("§5's hover tokens", () => {
  it.each(Object.entries(HOVER))(
    "--np-hover-%s is declared in both themes",
    (name, [dark, light]) => {
      expect(darkBlock).toContain(`--np-hover-${name}: ${dark};`)
      expect(lightBlock).toContain(`--np-hover-${name}: ${light};`)
    },
  )

  /**
   * A token with no utility is a token nobody can use, which is exactly how §3's weights sat unused
   * for the life of the project. The eight colours become `bg-`/`text-`/`border-`; the two specular
   * edges are shadows, because Tailwind splits them by utility family and `hover:bg-hover-fill
   * hover:shadow-hover-spec` is the pair that reproduces one `style-hover` rule in the mockup.
   */
  it("exposes every one of them to Tailwind", () => {
    for (const name of Object.keys(HOVER)) {
      const utility =
        name === "spec" || name === "row-spec"
          ? `--shadow-hover-${name}: var(--np-hover-${name});`
          : `--color-hover-${name}: var(--np-hover-${name});`
      expect(tokens, `no utility for --np-hover-${name}`).toContain(utility)
    }
  })
})

/**
 * §2's blur recipes, and the prefix rule that only the source can answer.
 *
 * The four values were tokens with no consumer anywhere — no utility, no call site — so nothing in
 * either app was blurred, while ADR-0050 says "`backdrop-filter` stays in the component styles
 * unguarded" (defect 86). They are classes rather than Tailwind utilities for the reason asserted
 * below: §2 says *"Always ship the `-webkit-` prefix alongside `backdrop-filter`"*, and Chromium does
 * not expose that alias as a computed property, so a browser check cannot see it. Here it is just text.
 */
describe("§2's blur recipes", () => {
  const RECIPES = [
    ["window", "blur(64px) saturate(190%)"],
    ["panel", "blur(50px) saturate(180%)"],
    ["bar", "blur(40px) saturate(180%)"],
    ["chip", "blur(30px) saturate(180%)"],
  ] as const

  it.each(RECIPES)("--np-blur-%s is §2's recipe", (name, value) => {
    expect(normalise(tokens)).toContain(normalise(`--np-blur-${name}: ${value};`))
  })

  it.each(RECIPES)("the .np-glass-%s class ships both the prefixed and plain property", (name) => {
    const rule = tokens.slice(tokens.indexOf(`.np-glass-${name} {`))
    const body = rule.slice(0, rule.indexOf("}"))
    expect(body).toContain(`-webkit-backdrop-filter: var(--np-blur-${name});`)
    expect(body).toContain(`backdrop-filter: var(--np-blur-${name});`)
  })
})

/**
 * §4's hairline, which is a width rather than a colour and so had nothing guarding it (defect 121).
 *
 * "Borders are hairlines — `.5px solid var(hair)`, never 1px." `--color-hair` carried the colour and
 * every border in both apps was 1px, because that is Tailwind's bare `border` and nothing overrode
 * it. The design draws `.5px` throughout and 1px nowhere.
 *
 * **Asserted here rather than in the browser**, and that is not a preference: `getComputedStyle`
 * reports a border's *used* width, which Chromium rounds to a whole pixel, so a `.5px` hairline reads
 * back as `1px` at any device scale. A census of the desktop window duly reported all 31 of its
 * borders as 1px *after* this was fixed — true of what was drawn, and no evidence at all about the
 * stylesheet. The value is only observable where it is declared.
 */
describe("§4's hairline", () => {
  it("sets Tailwind's default border width to the design's .5px", () => {
    expect(normalise(tokens)).toContain(normalise("--default-border-width: 0.5px;"))
  })

  it("declares it inside @theme, which is what makes the bare `border` utility take it", () => {
    const theme = tokens.slice(tokens.indexOf("@theme {"))
    expect(theme.slice(0, theme.indexOf("\n}")).includes("--default-border-width")).toBe(true)
  })
})

/**
 * **Every token is reachable, or is listed here with a reason.**
 *
 * Four defects in a row had one shape: a value the design specifies, transcribed into this sheet, and
 * mapped into nothing — §3's weights (67), §5's hovers (83), §2's blur recipes (86), and §6's field
 * inset (88), where `--np-sh-inset` was declared in both themes and reached `@theme` never, so every
 * `shadow-inset` in the app compiled to no rule at all and the field simply had no inset. Each was
 * found by eye, months apart. This finds the next one on the first run.
 *
 * A token is reachable if anything else in the sheet references it — an `@theme` mapping, a class, or
 * another token. What is left is listed below, and the list is the point: an exemption has to be
 * argued for, and "it is in the handoff so it must exist" is an argument for keeping the *token*, not
 * for it having no consumer.
 */
describe("token reachability", () => {
  /** Declared, referenced by nothing, and correct that way. Each line is a claim somebody made. */
  const UNREACHED: Record<string, string> = {
    // macOS draws the real ones: `titleBarStyle: "Overlay"` puts them over the sidebar's `pt-10`.
    // Drawing our own would double them. They are here for X-1 and X-2, where there is no overlay.
    "--np-tl-red": "the OS draws the traffic lights on macOS",
    "--np-tl-yellow": "the OS draws the traffic lights on macOS",
    "--np-tl-green": "the OS draws the traffic lights on macOS",
    // Tailwind v4 has no duration namespace, so these cannot become utilities. Durations live in
    // class names taken per element from the mockup, which uses six values rather than these three
    // (defect 87). Kept because the handoff defines them and the transcription test reads it.
    "--np-t-fast": "no Tailwind namespace for durations; see defect 87",
    "--np-t-base": "no Tailwind namespace for durations; see defect 87",
    "--np-t-slow": "no Tailwind namespace for durations; see defect 87",
    // The ring is applied as an `outline`, which needs the colour rather than the whole shadow.
    "--np-focus-ring": "applied via --np-focus-ring-color as an outline",
    // Tailwind's own default weight is already 400.
    "--np-w-regular": "400 is Tailwind's default font-weight",
    // A gradient is a `background-image`, and Tailwind v4 has no `@theme` namespace that turns one
    // into a `bg-*` utility — mapping it to `--color-*` would emit an invalid `background-color`.
    // So the lease bar reaches it directly, as `bg-[image:var(--np-rail-fill)]`. **This exemption is
    // weaker than the others**: the token genuinely is consumed, just not from inside this sheet, so
    // deleting that call site would leave the claim here true-sounding and wrong. This test reads
    // only `tokens.css`, deliberately — teaching it to scan two apps' source would couple a shared
    // package's test to both consumers.
    // **Written without the bracket syntax on purpose** (defect 155). Tailwind v4 scans this file for
    // class candidates and does not care that it is a string in a test. An **elided** form here — the
    // utility written with an ellipsis instead of the token — was read as a candidate and generated
    // a rule with that ellipsis in it, which Lightning CSS then reported
    // on **every desktop build**. Nothing invalid shipped — the minifier drops the declaration — but a
    // build that always warns is a build nobody reads, and defect 154 got through precisely because
    // Vite's resolve warning went unread.
    //
    // **So prose names the real utility, `bg-[image:var(--np-rail-fill)]`, or none at all.** Spelled in full it
    // generates the rule the lease bar already uses; elided, it generates a broken one.
    "--np-rail-fill":
      "a gradient has no Tailwind namespace; reached with an arbitrary bg-image utility",
    // The sidebar meter's own gradient, which fades in from 50% where the lease rail's fades from
    // 40% (defect 170). Same exemption, same reason, and the same rule about naming the utility:
    // spelled in full above for `--np-rail-fill`, and deliberately not respelled here.
    "--np-meter-fill":
      "a gradient has no Tailwind namespace; reached with an arbitrary bg-image utility",
  }

  it("has a consumer for every token, or a stated reason", () => {
    const declared = [...(tokens + fonts).matchAll(/^\s*(--np-[a-z0-9-]+):/gm)].map(
      (m) => m[1] as string,
    )
    const referenced = new Set(
      [...(tokens + fonts).matchAll(/var\((--np-[a-z0-9-]+)\)/g)].map((m) => m[1] as string),
    )
    const orphans = [...new Set(declared)].filter(
      (name) => !referenced.has(name) && !(name in UNREACHED),
    )
    expect(orphans).toEqual([])
  })

  it("keeps the exemption list honest", () => {
    // An exemption for a token that *is* reached is a stale claim, and the next reader trusts it.
    const referenced = new Set(
      [...(tokens + fonts).matchAll(/var\((--np-[a-z0-9-]+)\)/g)].map((m) => m[1] as string),
    )
    expect(Object.keys(UNREACHED).filter((name) => referenced.has(name))).toEqual([])
  })
})

/**
 * **No webfont ships, from either surface** (defect 141).
 *
 * `fonts.css`'s first line is a rule — "No `@font-face`, no `@import`, no `<link>` to a font CDN" —
 * and the paragraph justifying it claimed `apps/web` self-hosted Geist through `next/font`. It never
 * did. Nothing checked either half, so the rule and the false justification for it sat together for
 * the life of the project, and the sentence was one step from producing a wrong answer to UI-17.
 *
 * This pins the rule rather than the prose. **A failure here is not necessarily a bug**: UI-17 may
 * decide to bundle `Cookie`, and then this test is what forces `fonts.css`'s opening line to be
 * rewritten in the same change — which is the conversation that task exists to have, made loud
 * instead of silent.
 *
 * Sources only, deliberately. A built-output check would need a build to run first and would go
 * quietly green whenever the build was stale, which is the failure mode `getComputedStyle` gave
 * defect 121.
 */
describe("no webfont is loaded", () => {
  const ROOT = fileURLToPath(new URL("../..", import.meta.url))
  const SURFACES = ["apps/web/src", "apps/desktop/src", "packages/design-tokens"]

  /** Every `.css`, `.ts` and `.tsx` under the surfaces a page's fonts could be loaded from. */
  function files(dir: string): string[] {
    return readdirSync(dir, { withFileTypes: true }).flatMap((entry) => {
      const full = join(dir, entry.name)
      if (entry.isDirectory()) return entry.name === "node_modules" ? [] : files(full)
      return /\.(css|tsx?)$/.test(entry.name) ? [full] : []
    })
  }

  /**
   * The file with its block comments removed.
   *
   * **The rule is about declarations, not prose** — `fonts.css`'s opening line *states* the rule by
   * naming `@font-face`, and matching the raw bytes made the file that forbids the thing the only
   * file reported for it. Line comments are left alone: `//` inside a `url(https://…)` is not a
   * comment, and no mention this checks for lives in one.
   */
  const withoutComments = (body: string) => body.replace(/\/\*[\s\S]*?\*\//g, "")

  const sources = SURFACES.flatMap((surface) => files(join(ROOT, surface))).map(
    (path) => [path.slice(ROOT.length), withoutComments(readFileSync(path, "utf8"))] as const,
  )

  it.each([
    ["a font CDN", /fonts\.(googleapis|gstatic)\.com/],
    ["next/font", /from ["']next\/font/],
  ])("declares no %s", (_what, pattern) => {
    const offenders = sources
      .filter(([path, body]) => pattern.test(body) && !path.includes("tokens.test.ts"))
      .map(([path]) => path)

    expect(offenders).toEqual([])
  })

  /**
   * **One `@font-face`, and it is `Cookie`** (UI-17, answered by the owner 2026-08-14).
   *
   * This used to assert *no* `@font-face` anywhere, and its own docblock said a failure would not
   * necessarily be a bug — that if UI-17 decided to bundle a font, this is what would force
   * `fonts.css`'s opening rule to be rewritten in the same change. That is exactly what happened, so
   * the check narrows rather than disappears: the rule is now *one named family*, not *none*.
   *
   * Keeping it as an allowlist is the point. A second font is a second licence to record and a
   * second download on a page that may not need it, and both are decisions — so the next one fails
   * here and gets asked about, which is what happened to this one.
   */
  it("loads exactly one webfont, and it is the one UI-17 approved", () => {
    const faces = sources.flatMap(([path, body]) =>
      path.includes("tokens.test.ts")
        ? []
        : [...body.matchAll(/@font-face\s*\{[^}]*\}/g)].map((match) => ({ path, block: match[0] })),
    )

    expect(faces).toHaveLength(1)
    expect(faces[0]?.path).toBe("packages/design-tokens/fonts.css")
    expect(faces[0]?.block).toMatch(/font-family:\s*"Cookie"/)
    // **A package specifier, and this assertion used to pin the bug** (defect 154). It required
    // `url("./fonts/…`, which is what shipped a desktop bundle with no font in it: Tailwind v4
    // inlines this file's `@import` before Vite's asset pass, so a path relative to *this* file
    // survives verbatim into `dist/assets/` and points at nothing. Naming the package is what makes
    // both bundlers resolve and emit it, so that is what is pinned.
    expect(faces[0]?.block).toMatch(/url\("@nport\/design-tokens\/fonts\//)
  })
})
