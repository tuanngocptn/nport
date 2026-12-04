import { expect, test } from "@playwright/test"

/**
 * The marketing page: the sections, their order, and the copy that must not appear.
 *
 * The order is `apps/web/CLAUDE.md` rule 1 and is carried from v2 because it converts. Asserting it in a
 * browser rather than by reading `page.tsx` is the difference between "the JSX lists them in this order"
 * and "the document does" — the two diverge the moment a section becomes conditional.
 */

// `#download` is deliberately absent: SITE-8 moved that anchor into the hero, so it sits *above*
// `#how` and is not one of the ordered sections. `the navbar's anchors reach the sections they name`
// is what covers it — and covers it better, because what matters about that anchor is where it lands.
const SECTIONS = ["how", "features", "compare", "cta", "faq"]

test("every section is present, in the order rule 1 fixes", async ({ page }) => {
  await page.goto("/")

  const found = await page.evaluate((ids) => {
    const positions = ids
      .map((id) => {
        const element = document.getElementById(id)
        return element ? { id, top: element.getBoundingClientRect().top + window.scrollY } : null
      })
      .filter((entry): entry is { id: string; top: number } => entry !== null)
    return positions.sort((a, b) => a.top - b.top).map((entry) => entry.id)
  }, SECTIONS)

  expect(found).toEqual(SECTIONS)
})

test("the navbar's anchors reach the sections they name", async ({ page }) => {
  await page.goto("/")

  // Scoped to the nav's `aria-label`: the footer links to the same sections, so an unscoped locator is
  // ambiguous — which is Playwright telling us the labels are duplicated on purpose, not a bug.
  const nav = page.getByLabel("Main")

  for (const [name, id] of [
    ["How it works", "how"],
    ["Features", "features"],
    ["vs ngrok", "compare"],
    // The green pill, and the reason it is in this list: `#download` used to be the closing section,
    // so the one control on the page whose whole job is "get the thing" scrolled a reader past every
    // other section to reach the bottom. SITE-8 moved the anchor into the hero, where the design has
    // always drawn it.
    ["Download", "download"],
  ] as const) {
    await nav.getByRole("link", { name, exact: true }).click()
    await expect(page).toHaveURL(new RegExp(`#${id}$`))
    await expect(page.locator(`#${id}`)).toBeInViewport()
  }

  // **Above `#how`, not below `#compare`** — position is the whole of the change, and `toBeInViewport`
  // above would pass just as happily with the anchor back on the closing section.
  const [download, how] = await Promise.all([
    page.locator("#download").boundingBox(),
    page.locator("#how").boundingBox(),
  ])
  expect(download?.y, "#download is not in the hero").toBeLessThan(how?.y ?? 0)
})

test("no withheld claim reaches the page", async ({ page }) => {
  await page.goto("/")
  const text = (await page.locator("body").textContent()) ?? ""

  // The four features and one comparison row `src/content/site.ts` holds back, plus the third step the
  // design specifies. `site.test.ts` asserts the data; this asserts the rendered document, which is what
  // a reader and a crawler see. Both are worth having: the filter could be right and the component could
  // hardcode the design's copy anyway.
  for (const claim of [
    "Replay any request",
    "Live request inspector",
    "Menu bar control",
    "Presets and history",
    "Watch the traffic",
  ]) {
    expect(text, claim).not.toContain(claim)
  }
})

test("the FAQ answers are in the HTML whether or not they are open", async ({ page }) => {
  await page.goto("/")

  // `<details>` keeps its content in the document when closed, which is what makes the `FAQPage` markup
  // honest — a crawler and a screen reader both find the answer. A client-side accordion would not.
  const answer = page.getByText(/no signup, no API key and no dashboard/i)
  await expect(answer).toBeAttached()

  const question = page.getByRole("heading", { name: "Do I need an account?", exact: true })
  await question.click()
  await expect(answer).toBeVisible()
})

/**
 * `#download` offers every platform: the visitor's as the primary link, the other two as buttons that
 * switch to theirs, both builds named, and that platform's CLI command. Walked through all three, so a
 * platform whose links or command went missing fails here rather than for the visitors on it.
 */
test("the downloads switch between all three platforms, two builds and a CLI command each", async ({
  page,
}) => {
  await page.goto("/")
  const download = page.locator("#download")
  const { PLATFORMS, downloadUrl } = await import("../src/content/site")

  for (const platform of PLATFORMS) {
    const other = download.getByRole("button", { name: platform.os, exact: true })
    if (await other.count()) await other.click()

    const primary = download.getByRole("link", { name: `Download for ${platform.os}` })
    await expect(primary).toBeVisible()
    const href = await primary.getAttribute("href")
    expect(platform.builds.map((b) => downloadUrl(b.target))).toContain(href)
    for (const build of platform.builds) {
      await expect(download.getByRole("link", { name: build.label, exact: true })).toHaveAttribute(
        "href",
        downloadUrl(build.target),
      )
    }
    await expect(download.getByRole("button", { name: platform.cli })).toBeVisible()
  }
  // The page offers no npm path (owner, 2026-12-04).
  await expect(page.locator("body")).not.toContainText("npx")
})

/**
 * The download CTA is a card, and the supporter block sits inside it (defect 89).
 *
 * `docs/mockup/site/index.html` line 161 wraps the whole section in a 24px glass panel — logo, heading, copy,
 * buttons, and the 20px supporter card *nested* within it. The section shipped as bare text on the
 * page background with the supporter card as a sibling below.
 *
 * **Presence and containment, which is what a screenshot baseline cannot hold** — a baseline recorded
 * from the page without the card agrees with itself forever (the lesson of defect 68).
 */
