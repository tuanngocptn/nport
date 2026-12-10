import { ERROR_CODES } from "@nport/contract"
import { expect, test } from "@playwright/test"

import { DOC_PAGES } from "../src/content/docs"

/**
 * The SEO surface, asserted against what the Worker actually serves.
 *
 * `src/lib/seo.test.ts` already asserts the *builders* — that `featureList` is derived, that no version
 * is hardcoded, that each page gets its own canonical. What no unit test can say is whether any of it
 * reaches the response: a JSON-LD block is emitted by a component, a canonical by Next's metadata layer,
 * and `sitemap.xml` by a route handler that only exists once built. Three different mechanisms, all of
 * which can be correct in isolation and absent from the page.
 */

const REQUIRED_BLOCKS = ["WebSite", "SoftwareApplication", "HowTo", "FAQPage"]

async function jsonLd(page: import("@playwright/test").Page) {
  const raw = await page.locator('script[type="application/ld+json"]').allTextContents()
  return raw.map((text) => JSON.parse(text) as Record<string, unknown>)
}

test("the home page serves all four JSON-LD blocks, and they parse", async ({ page }) => {
  await page.goto("/")
  // `JSON.parse` is the assertion as much as the count is: a block that a crawler cannot parse is a block
  // that is not there, and the escaping in `serializeJsonLd` is exactly the kind of thing that breaks it.
  const blocks = await jsonLd(page)
  expect(blocks.map((block) => block["@type"])).toEqual(REQUIRED_BLOCKS)
})

test("the FAQ questions in the markup are the questions on the page", async ({ page }) => {
  await page.goto("/")

  const faq = (await jsonLd(page)).find((block) => block["@type"] === "FAQPage")
  // Asserted rather than optional-chained: if the block is missing, the failure should say so, not throw
  // a TypeError from `.map` several lines later.
  expect(faq, "no FAQPage block on the page").toBeDefined()

  // Cast after the assertion rather than chaining through `?.`: the shape is this block's contract, and
  // `expect` above is what establishes it is there.
  const questions = (faq as { mainEntity: Array<{ name: string }> }).mainEntity
  const marked = questions.map((entry) => entry.name)
  expect(marked.length).toBeGreaterThan(0)

  // Google requires `FAQPage` content be visible on the page carrying it, and v2 shipped five questions
  // that were nowhere on it. This is the only check that can see the difference, because the markup and
  // the section are both correct on their own.
  for (const question of marked) {
    await expect(page.getByRole("heading", { name: question, exact: true })).toBeVisible()
  }
})

test("the software block advertises nothing the page does not", async ({ page }) => {
  await page.goto("/")
  const software = (await jsonLd(page)).find((block) => block["@type"] === "SoftwareApplication")
  const features = software?.featureList as string[]

  // Withheld claims, from `src/content/site.ts`. Named literally so this still bites if `featureList`
  // stops being derived — the unit test compares it to a function, and a function can be changed.
  for (const withheld of ["Live request inspector", "Replay any request", "Menu bar control"]) {
    expect(features, withheld).not.toContain(withheld)
  }
  for (const shipping of ["Custom subdomains", "Automatic HTTPS"]) {
    expect(features, shipping).toContain(shipping)
  }
})

test("each page declares itself canonical, not the home page", async ({ page }) => {
  // The bug `pageMetadata()` exists to prevent: a canonical inherited from the layout would name `/` as
  // the canonical version of all 33 error pages, quietly asking Google to drop the pages the product
  // deep-links to. Nothing renders a canonical tag, so this is the only place it is observable.
  for (const [path, expected] of [
    ["/", "https://nport.link"],
    ["/errors", "https://nport.link/errors"],
    ["/errors/subdomain-in-use", "https://nport.link/errors/subdomain-in-use"],
  ] as const) {
    await page.goto(path)
    await expect(page.locator('link[rel="canonical"]'), path).toHaveAttribute("href", expected)
  }
})

