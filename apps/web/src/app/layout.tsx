import type { Metadata } from "next"
import type { ReactNode } from "react"

import { SITE_DESCRIPTION, SITE_KEYWORDS, SITE_URL } from "../lib/seo"

import "./globals.css"

/**
 * Only what is true of every route. The JSON-LD is per-page and lives in `page.tsx`.
 *
 * `metadataBase` belongs here and nowhere else: it is what resolves each page's relative canonical and
 * OpenGraph URLs to absolute ones, and without it Next emits relative OG tags no crawler follows.
 *
 * **Deliberately no `alternates` and no `openGraph` here.** Next lets a page inherit whatever the layout
 * declared, so a `canonical: "/"` at this level would put `<link rel="canonical" href="https://nport.link/">`
 * on every one of the error pages and ask Google to drop every one of them — the pages every error message in the
 * product links to. Each page states its own through `pageMetadata()` instead, which is a function a test
 * can check rather than an inheritance rule someone has to remember.
 *
 * The `title` and `description` below are a fallback for a route that sets neither, not the home page's:
 * `page.tsx` states its own.
 */
export const metadata: Metadata = {
  metadataBase: new URL(SITE_URL),
  title: "NPort",
  description: SITE_DESCRIPTION,
  keywords: SITE_KEYWORDS,
  applicationName: "NPort",
}

/**
 * Sets `data-theme` before first paint.
 *
 * Inline and synchronous on purpose: anything deferred runs *after* the browser has painted, so the
 * page flashes dark then corrects itself — the one FOUC a user actually notices
 * (`apps/web/CLAUDE.md` § Gotchas). It reads a `nport-theme` key and falls through to the OS
 * preference, and it is wrapped in try/catch because `localStorage` throws outright in a Safari
 * private window rather than returning null.
 *
 * **This used to say the key is "the same one the desktop app uses", and that was false twice over**
 * (defect 73). `apps/desktop` writes no such key — it hardcodes `data-theme="dark"` in `index.html`
 * and nothing in `src/` ever writes either — and it could not: a Tauri WebView has its own origin and
 * its own `localStorage`, so nothing it stores is visible to a page served from nport.link. The key
 * is read here and written by nobody, which makes the OS preference the only branch that runs.
 */
const THEME_SCRIPT = `try{
  var t = localStorage.getItem("nport-theme");
  if (t !== "dark" && t !== "light") {
    t = matchMedia("(prefers-color-scheme: light)").matches ? "light" : "dark";
  }
  document.documentElement.setAttribute("data-theme", t);
}catch(e){}`

/**
 * The home page's language, before first paint (ADR-0107).
 *
 * On `/` only: a language picked in the switcher (`data-lang`, remembered here) wins, then the
 * browser's first language, so a Vietnamese browser lands on `/vibe` and a Spanish one on `/es`.
 * Everyone else, and every crawler, stays on the English page they asked for. It also corrects
 * `<html lang>` on a translated page, which this shared layout cannot know.
 */
const LANG_SCRIPT = `try{
  var p = location.pathname, m = p.match(/^\\/(vibe|vi|es)(\\/|$)/);
  if (m) document.documentElement.lang = m[1] === "es" ? "es" : "vi";
  document.addEventListener("click", function (e) {
    var a = e.target && e.target.closest && e.target.closest("a[data-lang]");
    if (a) localStorage.setItem("nport-lang", a.getAttribute("data-lang"));
  });
  if (p === "/") {
    var s = localStorage.getItem("nport-lang");
    if (!s) {
      var n = (navigator.languages && navigator.languages[0]) || navigator.language || "";
      s = /^vi(-|$)/i.test(n) ? "vibe" : /^es(-|$)/i.test(n) ? "es" : "en";
    }
    if (s === "vibe" || s === "vi" || s === "es") location.replace("/" + s + location.hash);
  }
}catch(e){}`

export default function RootLayout({ children }: { children: ReactNode }) {
  return (
    <html lang="en" suppressHydrationWarning>
      <head>
        {/* Inline, and therefore `dangerouslySetInnerHTML`: the script must run before first paint,
            which rules out every deferred option. The content is the string constant above — no
            user input reaches it, so there is nothing here to inject. */}
        <script dangerouslySetInnerHTML={{ __html: THEME_SCRIPT }} />
        {/* Same reasoning: a redirect after paint would flash the wrong language. */}
        <script dangerouslySetInnerHTML={{ __html: LANG_SCRIPT }} />
      </head>
      <body>
        {/* **The design's own wrapper**, and it is load-bearing rather than decorative (defect 182).
            `docs/mockup/site/index.html` opens with `position:relative;min-height:100vh` around everything,
            and the backdrop is absolute *inside* it — so the backdrop's 1180px is clipped against
            the page rather than against the viewport. This was missing, so the clip that stops the
            backdrop adding dead space had nowhere to live except `body`, where it propagated to the
            viewport and stopped the page scrolling at all. */}
        <div className="np-page">
          {/* The design's backdrop, in its own layer because §7 says so — `overflow-x:hidden` on the
              page root would break the sticky nav (defect 95). `aria-hidden` and empty: it is a
              surface, not content. */}
          <div aria-hidden="true" className="np-backdrop" />
          {children}
        </div>
      </body>
    </html>
  )
}