test("the download CTA is a card, with the supporter block nested inside it", async ({ page }) => {
  await page.goto("/")

  const cta = page.locator("#cta > div").first()
  await expect(cta).toBeVisible()
  await expect(cta).toHaveCSS("border-radius", "24px")
  // §2's panel recipe, which had no consumer in either app until this card.
  await expect(cta).toHaveCSS("backdrop-filter", "blur(50px) saturate(1.8)")

  const supporter = cta.getByRole("heading", { name: /no paid tier/i })
  await expect(supporter, "the supporter card is not inside the CTA card").toBeVisible()
})

/**
 * The install command is a copy button (defect 90).
 *
 * `docs/mockup/site/index.html` line 75 draws it as a `<button>` with a `Copy` chip; both places the site
 * shows a command rendered a bare `<pre>`, so the design's one interaction was to select text by
 * hand. Asserted by **clicking it and reading the clipboard**, because a button that looks right and
 * copies nothing is the failure worth catching — and the `$` must not come with it.
 */
test("the hero command copies itself, without the shell prompt", async ({ page, context }) => {
  await context.grantPermissions(["clipboard-read", "clipboard-write"])
  await page.goto("/")

  // Linux, whatever the runner is, so the command is known: `sudo apt install nport`.
  const download = page.locator("#download")
  const linux = download.getByRole("button", { name: "Linux", exact: true })
  if (await linux.count()) await linux.click()
  const copy = download.getByRole("button", { name: /apt install nport/ })
  await expect(copy).toBeVisible()
  await copy.click()

  await expect(copy.getByText("Copied")).toBeVisible()
  const clipboard = await page.evaluate(() => navigator.clipboard.readText())
  expect(clipboard).toBe("sudo apt install nport")
})

/**
 * The request path, drawn (defect 91) — **once, inside `#how`** (SITE-8, defect 204).
 *
 * The design's four-hop diagram is the only one on the page and the one element that answers "where
 * does my traffic go" without prose. The section that used to hold it rendered a sentence instead,
 * which is what defect 91 was; the 2026-08-18 re-export then moved it up into `#how`, and for a while
 * the page drew **both** — hop three reading *Cloudflare Tunnel* in the old copy and *Relay node* in
 * the new one. Two diagrams disagreeing about the data plane is worse than the sentence was.
 *
 * So this asserts three things at once, and the count is the load-bearing one:
 *
 *   1. **Exactly one such list exists.** `toHaveCount(1)` on the list itself is what fails if a second
 *      copy is ever reintroduced — the old assertion scoped straight to the hops and would have passed
 *      with any number of duplicate diagrams on the page, which is precisely how this shipped.
 *   2. The hops are right — *Cloudflare Tunnel*. REL-3 had replaced it with a relay and this said
 *      *Relay node*; ADR-0077 removed the relay, so the connector is the data plane again.
 *   3. They are in order. A diagram whose hops are right and whose sequence is wrong describes a
 *      different product.
 */
test("the request path is drawn once, in order", async ({ page }) => {
  await page.goto("/")

  // Scoped by the list's own label: three other lists on this page mention Cloudflare, and the
  // first version of this assertion matched six items rather than four.
  const chain = page.getByRole("list", { name: "How a request reaches your machine" })
  await expect(chain, "the request-path diagram is drawn more than once").toHaveCount(1)

  const hops = chain.getByRole("listitem")
  await expect(hops).toHaveCount(4)
  for (const [index, label] of [
    "Internet",
    "Cloudflare Edge",
    "Cloudflare Tunnel",
    "Your machine",
  ].entries()) {
    await expect(hops.nth(index)).toContainText(label)
  }
})

/**
 * The backdrop, and the sticky nav it must not break (defect 95).
 *
 * §7's rule is the reason this layer exists rather than a `body` background: *"putting
 * `overflow-x:hidden` on the page root makes it a scroll container and breaks `position:sticky` in
 * the nav."* So the assertion is both halves — the layer is there **and** the nav still sticks after
 * scrolling, which is the regression the rule warns about.
 */
test("the backdrop is its own layer, and the nav still sticks", async ({ page }) => {
  await page.goto("/")

  const backdrop = page.locator(".np-backdrop")
  await expect(backdrop).toBeAttached()
  // **`absolute`, and this said `fixed` for a day while the CSS said otherwise** (defect 123). The
  // backdrop was viewport-pinned when this spec was written; SITE-16 anchored it to the document at
  // the design's 1180px and added the behavioural half in `layout.spec.ts` — "the backdrop scrolls
  // away rather than following the viewport" — without coming back for the value here. The two
  // specs then asserted opposite things about one element, and the suite was red from that commit
  // on with nobody able to see it: CI refuses every job (OPS-10) and this tier is slow enough by
  // hand that nothing ran it. A stale assertion is not a harmless leftover — it is a second, wrong
  // authority sitting next to the right one.
  await expect(backdrop).toHaveCSS("position", "absolute")
  // Behind everything and untouchable: it is a surface, not content.
  await expect(backdrop).toHaveCSS("z-index", "-1")
  await expect(backdrop).toHaveCSS("pointer-events", "none")

  await page.evaluate(() => window.scrollTo(0, 1200))
  const nav = page.locator("header").first()
  const box = await nav.boundingBox()
  expect(box?.y, "the nav did not stay at the top after scrolling").toBeLessThan(2)
})
