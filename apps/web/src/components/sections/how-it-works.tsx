import type { Locale } from "../../content/i18n"
import { t } from "../../content/i18n"
import { STEPS } from "../../content/site"
import { inlineMarkdown } from "../../lib/inline-markdown"

/**
 * `#how` — three steps. Design: `docs/mockup/site/index.html`.
 *
 * The heading is the design's. Step three is not: the design's is "Watch the traffic" in the inspector,
 * which is Phase 4, so the step that is true at 3.0 is the one the tunnel exists for
 * (`src/content/site.ts`).
 */

/**
 * The path a request takes, from `.chain` in `docs/mockup/site/styles.css` (SITE-8).
 *
 * **New with the 2026-08-18 re-export**, and it is the only place either surface says out loud where
 * a request actually goes. **It is also the only one now**: `sections/powered-by.tsx` drew a second
 * copy between `#features` and the CTA, from the previous mockup, and the page shipped both — with
 * hop three reading *Cloudflare Tunnel* there and *Relay node* here, so the page contradicted itself
 * about its own data plane (defect 204). That section is gone; its sentence was already duplicated
 * in the footer, which is where the re-export puts it. `#how`'s three cards describe what *you* do; this says what happens after
 * — which is the question the comparison section then answers against ngrok.
 *
 * Each hop is tinted with the accent for what it is: Cloudflare's orange for the edge, blue for the
 * tunnel, green for the machine that ends up serving. The first hop stays neutral because "anyone,
 * anywhere" is not a thing NPort runs.
 *
 * **Built from tokens, not the design's literals, because the site has a light theme and the design
 * does not.** `site/styles.css` is dark-only: the container is `rgba(255,255,255,.045)`, each box
 * `rgba(255,255,255,.06)`, the sub-labels `rgba(235,235,245,.48)`. Transcribed as written, all three
 * are white-on-white the moment `data-theme="light"` is set — the boxes disappear and the labels are
 * unreadable. That was in the recorded baseline, on the runner, before anybody looked at it; it is
 * `.claude/DESIGN.md` §5's defect 102 again, reading a dark column as though it were theme-blind.
 *
 * `hair`, `card`, `sidebar` and `muted` are those same values with their light halves attached, so
 * the dark rendering is unchanged and the light one exists at all. The accent tints stay literal —
 * a 12% orange reads on both grounds, which is why the design could get away with one column there.
 *
 * Wraps rather than scrolls, and the wrap is the design's own `flex-wrap` with the arrows as
 * siblings. **Below about 600px that leaves an arrow trailing the end of the first row**, pointing at
 * a box that has moved to the second — checked at 560px, and the mockup's markup does exactly the
 * same thing because it is exactly the same markup. Transcribed rather than corrected: hiding it
 * would need a rule the design does not have, and a horizontal scroller — the usual alternative —
 * loses the whole shape on the screens where the shape is the point.
 */
export const CHAIN = [
  { title: "Internet", note: "anyone with the link", tint: "" },
  {
    title: "Cloudflare Edge",
    note: "330+ cities",
    tint: "border-orange/35 bg-orange/12 [&>span:first-child]:text-orange",
  },
  {
    // **Not the design's "Relay node"**: the relay was removed (ADR-0077). The edge reaches your
    // machine over the Cloudflare Tunnel connection `nport` itself opens, outbound.
    title: "Cloudflare Tunnel",
    note: "encrypted connection",
    tint: "border-blue/35 bg-blue/12 [&>span:first-child]:text-blue",
  },
  {
    title: "Your machine",
    note: ":3000",
    tint: "border-green/35 bg-green/12 [&>span:first-child]:text-green",
  },
] as const

