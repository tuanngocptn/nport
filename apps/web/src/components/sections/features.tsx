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
 */
export function Features() {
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
          Features
        </span>
        <h2 className="font-display text-2xl font-title tracking-tight text-text sm:text-3xl">
          Everything a tunnel should do, and nothing you have to sign up for.
        </h2>
      </div>

      <ul className="mt-9 grid grid-cols-[repeat(auto-fit,minmax(248px,1fr))] gap-[14px]">
        {shippingFeatures().map((feature) => (
          <li
            key={feature.title}
            className="flex flex-col gap-[9px] rounded-panel border border-hair bg-card p-5 shadow-card transition-[transform,box-shadow,background-color] duration-220 ease-np hover:-translate-y-[3px] hover:bg-rim hover:shadow-card-hover"
          >
            <h3 className="font-semibold text-[14.5px] leading-[1.3] tracking-[-0.015em] text-text">
              {feature.title}
            </h3>
            <p className="text-[13px] leading-[1.55] text-muted">{feature.description}</p>
          </li>
        ))}
      </ul>
    </section>
  )
}
