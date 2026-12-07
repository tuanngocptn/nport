import { expect, test } from "@playwright/test"

import { DOC_PAGES, docHref } from "../src/content/docs"
import { CLI, usage } from "../src/lib/cli-reference"

/**
 * `/docs` — the user documentation, and the page that finally renders the generated flag reference.
 *
 * The unit tests cover the registry and the JSON's shape. What only a request can show is that MDX
 * compiled, that `mdx-components.tsx` actually styled it, and that the flag table on the page is the
 * flags in `schema/cli.json` — three separate mechanisms, each able to be correct while the page is blank.
 */

test("every registered page is served and titled", async ({ page }) => {
  for (const doc of DOC_PAGES) {
    const response = await page.goto(docHref(doc.slug))
    expect(response?.status(), doc.slug).toBe(200)
    // The `<h1>` comes from the MDX body and the `<title>` from its `meta` export. Both being present is
    // what proves the compile step ran rather than the route rendering an empty shell.
    await expect(page.getByRole("heading", { level: 1 }), doc.slug).toBeVisible()
    await expect(page).toHaveTitle(/— NPort$/)
  }
})

test("an unregistered slug is a 404", async ({ page }) => {
  // `dynamicParams = false` plus `isDocSlug`. Without it the Worker would render any path under `/docs`.
  expect((await page.goto("/docs/not-a-page"))?.status()).toBe(404)
  // Two segments deep is not a doc page either, and the optional catch-all would happily match it.
  expect((await page.goto("/docs/cli/extra"))?.status()).toBe(404)
})

test("the CLI page lists exactly the flags the binary accepts", async ({ page }) => {
  await page.goto("/docs/cli")
  // `main`, not `table`: the page renders two — Arguments and Options — and a bare `table` locator is a
  // strict-mode violation rather than a useful assertion.
  const content = page.locator("main")

  // Every flag in the generated reference, in its rendered form. This is the assertion defect 38 was
  // really about: three files claimed a generated flag reference existed, and nothing rendered one. If
  // `args.rs` gains a flag and codegen runs, this passes without an edit; if the page is hand-maintained
  // again, it fails.
  for (const flag of CLI.flags) {
    await expect(content, flag.id).toContainText(usage(flag))
  }
  for (const positional of CLI.positionals) {
    await expect(content, positional.id).toContainText(`[${positional.valueName}]`)
  }
})

test("the CLI page shows no value for a switch", async ({ page }) => {
  await page.goto("/docs/cli")
  // `--quiet QUIET` is what an unbuilt clap walk produced. It would be a documented value the binary
  // rejects, so it is asserted on the rendered page as well as in the generator's own tests.
  await expect(page.locator("main")).not.toContainText("--quiet <")
})

test("markdown is styled rather than served raw", async ({ page }) => {
  await page.goto("/docs")

  // `mdx-components.tsx` is the docs' entire stylesheet — Tailwind's preflight strips heading sizes and
  // list markers, so an unstyled page looks like a broken build. Checking one computed style is enough to
  // tell "the mapping ran" from "the mapping was dropped".
  const heading = page.getByRole("heading", { level: 1 })
  await expect(heading).toBeVisible()
  const size = await heading.evaluate((element) =>
    Number.parseFloat(getComputedStyle(element).fontSize),
  )
  expect(size).toBeGreaterThan(20)

  // A fenced block became a real `pre`, which is the construct most likely to be lost in an MDX misconfig.
  await expect(page.locator("pre").first()).toBeVisible()
})

test("the docs are reachable from the home page", async ({ page }) => {
  // The discoverability half of the bug that left 33 error pages unreachable: a docs site with no entry
  // point is a docs site nobody reads. The navbar link is not in the mockup, and `sections/navbar.tsx`
  // says why.
  await page.goto("/")
  await page.getByLabel("Main").getByRole("link", { name: "Docs", exact: true }).click()
  await expect(page).toHaveURL(/\/docs$/)
  await expect(page.getByRole("heading", { level: 1 })).toBeVisible()
})

