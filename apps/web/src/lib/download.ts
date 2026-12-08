import { LINKS } from "../content/site"

/** Every release, newest first: where a download goes when no build can be named. */
export const RELEASES = `${LINKS.github}/releases`

/** The desktop updater's manifest for the production channel (ADR-0082): one signed asset per target. */
export const MANIFEST = `${RELEASES}/download/desktop-stable/latest.json`

/**
 * What a visitor downloads for `target`: the installer the manifest lists (the DMG, the Windows setup,
 * the .deb), else the update archive, or `undefined`. The manifest is fetched from GitHub and this
 * answers a redirect, so only a URL into this repository's releases passes — anything else would make
 * `nport.link/download/…` an open redirect for whoever could write that file.
 */
export function assetFor(manifest: unknown, target: string): string | undefined {
  if (typeof manifest !== "object" || manifest === null || !("platforms" in manifest))
    return undefined
  const platforms = manifest.platforms
  if (typeof platforms !== "object" || platforms === null || !Object.hasOwn(platforms, target)) {
    return undefined
  }
  // Narrowed to an object with `target` as an own key just above; TypeScript cannot index by it.
  const entry: unknown = (platforms as Record<string, unknown>)[target]
  if (typeof entry !== "object" || entry === null) return undefined
  const ours = (url: unknown) =>
    typeof url === "string" && url.startsWith(`${RELEASES}/download/`) ? url : undefined
  return (
    ("installer" in entry ? ours(entry.installer) : undefined) ??
    ("url" in entry ? ours(entry.url) : undefined)
  )
}
