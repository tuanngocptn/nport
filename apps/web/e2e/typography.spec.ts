import { expect, test } from "@playwright/test"

/**
 * Computed `font-weight` for the four utilities UI-20 added: `font-title`, `font-link`,
 * `font-semibold` (redefined to 590) and, on the desktop app's side of the same token sheet,
 * `font-numeric` — covered here only where the site actually uses it (it does not; the desktop's
 * `check:tokens` harness covers that one).
 *
 * A new spec rather than folding into `home.spec.ts` or `coffee.spec.ts`: neither is about type at
 * all, and defects 60–66 are their own cluster the way the coffee pill's were (`coffee.spec.ts`'s own
 * docblock makes the same call for the same reason).
 *
 * **Computed style, not class name, is what's asserted.** `packages/design-tokens/tokens.test.ts`
 * proves the token sheet declares the right numbers; it cannot prove any component's class name still
 * resolves to one, which is exactly how defects 60–66 shipped — `font-display` with no weight
 * utility at all, silently rendering at body 400 where §3 says 600. A test on class names would have
 * passed the whole time this was broken.
 */

test("a section h2 computes to the title weight, 600", async ({ page }) => {
  await page.goto("/")
  // Any of the six qualifies — `hero.tsx`'s h1 and all five section h2s carry `font-title` — this one
  // picks a mid-page section rather than the hero so the hero gets its own assertion below.
  await expect(page.locator("#features h2")).toHaveCSS("font-weight", "600")
})

test("the hero h1 computes to the title weight, 600, not the family token's unweighted default", async ({
  page,
}) => {
  await page.goto("/")
  // The regression itself: the hero carried `font-display` (a font-*family* token) and no weight
  // utility at all, so it rendered at the browser's default 400 for that face rather than the 600 the
  // design specifies for a display heading.
  await expect(page.locator("#top h1")).toHaveCSS("font-weight", "600")
})

test("a navbar link computes to the link weight, 450", async ({ page }) => {
  await page.goto("/")
  const link = page.getByLabel("Main").getByRole("link", { name: "How it works", exact: true })
  await expect(link).toHaveCSS("font-weight", "450")
})

test("a footer link computes to the link weight, 450", async ({ page }) => {
  await page.goto("/")
  const link = page.locator("footer").getByRole("link", { name: "Features", exact: true })
  await expect(link).toHaveCSS("font-weight", "450")
})

test("the nav Download button computes to the semibold weight, 590", async ({ page }) => {
  await page.goto("/")
  // `font-semibold` is redefined by the token sheet to 590, not Tailwind's stock 600 — this is the one
  // utility on the page where that redefinition, rather than a new named utility, is what's on trial.
  // The nav's pill; the footer has a plain Download link too.
  const download = page.locator("header").getByRole("link", { name: "Download", exact: true })
  await expect(download).toHaveCSS("font-weight", "590")
})

test("a footer eyebrow heading computes to the semibold weight, 590", async ({ page }) => {
  await page.goto("/")
  const eyebrow = page.locator("footer").getByRole("heading", { name: "Product", exact: true })
  await expect(eyebrow).toHaveCSS("font-weight", "590")
})

/**
 * The section eyebrows (defect 68, SITE-5).
 *
 * **Presence, not appearance, is the assertion that matters here.** These were missing from the first
 * commit of the site to the day they were added, and nothing caught it: every behavioural spec passed,
 * and the visual baseline matched perfectly — because the baseline had been recorded from the same
 * page that was missing them. A baseline compares against what was, so an element that was never there
 * is the one thing it structurally cannot see. The weight and colour are checked too, but the count is
 * the part that would have failed in 2c.
 */
test("every section the design gives an eyebrow renders one", async ({ page }) => {
  await page.goto("/")

  for (const [section, label] of [
    ["#how", "How it works"],
    ["#features", "Features"],
    ["#compare", "Comparison"],
  ] as const) {
    const eyebrow = page.locator(section).getByText(label, { exact: true })
    await expect(eyebrow, `${section} is missing its "${label}" eyebrow`).toBeVisible()

    // Green, 590, uppercase — `.claude/DESIGN.md` §3 and the site mockup's own declaration. The
    // colour is asserted because an eyebrow set in muted grey is the compare table's column head,
    // which is a different element with a different job.
    await expect(eyebrow).toHaveCSS("font-weight", "590")
    await expect(eyebrow).toHaveCSS("text-transform", "uppercase")
    await expect(eyebrow).toHaveCSS("color", "rgb(48, 209, 88)")
  }
})

/**
 * §10's brand marks (defect 70).
 *
 * The same shape as the eyebrows one section up: these were not wrong, they were absent. The footer
 * had a text wordmark with no logo beside it, text links with no GitHub or npm mark, and no
 * Cloudflare line at all — and `apps/web/public/` held no logo file, though `apps/desktop` has
 * shipped both variants since defect 61. Presence first, again, for the same reason.
 */
