import { ErrorsView, errorsMetadata } from "../../components/errors-view"

/** The error index in English; `components/errors-view.tsx` is the page, `app/[lang]/errors` the others. */
export const metadata = errorsMetadata("en")

export default function ErrorsIndexPage() {
  return <ErrorsView locale="en" />
}
