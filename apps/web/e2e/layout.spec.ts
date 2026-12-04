import { expect, test } from "@playwright/test"

/**
 * The page's three containers, against `docs/mockup/site/index.html`'s own numbers (defect 106).
 *
 * A new spec rather than an addition to `typography.spec.ts`, for the reason that file gives about
 * itself: it is about type, and this is about geometry. `visual.spec.ts`'s baselines would catch all
 * three at once — and cannot run, because they are recorded on Linux in CI and CI is refusing jobs
 * for billing (OPS-10). Assertions with numbers in them survive that; a baseline does not.
 *
 * **Widths are asserted as bounding boxes rather than as CSS**, because `max-width` is what the
 * component sets and *width* is what a reader sees. At the 1280px viewport Playwright uses, every one
 * of these containers is narrower than the viewport, so the box is the max-width.
 */

test("the nav is the design's floating capsule, not a full-bleed bar", async ({ page }) => {
  await page.goto("/")
  const nav = page.locator('nav[aria-label="Main"]')

  // Radius 999 is the whole shape claim: a bar cannot have it and a capsule cannot lack it.
  await expect(nav).toHaveCSS("border-radius", "999px")

  // And it shrinks to its content rather than spanning the page — the property that makes it float.
  const box = await nav.boundingBox()
  const viewport = page.viewportSize()
  expect(box).not.toBeNull()
  expect(viewport).not.toBeNull()
  expect(box?.width).toBeLessThan((viewport?.width ?? 0) - 100)
})

/**
 * 1120 for every section but the comparison, which the design narrows to 900. Both are literal
 * numbers in the mockup, and both were wrong: everything rendered at Tailwind's `max-w-5xl` (1024)
 * or `max-w-3xl` (768), so the page was ~9% narrower than drawn throughout.
 *
 * `#faq` is absent from this list and asserted separately below. This note used to say the design
 * specifies no width for it so asserting one would be inventing a number — true about the design,
 * and it left the section on `max-w-3xl`, the very Tailwind step this test exists to catch
 * everywhere else (defect 122). "The design is silent" is a reason to copy the nearest thing it
 * draws, not a reason to take a framework default.
 */
for (const [selector, width] of [
  ["#top", 1120],
  ["#how", 1120],
  ["#features", 1120],
  ["#compare", 900],
  ["#cta", 1120],
] as const) {
  test(`${selector} is the design's ${width}px`, async ({ page }) => {
    await page.goto("/")
    const box = await page.locator(selector).boundingBox()
    expect(box?.width).toBe(width)
  })
}

/**
 * The FAQ takes the comparison's container, and is asserted **against `#compare` rather than against
 * 900** (defect 122).
 *
 * The design draws no FAQ, so 900 is not its number for this section — it is the number of the
 * nearest section the design *does* draw, a bordered card of rows in a container narrower than the
 * page. Writing the literal here would claim the mockup specifies a width it never mentions, which
 * is the kind of quiet promotion `typography.spec.ts` avoids by keeping this section out of its
 * eyebrow list. Comparing the two boxes says the real rule: whatever `#compare` is, this matches it.
 */
test("#faq shares the comparison's container, since the design gives it none of its own", async ({
  page,
}) => {
  await page.goto("/")
  const faq = await page.locator("#faq").boundingBox()
  const compare = await page.locator("#compare").boundingBox()
  expect(faq?.width).toBe(compare?.width)
  expect(faq?.x).toBe(compare?.x)
})

/**
 * The page's vertical rhythm (defect 107).
 *
 * `sectionPad` is `104px 24px 0` above 760px wide and `72px 20px 0` below it; the hero is a literal
 * `52px 24px 0`. Ours were `py-16` and `pt-20 pb-16` — 64 and 80, **neither of which is on §4's
 * spacing scale at all** (4, 8, 12, 16, 20, 24, 32, 40, 52, 72, 104). Tailwind's `py-16` is a round
 * number in `rem`, not a number from this design.
 *
 * Zero bottom padding is the load-bearing half: the design separates sections with the *next* one's
 * top padding, so `py-16` on both sides made every gap 128px where the design gives 104.
 */
