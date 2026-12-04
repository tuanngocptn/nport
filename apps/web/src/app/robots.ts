import type { MetadataRoute } from "next"

import { SITE_URL } from "../lib/seo"

/**
 * `/robots.txt` — v2's three lines, generated so the sitemap URL cannot drift from `sitemap.ts`.
 *
 * Everything is allowed, and there is nothing here to disallow: there are no accounts (ADR-0007), so the
 * site has no authenticated surface, no search endpoint and no per-user page. A `Disallow` rule added
 * here would be a hint that one of those had appeared.
 *
 * **AI crawlers are welcome, and `*` is what says so** — GPTBot, ClaudeBot, PerplexityBot and Google-Extended
 * included. Being quotable by answer engines is a goal (`/llms.txt` exists for them). Naming each bot here
 * would add nothing, but Cloudflare's zone-level "Block AI bots" / managed robots.txt would override this
 * file silently, so that setting must stay off for the site's zone (`docs/OPERATIONS.md`).
 *
 * It is not an access control either way — `robots.txt` is a request, and the Worker serves the same
 * bytes to a crawler that ignores it.
 */
export default function robots(): MetadataRoute.Robots {
  return {
    rules: [{ userAgent: "*", allow: "/" }],
    sitemap: `${SITE_URL}/sitemap.xml`,
  }
}
