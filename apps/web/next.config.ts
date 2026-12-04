import type { NextConfig } from "vinext"

/**
 * vinext reads this file the way Next would (ADR-0081). Most of what lived here was for the Next
 * compiler and OpenNext and has no meaning on Vite: `transpilePackages` (Vite compiles workspace TS
 * source as-is), `typescript.ignoreBuildErrors` and `useTypeScriptCli` (vinext does not type-check;
 * `pnpm typecheck` does), the `@next/mdx` wrapper (vinext registers MDX itself), and the `/embed`
 * rewrite (the embedded demo is gone with the web desktop app, ADR-0074).
 */
const config: NextConfig = {
  reactStrictMode: true,
}

export default config
