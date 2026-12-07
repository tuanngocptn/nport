import { OfflineNotice } from "../../components/offline-notice"
import { pageMetadata } from "../../lib/seo"

/**
 * `/offline` — what a visitor sees when a tunnel's app is not answering.
 *
 * The connector serves a small page that frames this one (`crates/core/src/exchange.rs`), passing the
 * local port as `?port=`, so the copy here can change with a site deploy instead of a CLI release.
 * Production tunnels frame nport.link, staging tunnels nport.online.
 *
 * It is always shown inside a frame on someone else's tunnel URL, so there is no navbar, and every link
 * opens a new tab rather than navigating the frame. Not in the sitemap and not indexed: it is not a
 * page anyone searches for.
 */
export const metadata = {
  ...pageMetadata({
    path: "/offline",
    title: "Local app not responding — NPort",
    description: "This NPort tunnel is connected, but the app behind it is not responding.",
  }),
  robots: { index: false },
}

export default function OfflinePage() {
  return <OfflineNotice />
}
