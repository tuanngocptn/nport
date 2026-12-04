"use client"

import type { ReactNode } from "react"
import { useState } from "react"

/**
 * The install command, as the design draws it: a button that copies itself.
 *
 * `docs/mockup/site/index.html` line 75 makes the command block a `<button>` with the command in mono and a
 * `Copy` chip beside it that becomes `Copied`. Both places the site shows a command — the hero and
 * the download CTA — rendered a bare `<pre>`, so the one action the design gives its most-read
 * element was to select the text by hand (defect 90).
 *
 * **`"use client"` with a reason, per `apps/web/CLAUDE.md` rule 5.** Reading the clipboard is not a
 * thing a server component can do, and this is the site's entire interaction budget: one button, one
 * boolean, no library. v2 shipped roughly forty lines of vanilla JS for the same job.
 *
 * **The `$` is not part of what is copied**, which is the whole point of drawing it separately — the
 * design colours it green and leaves it outside the command text. A reader who pastes a `$` into
 * their shell gets an error, and that is the classic version of this bug.
 */
export function CopyCommand({ command, className }: { command: string; className?: string }) {
  const [copied, setCopied] = useState(false)

  return (
    <button
      type="button"
      // Hover moves the border and adds the specular edge — §5's "hover is light, not colour", and
      // the mockup's own rule for this control rather than the capsule fill it gives pills.
      className={`flex items-center gap-3 rounded-md border border-hair bg-field px-[15px] py-[9px] pr-3 transition-colors duration-180 ease-plain hover:border-rim hover:bg-card hover:shadow-hover-spec ${className ?? ""}`}
      onClick={() => {
        void navigator.clipboard.writeText(command).then(() => {
          setCopied(true)
          setTimeout(() => setCopied(false), 1600)
        })
      }}
    >
      <span className="font-mono text-[13px] text-text">
        <span className="text-green select-none">$</span> {command}
      </span>
      <span className="rounded-[6px] bg-chip px-2 py-1 font-medium text-[11px] text-muted">
        {copied ? "Copied" : "Copy"}
      </span>
    </button>
  )
}

/**
 * A fenced code block with a `Copy` chip in its corner. `/docs` only (SITE-29).
 *
 * **The mockup designs neither the docs nor the error pages** (`apps/web/CLAUDE.md`), so the rule
 * defect 122 settled applies: take the treatment from the nearest thing the design *does* draw. That
 * is [`CopyCommand`] above — mono text with a `Copy` chip that becomes `Copied` — so this reuses its
 * chip verbatim rather than inventing a docs affordance.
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
export function CopyBlock({ code, children }: { code: string; children: ReactNode }) {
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
        {copied ? "Copied" : "Copy"}
      </button>
    </div>
  )
}