test("the sidebar marks the page you are on", async ({ page }) => {
  await page.goto("/docs/cli")
  const nav = page.getByLabel("Documentation")
  await expect(nav.locator('[aria-current="page"]')).toHaveText("CLI reference")

  await nav.getByRole("link", { name: "Getting started" }).click()
  await expect(page).toHaveURL(/\/docs$/)
})

/**
 * The sidebar's selected item is §5's tinted glass, in **both** themes (defect 127).
 *
 * It was `bg-chip`, a grey fill — the same mistake defect 102 fixed on the desktop app's sidebar,
 * where §5 says outright "Selected is tinted glass, not a solid fill" and names *sidebar nav* as the
 * first place it applies. `docs/mockup` draws no docs page, so the authority is the nearest rule that
 * does cover it, exactly as `#faq` took `#compare`'s numbers (defect 122).
 *
 * **Both themes, because that is where this class of defect hides.** Defect 102 was invisible until
 * the desktop app was rendered in light for the first time, and §5's own table prints a different
 * green and a much stronger specular for light — .22 under an .8 edge against .26 under .32. A
 * one-theme assertion would pass on a control that is grey in the other.
 */
for (const [scheme, fill] of [
  ["dark", "rgba(48, 209, 88, 0.26)"],
  ["light", "rgba(48, 209, 88, 0.22)"],
] as const) {
  test(`the docs sidebar's current page is §5's tinted glass in ${scheme}`, async ({ page }) => {
    // Before `goto`: the anti-FOUC script reads the preference and stamps `data-theme` at first paint.
    await page.emulateMedia({ colorScheme: scheme })
    await page.goto("/docs")

    const current = page.getByLabel("Documentation").locator('[aria-current="page"]')
    await expect(current).toHaveCSS("background-color", fill)
    // The specular edge and the green ring are what make it read as glass rather than as a fill.
    const shadow = await current.evaluate((el) => getComputedStyle(el).boxShadow)
    expect(shadow).toContain("inset")
    expect(shadow).toContain("48, 209, 88")
  })
}

/**
 * Every fenced block on a doc page copies itself (SITE-29).
 *
 * The task held this back because it adds client islands to a static page. Measured before building
 * it: `/docs` already loads the same nine chunks `/` does, and the whole addition is 1,244 bytes of
 * a 636 KB payload — the thing rule 5 protects was not there to protect.
 *
 * **Asserted by clicking and reading the clipboard**, like the hero's (defect 90), because the
 * failure worth catching is a chip that looks right and copies nothing. The block's own text is read
 * off the page rather than hardcoded, so this does not have to be edited when a doc changes.
 */
test("every command block on the docs index copies its own text", async ({ page, context }) => {
  await context.grantPermissions(["clipboard-read", "clipboard-write"])
  await page.goto("/docs")

  const blocks = page.locator("main pre")
  const count = await blocks.count()
  expect(count).toBeGreaterThan(0)

  for (let index = 0; index < count; index += 1) {
    const block = blocks.nth(index)
    // The chip is the `pre`'s sibling inside the wrapper, so it is reached from the parent.
    const copy = block.locator("xpath=..").getByRole("button", { name: /^Cop/ })

    await copy.click()
    await expect(copy).toHaveText("Copied")

    const clipboard = await page.evaluate(() => navigator.clipboard.readText())
    expect(clipboard).toBe(await block.innerText())
    // A `$` would be pasted into a shell and fail. The docs draw none, and this is what keeps it so.
    expect(clipboard.startsWith("$")).toBe(false)
  }
})

test("the server guide names a real server list, not the build token", async ({ page }) => {
  // vite.config.ts fills `%SERVER_LIST%` in before MDX compiles; a missed spot ships the token.
  for (const path of [
    "/docs/operator",
    "/vi/docs/operator",
    "/vibe/docs/operator",
    "/es/docs/operator",
  ]) {
    await page.goto(path)
    const text = await page.locator("main").innerText()
    expect(text, path).not.toContain("%SERVER_LIST%")
    expect(text, path).toContain("curl https://api.nport.link/v1/nodes")
  }
})
