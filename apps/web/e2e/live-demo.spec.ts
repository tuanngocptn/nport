import { expect, test } from "@playwright/test"

/**
 * The embedded live demo: the desktop app built for the browser (ADR-0084), framed between the hero
 * and `#how` per `docs/mockup/site/index.html` lines 83-90.
 *
 * The app draws into a canvas, so nothing inside the frame is DOM text to assert on. What the app
 * shows is `crates/ui`'s kittest suite's job, embed mode included; this checks that the site serves
 * it, frames it in the right place at the right size, and that it painted.
 */

const FRAME_TITLE = "A working demo of the NPort desktop app"
const frameSelector = `iframe[title="${FRAME_TITLE}"]`

test("the demo's page, script and module are served from /embed/", async ({ request }) => {
  // `run_worker_first` excludes `/embed/*`; without that the Worker answers them, with a 404.
  for (const [path, type] of [
    ["/embed/index.html", "text/html"],
    ["/embed/app.js", "javascript"],
    ["/embed/app_bg.wasm", "application/wasm"],
  ] as const) {
    const response = await request.get(path)
    expect(response.status(), path).toBe(200)
    expect(response.headers()["content-type"], path).toContain(type)
  }
})

test("the iframe sits between the hero and #how in DOM order", async ({ page }) => {
  await page.goto("/")

  const order = await page.evaluate((selector) => {
    const hero = document.querySelector("#top")
    const demo = document.querySelector(selector)
    const how = document.querySelector("#how")
    if (!hero || !demo || !how) return null
    const heroBeforeDemo = Boolean(
      hero.compareDocumentPosition(demo) & Node.DOCUMENT_POSITION_FOLLOWING,
    )
    const demoBeforeHow = Boolean(
      demo.compareDocumentPosition(how) & Node.DOCUMENT_POSITION_FOLLOWING,
    )
    return heroBeforeDemo && demoBeforeHow
  }, frameSelector)

  expect(order, "expected hero < iframe < #how in document order").toBe(true)
})

test("the app paints into the frame without throwing", async ({ page }) => {
  const thrown: string[] = []
  page.on("pageerror", (error) => thrown.push(error.message))
  await page.goto("/")

  const canvas = page.frameLocator(frameSelector).locator("canvas#nport")
  // eframe sizes the canvas's backing store once the module has started.
  await expect.poll(() => canvas.evaluate((c: HTMLCanvasElement) => c.width)).toBeGreaterThan(0)
  // **A painted window, not a blank one.** A one-colour 1200×756 PNG compresses to a few KB; the
  // sidebar, toolbar and text are tens of KB. Crude, and the only signal a canvas gives a test.
  await expect
    .poll(async () => (await page.locator(frameSelector).screenshot()).length, { timeout: 15_000 })
    .toBeGreaterThan(20_000)

  expect(thrown, "the demo threw").toEqual([])
})

for (const width of [1400, 500]) {
  test(`the iframe's rendered height matches its holder's height at ${width}px wide`, async ({
    page,
  }) => {
    // A `transform: scale()` does not affect layout, so the holder div carries an explicit
    // `calc(756px * min(1, 100cqw/1200px))` height to reserve the right space in flow. If that height
    // were wrong or missing, the *visual* box would overlap `#how` rather than push it down.
    await page.setViewportSize({ width, height: 900 })
    await page.goto("/")

    const iframe = page.locator(frameSelector)
    const holder = iframe.locator("..")
    const [iframeBox, holderBox] = await Promise.all([iframe.boundingBox(), holder.boundingBox()])

    expect(iframeBox, "iframe has no bounding box").not.toBeNull()
    expect(holderBox, "holder has no bounding box").not.toBeNull()
    expect(Math.abs((iframeBox?.height ?? 0) - (holderBox?.height ?? 0))).toBeLessThanOrEqual(1)

    const scrollWidth = await page.evaluate(() => document.documentElement.scrollWidth)
    const innerWidth = await page.evaluate(() => window.innerWidth)
    expect(scrollWidth, "the page scrolls sideways").toBeLessThanOrEqual(innerWidth)
  })
}

test("the frame carries §6's 26px window radius and the design's shadow", async ({ page }) => {
  // `visual.spec.ts` masks the frame, and a mask is painted over the corners, so the baseline cannot
  // see either of these.
  await page.goto("/")
  const style = await page.locator(frameSelector).evaluate((el) => {
    const s = getComputedStyle(el)
    return { radius: s.borderTopLeftRadius, shadow: s.boxShadow }
  })
  expect(style.radius).toBe("26px")
  expect(style.shadow).toContain("0px 50px 110px -30px")
})

test("the caption is present beneath the demo", async ({ page }) => {
  await page.goto("/")
  await expect(
    page.getByText(
      "The desktop app, running in your browser. The servers are live; the tunnels are demo data. Click around.",
    ),
  ).toBeVisible()
})
