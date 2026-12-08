import type { Locale } from "../content/i18n"
import { LOCALE_INFO, LOCALES, localePath, t } from "../content/i18n"

/**
 * The language menu in the navbar, on every page: a `<details>` of plain links, so it needs no client
 * JS (rule 5). Each option is the page being read, in that language: `path` is its English path.
 *
 * Opaque `bg-page` rather than the download menu's glass: it sits over the navbar's own backdrop
 * filter, where a second blur does nothing and the headline shows through.
 *
 * `data-lang` is what the layout's script listens for: a language picked here is remembered, and
 * beats the browser's own on the next visit to `/`.
 */
export function LanguageSwitch({
  locale,
  path = "/",
}: {
  readonly locale: Locale
  readonly path?: string
}) {
  return (
    <details className="group relative">
      <summary
        aria-label={`${t(locale, "Language")}: ${LOCALE_INFO[locale].label}`}
        className="flex cursor-pointer list-none items-center gap-1.5 rounded-pill border border-hair px-2.5 py-[7px] text-[12.5px] font-semibold text-muted hover:text-text [&::-webkit-details-marker]:hidden"
      >
        <svg
          viewBox="0 0 16 16"
          width="14"
          height="14"
          fill="none"
          stroke="currentColor"
          strokeWidth="1.3"
          aria-hidden="true"
        >
          <circle cx="8" cy="8" r="6.5" />
          <path d="M1.5 8h13M8 1.5c1.8 1.8 2.7 4 2.7 6.5S9.8 12.7 8 14.5M8 1.5C6.2 3.3 5.3 5.5 5.3 8s.9 4.7 2.7 6.5" />
        </svg>
        {/* Globe only on a phone: the code would wrap the navbar onto a third line. */}
        <span className="hidden min-[560px]:inline">{LOCALE_INFO[locale].short}</span>
      </summary>
      <ul className="absolute top-full right-0 z-50 mt-2 w-44 rounded-xl border border-rim bg-page p-1.5 text-left shadow-popover">
        {LOCALES.map((option) => (
          <li key={option}>
            <a
              href={localePath(option, path)}
              hrefLang={LOCALE_INFO[option].htmlLang}
              lang={LOCALE_INFO[option].htmlLang}
              data-lang={option}
              aria-current={option === locale ? "page" : undefined}
              className="flex items-center justify-between rounded-md px-2.5 py-[7px] text-[13px] text-text hover:bg-hover-row aria-[current]:bg-selected"
            >
              {LOCALE_INFO[option].label}
              {option === locale && (
                <span aria-hidden="true" className="text-green">
                  ✓
                </span>
              )}
            </a>
          </li>
        ))}
      </ul>
    </details>
  )
}
