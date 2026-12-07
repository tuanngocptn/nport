import Link from "next/link"

import type { Locale } from "../../content/i18n"
import { homeAnchor, localePath, t } from "../../content/i18n"
import { LINKS } from "../../content/site"
import { CloudflareMark, GitHubMark } from "../marks"

/**
 * The footer. Design: `docs/mockup/site/index.html`.
 *
 * No year, no version: rule 8 forbids hardcoding either, and a copyright year is the classic thing that
 * silently goes stale. The licence and the author are facts that do not move.
 *
 * **The mockup draws three coffee surfaces and this was the third** — nav, download CTA, and a *Support*
 * column here carrying §8's "state the reason with the ask". Defect 65 fixed the first two and SITE-4's
 * own scope named only those, so this column was missing entirely: no ask, and no reason. Finding it by
 * re-reading the design after believing the task was finished is the whole point of §8's rule, and
 * repeating a partial sweep is the mistake defect 64 already recorded once.
 *
 * The column headings are the design's eyebrow — 590/10.5px uppercase, `.09em` — not the body-weight
 * headings they were. All three, so the row reads as one thing.
 *
 * **The link lists still differ from the mockup's, deliberately.** It draws *Download · How it works ·
 * Features · vs ngrok*; ours keeps Docs and Error codes, for the reason `navbar.tsx` gives for its own
 * `/docs` entry: the design predates both surfaces, and a docs site with no route into it is the
 * discoverability half of the bug that left 33 error pages unreachable.
 */
export function Footer({ locale = "en" }: { readonly locale?: Locale } = {}) {
  return (
    <footer className="mx-auto mt-24 max-w-[1120px] px-6 pb-[52px]">
      <div className="grid grid-cols-1 items-start gap-x-10 gap-y-8 border-hair border-t pt-10 text-sm min-[560px]:grid-cols-2 min-[760px]:grid-cols-[1.5fr_1fr_1fr_1.3fr]">
        {/* The design's brand column: the mark beside the wordmark, the tagline, and the Cloudflare
            line. The site drew none of the three — no logo file was even in `public/`, though
            `apps/desktop` has had both variants since defect 61. §10 covers all of it. */}
        <div className="flex max-w-[300px] flex-col gap-3">
          <a
            href={homeAnchor(locale, "top")}
            className="flex items-center gap-[9px] self-start text-text"
          >
            <img
              src="/nport-logo-dark.png"
              alt="NPort"
              width={20}
              height={20}
              className="np-logo-dark shrink-0 object-contain"
            />
            <img
              src="/nport-logo-light.png"
              alt=""
              aria-hidden="true"
              width={20}
              height={20}
              className="np-logo-light shrink-0 object-contain"
            />
            <span className="font-display text-[15px] font-semibold tracking-tight">NPort</span>
          </a>

          {/* The design's sentence, to the word. It read "over Cloudflare's edge" here, which is a
              paraphrase of a line the mockup states exactly once. */}
          <p className="text-xs leading-relaxed text-muted">
            {t(locale, "Localhost on the public internet, running on Cloudflare's edge.")}
          </p>

          <span className="flex items-center gap-2 text-xs text-muted">
            <span className="flex text-cloudflare">
              <CloudflareMark />
            </span>
            {t(locale, "Powered by Cloudflare")}
          </span>
        </div>

        {/* **`contents`, so the three groups are grid items rather than one** (defect 150). This was
            `flex flex-wrap`, which made the whole nav a *single* child of a four-column grid: the
            brand took column 1, all three link groups stacked inside column 2 at 198px, and columns
            3 and 4 rendered empty on every page of the site. The grid was right — measured at
            `297.5px 198.328px 198.328px 257.828px` — and had two children to put in it.

            `display: contents` removes the nav's box and promotes its children, so the landmark and
            its label survive while the layout is the design's. It is the one property that fixes
            this without either dropping the landmark or nesting a second grid inside the first, and
            every engine this site targets has kept `display: contents` in the accessibility tree
            since 2021. It also gives the design's other two widths for free: four rows below 560,
            two by two below 760. */}
        <nav aria-label="Footer" className="contents">
          <div>
            <h2 className="text-[10.5px] font-semibold uppercase tracking-[0.09em] text-muted">
              {t(locale, "Product")}
            </h2>
            <ul className="mt-2 space-y-1 text-muted">
              <li>
                <a href={homeAnchor(locale, "download")} className="font-link hover:text-text">
                  {t(locale, "Download")}
                </a>
              </li>
              <li>
                <a href={homeAnchor(locale, "features")} className="font-link hover:text-text">
                  {t(locale, "Features")}
                </a>
              </li>
              <li>
                <Link href={localePath(locale, "/docs")} className="font-link hover:text-text">
                  {t(locale, "Docs")}
                </Link>
              </li>
              <li>
                <Link href={localePath(locale, "/errors")} className="font-link hover:text-text">
                  {t(locale, "Error codes")}
                </Link>
              </li>
            </ul>
          </div>
          <div>
            <h2 className="text-[10.5px] font-semibold uppercase tracking-[0.09em] text-muted">
              {t(locale, "Project")}
            </h2>
            <ul className="mt-2 space-y-1 text-muted">
              <li>
                <a
                  href={LINKS.github}
                  target="_blank"
                  rel="noopener noreferrer"
                  className="flex items-center gap-2 font-link hover:text-text"
                >
                  <GitHubMark className="shrink-0" />
                  GitHub
                </a>
              </li>
              <li>
                <a
                  href={LINKS.issues}
                  target="_blank"
                  rel="noopener noreferrer"
                  className="font-link hover:text-text"
                >
                  {t(locale, "Report an issue")}
                </a>
              </li>
            </ul>
          </div>

          {/* The mockup's third column: the ask, and the reason for it in the same breath. §8 forbids
              selling this as a plan — there is no paid tier to buy — so the sentence explains the
              economics instead. The pill is the design's smallest of the three: an 11×16 cup and a
              20px Cookie label. */}
          <div className="flex flex-col gap-3.5">
            <h2 className="text-[10.5px] font-semibold uppercase tracking-[0.09em] text-muted">
              {t(locale, "Support")}
            </h2>
            <p className="max-w-[210px] text-xs leading-relaxed text-muted">
              {t(locale, "No paid tier. Coffees cover the server bill.")}
            </p>
            <a
              href={LINKS.coffee}
              target="_blank"
              rel="noopener noreferrer"
              className="flex items-center gap-[9px] self-start rounded-pill bg-coffee py-[7px] pr-[15px] pl-[9px] text-coffee-ink transition-transform duration-200 ease-np hover:-translate-y-px"
            >
              <img src="/buy-me-a-coffee.png" alt="" width={11} height={16} className="shrink-0" />
              <span className="font-coffee text-[20px] leading-none">Buy me a coffee</span>
            </a>
          </div>
        </nav>
      </div>

      {/* Two spans, spaced apart, as the design sets them — not one sentence joined by a separator.
          The licence half is gone with DEC-6 (ADR-0068): `LICENSE` is all-rights-reserved, so the
          claim that stood here is no longer true and the page must not make it. The attribution stays
          — §8 requires it, and it was never a licence claim. Worded around the phrase itself because
          `pnpm licence:check` reads comments too. */}
      <div className="flex flex-wrap justify-between gap-x-4 gap-y-2 pt-10 text-xs text-muted">
        <span>{t(locale, "Created by Nick — Ngoc Pham")}</span>
        <span>{t(locale, "Made with ❤️ in Vietnam")}</span>
      </div>
    </footer>
  )
}