test("sitemap.xml lists every real page and no fragment", async ({ request }) => {
  const response = await request.get("/sitemap.xml")
  expect(response.status()).toBe(200)
  const xml = await response.text()

  const locations = [...xml.matchAll(/<loc>(.*?)<\/loc>/g)].map((match) => match[1] ?? "")
  // Home in four languages (ADR-0107), the error index, one per code, and one per doc page.
  expect(locations).toHaveLength(4 * (2 + ERROR_CODES.length + DOC_PAGES.length))
  expect(locations).toContain("https://nport.link/")
  // v2 listed four `#fragment` URLs as separate documents; Google collapses them into one page.
  expect(locations.filter((location) => location.includes("#"))).toEqual([])
})

test("robots.txt allows everything and points at the sitemap", async ({ request }) => {
  const response = await request.get("/robots.txt")
  expect(response.status()).toBe(200)
  const text = await response.text()

  expect(text).toContain("Allow: /")
  expect(text).toContain("Sitemap: https://nport.link/sitemap.xml")
  expect(text.toLowerCase()).not.toContain("disallow")
})

test("the sitemap's own URLs resolve", async ({ request }) => {
  // A sitemap is a set of promises to a crawler. Nothing else in the repository checks that its entries
  // are pages rather than paths someone typed — and the error pages were 404ing while listed here.
  const xml = await (await request.get("/sitemap.xml")).text()
  const paths = [...xml.matchAll(/<loc>https:\/\/nport\.link(.*?)<\/loc>/g)].map(
    (match) => match[1] || "/",
  )

  const broken: string[] = []
  for (const path of paths) {
    const response = await request.get(path)
    if (response.status() !== 200) broken.push(`${path} -> ${response.status()}`)
  }
  expect(broken, `${broken.length} of ${paths.length} sitemap URLs do not resolve`).toEqual([])
})

test("/llms.txt is served from the Worker, and every URL in it resolves", async ({ request }) => {
  // The same promise the sitemap makes, to a different reader: an assistant that quotes a link from
  // here sends someone to it. `src/lib/llms.test.ts` checks what it claims; this checks it is reachable.
  const response = await request.get("/llms.txt")
  expect(response.status()).toBe(200)
  expect(response.headers()["content-type"]).toContain("text/plain")
  const text = await response.text()
  expect(text.startsWith("# NPort")).toBe(true)

  const paths = [...text.matchAll(/\(https:\/\/nport\.link(\/[^)]*)\)/g)].map(
    (match) => match[1] ?? "/",
  )
  expect(paths.length).toBeGreaterThan(30)
  const broken: string[] = []
  for (const path of new Set(paths)) {
    const page = await request.get(path)
    if (page.status() !== 200) broken.push(`${path} -> ${page.status()}`)
  }
  expect(broken).toEqual([])
})

test("the OpenGraph card is a real 1200x630 PNG the metadata points at", async ({
  page,
  request,
}) => {
  await page.goto("/")

  // Next injects `og:image` from the `opengraph-image.tsx` file convention, so this asserts two things at
  // once: that the file was picked up, and that the URL it produced actually serves an image. A card that
  // 404s is the failure mode nobody sees, because the only place it shows is somebody else's chat client.
  const url = await page.locator('meta[property="og:image"]').getAttribute("content")
  expect(url).toBeTruthy()
  await expect(page.locator('meta[property="og:image:width"]')).toHaveAttribute("content", "1200")
  await expect(page.locator('meta[name="twitter:card"]')).toHaveAttribute(
    "content",
    "summary_large_image",
  )

  // Fetched by path, because the metadata is absolute to nport.link and the server under test is not.
  const response = await request.get(new URL(url ?? "").pathname)
  expect(response.status()).toBe(200)
  expect(response.headers()["content-type"]).toContain("image/png")

  // The PNG signature and the IHDR dimensions — proof it is an image rather than an error page served
  // with the wrong content type.
  const bytes = await response.body()
  expect([...bytes.subarray(0, 4)]).toEqual([0x89, 0x50, 0x4e, 0x47])
  expect(bytes.readUInt32BE(16)).toBe(1200)
  expect(bytes.readUInt32BE(20)).toBe(630)
})