for (const [selector, top] of [
  ["#top", "52px"],
  ["#how", "104px"],
  ["#features", "104px"],
  ["#compare", "104px"],
  ["#cta", "104px"],
] as const) {
  test(`${selector} takes the design's ${top} of top padding and none below`, async ({ page }) => {
    await page.goto("/")
    await expect(page.locator(selector)).toHaveCSS("padding-top", top)
    await expect(page.locator(selector)).toHaveCSS("padding-bottom", "0px")
  })
}

test("the footer sits 96px below the page and pads 52px under itself", async ({ page }) => {
  await page.goto("/")
  await expect(page.locator("footer")).toHaveCSS("margin-top", "96px")
  await expect(page.locator("footer")).toHaveCSS("padding-bottom", "52px")
})

/**
 * The two card grids reflow on their own, as the design does (defect 108).
 *
 * `#how` is `repeat(auto-fit, minmax(280px, 1fr))` at gap 16 and `#features` was the design's
 * `minmax(248px, 1fr)` at gap **14** (300px now, for three across: `features.tsx`). Ours were `sm:grid-cols-3` and `sm:grid-cols-2 lg:grid-cols-3` at gap 16 — fixed
 * counts switched at Tailwind's breakpoints, which is a different mechanism from the design's, not
 * merely different numbers. At 640px the old rule put three cards in a row the design would have
 * given two, each ~189px against a stated 280px minimum.
 *
 * Asserted by **counting the tracks at two widths**, because the count is the whole point: a fixed
 * grid gives the same number everywhere its breakpoint says, and a fluid one does not.
 */
test("the how-it-works grid reflows by width, not by breakpoint", async ({ page }) => {
  await page.setViewportSize({ width: 1280, height: 720 })
  await page.goto("/")
  // By name, not by `#how ol`: the section holds a second list — the request-path diagram the
  // 2026-08-18 re-export moved up into it (SITE-8) — and a bare tag selector matched both.
  const steps = page.getByRole("list", { name: "Getting a tunnel, in three steps" })
  const tracks = async () =>
    steps.evaluate((el) => getComputedStyle(el).gridTemplateColumns.split(" ").length)

  await expect(steps).toHaveCSS("column-gap", "16px")
  expect(await tracks()).toBe(3)

  await page.setViewportSize({ width: 900, height: 720 })
  expect(await tracks()).toBe(2)
})

test("the features grid reflows three across at its 14px gap", async ({ page }) => {
  await page.setViewportSize({ width: 1280, height: 720 })
  await page.goto("/")
  await expect(page.locator("#features ul")).toHaveCSS("column-gap", "14px")

  // Three, not the design's four: six cards as two full rows (`features.tsx` has why). Still fluid —
  // two at 900px — which is the property defect 108 was about.
  const tracks = () =>
    page
      .locator("#features ul")
      .evaluate((el) => getComputedStyle(el).gridTemplateColumns.split(" ").length)
  expect(await tracks()).toBe(3)

  await page.setViewportSize({ width: 900, height: 720 })
  expect(await tracks()).toBe(2)
})

/**
 * The two cards' interiors (defect 109).
 *
 * The design specifies these to the half-pixel — a step card is 24px of padding around a 12px column
 * gap with its title at `590 16px/1.25` and `-.02em`; a feature card is 20px around 9px with its
 * title at `590 14.5px/1.3` and `-.015em`. Ours used `p-5`, `mt-3`/`mt-1` and `text-sm
 * leading-relaxed`: Tailwind's nearest utility in every case, which is a different scale.
 *
 * Line heights are asserted in **pixels**, because that is what `getComputedStyle` returns for a
 * unitless multiplier — 16 × 1.25 = 20, 13.5 × 1.6 = 21.6. Asserting the ratio would mean asserting
 * the string this browser happens to print.
 */
test("a step card is the design's box, gap and title", async ({ page }) => {
  await page.goto("/")
  const card = page.locator("#how li").first()
  await expect(card).toHaveCSS("padding", "24px")
  await expect(card).toHaveCSS("gap", "12px")

  const title = page.locator("#how h3").first()
  await expect(title).toHaveCSS("font-size", "16px")
  await expect(title).toHaveCSS("line-height", "20px")
  await expect(title).toHaveCSS("letter-spacing", "-0.32px")

  await expect(page.locator("#how li p").first()).toHaveCSS("font-size", "13.5px")
})

