import type { Locale } from "../../content/i18n"
import { t } from "../../content/i18n"
import { shippingCompareRows } from "../../content/site"

/**
 * `#compare` — the ngrok table. Design: `docs/mockup/site/index.html`.
 *
 * **Placing this was an open decision** (`apps/web/CLAUDE.md` rule 1): the v2 section order has no slot
 * for it, and the mockup puts it between features and download. Kept there, which in the fixed order means
 * after `#features` and immediately before the CTA — so the v2 sequence is intact and the new section
 * slots into the one gap it leaves.
 *
 * That position is also the strongest one available: a reader who has just seen what NPort does and where
 * it runs is exactly the one asking how it differs. Moving it earlier would argue with a competitor
 * before saying what the product is.
 *
 * Every row is checkable against something in this repository. The design's `Request inspector` row is
 * withheld until Phase 4: a table that names a competitor is the last place to be optimistic.
 */
export function Compare({ locale }: { readonly locale: Locale }) {
  return (
    <section
      id="compare"
      className="mx-auto max-w-[900px] px-5 pt-[72px] min-[760px]:px-6 min-[760px]:pt-[104px]"
    >
      {/* The design puts an eyebrow above every section heading — green, 590/11px, uppercase at
          `.09em` — and the site had never drawn one anywhere (defect 68). The wrapper is the
          mockup's own: a column with a 12px gap, 36px clear of what follows. */}
      <div className="flex flex-col gap-3">
        <span className="text-[11px] font-semibold uppercase tracking-[0.09em] text-green">
          {t(locale, "Comparison")}
        </span>
        <h2 className="font-display text-2xl font-title tracking-tight text-text sm:text-3xl">
          {t(locale, "NPort vs ngrok")}
        </h2>
      </div>

      {/* Scrolls inside itself rather than widening the page, which is the rule for any wide block. */}
      <div className="mt-9 overflow-x-auto rounded-xl border border-hair bg-card shadow-card">
        <table className="w-full table-fixed text-left text-sm">
          {/* **The design fixes these proportions and ours let the browser guess** (defect 111).
              `cmpCols` is `1.6fr 1fr 1fr`, narrowing to `1.4fr .8fr .8fr` below 560px — so the feature
              column always takes a little under half and the two value columns split the rest evenly.
              An auto-sized table instead sizes by *content*, which makes the columns move whenever a
              string changes: "Free tier, limited" was setting the ngrok column's width.

              A `<colgroup>` rather than widths on the cells, because the proportion is a property of
              the column and not of any row — and `table-fixed`, without which the browser is free to
              ignore all of it. The `<table>` itself stays: this is tabular data with a caption, a
              header scope and a row scope, and the design's grid is a layout choice rather than a
              semantic one. */}
          <colgroup>
            <col className="w-[46.6667%] min-[560px]:w-[44.4444%]" />
            <col className="w-[26.6667%] min-[560px]:w-[27.7778%]" />
            <col className="w-[26.6667%] min-[560px]:w-[27.7778%]" />
          </colgroup>
          <caption className="sr-only">
            {t(
              locale,
              "How NPort compares to ngrok on price, subdomains, accounts, concurrency and self-hosting.",
            )}
          </caption>
          {/* The design's header is an **eyebrow row** — 11px, 590, uppercase, `.07em` — with the NPort
              column in green, not a sentence-case 14px row (defect 92). Same treatment §3 gives every
              other eyebrow on this page, which is why it reads as a label rather than a first row. */}
          <thead>
            <tr className="border-b border-hair">
              <th
                scope="col"
                className="px-5 py-3.5 font-semibold text-[11px] leading-none uppercase tracking-[0.07em] text-muted"
              >
                {t(locale, "Feature")}
              </th>
              <th
                scope="col"
                className="px-5 py-3.5 font-semibold text-[12.5px] leading-none text-green normal-case"
              >
                NPort
              </th>
              <th
                scope="col"
                className="px-5 py-3.5 font-semibold text-[12.5px] leading-none text-muted normal-case"
              >
                ngrok
              </th>
            </tr>
          </thead>
          {/* **Both value columns are mono, and NPort's is green** — the design sets every value in
              `SF Mono` at 500 and colours ours with the accent, which is the emphasis the section
              exists for. They were sans, white and muted. The feature column is 450 (`font-link`), the
              weight §3's prose does not name. Rows take the hover the design gives them. */}
          <tbody>
            {shippingCompareRows().map((row) => (
              <tr
                key={t(locale, row.feature)}
                className="border-b border-hair transition-colors duration-160 ease-plain last:border-0 hover:bg-hover-row hover:shadow-hover-row-spec"
              >
                <th
                  scope="row"
                  className="px-5 py-3.5 font-link text-[13.5px] leading-[1.4] text-text"
                >
                  {t(locale, row.feature)}
                </th>
                <td className="px-5 py-3.5 font-mono font-numeric text-[13px] leading-[1.4] text-green">
                  {t(locale, row.nport)}
                </td>
                <td className="px-5 py-3.5 font-mono text-[13px] leading-[1.4] text-muted">
                  {t(locale, row.ngrok)}
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>

      <p className="mt-3 text-xs text-muted">
        {t(
          locale,
          "Compared against ngrok's published free tier. If something here is out of date, please open an issue — a comparison that has gone stale is worse than none.",
        )}
      </p>
    </section>
  )
}
