import type { NextConfig } from "vinext"

/**
 * vinext reads this file the way Next would (ADR-0081). Most of what lived here was for the Next
 * compiler and OpenNext and has no meaning on Vite: `transpilePackages` (Vite compiles workspace TS
 * source as-is), `typescript.ignoreBuildErrors` and `useTypeScriptCli` (vinext does not type-check;
 * `pnpm typecheck` does), the `@next/mdx` wrapper (vinext registers MDX itself), and the `/embed`
 * rewrite (the embedded demo is gone with the web desktop app, ADR-0074).
 */

/**
 * **Staging asks not to be indexed.** It serves the same pages as production, and it is where a site
 * describing an unreleased CLI goes first — a search engine or an answer engine quoting it would send
 * people to instructions that do not work yet. `CLOUDFLARE_ENV` is what `deploy.yml` builds with, so the
 * choice is made at build time; a local build has it unset and behaves like production.
 *
 * A header rather than `Disallow` in robots.txt: a crawler has to fetch a page to see `noindex`, and a
 * disallowed URL can still be indexed from links elsewhere.
 */
const STAGING = process.env.CLOUDFLARE_ENV === "staging"

const config: NextConfig = {
  reactStrictMode: true,
  async headers() {
    return STAGING
      ? [{ source: "/:path*", headers: [{ key: "X-Robots-Tag", value: "noindex, nofollow" }] }]
      : []
  },
}

export default config
