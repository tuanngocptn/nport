/**
 * The hero. Design: `docs/mockup/site/index.html` §`#top`.
 *
 * The headline is the design's, verbatim — "Your tunnels, your Cloudflare, your rules." — because it is
 * true and it is good.
 *
 * The **supporting line is not**. The design's reads "with a real desktop app — custom subdomains, live
 * request inspection, and the option to run every tunnel on infrastructure you own", and two of those
 * three do not exist when this page ships: the desktop app is Phase 4 and the inspector's UI with it.
 * `src/content/site.ts` records the whole divergence; this is the most visible part of it.
 *
 * The design also puts an interactive demo of the desktop app here ("The real app, running right here.
 * Click anything."). There is no app to embed, so the slot holds the one command instead — which is
 * arguably the better hero for a CLI anyway.
 *
 * **Two more things the design draws here and this does not, both on purpose** (defect 90):
 *
 * - A **star pill above the headline**, whose label is a star count and a licence identifier. The
 *   count is no longer the blocker — ADR-0062 settled it, and the desktop app fetches one — but **the
 *   licence identifier still is**: it is DEC-6's to make or withdraw. Building this would add a claim
 *   to the page that a pending decision may have to remove, which is the opposite of what defect 81
 *   asked for. So the pill still waits, on half the reasons it used to. **The label is described rather
 *   than quoted**: `pnpm licence:check` reads this file, and a comment quoting a claim is
 *   indistinguishable from the claim to anything that greps (defect 82 hit this in `i18n.ts`).
 * - **A "Download for macOS" button and its per-OS alternatives.** There are no installers: PKG-5 is
 *   blocked on code-signing identities (OPS-8). A download button that downloads nothing is the
 *   falsest thing this page could say, and `apps/web/CLAUDE.md` rule 2 forbids it outright.
 *
 * The command block **is** the design's, now: a button that copies itself, which it always was and
 * this never built.
 */

import { HERO } from "../../content/site"
import { CopyCommand } from "../copy-command"

export function Hero() {
  return (
    <section
      id="top"
      className="mx-auto flex max-w-[1120px] flex-col items-center gap-[26px] px-6 pt-[52px] text-center"
    >
      {/* From `src/content/site.ts`, because `src/app/opengraph-image.tsx` renders the same words. */}
      {/* **Two-tone, fluid, and tighter than this was** (defect 94). The design sets the headline at
          `clamp(44px, 6.4vw, 76px)/1.03` with `-.04em` — the bottom of §3's display tracking range —
          and renders the **second line at 42% white**, so "your rules." recedes and the claim above it
          carries the weight. This was one flat colour, 36→60px, at line-height 1.25: a headline that
          filled more vertical space and said less.

          `text-wrap: balance` is the design's too, and it is what keeps a two-line headline from
          breaking one word onto the second line at an awkward viewport. */}
      <h1 className="max-w-[900px] text-balance font-display font-title text-[clamp(44px,6.4vw,76px)] leading-[1.03] tracking-[-0.04em] text-text">
        {HERO.headline.map((line, index) => {
          const last = index === HERO.headline.length - 1
          return (
            <span key={line} className={last ? "text-headline-echo" : undefined}>
              {line}
              {last ? null : <br />}
            </span>
          )
        })}
      </h1>

      {/* 17px at 1.6 in a 600px measure, per the design — not 18px at 1.75 in 672px. A supporting
          line is meant to be read in two or three lines under the headline, not to become a paragraph. */}
      <p className="max-w-[600px] text-pretty text-[17px] leading-[1.6] text-muted">
        {HERO.supporting}
      </p>

      {/* The design's install block is a 10px column. **Its note is `rgba(235,235,245,.44)` and this
          keeps `--np-muted` at `.54`** — §11 names that value as the contrast *floor* on dark and
          the mockup's own line sits below it. `docs/mockup/README.md` rule 4 is the licence for
          exactly this: the design is not the authority where it contradicts an invariant, and an
          accessibility floor is one (defect 110).

          **The note's position is the design's too, and its wording is not.** The mockup reads "or
          install from your package manager" *above* the command, introducing it as the alternative
          to download buttons — which this page does not have (PKG-5, OPS-8). With nothing to be an
          alternative *to*, that sentence has no referent, so ours stays a reassurance line below the
          command. */}
      {/* **`#download` lives here, in the hero, since SITE-8.** The 2026-08-18 re-export puts the
          anchor on a `.downloads` div directly under the lede, and the nav's Download pill and the
          closing CTA both point at it. It was on the closing section, so "Download" scrolled a reader
          past the entire page to reach it.

          What the anchor lands on differs from the design, for the reason two comments up: the design
          fills that div with per-OS installer buttons and there are no installers (PKG-5, OPS-8). The
          install command is how you get NPort today, so it is what `#download` names. The anchor is
          the design's; its contents are what is true. */}
      <div id="download" className="flex max-w-md flex-col items-center gap-2.5">
        <CopyCommand command={HERO.command} />
        <p className="text-[12.5px] leading-none text-muted">{HERO.commandNote}</p>
      </div>
    </section>
  )
}
