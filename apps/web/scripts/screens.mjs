/**
 * Screenshots every page of the site, so the design can be compared against `docs/mockup`.
 *
 *   pnpm --filter @nport/web screens          # writes apps/web/screens/
 *
 * ## Why this exists next to `visual.spec.ts`
 *
 * They answer different questions. `e2e/visual.spec.ts` compares the page against a baseline
 * recorded on Linux and tells you **what changed**. This renders the page for a person to look at
 * and tells you **what is wrong** — which a baseline structurally cannot, because it was recorded
 * from the same page and agrees with whatever was there. `e2e/typography.spec.ts` makes the argument
 * at length about the section eyebrows: they were missing from the first commit to the day they were
 * added, every behavioural spec passed, and the baseline matched perfectly.
 *
 * The desktop has had this since Phase 4 and nine defects came out of reading its output, four of
 * them from rendering the light theme for the first time. The site had nothing equivalent, and
 * defect 122 — `#faq` built entirely from Tailwind's default scale on a page whose every other
 * section had been corrected — was found by rendering it by hand. This is that, made repeatable.
 *
 * ## Against the built Worker, not `vite dev`
 *
 * The same reason `playwright.config.ts` gives, and it is not caution: **all 33 `/errors/[code]`
 * pages once returned 404 from the Worker** while the framework build prerendered every one and the
 * unit tests passed (ADR-0048). A screenshot of a page from a dev server can therefore show a page
 * nobody can reach.
 *
 * It reuses a server already listening on the port, so running the e2e suite first makes this fast.
 *
 * ## What this proves, and what it does not
 *
 * Chromium at two viewports. It proves layout, spacing, colour and copy — everything
 * `.claude/DESIGN.md` and the mockup specify. It proves nothing about Safari or Firefox, and nothing
 * about how the page behaves for a real reader.
 */
import { spawn } from "node:child_process"
import { mkdir } from "node:fs/promises"
import { dirname, join } from "node:path"
import { fileURLToPath } from "node:url"

import { chromium } from "@playwright/test"

const ROOT = join(dirname(fileURLToPath(import.meta.url)), "..")

/**
 * **3101, and the number matters** (defect 173).
 *
 * This was `8788`, which is `apps/node`'s dev port — `wrangler dev --port 8788`. Two commands the
 * repository documents, colliding: `pnpm dev` brings the node Worker up on it, and
 * `pnpm --filter @nport/web screens` wanted the same one.
 *
 * **The collision is silent, which is what makes it worth a number rather than a note.** This script
 * reuses whatever is already listening — deliberately, so running the e2e suite first makes it fast —
 * so with `pnpm dev` up it would find the *node Worker* answering, screenshot that, and write the
 * files as though they were the site. Not an error; a directory of pictures of a JSON API, captioned
 * `home-dark.png`.
 *
 * `playwright.config.ts` already sits on 3100 for the same reason. This is its neighbour, so the
 * whole web tooling band is clear of the 87xx Workers range.
 */
const PORT = Number(process.env.PORT ?? 3101)
const BASE = `http://localhost:${PORT}`
const OUT = join(ROOT, "screens")

/**
 * Every surface the site serves, and one representative of each *kind*.
 *
 * `/errors/subdomain-in-use` stands in for all 33: they are one generated template, so shooting
 * every one would be 33 pictures of the same layout. It is here at all because that template is the
 * page every error message in the product links to, and it is the one the Worker got wrong.
 *
 * The docs and error pages are **not in the mockup** — it specifies the marketing page's five
 * sections and nothing else (`apps/web/CLAUDE.md`). They are shot anyway because they follow the
 * same tokens, and a token regression shows up on them first.
 */
const PAGES = [
  ["home", "/"],
  ["docs", "/docs"],
  ["errors-index", "/errors"],
  ["error-page", "/errors/subdomain-in-use"],
]

/**
 * Both themes, because the site honours an OS light preference and half the token sheet only exists
 * there. Four of the desktop's nine defects were invisible until it was rendered in light — the
 * switch knob inverting (103) and the selected state drawing a grey chip (102) among them.
 */
const THEMES = ["dark", "light"]

/**
 * 1280 for the design's 1120px container plus its gutters, and 390 for a phone.
 *
 * **The narrow shot is the one nothing else covers.** `e2e/layout.spec.ts` asserts the design's
 * breakpoints numerically — 760px for the section padding, 560px for the comparison table's columns
 * — but asserting a number holds is not the same as seeing what the page looks like when it does.
 */
const VIEWPORTS = [
  ["wide", 1280],
  ["narrow", 390],
]

async function waitForServer(deadlineMs = 240_000) {
  const until = Date.now() + deadlineMs
  while (Date.now() < until) {
    try {
      const response = await fetch(BASE)
      if (response.ok) return true
    } catch {
      // Not up yet: the build prerenders every route before the Worker starts.
    }
    await new Promise((resolve) => setTimeout(resolve, 1_000))
  }
  return false
}

// Reuse whatever is already listening, exactly as `playwright.config.ts` does locally — the build is
// the slow part and running the e2e suite first leaves a server up.
let server = null
if (!(await waitForServer(1_000))) {
  console.log("building and starting the Worker — this builds and prerenders every route")
  // `preview` is `vite build && wrangler dev` on this port: two steps, since serving alone would
  // show whatever was last built, including a build from before the change being looked at.
  server = spawn("pnpm", ["preview", "--port", String(PORT)], {
    cwd: ROOT,
    stdio: "ignore",
    detached: true,
  })
  if (!(await waitForServer())) {
    console.error(`no response from ${BASE} within 240 s`)
    process.exit(1)
  }
}

await mkdir(OUT, { recursive: true })

const browser = await chromium.launch()
for (const [viewport, width] of VIEWPORTS) {
  for (const theme of THEMES) {
    const context = await browser.newContext({
      viewport: { width, height: 900 },
      deviceScaleFactor: 2,
      colorScheme: theme,
      // The backdrop drifts on a 28s loop and the FAQ's chevron rotates. Neither is what these
      // pictures are for, and a moving element makes two runs disagree for no reason.
      reducedMotion: "reduce",
    })
    const page = await context.newPage()

    for (const [name, path] of PAGES) {
      // The narrow shots are for the marketing page's own breakpoints; the docs and error pages are
      // one column at every width, so shooting them twice would be two identical pictures.
      if (viewport === "narrow" && name !== "home") continue

      const response = await page.goto(`${BASE}${path}`, { waitUntil: "networkidle" })
      // **A 404 is the finding, not an error.** This is the harness that would have shown the
      // `/errors/[code]` 404s as a picture of a 404 page rather than as a passing test suite.
      if (response !== null && !response.ok()) {
        console.log(`  ! ${path} answered ${response.status()}`)
      }
      await page.waitForTimeout(400)

      const file = viewport === "narrow" ? `${name}-narrow-${theme}` : `${name}-${theme}`
      await page.screenshot({ path: join(OUT, `${file}.png`), fullPage: true })
      console.log(`shot ${file}`)
    }

    await context.close()
  }
}
await browser.close()

if (server !== null) {
  // Its own process group: `pnpm preview` is several processes deep and `workerd`
  // is the one holding the port, so killing the child we spawned would leave that alive — the same
  // leak `scripts/smoke.mjs` documents about `wrangler dev`.
  process.kill(-server.pid, "SIGTERM")
}
