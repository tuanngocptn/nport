import { expect, test } from "@playwright/test"

/**
 * Visual baselines (ADR-0023) — **armed**, on Linux only.
 *
 * The ADR pins baselines to one OS because font rasterisation differs per platform, and names Linux:
 * "Linux is the baseline; local runs compare behaviour only". Those baselines now exist, recorded on
 * the `ubuntu-latest` runner that compares them — `docs/TESTING.md` § Frontend e2e has the how and the
 * review rule for a changed one.
 *
 * **Skipped off Linux rather than off a flag**, which is what "local runs compare behaviour only"
 * means in practice. `snapshotPathTemplate` puts the platform in the path, so a macOS run looks for
 * `__screenshots__/darwin/` and fails on a missing snapshot — a failure about nothing, on every local
 * `pnpm test:e2e`. Recording one to satisfy it would be worse: a second baseline drifting from the
 * first, telling you the page changed when the machine did.
 *
 * `NPORT_VISUAL=1` still forces a run, which is how the recording job arms itself in CI and how
 * somebody on Linux can check a change locally.
 *
 * `animations: "disabled"` and the demo's mask below are the churn controls the ADR asks for, applied up
 * front rather than after the first intermittent failure.
 */

const LINUX = process.platform === "linux"
const FORCED = process.env.NPORT_VISUAL === "1"

/**
 * Wait until the page has stopped changing height.
 *
 * **A full-page screenshot is only as stable as the document's height**, and `toHaveScreenshot`
 * compares sizes before it compares pixels — so a one-pixel reflow is not a small diff, it is a hard
 * failure with no ratio to tolerate it. Playwright retries until two consecutive captures agree; when
 * the height oscillates it never converges and the test times out instead.
 *
 * That is what this repository hit the first time CI ran after UI-17: `home.png` came back 3991px on
 * one capture and 3992px on the next, forever. The cause is the webfont. UI-17 bundled Cookie, and a
 * face that arrives *after* first paint reflows every line it touches — between two screenshots, if
 * the timing is unlucky. `document.fonts.ready` is the wait that removes it, and it belongs here
 * rather than in a retry count because the fix is deterministic and a retry count is a guess.
 *
 * The second wait is for the height itself, because font loading is not the only thing that can
 * settle late and the failure mode is identical for all of them.
 */
async function settled(page: import("@playwright/test").Page) {
  await page.evaluate(() => document.fonts.ready)
  await page.waitForFunction(
    () => {
      const now = document.documentElement.scrollHeight
      const previous = (window as unknown as { __h?: number }).__h
      ;(window as unknown as { __h?: number }).__h = now
      return previous === now
    },
    undefined,
    { polling: 250 },
  )
  // **A fractional height never converges either.** The error page is 1182.22px tall, and a
  // full-page capture rounds that to 1181 on one shot and 1182 on the next. Padding the document to
  // the next whole pixel adds nothing visible and makes every capture the same size.
  await page.evaluate(() => {
    const height = document.documentElement.getBoundingClientRect().height
    document.documentElement.style.minHeight = `${Math.ceil(height)}px`
  })
}

test.describe("visual baselines", () => {
  test.skip(
    !LINUX && !FORCED,
    `baselines are Linux-only (ADR-0023); this is ${process.platform}. Behaviour specs still ran.`,
  )

  test("the home page matches its baseline", async ({ page }) => {
    await page.goto("/")
    // `<details>` renders differently open and closed, and the FAQ's default state is closed; nothing
    // needs normalising, but a future toggle here would.
    await settled(page)
    await expect(page).toHaveScreenshot("home.png", {
      fullPage: true,
      animations: "disabled",
      // The demo is a canvas animating on its own clock (ADR-0084); `live-demo.spec.ts` covers it.
      mask: [page.locator('iframe[title*="NPort desktop app"]')],
    })
  })

  test("an error page matches its baseline", async ({ page }) => {
    // One representative page rather than 33: they share a single component, so the baseline's job is the
    // layout and the tokens, and 33 near-identical snapshots is 33 things to re-record.
    await page.goto("/errors/subdomain-in-use")
    await settled(page)
    await expect(page).toHaveScreenshot("error-page.png", {
      fullPage: true,
      animations: "disabled",
    })
  })
})
