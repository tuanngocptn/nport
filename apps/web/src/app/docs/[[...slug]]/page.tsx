import type { Metadata } from "next"

import { DocsView, docsMetadata, docsStaticParams } from "../../../components/docs-view"

/** The docs in English; `components/docs-view.tsx` is the page, and `app/[lang]/docs` the others. */
export const generateStaticParams = docsStaticParams

export const dynamicParams = false

interface PageProps {
  readonly params: Promise<{ readonly slug?: string[] }>
}

export async function generateMetadata({ params }: PageProps): Promise<Metadata> {
  return docsMetadata("en", (await params).slug)
}

export default async function DocsPage({ params }: PageProps) {
  return <DocsView locale="en" segments={(await params).slug} />
}