function Chain({ locale }: { readonly locale: Locale }) {
  return (
    // **An `<ol>` with a name, where the mockup draws a `<div>` of `<div>`s** — carried over from the
    // section this replaced (SITE-8), which had reasoned it out already: four tinted words in a row
    // are a diagram to a sighted reader and an unexplained list to everybody else. `docs/mockup/
    // README.md` rule 4 licenses it, the same way §11's contrast floor overrides the mockup's own
    // sub-label colour two comments up. Ordered, because the order *is* the content.
    <ol
      aria-label={t(locale, "How a request reaches your machine")}
      className="mt-4 flex flex-wrap items-center justify-center gap-2 rounded-[18px] border border-hair bg-sidebar px-[26px] py-[30px]"
    >
      {CHAIN.map((hop, index) => (
        <li key={hop.title} className="flex items-center gap-2">
          {/* The arrow belongs between two hops, so it is drawn by the second of the pair rather than
              trailing the first — that way the last box never emits one pointing at nothing. */}
          {index > 0 && (
            <span aria-hidden="true" className="text-[14px] text-muted">
              →
            </span>
          )}
          <div
            className={`flex min-w-[132px] flex-col items-center gap-[5px] rounded-[14px] border border-hair bg-card px-[18px] py-3 ${hop.tint}`}
          >
            <span className="font-semibold text-[12.5px] text-text">{t(locale, hop.title)}</span>
            <span className="font-mono text-[10.5px] text-muted">{t(locale, hop.note)}</span>
          </div>
        </li>
      ))}
    </ol>
  )
}

export function HowItWorks({ locale }: { readonly locale: Locale }) {
  return (
    <section
      id="how"
      className="mx-auto max-w-[1120px] px-5 pt-[72px] min-[760px]:px-6 min-[760px]:pt-[104px]"
    >
      {/* The design puts an eyebrow above every section heading — green, 590/11px, uppercase at
          `.09em` — and the site had never drawn one anywhere (defect 68). The wrapper is the
          mockup's own: a column with a 12px gap, 36px clear of what follows. */}
      <div className="flex flex-col gap-3">
        <span className="text-[11px] font-semibold uppercase tracking-[0.09em] text-green">
          {t(locale, "How it works")}
        </span>
        <h2 className="font-display text-2xl font-title tracking-tight text-text sm:text-3xl">
          {t(locale, "From a local port to a public URL in three steps")}
        </h2>
      </div>

      {/* Named, because `#how` now holds two lists — the steps and the request path — and a screen
          reader meeting the second one needs to know it is not more of the first. Naming both is also
          what lets each e2e locator say which it means, rather than depending on DOM order. */}
      <ol
        aria-label={t(locale, "Getting a tunnel, in three steps")}
        className="mt-9 grid grid-cols-[repeat(auto-fit,minmax(280px,1fr))] gap-4"
      >
        {STEPS.map((step) => (
          <li
            key={step.n}
            className="flex flex-col gap-3 rounded-xl border border-hair bg-card p-6 shadow-card"
          >
            {/* **A green-tinted rounded square, not a grey pill** (defect 93). The design gives the
                step number a 26px box at radius 8 with a green fill, a green hairline and the number
                in mono 600 — the same tint the request-path diagram uses for the machine. It rendered
                as a 28px grey capsule, which reads as a tag rather than a step. */}
            <span
              aria-hidden="true"
              className="inline-flex size-[26px] shrink-0 items-center justify-center self-start rounded-[8px] border border-green/40 bg-green/18 font-mono font-title text-[12px] text-green"
            >
              {step.n}
            </span>
            <h3 className="font-semibold text-base leading-[1.25] tracking-[-0.02em] text-text">
              {t(locale, step.title)}
            </h3>
            {/* Backticks in the copy render as code through `inlineMarkdown` — the same helper the error
                pages use, so the two places prose carries markup share one renderer. */}
            <p className="text-[13.5px] leading-[1.6] text-muted">
              {inlineMarkdown(t(locale, step.description))}
            </p>
          </li>
        ))}
      </ol>

      <Chain locale={locale} />
    </section>
  )
}
