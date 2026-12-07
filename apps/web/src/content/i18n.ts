/**
 * The site's languages: the same four as the CLI and the desktop app (ADR-0104), English at `/`.
 *
 * **Keyed by the English sentence**, not by an invented id, so a component reads as the page reads:
 * `t(locale, "How it works")`. `i18n.test.ts` collects every key the home page uses and fails if a
 * language lacks one or keeps one nothing uses — so changing an English sentence without its
 * translations is a red test, not a page that quietly falls back to English.
 *
 * Every page is translated: the home page here, the docs as MDX per language under `docs/<locale>/`,
 * and the error codes and CLI flags in `reference/<locale>.ts`, which `translations.ts` merges in.
 */

import { TRANSLATIONS } from "./translations"

export const LOCALES = ["en", "vibe", "vi", "es"] as const
export type Locale = (typeof LOCALES)[number]

interface LocaleInfo {
  /** What the switcher shows, the same names the desktop app's Settings uses. */
  readonly label: string
  readonly short: string
  /** BCP 47 for `lang=` and `hreflang`. Both Vietnamese voices are `vi`. */
  readonly htmlLang: string
  readonly ogLocale: string
}

export const LOCALE_INFO: Record<Locale, LocaleInfo> = {
  en: { label: "English", short: "EN", htmlLang: "en", ogLocale: "en_US" },
  vibe: { label: "VN Viber", short: "VIBE", htmlLang: "vi", ogLocale: "vi_VN" },
  vi: { label: "Tiếng Việt", short: "VI", htmlLang: "vi", ogLocale: "vi_VN" },
  es: { label: "Español", short: "ES", htmlLang: "es", ogLocale: "es_ES" },
}

export function isLocale(value: string): value is Locale {
  return (LOCALES as readonly string[]).includes(value)
}

/** A page in a language: `localePath("vi", "/docs")` is `/vi/docs`; English has no prefix. */
export function localePath(locale: Locale, path: string): string {
  if (locale === "en") return path
  return path === "/" ? `/${locale}` : `/${locale}${path}`
}

/** The home page in a language: `/`, `/vibe`, `/vi`, `/es`. */
export function homePath(locale: Locale): string {
  return localePath(locale, "/")
}

/** A section of the home page in a language: `/#how`, `/vi#how`. */
export function homeAnchor(locale: Locale, id: string): string {
  return locale === "en" ? `/#${id}` : `/${locale}#${id}`
}

/**
 * `hreflang` alternates for a page, given its English path. **Plain `vi` is left out**: one URL per
 * language tag, and the Vietnamese a search engine should send people to is the default voice, `vibe`
 * (ADR-0103).
 */
export function languagesFor(path: string): Record<string, string> {
  return {
    en: path,
    vi: localePath("vibe", path),
    es: localePath("es", path),
    "x-default": path,
  }
}

/** `{name}` placeholders, for sentences that carry a value. */
export function fill(template: string, vars: Readonly<Record<string, string>>): string {
  return template.replace(/\{(\w+)\}/g, (match, key: string) => vars[key] ?? match)
}

/** The sentence in `locale`; English when it has no translation, which `i18n.test.ts` forbids. */
export function t(
  locale: Locale,
  english: string,
  vars?: Readonly<Record<string, string>>,
): string {
  const text = locale === "en" ? english : (TRANSLATIONS[locale][english] ?? english)
  return vars ? fill(text, vars) : text
}
