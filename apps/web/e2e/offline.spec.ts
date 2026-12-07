import { expect, test } from "@playwright/test"

import { LINKS } from "../src/content/site"

/**
 * `/offline`, the page the connector frames when a tunnel's local app is down
 * (`crates/core/src/exchange.rs`). Its port and language only exist in the browser, so a unit test of
 * the component would prove nothing about what a visitor sees.
 */

test("names the port from the query string in the warning", async ({ page }) => {
  await page.goto("/offline?port=3917&lang=en")
  // `main` because the router's route announcer is an `alert` too.
  await expect(page.locator("main").getByRole("alert")).toContainText("503")
  await expect(page.getByRole("heading", { level: 1 })).toHaveText(
    "localhost:3917 is not responding",
  )
  await expect(page.getByText("open http://localhost:3917 on that machine")).toBeVisible()
})

test("ignores a port that is not a number", async ({ page }) => {
  await page.goto("/offline?port=%3Cscript%3E&lang=en")
  await expect(page.getByRole("heading", { level: 1 })).toHaveText("localhost is not responding")
  await expect(page.locator("body")).not.toContainText("<script>")
})

test("picks the browser's language, and the dropdown switches it", async ({ browser }) => {
  const context = await browser.newContext({ locale: "vi-VN" })
  const page = await context.newPage()
  await page.goto("/offline?port=3917")
  await expect(page.getByRole("heading", { level: 1 })).toHaveText("localhost:3917 không phản hồi")
  await expect(page.locator("html")).toHaveAttribute("lang", "vi")

  const language = page.getByRole("combobox")
  await expect(language).toHaveValue("vi")
  await language.selectOption("es")
  await expect(page.getByRole("heading", { level: 1 })).toHaveText("localhost:3917 no responde")

  // The choice is remembered over the browser's language.
  await page.reload()
  await expect(language).toHaveValue("es")
  await context.close()
})

test("every link opens in a new tab, so the frame never navigates", async ({ page }) => {
  await page.goto("/offline?port=3917&lang=en")
  const links = page.locator("main a")
  await expect(links).toHaveCount(4)
  for (const link of await links.all()) {
    await expect(link).toHaveAttribute("target", "_blank")
    await expect(link).toHaveAttribute("rel", "noopener noreferrer")
  }
  await expect(page.locator("main a", { hasText: "Buy me a coffee" })).toHaveAttribute(
    "href",
    LINKS.coffee,
  )
})

test("is not indexed and renders inside a frame", async ({ page }) => {
  await page.goto("/offline")
  await expect(page.locator('meta[name="robots"]')).toHaveAttribute("content", /noindex/)

  // What the connector serves, pointed at this server instead of nport.link.
  await page.setContent(
    `<iframe src="${new URL("/offline?port=3917&lang=en", page.url())}" style="width:800px;height:600px"></iframe>`,
  )
  const framed = page.frameLocator("iframe")
  await expect(framed.getByRole("heading", { level: 1 })).toHaveText(
    "localhost:3917 is not responding",
  )
})
