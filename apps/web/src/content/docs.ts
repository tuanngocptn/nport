import type { Locale } from "./i18n"

/**
 * The docs registry: which pages exist, in what order, and how to load one.
 *
 * **A map rather than a directory scan**, because the route needs `generateStaticParams` at build time
 * and a Worker has no filesystem to read at request time. The order here is the nav order, which is a
 * decision no directory listing can express.
 *
 * The obvious risk is the one this repository has hit four times: a registry that drifts from the thing it
 * claims to describe. `docs.test.ts` reads `src/content/docs/` and fails if any `.mdx` file is missing
 * from this list or listed here without existing — so adding a page is two edits, and forgetting the
 * second one is a failing test rather than a page nobody can reach.
 */

export interface DocPage {
  /** URL segment. `/docs/<slug>`, and `""` for the index. */
  readonly slug: string
  /** Nav label. Shorter than the page's own `<h1>`, which `meta.title` carries. */
  readonly label: string
}

/**
 * Every page, in nav order.
 *
 * Deliberately short. `docs/` at the repo root is contributor documentation and stays there; this is the
 * set a *user* needs, and a docs site that opens with twelve links is one nobody reads the first page of.
 */
export const DOC_PAGES: readonly DocPage[] = [
  { slug: "", label: "Getting started" },
  { slug: "install", label: "Install" },
  { slug: "configuration", label: "Configuration" },
  { slug: "troubleshooting", label: "Troubleshooting" },
  { slug: "mcp", label: "AI assistants" },
  { slug: "operator", label: "Run your own server (node)" },
  { slug: "cli", label: "CLI reference" },
]

type DocModule = typeof import("./docs/index.mdx")

/** One language's pages. Literal imports, because a bundler can only follow those (see `loadDoc`). */
type Loaders = Readonly<Record<string, () => Promise<DocModule>>>

/**
 * Every page in every language, English at `docs/` and the rest under `docs/<locale>/` (ADR-0107).
 *
 * Literal `import()`s rather than a template literal, because a bundler can only follow the former:
 * `import(`../content/docs/${slug}.mdx`)` makes it include every match it can guess at, or none, and
 * which one you get is not something to leave to inference in a Worker bundle. `docs.test.ts` checks
 * that every language has exactly the registered pages.
 */
const LOADERS: Readonly<Record<Locale, Loaders>> = {
  en: {
    "": () => import("./docs/index.mdx"),
    install: () => import("./docs/install.mdx"),
    configuration: () => import("./docs/configuration.mdx"),
    troubleshooting: () => import("./docs/troubleshooting.mdx"),
    mcp: () => import("./docs/mcp.mdx"),
    operator: () => import("./docs/operator.mdx"),
    cli: () => import("./docs/cli.mdx"),
  },
  vibe: {
    "": () => import("./docs/vibe/index.mdx"),
    install: () => import("./docs/vibe/install.mdx"),
    configuration: () => import("./docs/vibe/configuration.mdx"),
    troubleshooting: () => import("./docs/vibe/troubleshooting.mdx"),
    mcp: () => import("./docs/vibe/mcp.mdx"),
    operator: () => import("./docs/vibe/operator.mdx"),
    cli: () => import("./docs/vibe/cli.mdx"),
  },
  vi: {
    "": () => import("./docs/vi/index.mdx"),
    install: () => import("./docs/vi/install.mdx"),
    configuration: () => import("./docs/vi/configuration.mdx"),
    troubleshooting: () => import("./docs/vi/troubleshooting.mdx"),
    mcp: () => import("./docs/vi/mcp.mdx"),
    operator: () => import("./docs/vi/operator.mdx"),
    cli: () => import("./docs/vi/cli.mdx"),
  },
  es: {
    "": () => import("./docs/es/index.mdx"),
    install: () => import("./docs/es/install.mdx"),
    configuration: () => import("./docs/es/configuration.mdx"),
    troubleshooting: () => import("./docs/es/troubleshooting.mdx"),
    mcp: () => import("./docs/es/mcp.mdx"),
    operator: () => import("./docs/es/operator.mdx"),
    cli: () => import("./docs/es/cli.mdx"),
  },
}

/** Loads a page's module in a language; `null` for a slug that is not a page. */
export async function loadDoc(slug: string, locale: Locale = "en"): Promise<DocModule | null> {
  const load = LOADERS[locale][slug]
  return load ? load() : null
}

export function isDocSlug(slug: string): boolean {
  return DOC_PAGES.some((page) => page.slug === slug)
}

/** The path for a slug, with no trailing slash on the index. */
export function docHref(slug: string): string {
  return slug === "" ? "/docs" : `/docs/${slug}`
}

/** Every English page's link, title and description, in nav order: what `/llms.txt` lists. */
export function docSummaries(): Promise<
  Array<{ href: string; title: string; description: string }>
> {
  return Promise.all(
    DOC_PAGES.map(async (page) => {
      const doc = await loadDoc(page.slug)
      return {
        href: docHref(page.slug),
        title: doc?.meta.title ?? page.label,
        description: doc?.meta.description ?? "",
      }
    }),
  )
}
