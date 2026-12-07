import type { Metadata } from "next"
import { notFound } from "next/navigation"

import { DocsView, docsMetadata, docsStaticParams } from "../../../../components/docs-view"
import { isLocale, LOCALES } from "../../../../content/i18n"

/** The docs in every language but English, which is `/docs` (ADR-0107). */
export function generateStaticParams(): Array<{ lang: string; slug: string[] }> {
  return LOCALES.filter((locale) => locale !== "en").flatMap((lang) =>
    docsStaticParams().map(({ slug }) => ({ lang, slug })),
  )
}

export const dynamicParams = false

interface PageProps {
  readonly params: Promise<{ readonly lang: string; readonly slug?: string[] }>
}

export async function generateMetadata({ params }: PageProps): Promise<Metadata> {
  const { lang, slug } = await params
  return isLocale(lang) && lang !== "en" ? docsMetadata(lang, slug) : { title: "Not found — NPort" }
}

export default async function LocalizedDocsPage({ params }: PageProps) {
  const { lang, slug } = await params
  if (!isLocale(lang) || lang === "en") notFound()
  return <DocsView locale={lang} segments={slug} />
}
