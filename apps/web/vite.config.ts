import { cloudflare } from "@cloudflare/vite-plugin"
import { staticAssetsAdapter } from "@vinext/cloudflare/cache/static-assets-adapter"
import vinext from "vinext"
import { defineConfig, type Plugin } from "vite"

/**
 * The server list an operator joins is this deployment's own, so the docs write it as a token and the
 * build fills it in: staging's site shows staging's list, production's shows production's. Replaced
 * before MDX compiles, so it reaches code blocks and the copy button too. `CLOUDFLARE_ENV` is what
 * `deploy.yml` builds with; a local build reads as production.
 */
const SERVER_LIST =
  process.env.CLOUDFLARE_ENV === "staging" ? "https://api.nport.online" : "https://api.nport.link"

function serverList(): Plugin {
  return {
    name: "nport-server-list",
    enforce: "pre",
    transform(code, id) {
      if (/\.mdx($|\?)/.test(id)) return code.replaceAll("%SERVER_LIST%", SERVER_LIST)
    },
  }
}

/**
 * vinext builds the Next.js App Router source in `src/app` on Vite (ADR-0081).
 *
 * **Every route is prerendered and served from Workers Static Assets.** This is ADR-0048 again, on a
 * different adapter: a prerendered page is stored in a cache *and read back from it on every request*,
 * so with no cache the Worker would render all 33 `/errors/[code]` pages on demand — or, if rendering
 * failed, 404 them. `staticAssetsAdapter()` copies the prerendered HTML and RSC payloads into the client
 * output and serves them through a read-only cache: no namespace, no bucket, no binding to provision,
 * and a route that starts wanting real revalidation fails loudly instead of serving a stale page.
 *
 * It also keeps the OpenGraph card off the request path. Rendering it through Satori and resvg on every
 * request would not fit a free-plan Worker's CPU budget, and the card is the same bytes until the next
 * deploy.
 *
 * MDX needs no entry here: vinext sees `.mdx` files and registers `@mdx-js/rollup` itself, resolving
 * components from `src/mdx-components.tsx` the way `@next/mdx` did.
 */
export default defineConfig({
  plugins: [
    serverList(),
    vinext({
      cache: { cdn: staticAssetsAdapter() },
      prerender: { routes: "*" },
    }),
    // The RSC environment runs in workerd, so `next dev` bugs that only show up in the Worker show up
    // in `vite dev` too.
    cloudflare({
      viteEnvironment: { name: "rsc", childEnvironments: ["ssr"] },
    }),
  ],
})
