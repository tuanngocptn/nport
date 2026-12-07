import type { Metadata } from "next"
import { notFound } from "next/navigation"

import { ErrorsView, errorsMetadata } from "../../../components/errors-view"
import { isLocale, LOCALES } from "../../../content/i18n"

/** The error index in every language but English, which is `/errors` (ADR-0104). */
export function generateStaticParams(): Array<{ lang: string }> {
  return LOCALES.filter((locale) => locale !== "en").map((lang) => ({ lang }))
}

export const dynamicParams = false

interface PageProps {
  readonly params: Promise<{ readonly lang: string }>
}

export async function generateMetadata({ params }: PageProps): Promise<Metadata> {
  const { lang } = await params
  return isLocale(lang) && lang !== "en" ? errorsMetadata(lang) : { title: "Not found — NPort" }
}

export default async function LocalizedErrorsPage({ params }: PageProps) {
  const { lang } = await params
  if (!isLocale(lang) || lang === "en") notFound()
  return <ErrorsView locale={lang} />
}
