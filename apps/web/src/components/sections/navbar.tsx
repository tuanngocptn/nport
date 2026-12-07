import Link from "next/link"

import type { Locale } from "../../content/i18n"
import { homeAnchor, homePath, localePath, t } from "../../content/i18n"
import { LINKS } from "../../content/site"
import { LanguageSwitch } from "../language-switch"
import { GitHubMark } from "../marks"

/**
 * The top bar. Design: `docs/mockup/site/index.html`.
 *
 * The mockup's nav is `How it works · Features · vs ngrok · GitHub · Buy me a coffee · Download`. Kept,
 * minus nothing — every destination exists.
 *
 * That last sentence was false for as long as it has existed: **there was no coffee pill here at all**,
 * so the nav claimed to have dropped nothing while having dropped the one item the design draws in a
 * saturated accent. Defect 65. It is back, at the mockup's own geometry (`docs/mockup/site/index.html` line 48)
 * rather than approximated — the same correction `apps/desktop` needed in defect 61.
 *
 * **A floating capsule, not a full-bleed bar** (defect 106). `docs/mockup/site/index.html` lines 35–36
 * draw a transparent sticky wrapper — `justify-content:center`, `padding:14px 20px` — holding a
 * pill that shrinks to its own content: radius 999, its own glass, a hairline rim and an
 * elevation of its own. This was a `<header>` spanning the viewport with a bottom hairline,
 * which is the one shape the design does not use anywhere.
 *
 * **The colour is the token, not the mockup's literal.** The design writes
 * `background:rgba(30,30,34,.55)` unconditionally, because the site mockup is drawn dark-only;
 * this site has a complete light theme, so transcribing that literal would paint a dark capsule
 * on a white page. `--np-window` is §2's glass for exactly this surface and moves with the
 * theme — the same call defect 95 made about the backdrop's blooms.
 */
/**
 * `locale` is the page's language and `path` its English path, so the switcher can offer the same page
 * in the others (ADR-0107).
 */
export function Navbar({
  locale = "en",
  path = "/",
}: {
  readonly locale?: Locale
  readonly path?: string
} = {}) {
  const lang = locale
  return (
    <header className="sticky top-0 z-50 flex justify-center px-5 py-3.5">
      <nav
        aria-label="Main"
        // **`flex-wrap` and `justify-center` are the design's own**, and leaving them off is what
        // forced the choice below to be made at all (defect 124). `docs/mockup/site/index.html` line 36 sets
        // `flex-wrap:wrap; justify-content:center` on this capsule: when its three groups stop
        // fitting on one line, the design lets it become two lines. Without that it can only be
        // solved by dropping something.
        className="flex max-w-full flex-wrap items-center justify-center gap-3.5 rounded-pill border border-rim bg-window py-[9px] pr-2.5 pl-4 text-sm shadow-nav backdrop-blur-[40px] backdrop-saturate-[190%]"
      >
        {/* **The design's brand is the mark and the word, and this was the word alone** (defect 93).
            `docs/mockup/site/index.html` line 38 puts a 19px logo beside it — the same pair §10 requires and
            defect 70 shipped to the footer, in the one place on the page a reader looks for it first.
            Both variants with a literal `src` and a `display` toggle, per §10: a templated `src`
            404s during render. */}
        <Link
          href={homePath(lang)}
          className="flex items-center gap-2 font-display text-base font-semibold text-text"
        >
          <img
            src="/nport-logo-dark.png"
            alt=""
            aria-hidden="true"
            width={19}
            height={19}
            className="np-logo-dark"
          />
          <img
            src="/nport-logo-light.png"
            alt=""
            aria-hidden="true"
            width={19}
            height={19}
            className="np-logo-light"
          />
          NPort
        </Link>

        {/* Hidden on small screens rather than collapsed into a menu: a menu needs client JS, and
            every destination here is also reachable from the page itself (rule 5).

            **Below 760, which is the design's own breakpoint and not Tailwind's `sm`** (defect 124).
            The mockup has no `@media` at all — its responsive rules are JavaScript, `sm = w < 760`
            and `xs = w < 560` at line 348 — so they are easy to miss and were: `sectionPad`,
            `cmpCols` and `footerCols` were transcribed by defects 107, 111 and 108, and `navLinks`
            was not. Between 640 and 760 this bar showed every link the design hides. */}
        <ul className="hidden items-center gap-5 text-muted min-[760px]:flex">
          <li>
            <a href={homeAnchor(lang, "how")} className="font-link hover:text-text">
              {t(lang, "How it works")}
            </a>
          </li>
          <li>
            <a href={homeAnchor(lang, "features")} className="font-link hover:text-text">
              {t(lang, "Features")}
            </a>
          </li>
          <li>
            <a href={homeAnchor(lang, "compare")} className="font-link hover:text-text">
              {t(lang, "vs ngrok")}
            </a>
          </li>
          {/* Not in the mockup's nav, for the same reason `#faq` is not in its sections: the design was
              drawn before there were docs to link to. A docs site with no entry point from the home page
              is the discoverability half of the bug that left 33 error pages unreachable — so this is a
              `Link`, not an anchor, and it is the only nav item that leaves the page. */}
          <li>
            <Link href={localePath(lang, "/docs")} className="font-link hover:text-text">
              {t(lang, "Docs")}
            </Link>
          </li>
          {/* **GitHub belongs to this group, not to the buttons** (defect 124). The mockup puts it
              last inside `navLinks` — with its mark, at the same 450/13px as its neighbours — so it
              is one of the four things that disappear on a narrow screen. Ours had it beside
              Download in the always-visible group, which inverted the design exactly: on a phone the
              bar showed the link the design hides and hid the pill the design keeps. */}
          <li>
            <a
              href={LINKS.github}
              target="_blank"
              rel="noopener noreferrer"
              className="flex items-center gap-1.5 font-link hover:text-text"
            >
              <GitHubMark className="shrink-0" />
              GitHub
            </a>
          </li>
        </ul>

        <div className="flex items-center gap-2">
          <LanguageSwitch locale={lang} path={path} />
          {/* §5: solid, not glass — the coffee pill is a true accent button. Cookie at 22px with the
              cup glyph, per §8's rule that a Buy Me a Coffee label is never set in the UI face.

              **Never hidden.** This carried `hidden … sm:flex` on the argument that at 375px the pill
              and Download do not both fit and "Download is the one the page is for" — reasonable, and
              not what the design says. The mockup keeps this pill at every width and wraps the
              capsule instead, which is the line above. It is also the wrong thing to drop: §8 says
              state the reason with the ask, "No paid tier. Coffees cover the server bill", and this
              is the ask. */}
          <a
            href={LINKS.coffee}
            target="_blank"
            rel="noopener noreferrer"
            className="flex items-center gap-[7px] rounded-pill bg-coffee py-[7px] pr-4 pl-3 text-coffee-ink shadow-coffee-pill transition-transform duration-200 ease-np hover:-translate-y-px"
          >
            <img src="/buy-me-a-coffee.png" alt="" width={13} height={19} className="shrink-0" />
            <span className="font-coffee text-[22px] leading-none">Buy me a coffee</span>
          </a>
          <a
            href={homeAnchor(lang, "download")}
            className="rounded-pill bg-linear-to-b from-green-hi to-green-lo px-4 py-2 font-semibold text-on-accent shadow-green"
          >
            {t(lang, "Download")}
          </a>
        </div>
      </nav>
    </header>
  )
}
