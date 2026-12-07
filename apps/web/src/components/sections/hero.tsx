/**
 * The hero. Design: `docs/mockup/site/index.html` §`#top`.
 *
 * The headline is the owner's, not the design's: ADR-0105 replaced the design's three-beat slogan with
 * a plain sentence, and every other word on the page followed it.
 *
 * The **supporting line is not**. The design's reads "with a real desktop app — custom subdomains, live
 * request inspection, and the option to run every tunnel on infrastructure you own", and two of those
 * three do not exist when this page ships: the desktop app is Phase 4 and the inspector's UI with it.
 * `src/content/site.ts` records the whole divergence; this is the most visible part of it.
 *
 * The design's interactive demo of the desktop app is `sections/live-demo.tsx`, directly below; the
 * hero itself holds the one command — which is arguably the better hero for a CLI anyway.
 *
 * **One more thing the design draws here and this does not, on purpose** (defect 90):
 *
 * - A **star pill above the headline**, whose label is a star count and a licence identifier. The
 *   count is no longer the blocker — ADR-0062 settled it, and the desktop app fetches one — but **the
 *   licence identifier still is**: it is DEC-6's to make or withdraw. Building this would add a claim
 *   to the page that a pending decision may have to remove, which is the opposite of what defect 81
 *   asked for. So the pill still waits, on half the reasons it used to. **The label is described rather
 *   than quoted**: `pnpm licence:check` reads this file, and a comment quoting a claim is
 *   indistinguishable from the claim to anything that greps (defect 82 hit this in `i18n.ts`).
 *
 * **The download under the lede is ours, not the design's** (`components/downloads.tsx`, owner,
 * 2026-12-04). The design shows three OS buttons and a package-manager command; this shows one button
 * for the visitor's own build of the app and a dropdown with every other build and each CLI, because
 * the page's job is getting people into the app.
 */

import type { Locale } from "../../content/i18n"
import { t } from "../../content/i18n"
import { HERO } from "../../content/site"
import { downloadLabels } from "../download-labels"
import { Downloads } from "../downloads"

export function Hero({ locale }: { readonly locale: Locale }) {
  return (
    <section
      id="top"
      className="mx-auto flex max-w-[1120px] flex-col items-center gap-[26px] px-6 pt-[52px] text-center"
    >
      {/* From `src/content/site.ts`, because `src/app/opengraph-image.tsx` renders the same words. */}
      {/* **Two-tone, fluid, and tighter than this was** (defect 94). The design sets the headline at
          `clamp(44px, 6.4vw, 76px)/1.03` with `-.04em` — the bottom of §3's display tracking range —
          and renders the **second line at 42% white**, so the second line recedes and the claim above it
          carries the weight. This was one flat colour, 36→60px, at line-height 1.25: a headline that
          filled more vertical space and said less.

          `text-wrap: balance` is the design's too, and it is what keeps a two-line headline from
          breaking one word onto the second line at an awkward viewport. */}
      <h1 className="max-w-[900px] text-balance font-display font-title text-[clamp(44px,6.4vw,76px)] leading-[1.03] tracking-[-0.04em] text-text">
        {HERO.headline.map((line, index) => {
          const last = index === HERO.headline.length - 1
          return (
            <span key={line} className={last ? "text-headline-echo" : undefined}>
              {t(locale, line)}
              {last ? null : <br />}
            </span>
          )
        })}
      </h1>

      {/* 17px at 1.6 in a 600px measure, per the design — not 18px at 1.75 in 672px. A supporting
          line is meant to be read in two or three lines under the headline, not to become a paragraph. */}
      <p className="max-w-[600px] text-pretty text-[17px] leading-[1.6] text-muted">
        {t(locale, HERO.supporting)}
      </p>

      {/* `#download` is here, in the hero, since SITE-8: the nav's Download pill and the closing CTA
          both point at it, as the 2026-08-18 re-export does. */}
      <Downloads labels={downloadLabels(locale)} />
      {/* The same line the OpenGraph card shows where the page has buttons. */}
      <p className="text-[12.5px] leading-none text-muted">{t(locale, HERO.platforms)}</p>
    </section>
  )
}