test("a feature card is the design's box, gap and title", async ({ page }) => {
  await page.goto("/")
  const card = page.locator("#features li").first()
  await expect(card).toHaveCSS("padding", "20px")
  await expect(card).toHaveCSS("gap", "9px")
  // §4's state duration, which the mockup gives this card's lift and background.
  await expect(card).toHaveCSS("transition-duration", "0.22s")

  const title = page.locator("#features h3").first()
  await expect(title).toHaveCSS("font-size", "14.5px")
  await expect(title).toHaveCSS("letter-spacing", "-0.2175px")

  await expect(page.locator("#features li p").first()).toHaveCSS("font-size", "13px")
})

/**
 * The comparison table's column proportions (defect 111).
 *
 * `cmpCols` is `1.6fr 1fr 1fr`, narrowing to `1.4fr .8fr .8fr` below 560px. An auto-sized table
 * sizes by *content* instead, so the columns moved whenever a string did — "Free tier, limited" was
 * setting the ngrok column's width.
 *
 * Asserted as a **ratio of the row's total**, not in pixels: the point is the proportion, and the
 * table's absolute width is already covered by `#compare`'s own 900px assertion above.
 */
for (const [width, expected] of [
  [1280, [44.44, 27.78, 27.78]],
  [500, [46.67, 26.67, 26.67]],
] as const) {
  test(`the comparison columns keep the design's ratio at ${width}px`, async ({ page }) => {
    await page.setViewportSize({ width, height: 900 })
    await page.goto("/")
    const shares = await page.evaluate(() => {
      const cells = [...document.querySelectorAll("#compare tbody tr:first-child > *")]
      const total = cells.reduce((sum, c) => sum + c.getBoundingClientRect().width, 0)
      return cells.map((c) => (c.getBoundingClientRect().width / total) * 100)
    })
    for (const [i, want] of expected.entries()) {
      expect(shares[i] ?? 0).toBeCloseTo(want, 0)
    }
  })
}

/** 13.5 × 1.4. It inherited `text-sm`'s absolute 20px, which is not a ratio of anything. */
test("comparison cells take the design's 1.4 line height", async ({ page }) => {
  await page.goto("/")
  await expect(page.locator("#compare tbody th").first()).toHaveCSS("line-height", "18.9px")
})

/**
 * The backdrop is bounded to the top of the document, not pinned to the viewport.
 *
 * It shipped `position: fixed; inset: 0`, so the blooms followed the reader down the page and sat
 * behind the comparison table and the footer forever. The design gives them `height:1180px` from the
 * document origin. Asserted by scrolling past that and checking the layer has left the viewport —
 * the behaviour, rather than the two CSS properties that produce it.
 */
test("the backdrop scrolls away rather than following the viewport", async ({ page }) => {
  await page.goto("/")
  const backdrop = page.locator(".np-backdrop")
  await expect(backdrop).toHaveCSS("position", "absolute")

  await page.evaluate(() => window.scrollTo(0, 2200))
  const top = await backdrop.evaluate((el) => el.getBoundingClientRect().bottom)
  expect(top).toBeLessThan(0)
})

/** The sticky nav must survive all of it — §7's warning, and what defect 95 asserted both ways. */
test("the nav is still sticky at the top of the viewport after scrolling", async ({ page }) => {
  await page.goto("/")
  await page.evaluate(() => window.scrollTo(0, 2200))
  const box = await page.locator('nav[aria-label="Main"]').boundingBox()
  expect(box?.y).toBeLessThan(60)
})

/**
 * The nav's own breakpoint, which is the design's 760 and not Tailwind's `sm` (defect 124).
 *
 * **The mockup has no `@media` rule anywhere.** Its responsive behaviour is JavaScript —
 * `const w = this.state.w, sm = w < 760, xs = w < 560` — and the values fall out of that: `navLinks`,
 * `footerCols`, `cmpCols`, `sectionPad`, `ctaPad`. Three of those were transcribed by earlier defects
 * because the sections they belong to were being rebuilt anyway; `navLinks` was not, so the bar used
 * `sm:` (640) and showed every link between 640 and 760 that the design hides.
 *
 * Both sides are asserted, one pixel apart. A single-sided check passes on a bar that is always
 * hidden or always shown, which is the state this was in.
 */
