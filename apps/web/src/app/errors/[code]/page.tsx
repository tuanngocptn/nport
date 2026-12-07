import type { Metadata } from "next"

import { ErrorCodeView, errorCodeMetadata } from "../../../components/error-code-view"

/**
 * One error code in English; `components/error-code-view.tsx` is the page (ADR-0107).
 *
 * `generateStaticParams` is a **re-export, not a wrapper**: the implementation lives in
 * `src/lib/error-codes.ts` where a unit test can reach it, and `dynamicParams = false` stops a Worker
 * that answers any path from being asked to render a million of them.
 */
export { errorPageParams as generateStaticParams } from "../../../lib/error-codes"

export const dynamicParams = false

interface PageProps {
  readonly params: Promise<{ readonly code: string }>
}

export async function generateMetadata({ params }: PageProps): Promise<Metadata> {
  return errorCodeMetadata("en", (await params).code)
}

export default async function ErrorCodePage({ params }: PageProps) {
  return <ErrorCodeView locale="en" slug={(await params).code} />
}
