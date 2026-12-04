import { expect, test } from "@playwright/test"

import { LINKS } from "../src/content/site"

/**
 * The Buy Me a Coffee pill and CTA, and the Download button's accent gradient — all landed together
 * (defect 65 and 66) and all only observable in a browser, which is why this is its own spec rather
 * than folded into `home.spec.ts`: that file is about section order and withheld copy, and none of
 * these assertions are about either.
 *
 * The nav pill did not exist before this change — `sections/navbar.tsx`'s own docblock claimed the
 * mockup's nav was reproduced "minus nothing" while missing it — so what matters here is not just
 * that the link is correct but that it is *findable at all*, and that it disappears at exactly the
 * breakpoint the component hides it at (a deliberate decision, per the component's own comment, not
 * an oversight to be re-litigated by a future viewport change).
 */

// Three "Buy me a coffee" links exist on the page — nav, #cta and the footer — so every locator
// below is scoped to one container rather than matched by accessible name alone. That scoping also matters for
// the hidden/visible test: `getByRole` reads the accessibility tree, which excludes a `display:none`
// element entirely, so a role-based locator for the nav pill would silently resolve to the *other*
// link the moment the nav one is hidden. A plain DOM locator sees it either way.
function navPill(page: import("@playwright/test").Page) {
  return page.getByLabel("Main").locator("a", { hasText: "Buy me a coffee" })
}

function downloadCta(page: import("@playwright/test").Page) {
  return page.locator("#cta").locator("a", { hasText: "Buy me a coffee" })
}

function footerPill(page: import("@playwright/test").Page) {
  return page.locator("footer").locator("a", { hasText: "Buy me a coffee" })
}

test("the nav coffee pill points at LINKS.coffee and opens safely in a new tab", async ({
  page,
}) => {
  await page.goto("/")
  const pill = navPill(page)

  // rule 10: every external link gets target="_blank" and a rel carrying both keywords.
  await expect(pill).toHaveAttribute("href", LINKS.coffee)
  await expect(pill).toHaveAttribute("target", "_blank")
  const rel = await pill.getAttribute("rel")
  expect(rel).toContain("noopener")
  expect(rel).toContain("noreferrer")
})

/**
 * **The pill's visibility by width is asserted in `e2e/layout.spec.ts`, and the assertion is the
 * opposite of the one that used to be here** (defect 124).
 *
 * This file held a test that the pill is *hidden* at 375px, pinning "the breakpoint as a decision
 * rather than leaving it to whatever Tailwind's default happens to be" — and the decision it pinned
 * was not the design's. The mockup keeps this pill at every width and wraps the capsule instead;
 * dropping it drops the one element §8 calls the ask.
 *
 * Not re-added here in the other direction, because that would put the same claim in two files, and
 * two specs disagreeing about one element is exactly what left the suite red for a day (defect 123).
 * Responsive geometry lives in `layout.spec.ts`; this file is about where the coffee links point and
 * how they are set.
 */

test("the download-section coffee CTA points at LINKS.coffee and opens safely in a new tab", async ({
  page,
}) => {
  await page.goto("/")
  const cta = downloadCta(page)

  await expect(cta).toHaveAttribute("href", LINKS.coffee)
  await expect(cta).toHaveAttribute("target", "_blank")
  const rel = await cta.getAttribute("rel")
  expect(rel).toContain("noopener")
  expect(rel).toContain("noreferrer")
})

test("the footer's Support column carries the ask and the reason for it", async ({ page }) => {
  await page.goto("/")
  const pill = footerPill(page)

  await expect(pill).toHaveAttribute("href", LINKS.coffee)
  await expect(pill).toHaveAttribute("target", "_blank")
  const rel = await pill.getAttribute("rel")
  expect(rel).toContain("noopener")
  expect(rel).toContain("noreferrer")

  // §8: never sell the cap as a plan — state the reason with the ask. The sentence is as
  // load-bearing as the button, and a footer that asks for money without it is the thing the rule
  // exists to prevent.
  await expect(page.locator("footer")).toContainText("No paid tier. Coffees cover the server bill.")
})

test("all three coffee cup images declare width and height, and the asset resolves", async ({
  page,
  request,
}) => {
  await page.goto("/", { waitUntil: "domcontentloaded" })

  // rule 10: every image gets explicit width/height. `apps/web/public/` is brand new — this is its
  // first asset — so the interesting claim is not the markup but that the file the markup points at
  // is actually served, rather than 404ing the way the errors pages did behind a fine-looking build
  // (docs/TESTING.md § Frontend e2e).
  // Three, not two: the mockup draws the pill in the nav, the download CTA *and* the footer, and
  // the third was missed the first time round. The count is asserted so dropping one is a failure
  // rather than something a reader has to notice.
  const images = page.locator('img[src="/buy-me-a-coffee.png"]')
  await expect(images).toHaveCount(3)
  for (let i = 0; i < 3; i += 1) {
    const image = images.nth(i)
    await expect(image).toHaveAttribute("width", /^\d+$/)
    await expect(image).toHaveAttribute("height", /^\d+$/)
  }

  const response = await request.get("/buy-me-a-coffee.png")
  expect(response.status()).toBe(200)
})

test("the nav Download button carries the accent gradient, not a flat fill, with white ink", async ({
  page,
}) => {
  await page.goto("/")
  // This is the regression that shipped: `bg-green` + `text-black` on a button the mockup paints
  // `linear-gradient(180deg,#3ADB63,#28B84C)` with white text. Asserting the computed style rather
  // than the class name is what would have caught it — the class changed, the token behind it could
  // still be wrong.
  // The nav's pill; the footer has a plain Download link too.
  const download = page.locator("header").getByRole("link", { name: "Download", exact: true })

  await expect(download).toHaveCSS("color", "rgb(255, 255, 255)")
  const backgroundImage = await download.evaluate(
    (element) => getComputedStyle(element).backgroundImage,
  )
  expect(backgroundImage).not.toBe("none")
  expect(backgroundImage).toContain("gradient")
})
