import { DIRECTORY, directoryResponse } from "../../../lib/directory"

/** Answered per request: the directory changes every minute, not with the site. */
export const dynamic = "force-dynamic"

/**
 * `/api/nodes` — the node directory, for the embedded demo's Servers screen and capacity meter
 * (ADR-0121). Same origin as the demo, because the registry sends no CORS header.
 *
 * **Cached here for a minute, and that is load-bearing.** Every visitor's request reaches the
 * registry from this Worker, so without it a busy hour would be one source and trip the gateway's
 * per-source rate limit (60 a minute). With it the registry sees about one request a minute per
 * Cloudflare location. Only a good answer is stored; a 502 is retried by the next visitor.
 */
export async function GET(): Promise<Response> {
  const cache = await caches.open("nport-directory")
  const hit = await cache.match(DIRECTORY)
  if (hit) return hit
  const response = await directoryResponse()
  if (response.ok) await cache.put(DIRECTORY, response.clone())
  return response
}
