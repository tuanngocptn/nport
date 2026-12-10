import { DOC_PAGES, docSummaries } from "../../content/docs"
import { llmsFullTxt } from "../../lib/llms"

/** Prerendered with every other route: the file only changes when the content does. */
export const dynamic = "force-static"

// The English sources as text. Vite inlines them at build time; a Worker has no filesystem to read.
const SOURCES = import.meta.glob<string>("../../content/docs/*.mdx", {
  query: "?raw",
  import: "default",
  eager: true,
})

/** `/llms-full.txt` — `src/lib/llms.ts` builds it, in the docs' nav order. */
export async function GET(): Promise<Response> {
  const sources = DOC_PAGES.map(
    (page) => SOURCES[`../../content/docs/${page.slug || "index"}.mdx`] ?? "",
  )
  return new Response(llmsFullTxt(await docSummaries(), sources), {
    headers: { "content-type": "text/plain; charset=utf-8" },
  })
}