test("the footer carries the marks the design gives it", async ({ page, request }) => {
  await page.goto("/")
  const footer = page.locator("footer")

  // Both logo variants ship with a literal `src` — §10 is explicit that a templated one 404s during
  // render — and which shows is a CSS `display` toggle, so both are in the DOM at all times.
  for (const file of ["nport-logo-dark.png", "nport-logo-light.png"]) {
    await expect(footer.locator(`img[src="/${file}"]`)).toHaveCount(1)
    expect((await request.get(`/${file}`)).status(), `/${file} must be served`).toBe(200)
  }

  // Two inline marks: GitHub beside its link, Cloudflare beside its line. The npm link and its mark
  // went when the page stopped offering npm (owner, 2026-12-04).
  await expect(footer.locator("svg")).toHaveCount(2)
  await expect(footer).toContainText("Powered by Cloudflare")

  // The tagline is the design's sentence to the word, not a paraphrase of it.
  await expect(footer).toContainText(
    "Localhost on the public internet, running on Cloudflare's edge.",
  )
})

/**
 * The comparison table's type (defect 92).
 *
 * The design sets **every value in mono at 500** and colours the NPort column green — that colour is
 * the emphasis the section exists for, since the table is the one place the page names a competitor.
 * Both columns rendered in the UI face, white and muted, and the header row was sentence-case 14px
 * where the design gives it the same uppercase eyebrow treatment as every other label on the page.
 *
 * Computed, in the same spirit as the weight assertions above: a class name that resolves to nothing
 * looks identical to one nobody wrote.
 */
test("the comparison table sets its values in mono, with NPort's column in the accent", async ({
  page,
}) => {
  await page.goto("/")

  const nport = page.locator("#compare tbody tr").first().locator("td").first()
  await expect(nport).toHaveCSS("font-weight", "500")
  await expect(nport).toHaveCSS("color", "rgb(48, 209, 88)")
  expect(await nport.evaluate((el) => getComputedStyle(el).fontFamily)).toMatch(/mono/i)

  const header = page.locator("#compare thead th").first()
  await expect(header).toHaveCSS("font-weight", "590")
  await expect(header).toHaveCSS("text-transform", "uppercase")
})

/**
 * The hero headline is two-tone and fluid (defect 94).
 *
 * The design renders the second line at 42% white so "your rules." recedes and the claim above it
 * carries the weight, and sizes the whole thing `clamp(44px, 6.4vw, 76px)` at line-height 1.03. It
 * shipped as one flat colour at 36→60px and 1.25, which is a headline that fills more vertical space
 * and says less.
 *
 * The two spans must differ — asserting a hex would pin the theme rather than the relationship.
 */
test("the hero headline dims its second line", async ({ page }) => {
  await page.goto("/")

  const lines = page.getByRole("heading", { level: 1 }).locator("span")
  await expect(lines).toHaveCount(2)

  const [first, second] = await lines.evaluateAll((spans) =>
    spans.map((span) => getComputedStyle(span).color),
  )
  expect(first).not.toBe(second)
  // The **alpha**, not the colour: this page renders in whichever theme the visitor last chose, and
  // the first version of this assertion pinned the dark value and failed in light. 42% is the design's
  // number; which ink it is applied to is the theme's business.
  expect(second, `the second line is not dimmed: ${second}`).toMatch(/0\.42\)$/)

  const heading = page.getByRole("heading", { level: 1 })
  const size = await heading.evaluate((el) => Number.parseFloat(getComputedStyle(el).fontSize))
  expect(size).toBeGreaterThanOrEqual(44)
  expect(size).toBeLessThanOrEqual(76)
})

/**
 * The bundled font is actually served (defect 154).
 *
 * `packages/design-tokens/tokens.test.ts` pins the `url()`'s *shape*; only a request proves the
 * bundler resolved it and the artifact carries the bytes. The first version of this font shipped a
 * desktop bundle with the rule intact and no file behind it, and every unit check passed — this is
 * the tier ADR-0048 exists for, driving what deploys rather than what compiles.
 *
 * Followed from the stylesheet rather than hardcoded: the emitted name is content-hashed, so a
 * literal here would be a second thing to update and the first to go stale.
 */
test("the Cookie face is served, not just declared", async ({ page, request }) => {
  await page.goto("/")

  const sheets = await page.evaluate(() =>
    [...document.querySelectorAll('link[rel="stylesheet"]')].map(
      (el) => (el as HTMLLinkElement).href,
    ),
  )
  expect(sheets.length).toBeGreaterThan(0)

  const bodies = await Promise.all(sheets.map(async (href) => (await request.get(href)).text()))
  const rule = bodies.join("\n").match(/@font-face\{[^}]*Cookie[^}]*\}/)
  expect(rule, "no @font-face for Cookie in any served stylesheet").not.toBeNull()

  const url = rule?.[0].match(/src:url\(([^)]+)\)/)?.[1]
  expect(url, "the Cookie rule has no src").toBeTruthy()

  const font = await request.get(new URL(url ?? "", sheets[0]).toString())
  expect(font.status(), `the font 404s at ${url}`).toBe(200)
  expect(Number(font.headers()["content-length"] ?? 0)).toBeGreaterThan(1000)
})
