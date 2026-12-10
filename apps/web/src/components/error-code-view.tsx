import { ERRORS, type ErrorDefinition } from "@nport/contract"
import type { Metadata } from "next"
import Link from "next/link"
import { notFound } from "next/navigation"

import type { Locale } from "../content/i18n"
import { localePath, t } from "../content/i18n"
import { codeFromSlug } from "../lib/error-codes"
import { inlineMarkdown } from "../lib/inline-markdown"
import { articleJsonLd, localizedMetadata } from "../lib/seo"
import { JsonLd } from "./json-ld"
import { Footer } from "./sections/footer"
import { Navbar } from "./sections/navbar"

/**
 * `/errors/<slug>` — the page every NPort error message points at.
 *
 * **This is the other end of a promise the product has been making since Phase 2a.** Every error
 * envelope the API returns carries `docsUrl: https://nport.link/errors/<slug>`, and for the seven codes
 * `apps/cli` does not translate, that URL *is* the entire remedy the user is offered — `render.rs`
 * prints `[CODE] — see: <url>` and nothing else. Thirty-three such URLs existed and none of them
 * resolved.
 *
 * **Generated from the registry, never written by hand** (invariant 7). Adding a code in
 * `packages/contract` gives it a page; there is nothing here to keep in step, which is the property
 * `docs/ERRORS.md` already relies on when it says the page behind the URL "is always current in a way a
 * hand-written translation is not".
 *
 * `docs/mockup` designs the marketing site's five sections and does not cover this page, so the
 * aesthetic here comes from `packages/design-tokens` rather than from a screen in the mockup — noted
 * because "follow the mockup" is otherwise the rule for anything visual.
 */

export function errorCodeMetadata(locale: Locale, slug: string): Metadata {
  const code = codeFromSlug(slug)
  if (!code) {
    return { title: "Unknown error code — NPort" }
  }
  const definition: ErrorDefinition = ERRORS[code]
  // Its own canonical, not the layout's (`src/lib/seo.ts`). The description is the registry's own
  // one-line cause: someone arriving here has already seen the message and wants to know what it means.
  return localizedMetadata(
    locale,
    `/errors/${slug}`,
    `${code} — NPort`,
    `${t(locale, definition.message)} ${t(locale, definition.cause)}.`,
  )
}

export function ErrorCodeView({
  locale,
  slug,
}: {
  readonly locale: Locale
  readonly slug: string
}) {
  const code = codeFromSlug(slug)
  if (!code) {
    notFound()
  }

  // Widened from the `as const satisfies` literal union. Narrowed, each entry has its own type and
  // `details` only exists on the ones that declare it — so reading it needs the interface the registry
  // satisfies rather than the literal.
  const definition: ErrorDefinition = ERRORS[code]
  const isServer = definition.origin === "server"

  return (
    <>
      {/* **The site's chrome, which these pages had none of** (defect 126). This is the page every
          error message in the product links to — for the seven codes `apps/cli` does not translate,
          this URL *is* the whole remedy — and it offered one way onward, back to the index, and no way
          to the docs or the home page at all. `docs/mockup` designs neither this surface nor `/docs`,
          so the authority is what the site already does with an undesigned page: `/docs` composes
          these two, and these routes were simply never given them. */}
      <Navbar locale={locale} path={`/errors/${slug}`} />
      <main className="mx-auto max-w-2xl px-6 py-16">
        <JsonLd
          blocks={articleJsonLd(
            locale,
            `/errors/${slug}`,
            code,
            `${t(locale, definition.message)} ${t(locale, definition.cause)}.`,
            { name: t(locale, "Error codes"), path: "/errors" },
          )}
        />
        <Link href={localePath(locale, "/errors")} className="text-sm text-muted hover:text-text">
          ← {t(locale, "All error codes")}
        </Link>

        <h1 className="mt-6 font-mono text-2xl font-semibold break-words text-text sm:text-3xl">
          {code}
        </h1>
        <p className="mt-3 text-lg text-muted">{t(locale, definition.message)}</p>

        <dl className="mt-8 flex flex-wrap gap-2">
          <Fact
            label={t(locale, "Origin")}
            value={isServer ? t(locale, "Server") : t(locale, "On your machine")}
          />
          {/* A client-side code never crosses the network, so it has no status — and showing a blank or a
            zero would imply it does. `docs/ERRORS.md` splits its tables for the same reason. */}
          {isServer && definition.status !== null ? (
            <Fact label="HTTP" value={String(definition.status)} />
          ) : null}
          <Fact
            label={t(locale, "Retry")}
            value={
              definition.retryable ? t(locale, "Worth retrying") : t(locale, "Retrying won't help")
            }
            tone={definition.retryable ? "green" : "orange"}
          />
        </dl>

        <Section title={t(locale, "What happened")}>
          <p className="text-muted">{inlineMarkdown(t(locale, definition.cause))}</p>
        </Section>

        <Section title={t(locale, "What to do")}>
          <p className="text-muted">{inlineMarkdown(t(locale, definition.action))}</p>
        </Section>

        {definition.details && definition.details.length > 0 ? (
          <Section title={t(locale, "Extra fields on this error")}>
            {/* Documented because clients are told they may rely on these keys, so the page has to say
              which ones exist rather than leaving a caller to discover them from a response. */}
            <ul className="flex flex-wrap gap-2">
              {definition.details.map((key: string) => (
                <li key={key} className="rounded-xs bg-chip px-2 py-1 font-mono text-sm text-text">
                  error.details.{key}
                </li>
              ))}
            </ul>
          </Section>
        ) : null}

        <Section title={t(locale, "Where this comes from")}>
          <p className="text-muted">
            {inlineMarkdown(
              isServer
                ? t(
                    locale,
                    "The control plane sent this in an error envelope. Check `error.code` in your code, not `error.message`, because messages are translated and can change.",
                  )
                : t(
                    locale,
                    "`nport` raised this on your machine. Nothing went over the network, so there's no request to retry and no `requestId` to quote.",
                  ),
            )}
          </p>
        </Section>
      </main>
      <Footer locale={locale} />
    </>
  )
}

function Section({ title, children }: { title: string; children: React.ReactNode }) {
  return (
    <section className="mt-8">
      <h2 className="text-sm font-semibold tracking-wide text-text uppercase">{title}</h2>
      <div className="mt-2 leading-relaxed">{children}</div>
    </section>
  )
}

function Fact({ label, value, tone }: { label: string; value: string; tone?: "green" | "orange" }) {
  const colour = tone === "green" ? "text-green" : tone === "orange" ? "text-orange" : "text-text"
  return (
    <div className="rounded-md border border-hair bg-card px-3 py-2">
      <dt className="text-xs text-muted">{label}</dt>
      <dd className={`text-sm font-medium ${colour}`}>{value}</dd>
    </div>
  )
}