for (const [width, visible] of [
  [759, false],
  [761, true],
] as const) {
  test(`at ${width}px the nav links are ${visible ? "shown" : "hidden"}`, async ({ page }) => {
    await page.setViewportSize({ width, height: 800 })
    await page.goto("/")
    const links = page.getByRole("navigation", { name: "Main" }).getByRole("link", { name: "Docs" })
    if (visible) await expect(links).toBeVisible()
    else await expect(links).toBeHidden()
  })
}

/**
 * The ask survives every width, because the design never drops it.
 *
 * This pill was `hidden … sm:flex` on the argument that at 375px it and Download do not both fit.
 * They do not — and the design's answer is `flex-wrap:wrap` on the capsule, so the bar becomes two
 * lines rather than losing the one element §8 calls the ask. 375 is asserted because it is the
 * narrowest phone anyone still carries, and it is the width the old comment named.
 */
test("the coffee pill is in the bar at 375px, where the design keeps it", async ({ page }) => {
  await page.setViewportSize({ width: 375, height: 800 })
  await page.goto("/")
  const bar = page.getByRole("navigation", { name: "Main" })
  await expect(bar.getByRole("link", { name: /Buy me a coffee/i })).toBeVisible()
  await expect(bar.getByRole("link", { name: "Download" })).toBeVisible()
  // Two lines, not one — which is what makes keeping both possible rather than a wish.
  const box = await bar.boundingBox()
  expect(box?.height).toBeGreaterThan(60)
})

/**
 * A decoration must not set the page's scroll height (defect 125).
 *
 * An absolutely positioned box is out of flow but still contributes to its containing block's
 * *scrollable* overflow, so the 1180px backdrop made every page at least 1180px of scroll. Invisible
 * on the marketing page, whose content is three times taller, and obvious on `/errors/<slug>`: the
 * content ended at 712px and the page scrolled to 1180 — 468px of nothing under the page every error
 * message in the product links to.
 *
 * Asserted on the **shortest** page in the site, because that is the only place the bug is visible;
 * `/` would pass with the backdrop unbounded. The fix is `overflow: clip` on the body, which clips
 * without becoming a scroll container — `hidden` would, and §7 says that breaks the sticky nav, which
 * the test above still covers.
 */
test("a short page does not scroll past its own content", async ({ page }) => {
  await page.setViewportSize({ width: 1280, height: 900 })
  await page.goto("/errors/subdomain-in-use")

  const { scrollHeight, contentBottom } = await page.evaluate(() => {
    const footer = document.querySelector("footer")
    const last = footer ?? document.querySelector("main")
    return {
      scrollHeight: document.documentElement.scrollHeight,
      contentBottom: Math.round((last?.getBoundingClientRect().bottom ?? 0) + window.scrollY),
    }
  })
  // A little slack for the body's own bottom padding; 468px of empty backdrop is not slack.
  expect(scrollHeight - contentBottom).toBeLessThan(80)
})

/**
 * The 33 error pages and their index carry the site's chrome (defect 126).
 *
 * This is the surface every error message in the product points at — for the seven codes
 * `apps/cli` does not translate, the URL *is* the whole remedy — and it had no navbar and no
 * footer, so the only way onward was back to the index. `docs/mockup` designs neither this surface
 * nor `/docs`; the authority is what the site already does with an undesigned page, and `/docs`
 * composes both.
 */
for (const path of ["/errors", "/errors/subdomain-in-use"]) {
  test(`${path} has the navbar and footer every other page has`, async ({ page }) => {
    await page.goto(path)
    await expect(page.getByRole("navigation", { name: "Main" })).toBeVisible()
    await expect(page.locator("footer")).toBeVisible()
  })
}

/**
 * The footer's three link groups are three columns, not one (defect 150).
 *
 * The grid was always right — `1.5fr 1fr 1fr 1.3fr`, measured — and had **two** children to put in
 * it: the brand block, and a `<nav>` wrapping all three groups. So the brand took column 1, the
 * three groups stacked inside column 2 at 198px, and columns 3 and 4 rendered empty on every page
 * of the site. `display: contents` on the nav promotes the groups to grid items while keeping the
 * landmark.
 *
 * **Asserted by position rather than by CSS.** `grid-template-columns` was correct throughout and
 * told you nothing; where the boxes actually land is the only thing that would have caught this.
 * The design's other two widths come with it — `footerCols` is `1fr` below 560 and `repeat(2,1fr)`
 * below 760 (SITE-24 measured the exact breakpoints).
 */
