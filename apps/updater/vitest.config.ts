import { cloudflareTest } from "@cloudflare/vitest-pool-workers"
import { defineConfig } from "vitest/config"

/** Real `workerd`, for the Durable Object and for `crypto.subtle`'s Ed25519. `docs/TESTING.md`. */
export default defineConfig({
  plugins: [
    cloudflareTest({
      wrangler: { configPath: "./wrangler.jsonc" },
      miniflare: {
        // Test-only. Every call to GitHub or Cloudflare is answered by the test's own `fetch`.
        bindings: { CF_API_TOKEN: "test-token", CF_ACCOUNT_ID: "test-account" },
      },
    }),
  ],
})
