import { nodeListResponseSchema } from "@nport/contract"

/**
 * Production's node directory: the list the desktop app's Servers screen and capacity meter read
 * (ADR-0121). A URL, not a secret. Staging's site reads it too: the embed shows the network people
 * actually use, and staging's directory is a canary node nobody tunnels through.
 */
export const DIRECTORY = "https://gw.nport.link/v1/nodes"

/** How long one copy is reused: the registry's own `cache-control: max-age`. */
export const MAX_AGE_SECONDS = 60

/**
 * The directory as this site serves it at `/api/nodes`, for the embedded demo (ADR-0121): fetched
 * from the registry, checked against the contract, and re-serialised, so only fields the contract
 * names reach the page. Anything else is a 502 and the demo keeps its sample servers.
 */
export async function directoryResponse(load: typeof fetch = fetch): Promise<Response> {
  let body: unknown
  try {
    const response = await load(DIRECTORY, { headers: { accept: "application/json" } })
    if (!response.ok) return unavailable()
    body = await response.json()
  } catch {
    return unavailable()
  }
  const parsed = nodeListResponseSchema.safeParse(body)
  if (!parsed.success) return unavailable()
  return Response.json(parsed.data, {
    headers: { "cache-control": `public, max-age=${MAX_AGE_SECONDS}` },
  })
}

function unavailable(): Response {
  return new Response(null, { status: 502, headers: { "cache-control": "no-store" } })
}
