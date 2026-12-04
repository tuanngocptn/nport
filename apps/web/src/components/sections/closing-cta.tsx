import { HERO, LINKS } from "../../content/site"
import { CopyCommand } from "../copy-command"

/**
 * The closing CTA. Design: `docs/mockup/site/index.html`, the last `<section class="sec">`.
 *
 * **This was `#download` until SITE-8**, and the anchor was the whole of the confusion. In the design
 * `#download` is a div *in the hero* — the per-OS installer buttons — and this section's primary
 * button links back up to it. Ours had taken the id, so the nav's Download pill scrolled a reader past
 * `#how`, `#features` and `#compare` to reach the bottom of the page. `hero.tsx` holds the anchor now.
 *
 * The section keeps `id="cta"`, which the design does not give it: the mockup's is a bare
 * `<section class="sec">`, and three e2e specs need a handle on it. An id is not a visual decision,
 * so this is not a deviation the design has an opinion about.
 *
 * **The design's heading was kept verbatim until DEC-6.** Its middle beat was a licence claim, and
 * ADR-0068 made that claim false, so it is replaced rather than dropped: the row keeps three beats and
 * every one is still an invariant rather than marketing (ADR-0007, invariant 1, and §8's rule that
 * there is no paid tier). `docs/mockup/README.md` rule 4 is what licenses the change — the design is
 * not the authority on whether a claim is true.
 *
 * **The old beat is described rather than quoted**, because `pnpm licence:check` reads this file and
 * a comment repeating a claim is indistinguishable from the claim to anything that greps — the same
 * reason `hero.tsx` describes its star pill's label instead of writing it out.
 *
 * **No version number and no install command per platform yet.** Rule 8 forbids hardcoding a version,
 * and Homebrew, Scoop and the npm packages are Phase 3 — so this offers the one install path that works
 * today and links to the repository for the rest. A download button for an artifact that does not exist
 * is the same class of claim as the features held back in `src/content/site.ts`.
 */
export function ClosingCta() {
  return (
    <section
      id="cta"
      className="mx-auto max-w-[1120px] px-5 pt-[72px] min-[760px]:px-6 min-[760px]:pt-[104px]"
    >
      {/* **The design's CTA is a 24px glass card, and this was a bare section** (defect 89). The
          mockup (`docs/mockup/site/index.html` line 161) wraps the whole thing: the logo mark, the heading,
          the copy, the buttons, and the supporter card *nested inside it* at 20px. It carries §2's
          panel blur — the first consumer that recipe has had — a hairline, and §4's specular edge.

          The `<pre>` below is ours and stays: the mockup puts the install command only in the hero,
          and a download section whose reader has to scroll back up for it is worse than one extra
          line of duplication. Everything else here is the design's. */}
      <div className="np-glass-panel flex flex-col items-center gap-[22px] rounded-cta border border-hair bg-card px-[22px] py-10 text-center shadow-card min-[760px]:px-10 min-[760px]:py-14">
        <img
          src="/nport-logo-dark.png"
          alt="NPort"
          width={44}
          height={44}
          className="np-logo-dark"
        />
        <img
          src="/nport-logo-light.png"
          alt=""
          aria-hidden="true"
          width={44}
          height={44}
          className="np-logo-light"
        />
        <h2 className="font-display text-2xl font-title tracking-tight text-text sm:text-3xl">
          Free forever. No account. One command.
        </h2>
        {/* **The design writes "Worker", and this said "account"** (defect 158). There is nothing to
            point NPort at called an account: `--backend` takes the URL of a node you deployed, and
            DEC-2 answered that connecting a Cloudflare account does not make one. Same substitution
            defect 57 found in the desktop sidebar, on the surface that was not swept with it. */}
        <p className="mx-auto mt-4 max-w-xl text-muted">
          Point NPort at your own Cloudflare Worker and every tunnel runs on infrastructure you
          control.
        </p>

        <CopyCommand command={HERO.command} />

        <div className="mt-6 flex flex-wrap justify-center gap-3 text-sm">
          <a
            href={LINKS.github}
            target="_blank"
            rel="noopener noreferrer"
            className="rounded-pill border border-hair bg-card px-4 py-2 text-text hover:bg-chip"
          >
            Star on GitHub
          </a>
          {/* The mockup's CTA is not a pill: radius 14, a 27px Cookie label and a larger cup than the
            nav's, sitting further off the page (`docs/mockup/site/index.html` line 174). Rendering it as a
            plain yellow capsule in the UI face broke §8 — a coffee label is always Cookie with the
            cup — and flattened the one place the design puts a second, heavier accent. Defect 65. */}
          <a
            href={LINKS.coffee}
            target="_blank"
            rel="noopener noreferrer"
            className="flex items-center gap-2.5 rounded-lg bg-coffee py-[11px] pr-[26px] pl-5 text-coffee-ink shadow-coffee-cta transition-transform duration-200 ease-np hover:-translate-y-0.5"
          >
            <img src="/buy-me-a-coffee.png" alt="" width={17} height={24} className="shrink-0" />
            <span className="font-coffee text-[27px] leading-none">Buy me a coffee</span>
          </a>
        </div>

        {/* Nested inside the CTA card, as the design nests it (line 170) — it was a sibling below. */}
        {/* **Coffee-tinted, not neutral** — the design fills this card with a yellow ramp and gives
            it a yellow hairline (line 170), which is §8's rule that a coffee surface is always the
            brand yellow. It rendered as one more grey card, so the one place on the page that asks
            for money looked like the places that do not. */}
        <div className="flex w-full flex-col items-center gap-3.5 rounded-sheet border border-coffee/42 bg-linear-to-b from-coffee/20 to-coffee/10 px-[26px] py-7 text-center shadow-card">
          <h3 className="font-semibold text-text">NPort has no paid tier. It runs on coffee.</h3>
          <p className="mt-2 text-sm leading-relaxed text-muted">
            One developer maintains it and pays the server bills out of pocket. If NPort replaced a
            subscription for you, sending a few back keeps it free for everyone else.
          </p>
        </div>
      </div>
    </section>
  )
}
