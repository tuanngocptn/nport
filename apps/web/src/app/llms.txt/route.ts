import { DOC_PAGES, docHref, loadDoc } from "../../content/docs"
import { llmsTxt } from "../../lib/llms"

/** Prerendered with every other route: the file only changes when the content does. */
export const dynamic = "force-static"

/** `/llms.txt` — `src/lib/llms.ts` builds it; this only loads each doc's `meta`. */
export async function GET(): Promise<Response> {
  const docs = await Promise.all(
    DOC_PAGES.map(async (page) => {
      const doc = await loadDoc(page.slug)
      return {
        href: docHref(page.slug),
        title: doc?.meta.title ?? page.label,
        description: doc?.meta.description ?? "",
      }
    }),
  )
  return new Response(llmsTxt(docs), {
    headers: { "content-type": "text/plain; charset=utf-8" },
  })
}