test("the footer's link groups sit in their own columns, and stack on a phone", async ({
  page,
}) => {
  const groups = page.locator("footer nav > div")

  await page.setViewportSize({ width: 1280, height: 900 })
  await page.goto("/")
  const wide = await groups.evaluateAll((els) => els.map((el) => el.getBoundingClientRect()))
  expect(wide).toHaveLength(3)
  // One row: one distinct top, and lefts already in ascending order.
  expect(new Set(wide.map((box) => Math.round(box.y))).size).toBe(1)
  const lefts = wide.map((box) => box.x)
  expect([...lefts].sort((a, b) => a - b)).toEqual(lefts)

  await page.setViewportSize({ width: 390, height: 900 })
  const narrow = await groups.evaluateAll((els) => els.map((el) => el.getBoundingClientRect()))
  // One column: one distinct left, and tops already in ascending order.
  expect(new Set(narrow.map((box) => Math.round(box.x))).size).toBe(1)
  const tops = narrow.map((box) => box.y)
  expect([...tops].sort((a, b) => a - b)).toEqual(tops)
})

/**
 * **A person can scroll the page** (defect 182).
 *
 * `body { overflow: clip }` propagates to the viewport, and a viewport that clips has no user
 * scrolling mechanism — the whole site was unscrollable by wheel and by keyboard on every page, in
 * production, for as long as that rule existed.
 *
 * **Nothing here caught it, and the reason is the point of this test.** Every other check drives the
 * page programmatically: `page.screenshot({fullPage:true})` renders the whole document without
 * scrolling it, the visual baselines compare those screenshots, and `window.scrollTo()` still moves
 * the offset even when the viewport clips. The one thing no assertion did was scroll the page the way
 * a reader does, so `wheel` and `PageDown` are the assertion rather than `scrollTo`.
 */
test("the page scrolls by wheel and by keyboard, as a reader would", async ({ page }) => {
  await page.goto("/")
  await page.mouse.move(640, 400)

  await page.mouse.wheel(0, 700)
  await expect.poll(() => page.evaluate(() => window.scrollY)).toBeGreaterThan(0)
  const afterWheel = await page.evaluate(() => window.scrollY)

  await page.keyboard.press("PageDown")
  await expect.poll(() => page.evaluate(() => window.scrollY)).toBeGreaterThan(afterWheel)
})

/**
 * **The backdrop is clipped by the page, not by the viewport** (defects 125 and 182).
 *
 * The design's decoration is 1180px tall and `/errors/<slug>` is shorter than that, so an unclipped
 * backdrop leaves a screenful of nothing under the one page every error message in the product links
 * to. The clip lives on `.np-page` — the design's own `position:relative` wrapper, which is the
 * backdrop's containing block — because on `body` it would take the viewport's scrolling with it.
 */
test("a short page ends where its content ends", async ({ page }) => {
  await page.goto("/errors/subdomain-in-use")

  const { docHeight, contentBottom } = await page.evaluate(() => {
    const last = document.querySelector("footer") ?? document.body.lastElementChild
    if (!last) throw new Error("no footer and no last child to measure against")
    return {
      docHeight: document.documentElement.scrollHeight,
      contentBottom: Math.round(last.getBoundingClientRect().bottom + window.scrollY),
    }
  })

  // A hairline of rounding is fine; a screenful of backdrop is not.
  expect(docHeight - contentBottom).toBeLessThanOrEqual(24)
})

/**
 * The clip must be `clip` and must be on the wrapper — the two halves that make the two tests above
 * pass at the same time. `hidden` would make `.np-page` a scroll container and break the sticky nav
 * (§7, defect 95); anything on `body` would propagate to the viewport (defect 182).
 */
test("the clip is on the page wrapper and body does not clip", async ({ page }) => {
  await page.goto("/")

  const overflow = await page.evaluate(() => ({
    body: getComputedStyle(document.body).overflow,
    page: getComputedStyle(document.querySelector(".np-page") as Element).overflow,
  }))

  expect(overflow.page).toBe("clip")
  expect(overflow.body).not.toContain("clip")
  expect(overflow.body).not.toContain("hidden")
})
