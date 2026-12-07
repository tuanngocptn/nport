"use client"

import type { ReactNode } from "react"
import { useState } from "react"

/**
 * A fenced code block with a `Copy` chip in its corner. `/docs` only (SITE-29).
 *
 * **The mockup designs neither the docs nor the error pages** (`apps/web/CLAUDE.md`), so the rule
 * defect 122 settled applies: take the treatment from the nearest thing the design *does* draw. That
 * is the hero's old install command — mono text with a `Copy` chip that becomes `Copied` — so this
 * reuses its chip rather than inventing a docs affordance.
 *
 * **Not [`CopyCommand`] itself.** That control is one line with a green `$` outside the copied text,
 * which is right for an install command and wrong for a block of four: a `$` on the first line only
 * would be worse than none, and the design draws no such thing.
 *
 * **`"use client"` with a reason, per rule 5.** SITE-29 held this back because it adds client islands
 * to a static docs page. Measured rather than assumed: `/docs` already loads the same nine chunks `/`
 * does — the App Router ships its runtime on every route — so the marginal cost is this component,
 * which the bundle already carries for the hero. What was being protected was not there to protect.
 */
export function CopyBlock({
  code,
  labels = { copy: "Copy", copied: "Copied" },
  children,
}: {
  code: string
  /** Translated on the server (ADR-0104), so the translation table stays out of the browser. */
  labels?: { readonly copy: string; readonly copied: string }
  children: ReactNode
}) {
  const [copied, setCopied] = useState(false)

  return (
    <div className="relative">
      {children}
      <button
        type="button"
        // Top right, inside the block's own padding. `overflow-x: auto` on the `pre` is why this sits
        // on the wrapper instead: a button inside a scroll container scrolls away from a wide line.
        className="absolute top-2.5 right-2.5 rounded-[6px] bg-chip px-2 py-1 font-medium text-[11px] text-muted transition-colors duration-180 ease-plain hover:bg-hover-fill hover:text-hover-text"
        onClick={() => {
          void navigator.clipboard.writeText(code).then(() => {
            setCopied(true)
            setTimeout(() => setCopied(false), 1600)
          })
        }}
      >
        {copied ? labels.copied : labels.copy}
      </button>
    </div>
  )
}
