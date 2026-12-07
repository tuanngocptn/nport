import type { Metadata } from "next"
import { notFound } from "next/navigation"

import { ErrorCodeView, errorCodeMetadata } from "../../../../components/error-code-view"
import { isLocale, LOCALES } from "../../../../content/i18n"
import { errorPageParams } from "../../../../lib/error-codes"

/** One error code in every language but English, which is `/errors/<code>` (ADR-0104). */
export function generateStaticParams(): Array<{ lang: string; code: string }> {
  return LOCALES.filter((locale) => locale !== "en").flatMap((lang) =>
    errorPageParams().map(({ code }) => ({ lang, code })),
  )
}

export const dynamicParams = false

interface PageProps {
  readonly params: Promise<{ readonly lang: string; readonly code: string }>
}

export async function generateMetadata({ params }: PageProps): Promise<Metadata> {
  const { lang, code } = await params
  return isLocale(lang) && lang !== "en"
    ? errorCodeMetadata(lang, code)
    : { title: "Not found — NPort" }
}

export default async function LocalizedErrorCodePage({ params }: PageProps) {
  const { lang, code } = await params
  if (!isLocale(lang) || lang === "en") notFound()
  return <ErrorCodeView locale={lang} slug={code} />
}
