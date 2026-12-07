import type { Metadata } from "next"
import { notFound } from "next/navigation"

import { HomePage } from "../../components/home"
import { isLocale, LOCALES } from "../../content/i18n"
import { homeMetadata } from "../../lib/seo"

/**
 * The home page in every language but English, which is `/` (ADR-0107).
 *
 * Prerendered per language, and nothing else matches: a static route (`/docs`, `/errors`) always wins
 * over this segment, and `dynamicParams = false` makes any other single segment a 404.
 */
export function generateStaticParams(): Array<{ lang: string }> {
  return LOCALES.filter((locale) => locale !== "en").map((lang) => ({ lang }))
}

export const dynamicParams = false

interface PageProps {
  readonly params: Promise<{ readonly lang: string }>
}

export async function generateMetadata({ params }: PageProps): Promise<Metadata> {
  const { lang } = await params
  return isLocale(lang) && lang !== "en" ? homeMetadata(lang) : { title: "Not found — NPort" }
}

export default async function LocalizedHome({ params }: PageProps) {
  const { lang } = await params
  if (!isLocale(lang) || lang === "en") notFound()
  return <HomePage locale={lang} />
}
