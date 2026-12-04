import { assetFor, MANIFEST, RELEASES } from "../../../lib/download"

/** Answered per request: the newest build changes with every desktop release, not with the site. */
export const dynamic = "force-dynamic"

/**
 * `/download/<target>` — a 302 to the newest desktop build for that target, read from the updater's
 * manifest (ADR-0088). When there is none yet, or GitHub does not answer, the releases page.
 */
export async function GET(
  _request: Request,
  { params }: { readonly params: Promise<{ readonly target: string }> },
): Promise<Response> {
  const { target } = await params
  let asset: string | undefined
  try {
    const response = await fetch(MANIFEST)
    if (response.ok) asset = assetFor(await response.json(), target)
  } catch {
    // Unreachable or not JSON: the releases page below is the answer either way.
  }
  return Response.redirect(asset ?? RELEASES, 302)
}
