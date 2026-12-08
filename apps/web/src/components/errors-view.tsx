import { ERRORS, type ErrorCode, type ErrorDefinition, errorSlug } from "@nport/contract"
import Link from "next/link"

import type { Locale } from "../content/i18n"
import { localePath, t } from "../content/i18n"
import { localizedMetadata } from "../lib/seo"
import { Footer } from "./sections/footer"
import { Navbar } from "./sections/navbar"

/**
 * `/errors` — every code NPort can return or raise.
 *
 * Generated from `packages/contract`, like the per-code pages. Grouped the way `docs/ERRORS.md` groups
 * them, because the split is a real distinction and not a presentation choice: a `server` code arrived
 * over the network and carries an HTTP status, a `client` code was raised by `nport` on the user's own
 * machine and never left it. Someone who saw one of these in a terminal wants to know which kind it
 * was before anything else.
 */

export function errorsMetadata(locale: Locale) {
  return localizedMetadata(
    locale,
    "/errors",
    `${t(locale, "Error codes")} — NPort`,
    t(locale, "Every error code NPort can return or raise, what causes it and how to fix it."),
  )
}

export function ErrorsView({ locale }: { readonly locale: Locale }) {
  // Widened deliberately: narrowed, every entry has a distinct literal type and the shared
  // optional fields are invisible.
  const entries = Object.entries(ERRORS) as Array<[ErrorCode, ErrorDefinition]>
  const server = entries
    .filter(([, definition]) => definition.origin === "server")
    // By status, so the list reads as a taxonomy rather than an alphabet — the same ordering
    // `docs/ERRORS.md` uses, and for the same reason.
    .sort(([a, x], [b, y]) => (x.status ?? 0) - (y.status ?? 0) || a.localeCompare(b))
  const client = entries
    .filter(([, definition]) => definition.origin === "client")
    .sort(([a], [b]) => a.localeCompare(b))

  return (
    <>
      {/* **The site's chrome, which these pages had none of** (defect 126). This is the page every
          error message in the product links to — for the seven codes `apps/cli` does not translate,
          this URL *is* the whole remedy. The index had no way onward at all. `docs/mockup` designs neither this surface nor `/docs`,
          so the authority is what the site already does with an undesigned page: `/docs` composes
          these two, and these routes were simply never given them. */}
      <Navbar locale={locale} path="/errors" />
      <main className="mx-auto max-w-3xl px-6 py-16">
        <h1 className="text-3xl font-semibold text-text">{t(locale, "Error codes")}</h1>
        <p className="mt-3 max-w-prose text-muted">
          {t(
            locale,
            "Every error NPort reports comes with one of these codes. Check the code, not the message, because messages are translated and can change.",
          )}
        </p>

        <Group
          locale={locale}
          title={t(locale, "From the server")}
          note={t(locale, "{count} codes. These come over the network with an HTTP status.", {
            count: String(server.length),
          })}
          codes={server}
          showStatus
        />
        <Group
          locale={locale}
          title={t(locale, "From your machine")}
          note={t(
            locale,
            "{count} codes. nport raises these on your machine, and they never go over the network.",
            {
              count: String(client.length),
            },
          )}
          codes={client}
        />
      </main>
      <Footer locale={locale} />
    </>
  )
}

function Group({
  locale,
  title,
  note,
  codes,
  showStatus = false,
}: {
  locale: Locale
  title: string
  note: string
  codes: Array<[ErrorCode, ErrorDefinition]>
  showStatus?: boolean
}) {
  return (
    <section className="mt-12">
      <h2 className="text-sm font-semibold tracking-wide text-text uppercase">{title}</h2>
      <p className="mt-1 text-sm text-muted">{note}</p>
      <ul className="mt-4 divide-y divide-hair overflow-hidden rounded-lg border border-hair bg-card">
        {codes.map(([code, definition]) => (
          <li key={code}>
            <Link
              href={localePath(locale, `/errors/${errorSlug(code)}`)}
              className="flex flex-wrap items-baseline gap-x-3 gap-y-1 px-4 py-3 hover:bg-chip"
            >
              <span className="font-mono text-sm font-medium text-text">{code}</span>
              {showStatus && definition.status !== null ? (
                <span className="font-mono text-xs text-muted">{definition.status}</span>
              ) : null}
              <span className="w-full text-sm text-muted sm:w-auto sm:flex-1">
                {t(locale, definition.message)}
              </span>
            </Link>
          </li>
        ))}
      </ul>
    </section>
  )
}
