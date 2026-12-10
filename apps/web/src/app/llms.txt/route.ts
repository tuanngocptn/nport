import { docSummaries } from "../../content/docs"
import { llmsTxt } from "../../lib/llms"

/** Prerendered with every other route: the file only changes when the content does. */
export const dynamic = "force-static"

/** `/llms.txt` — `src/lib/llms.ts` builds it from each doc's `meta`. */
export async function GET(): Promise<Response> {
  return new Response(llmsTxt(await docSummaries()), {
    headers: { "content-type": "text/plain; charset=utf-8" },
  })
}
