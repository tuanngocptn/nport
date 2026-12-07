import { HERO, LINKS, shippingFeatures } from "../../content/site"
import { pageMetadata } from "../../lib/seo"

/**
 * `/offline` — what a visitor sees when a tunnel's app is not answering.
 *
 * The connector serves a small page that frames this one (`crates/core/src/exchange.rs`), so the copy
 * here can change with a site deploy instead of a CLI release. Production tunnels frame nport.link,
 * staging tunnels nport.online.
 *
 * It is always shown inside a frame on someone else's tunnel URL, so there is no navbar, and every link
 * opens a new tab rather than navigating the frame. Not in the sitemap and not indexed: it is not a
 * page anyone searches for.
 */
export const metadata = {
  ...pageMetadata({
    path: "/offline",
    title: "Nothing is answering here — NPort",
    description: "This NPort tunnel's app is not responding right now.",
  }),
  robots: { index: false },
}

const LINK = { target: "_blank", rel: "noopener noreferrer" } as const

export default function OfflinePage() {
  return (
    <main className="mx-auto flex max-w-2xl flex-col gap-10 px-6 py-16">
      <section>
        <h1 className="font-display text-3xl font-title tracking-tight text-text sm:text-4xl">
          Nothing is answering here right now.
        </h1>
        <p className="mt-4 text-muted">
          This address is an NPort tunnel, but the app behind it is not responding. It may be
          restarting, or the tunnel may have closed.
        </p>
      </section>

      <section className="rounded-lg border border-hair bg-card px-5 py-5">
        <h2 className="font-semibold text-text">Is this your tunnel?</h2>
        <ul className="mt-3 list-disc space-y-2 pl-5 text-sm text-muted">
          <li>
            Check that your app is running on the port you shared. Open it on your own machine, for
            example <span className="font-mono text-text">http://localhost:3000</span>.
          </li>
          <li>Check that nport is still running, in your terminal or in the desktop app.</li>
          <li>Reload this page once it is back. Nothing else needs to change.</li>
        </ul>
      </section>

      <section>
        <h2 className="font-semibold text-text">What is NPort?</h2>
        <p className="mt-2 text-muted">{HERO.supporting.replaceAll("`", "")}</p>
        <ul className="mt-4 grid gap-3 sm:grid-cols-2">
          {shippingFeatures()
            .slice(0, 4)
            .map((feature) => (
              <li key={feature.title} className="rounded-lg border border-hair bg-card px-4 py-3">
                <p className="text-sm font-medium text-text">{feature.title}</p>
                <p className="mt-1 text-sm text-muted">{feature.description.replaceAll("`", "")}</p>
              </li>
            ))}
        </ul>
        <div className="mt-6 flex flex-wrap gap-3 text-sm">
          <a
            href="/"
            {...LINK}
            className="rounded-pill bg-linear-to-b from-green-hi to-green-lo px-4 py-2 font-semibold text-on-accent shadow-green"
          >
            Get NPort
          </a>
          <a
            href="/docs"
            {...LINK}
            className="rounded-pill border border-hair bg-card px-4 py-2 text-text hover:bg-chip"
          >
            Read the docs
          </a>
          <a
            href={LINKS.github}
            {...LINK}
            className="rounded-pill border border-hair bg-card px-4 py-2 text-text hover:bg-chip"
          >
            GitHub
          </a>
        </div>
      </section>
    </main>
  )
}
