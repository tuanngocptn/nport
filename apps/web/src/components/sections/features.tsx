import type { Locale } from "../../content/i18n"
import { t } from "../../content/i18n"
import type { FeatureIcon } from "../../content/site"
import { shippingFeatures } from "../../content/site"

/**
 * `#features`. Design: `docs/mockup/site/` — `index.html` and `app.js`'s `FEATURES`.
 *
 * **The heading here is deliberately not the design's, and it survived a re-export.** The design says
 * "Everything the CLI does, plus what a terminal can't show you", which is a promise about the desktop
 * app's inspector — Phase 4, and rule 2 of `apps/web/CLAUDE.md` forbids claiming it. The 2026-08-18
 * handoff package repeats the same sentence, and repeating it does not make it true; the inspector is
 * as unshipped as it was. **Transcribed once during that re-export and reverted in the same commit**,
 * which is the whole reason this paragraph now names the deviation instead of describing it.
 *
 * The grid renders `shippingFeatures()`, and `src/content/site.ts` holds the ones waiting on Phase 4
 * or deferred, with the reason each is absent — including the design's merged inspector-and-replay
 * card, whose second half is on the Deferred list outright.
 *
 * **Three tracks, not the design's four** (owner, 2026-12-04: "too unbalanced"). The design's
 * `minmax(248px, 1fr)` fits four across, which suits its eight cards as two full rows; held to the six
 * that are true, it left a row of four over a row of two. A 300px minimum fits three in the 1120px
 * container — two rows of three — and still reflows by width rather than breakpoint (defect 108):
 * two across below ~930px, one on a phone. Each card leads with a glyph the design does not draw,
 * for the same reason: six text boxes read as a wall.
 */
export function Features({ locale }: { readonly locale: Locale }) {
  return (
    <section
      id="features"
      className="mx-auto max-w-[1120px] px-5 pt-[72px] min-[760px]:px-6 min-[760px]:pt-[104px]"
    >
      {/* The design puts an eyebrow above every section heading — green, 590/11px, uppercase at
          `.09em` — and the site had never drawn one anywhere (defect 68). The wrapper is the
          mockup's own: a column with a 12px gap, 36px clear of what follows. */}
      <div className="flex flex-col gap-3">
        <span className="text-[11px] font-semibold uppercase tracking-[0.09em] text-green">
          {t(locale, "Features")}
        </span>
        <h2 className="font-display text-2xl font-title tracking-tight text-text sm:text-3xl">
          {t(locale, "Everything a tunnel should do, and nothing you have to sign up for.")}
        </h2>
      </div>

      <ul className="mt-9 grid grid-cols-[repeat(auto-fit,minmax(min(300px,100%),1fr))] gap-[14px]">
        {shippingFeatures().map((feature) => (
          <li
            key={t(locale, feature.title)}
            className="flex flex-col gap-[9px] rounded-panel border border-hair bg-card p-5 shadow-card transition-[transform,box-shadow,background-color] duration-220 ease-np hover:-translate-y-[3px] hover:bg-rim hover:shadow-card-hover"
          >
            <span className="mb-1.5 flex size-9 items-center justify-center rounded-md border border-green/25 bg-green/10 text-green">
              <Glyph icon={feature.icon} />
            </span>
            <h3 className="font-semibold text-[14.5px] leading-[1.3] tracking-[-0.015em] text-text">
              {t(locale, feature.title)}
            </h3>
            <p className="text-[13px] leading-[1.55] text-muted">
              {t(locale, feature.description)}
            </p>
          </li>
        ))}
      </ul>
    </section>
  )
}

/** 18px line glyphs on a 24px grid, stroked in the card's green. */
function Glyph({ icon }: { readonly icon: FeatureIcon | undefined }) {
  const paths: Record<FeatureIcon, string> = {
    link: "M10 14a4.5 4.5 0 0 0 6.4 0l3.2-3.2a4.5 4.5 0 0 0-6.4-6.4l-1 1M14 10a4.5 4.5 0 0 0-6.4 0l-3.2 3.2a4.5 4.5 0 0 0 6.4 6.4l1-1",
    server:
      "M5 4h14a2 2 0 0 1 2 2v3a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V6a2 2 0 0 1 2-2ZM5 13h14a2 2 0 0 1 2 2v3a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-3a2 2 0 0 1 2-2ZM7 7.5h.01M7 16.5h.01",
    lock: "M6 11h12a1.5 1.5 0 0 1 1.5 1.5v7A1.5 1.5 0 0 1 18 21H6a1.5 1.5 0 0 1-1.5-1.5v-7A1.5 1.5 0 0 1 6 11ZM8 11V7.5a4 4 0 0 1 8 0V11",
    layers: "M12 3 2.5 8 12 13l9.5-5L12 3ZM2.5 12 12 17l9.5-5M2.5 16 12 21l9.5-5",
    incognito: "M12 12a4 4 0 1 0 0-8 4 4 0 0 0 0 8ZM4 21a8 8 0 0 1 12.5-6.6M3 3l18 18",
    devices: "M4 5h16a1 1 0 0 1 1 1v10H3V6a1 1 0 0 1 1-1ZM1.5 19.5h21",
  }
  return (
    <svg
      viewBox="0 0 24 24"
      width="18"
      height="18"
      fill="none"
      stroke="currentColor"
      strokeWidth="1.7"
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden="true"
    >
      <path d={icon ? paths[icon] : "M12 12h.01"} />
    </svg>
  )
}
