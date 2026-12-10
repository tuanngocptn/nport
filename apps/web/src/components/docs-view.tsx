import type { Metadata } from "next"
import Link from "next/link"
import { notFound } from "next/navigation"

import { DOC_PAGES, docHref, isDocSlug, loadDoc } from "../content/docs"
import type { Locale } from "../content/i18n"
import { localePath, t } from "../content/i18n"
import { articleJsonLd, localizedMetadata } from "../lib/seo"
import { useMDXComponents } from "../mdx-components"
import { JsonLd } from "./json-ld"
import { Footer } from "./sections/footer"
import { Navbar } from "./sections/navbar"

/**
 * `/docs` and `/docs/<slug>` — the user documentation (`apps/web/CLAUDE.md` rule 9), in any language:
 * `app/docs` serves English and `app/[lang]/docs` the rest, both through this (ADR-0107).
 *
 * **An optional catch-all**, so `/docs` and `/docs/cli` are one route with one layout. The index is the
 * page whose slug is `""`, which keeps "the first doc page" and "the docs landing page" from being two
 * things that can disagree.
 *
 * `docs/mockup` does not design this surface — it specifies the marketing page's sections and nothing
 * else — so the styling comes from `packages/design-tokens` by way of `src/mdx-components.tsx`, the same
 * arrangement `/errors/[code]` uses and for the same reason.
 *
 * Static at build time, like the error pages: the content is fixed when the Worker is built, and
 * `dynamicParams = false` means a Worker that will answer `/docs/anything` is not a Worker anyone can ask
 * to render a million pages.
 */

export function docsStaticParams(): Array<{ slug: string[] }> {
  // `[]` for the index — an optional catch-all wants an empty array, not `undefined`, or Next treats the
  // entry as a missing parameter and drops `/docs` from the prerendered set.
  return DOC_PAGES.map((page) => ({ slug: page.slug === "" ? [] : [page.slug] }))
}

/** `["cli"]` → `"cli"`, `undefined` → `""`. Anything deeper is not a doc page. */
function slugFrom(segments: string[] | undefined): string | null {
  if (segments === undefined || segments.length === 0) return ""
  if (segments.length > 1) return null
  return segments[0] ?? null
}

export async function docsMetadata(
  locale: Locale,
  segments: string[] | undefined,
): Promise<Metadata> {
  const slug = slugFrom(segments)
  if (slug === null || !isDocSlug(slug)) {
    return { title: "Not found — NPort" }
  }

  const page = await loadDoc(slug, locale)
  if (page === null) {
    return { title: "Not found — NPort" }
  }

  // From the MDX file's own `meta` export rather than a second table here — the page and its title
  // cannot drift if there is only one of them.
  return localizedMetadata(
    locale,
    docHref(slug),
    `${page.meta.title} — NPort`,
    page.meta.description,
  )
}

export async function DocsView({
  locale,
  segments,
}: {
  readonly locale: Locale
  readonly segments: string[] | undefined
}) {
  const slug = slugFrom(segments)
  if (slug === null || !isDocSlug(slug)) {
    notFound()
  }

  const page = await loadDoc(slug, locale)
  if (page === null) {
    notFound()
  }

  const Content = page.default
  // Passed explicitly: vinext compiles MDX with `@mdx-js/rollup` and no provider, so nothing would
  // pick `src/mdx-components.tsx` up by convention the way `@next/mdx` did, and the page would render
  // unstyled (`e2e/docs.spec.ts` caught exactly that).
  const components = useMDXComponents({}, locale)

  return (
    <>
      <Navbar locale={locale} path={docHref(slug)} />
      <div className="mx-auto flex max-w-5xl gap-10 px-6 py-12">
        <Sidebar locale={locale} current={slug} />
        <main className="min-w-0 flex-1">
          <JsonLd
            blocks={articleJsonLd(locale, docHref(slug), page.meta.title, page.meta.description, {
              name: t(locale, "Docs"),
              path: "/docs",
            })}
          />
          <Content components={components} />
        </main>
      </div>
      <Footer locale={locale} />
    </>
  )
}

function Sidebar({ locale, current }: { locale: Locale; current: string }) {
  return (
    // Hidden below `sm` rather than collapsed into a menu: a menu needs client JS (rule 5), and with two
    // pages the cost of hiding it is that a phone reader scrolls to the footer to find the other one.
    <nav aria-label="Documentation" className="hidden w-44 shrink-0 sm:block">
      <ul className="sticky top-20 space-y-1 text-sm">
        {DOC_PAGES.map((page) => (
          <li key={page.slug}>
            <Link
              href={localePath(locale, docHref(page.slug))}
              // `aria-current` and not only a colour: the current page has to be announced, not just
              // look different (rule 10's spirit).
              aria-current={page.slug === current ? "page" : undefined}
              // **Selected is §5's tinted glass, not a grey chip** (defect 127). This was `bg-chip`,
              // which is the same mistake defect 102 fixed on the desktop app's sidebar: §5 says
              // "Selected is tinted glass, not a solid fill", gives the green and the specular edge
              // per theme, and names *sidebar nav* as the first place it applies. The mockup draws no
              // docs page, so — as with `#faq` (defect 122) — the authority is the nearest rule that
              // does cover it, and here the design system covers it by name. The two sidebars in the
              // product now agree.
              className={
                page.slug === current
                  ? "block rounded-md bg-selected px-3 py-1.5 font-medium text-text shadow-selected-spec"
                  : "block rounded-md px-3 py-1.5 text-muted transition-colors duration-160 ease-plain hover:bg-hover-row hover:text-hover-text hover:shadow-hover-row-spec"
              }
            >
              {t(locale, page.label)}
            </Link>
          </li>
        ))}
      </ul>
    </nav>
  )
}
