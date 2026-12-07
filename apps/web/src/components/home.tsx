import type { Locale } from "../content/i18n"
import { LOCALE_INFO } from "../content/i18n"
import { homeJsonLd } from "../lib/seo"
import { JsonLd } from "./json-ld"
import { ClosingCta } from "./sections/closing-cta"
import { Compare } from "./sections/compare"
import { Faq } from "./sections/faq"
import { Features } from "./sections/features"
import { Footer } from "./sections/footer"
import { Hero } from "./sections/hero"
import { HowItWorks } from "./sections/how-it-works"
import { LiveDemo } from "./sections/live-demo"
import { Navbar } from "./sections/navbar"

/**
 * The marketing page in one language, served at `/` and at `/[lang]` (ADR-0104).
 *
 * `display: contents` so the wrapper exists only to carry `lang`: the root layout's `<html lang="en">`
 * is shared by every route, and the layout's script corrects it for readers that run JavaScript.
 */
export function HomePage({ locale }: { readonly locale: Locale }) {
  return (
    <div lang={LOCALE_INFO[locale].htmlLang} className="contents">
      <JsonLd blocks={homeJsonLd(locale)} />
      <Navbar locale={locale} />
      <main>
        <Hero locale={locale} />
        <LiveDemo locale={locale} />
        <HowItWorks locale={locale} />
        <Features locale={locale} />
        <Compare locale={locale} />
        <ClosingCta locale={locale} />
        <Faq locale={locale} />
      </main>
      <Footer locale={locale} />
    </div>
  )
}