test("the card says what the page says", async ({ page, request }) => {
  // Both render `HERO` from `src/content/site.ts`. Asserting the page's copy here is the cheap half; the
  // card's text is inside a PNG and cannot be read back, so what is checkable is that the shared source is
  // what the page shows — if someone hardcodes the hero again, this fails and the card silently stops
  // matching.
  await page.goto("/")
  const { HERO } = await import("../src/content/site")
  for (const line of HERO.headline) {
    await expect(page.getByRole("heading", { level: 1 })).toContainText(line)
  }
  // The card shows `HERO.platforms` where the page has download buttons; the page shows it too.
  await expect(page.locator("#top")).toContainText(HERO.platforms)

  const response = await request.get("/opengraph-image")
  expect(response.status()).toBe(200)
})

/**
 * The home page in each language (ADR-0107): its own canonical, the shared `hreflang` set, its words,
 * and the demo told which language to draw. Plain `vi` is a real page but not an `hreflang` target.
 */
for (const [path, lang, heading] of [
  ["/vibe", "vi", "Ba bước là port trên máy có link public"],
  ["/vi", "vi", "Ba bước để port trên máy có URL công khai"],
  ["/es", "es", "De un port local a una URL pública en tres pasos"],
] as const) {
  test(`${path} is the home page in its language`, async ({ page }) => {
    await page.goto(path)
    await expect(page.locator("html")).toHaveAttribute("lang", lang)
    await expect(page.getByRole("heading", { name: heading })).toBeVisible()
    await expect(page.locator('link[rel="canonical"]')).toHaveAttribute(
      "href",
      `https://nport.link${path}`,
    )
    await expect(page.locator('link[rel="alternate"][hreflang="vi"]')).toHaveAttribute(
      "href",
      "https://nport.link/vibe",
    )
    await expect(page.locator("iframe")).toHaveAttribute(
      "src",
      `/embed/index.html?lang=${path.slice(1)}`,
    )
  })
}

test("a language picked in the switcher is remembered on the next visit to /", async ({
  browser,
}) => {
  const page = await (await browser.newContext({ locale: "vi-VN" })).newPage()
  await page.goto("/")
  await expect(page).toHaveURL(/\/vibe$/)
  await page.locator("summary", { hasText: "VIBE" }).click()
  await page.getByRole("link", { name: "English" }).click()
  await expect(page).toHaveURL(/\/$/)
  await page.goto("/")
  await expect(page).toHaveURL(/\/$/)
})

for (const [path, heading] of [
  ["/docs", "Primeros pasos"],
  ["/docs/operator", "Monta tu propio server (node)"],
  ["/errors", "Error codes"],
  ["/errors/subdomain-in-use", "Qué pasó"],
] as const) {
  test(`${path} has the language switcher, and it leads to the same page translated`, async ({
    page,
  }) => {
    await page.goto(path)
    await page.getByLabel("Main").locator("summary", { hasText: "EN" }).click()
    await page.getByRole("link", { name: "Español" }).click()
    await expect(page).toHaveURL(new RegExp(`/es${path}$`))
    await expect(page.locator("html")).toHaveAttribute("lang", "es")
    await expect(page.getByRole("heading", { name: heading }).first()).toBeVisible()
    await expect(page.locator('link[rel="canonical"]')).toHaveAttribute(
      "href",
      `https://nport.link/es${path}`,
    )
    await expect(page.locator('link[rel="alternate"][hreflang="en"]')).toHaveAttribute(
      "href",
      `https://nport.link${path}`,
    )
  })
}

test("docs and error pages carry a favicon, a TechArticle and a breadcrumb trail", async ({
  page,
}) => {
  for (const path of ["/docs/install", "/errors/subdomain-in-use"]) {
    await page.goto(path)
    await expect(page.locator('head link[rel="icon"]')).toHaveCount(1)
    const types = await page
      .locator('script[type="application/ld+json"]')
      .evaluateAll((nodes) => nodes.map((node) => JSON.parse(node.textContent ?? "{}")["@type"]))
    expect(types).toEqual(["TechArticle", "BreadcrumbList"])
  }
})
