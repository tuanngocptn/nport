import { JsonLd } from "../components/json-ld"
import { ClosingCta } from "../components/sections/closing-cta"
import { Compare } from "../components/sections/compare"
import { Faq } from "../components/sections/faq"
import { Features } from "../components/sections/features"
import { Footer } from "../components/sections/footer"
import { Hero } from "../components/sections/hero"
import { HowItWorks } from "../components/sections/how-it-works"
import { LiveDemo } from "../components/sections/live-demo"
import { Navbar } from "../components/sections/navbar"
import { homeJsonLd, pageMetadata, SITE_DESCRIPTION } from "../lib/seo"

export const metadata = pageMetadata({
  path: "/",
  // v2's title, whose shape is the reason it ranked: the brand, then the query people actually type.
  title: "NPort — free ngrok alternative for tunnelling localhost",
  description: SITE_DESCRIPTION,
})

/**
 * The marketing page. Design: `docs/mockup/site/index.html`.
 *
 * **The section order is fixed** and carried from v2 because it converts (`apps/web/CLAUDE.md` rule 1):
 * navbar → hero → how-it-works → features → CTA → footer. `#compare` is the mockup's sixth section,
 * which that order has no slot for; it sits between features and the CTA, which is where the design
 * puts it and where a comparison does the most work — see `sections/compare.tsx`.
 *
 * **`powered-by` was a seventh and is gone** (SITE-8, defect 204). The 2026-08-18 re-export splits it
 * in two: its sentence becomes one line in the footer, and its request-path diagram moves up into
 * `#how`. Both halves had already landed in their new homes — and the old section was still rendering,
 * so the page drew the diagram twice and the two copies disagreed about hop three.
 *
 * `#faq` is the eighth section and is **not** in the mockup: rule 3 requires a `FAQPage` JSON-LD block,
 * and that block is only valid if the questions are visible on the page carrying it. It is appended
 * after the CTA rather than inserted into the sequence — `sections/faq.tsx` carries the reasoning.
 *
 * The live demo between the hero and `#how` is the design's, not a section of its own: the page shows
 * the product before it explains it (ADR-0084, `sections/live-demo.tsx`).
 *
 * Every section is a server component. Nothing here needs `"use client"`: the only interactivity is
 * anchor links, the copy button in `copy-command.tsx`, the platform switch in `downloads.tsx`, and the
 * theme script in `layout.tsx`.
 *
 * The four JSON-LD blocks are emitted here rather than from `layout.tsx` because three of the four
 * describe *this* page's content — `HowTo` points at `#how` and `FAQPage` at the section below.
 *
 * **What this list used to say the page lacked — an OpenGraph image, the MDX docs, and a Playwright
 * tier — all three now exist**, and it said otherwise for long enough to be worth not replacing with
 * a fresh list. `apps/web/CLAUDE.md` records what 2c still owes, in one place, next to the check that
 * reads it.
 */
export default function Home() {
  return (
    <>
      <JsonLd blocks={homeJsonLd()} />
      <Navbar />
      <main>
        <Hero />
        <LiveDemo />
        <HowItWorks />
        <Features />
        <Compare />
        <ClosingCta />
        <Faq />
      </main>
      <Footer />
    </>
  )
}
