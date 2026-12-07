import type { Locale } from "../../content/i18n"
import { t } from "../../content/i18n"
import { shippingFaqs } from "../../content/site"

/**
 * `#faq` — the questions, visible.
 *
 * **This section is not in the mockup.** It exists because `apps/web/CLAUDE.md` rule 3 requires a
 * `FAQPage` JSON-LD block and Google requires that block's Q&A to be visible on the page carrying it.
 * v2 satisfied the first half and not the second: five questions in the markup, none rendered anywhere.
 * Copying that would have shipped structured data describing content the site does not have.
 *
 * **Placed after the CTA rather than inside the sequence**, which is the least invasive answer to rule 1.
 * `#compare` was inserted mid-sequence because the mockup shows it there; the mockup has no FAQ at all,
 * so there is no designed position to honour — and appending keeps navbar → hero → how → features →
 * powered-by → CTA at the same depth it converts at. Whoever reached the CTA and did not click is also
 * exactly the reader with a question left.
 *
 * Not in the navbar for the same reason: the mockup specifies that bar, and `#faq` still resolves for
 * anyone linking to it.
 *
 * `<details>` rather than a client component — disclosure is native, so this stays a server component
 * (rule 5) and the answers are in the HTML for a crawler whether or not they are open.
 *
 * **Every value here comes from `compare.tsx`, and none of it from Tailwind's scale** (defect 122).
 * The design draws no FAQ, so there is no line to transcribe — and "no design" was read as "no
 * numbers", leaving this the one section on a designed page built from `max-w-3xl`, `text-2xl`,
 * `mt-8`, `rounded-lg` and `text-sm leading-relaxed`. It showed: a third distinct left edge, a
 * heading with no eyebrow, and rows a different height from the ones directly above them.
 *
 * `#compare` is the nearest thing the design *does* draw — a bordered card of rows in a container
 * narrower than the page's — so its container, its 9px gap to the block, its radius, its row padding
 * and its `.16s` row hover are what this takes. Copying the neighbour is transcription at one
 * remove; picking the closest Tailwind step is the substitution defects 107, 109, 110 and 111 all
 * were.
 *
 * **The eyebrow is the one extension rather than a copy.** The design gives one to every section it
 * draws, and it draws no FAQ; adding one makes an addition look like it belongs instead of bolted
 * on. It is deliberately absent from `typography.spec.ts`'s list, which asserts the sections *the
 * design gives* an eyebrow — a fourth entry there would quietly promote a choice of ours into a
 * claim about the mockup.
 */
export function Faq({ locale }: { readonly locale: Locale }) {
  return (
    <section
      id="faq"
      className="mx-auto max-w-[900px] px-5 pt-[72px] min-[760px]:px-6 min-[760px]:pt-[104px]"
    >
      <div className="flex flex-col gap-3">
        <span className="text-[11px] font-semibold uppercase tracking-[0.09em] text-green">
          {t(locale, "Questions")}
        </span>
        <h2 className="font-display text-2xl font-title tracking-tight text-text sm:text-3xl">
          {t(locale, "Questions people actually ask.")}
        </h2>
      </div>

      {/* Not a `<dl>`: a definition list may only contain `dt`/`dd`/`div`, so wrapping each pair in a
          `<details>` would be invalid HTML — and invalid markup around a `FAQPage` block is the one place
          it matters, since that is what a crawler parses to check the questions are really here. */}
      <div className="mt-9 divide-y divide-hair overflow-hidden rounded-xl border border-hair bg-card shadow-card">
        {shippingFaqs().map((entry) => (
          <details
            key={entry.question}
            className="group px-5 py-3.5 transition-colors duration-160 ease-plain hover:bg-hover-row hover:shadow-hover-row-spec"
          >
            <summary className="flex cursor-pointer items-center justify-between gap-4 marker:content-none [&::-webkit-details-marker]:hidden">
              {/* The compare table's row label, which is the same thing in the same place: 450 at
                  13.5px. `font-semibold` here was heavier than any row label on the page. */}
              <h3 className="font-link text-[13.5px] leading-[1.4] text-text">
                {t(locale, entry.question)}
              </h3>
              <span
                aria-hidden="true"
                className="font-mono text-[13px] leading-[1.4] text-muted transition-transform duration-220 ease-np group-open:rotate-45"
              >
                +
              </span>
            </summary>
            <p className="mt-2.5 text-[13px] leading-[1.6] text-muted">{t(locale, entry.answer)}</p>
          </details>
        ))}
      </div>
    </section>
  )
}
