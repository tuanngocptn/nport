import { readFileSync } from "node:fs"
import { join } from "node:path"

import { describe, expect, it } from "vitest"

/**
 * The theme's two variants, asserted as text (defect 105).
 *
 * **Both must key on `data-theme`, and both must exist.** The tokens in `@nport/design-tokens` swap
 * under `[data-theme="light"]`, so a variant keyed on anything else would put half the palette on one
 * signal and half on another. `dark` is the one that fails silently: Tailwind v4 ships a built-in
 * `dark` variant on `prefers-color-scheme`, so omitting ours does not error — it compiles a utility
 * that follows the operating system instead of the site.
 *
 * Read as source rather than as computed CSS because that is where the mistake lives. A rendered
 * page cannot tell you *why* a `dark:` rule matched, and today it would match either way: nothing
 * writes `nport-theme`, so `data-theme` is derived from the OS preference and the two signals agree
 * by accident. They part company the moment a toggle ships (UI-11, DEC-5), which is after anyone
 * would still be looking.
 */
const CSS = readFileSync(join(__dirname, "globals.css"), "utf8")

describe("the theme variants", () => {
  it.each(["light", "dark"])("declares %s against the data-theme attribute", (name) => {
    expect(CSS).toContain(
      `@custom-variant ${name} (&:where([data-theme="${name}"], [data-theme="${name}"] *));`,
    )
  })

  /**
   * The specific wrong answer this file exists to reject, and the one `apps/web/CLAUDE.md` told
   * people to write until defect 105: Tailwind's class-based idiom, which nothing in this app sets.
   */
  it("keys neither variant on a class", () => {
    expect(CSS).not.toContain(".dark")
    expect(CSS).not.toContain(".light")
  })
})
