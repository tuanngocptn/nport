"use client"

import { useEffect, useState } from "react"

import type { Platform } from "../content/site"
import { downloadUrl, PLATFORMS } from "../content/site"
import { CopyCommand } from "./copy-command"

/**
 * The hero's downloads, as the design draws them (`docs/mockup/site/app.js` `renderOS`): the visitor's
 * platform is the primary button, the other two are glass buttons that switch to theirs, and the
 * package-manager command follows whichever is selected.
 *
 * **`"use client"` with a reason, per `apps/web/CLAUDE.md` rule 5.** Which platform a visitor is on is
 * only known in their browser. The server renders macOS, so the prerendered HTML is complete and works
 * without JavaScript; the browser swaps in the visitor's platform after hydration.
 *
 * **Two architectures per platform, and a browser rarely says which.** Chromium answers through User-Agent
 * Client Hints; Safari and Firefox do not, and an Apple-silicon Mac reports itself as Intel. So the
 * primary button takes the first build (the common one) unless the browser said otherwise, and both
 * builds are listed beneath it by name.
 */
export function Downloads() {
  const { platform, arm, choose } = useVisitorPlatform()
  const build =
    platform.builds.find((b) => arm !== undefined && b.arm === arm) ?? platform.builds[0]

  return (
    <div id="download" className="flex flex-col items-center gap-[18px]">
      <div className="flex flex-wrap items-center justify-center gap-3">
        <a
          href={downloadUrl(build.target)}
          className="rounded-lg bg-linear-to-b from-green-hi to-green-lo px-6 py-[13px] font-semibold text-[14.5px] text-on-accent tracking-[-0.01em] shadow-green transition-transform duration-180 ease-np hover:-translate-y-0.5"
        >
          Download for {platform.os}
        </a>
        {PLATFORMS.filter((p) => p !== platform).map((p) => (
          <button
            key={p.os}
            type="button"
            onClick={() => choose(p)}
            className="rounded-lg border border-hair bg-chip px-6 py-[13px] font-medium text-[14.5px] text-text tracking-[-0.01em] transition-colors duration-180 ease-plain hover:bg-hover-fill hover:shadow-hover-spec"
          >
            {p.os}
          </button>
        ))}
      </div>

      <p className="flex items-center gap-2 text-[12.5px] leading-none text-muted">
        {platform.builds.map((b, index) => (
          <span key={b.target} className="flex items-center gap-2">
            {index > 0 ? <span aria-hidden="true">·</span> : null}
            <a
              href={downloadUrl(b.target)}
              aria-current={b === build ? "true" : undefined}
              className={`underline-offset-4 hover:underline ${b === build ? "text-text" : ""}`}
            >
              {b.label}
            </a>
          </span>
        ))}
      </p>

      {/* The design's install block, and now its wording too: there are downloads above to be the
          alternative *to*. Its note is `.44` white in the mockup and `text-muted` here (defect 110). */}
      <div className="flex flex-col items-center gap-2.5">
        <span className="text-[12.5px] leading-none text-muted">
          or install from your package manager
        </span>
        <CopyCommand command={platform.cli} />
      </div>
    </div>
  )
}

/**
 * The closing CTA's button: the design's `Download for {os}`, pointing back up at `#download`.
 * A client component for the same reason as the one above; it renders "macOS" until hydration.
 */
export function DownloadFor() {
  const { platform } = useVisitorPlatform()
  return (
    <a
      href="#download"
      className="rounded-lg bg-linear-to-b from-green-hi to-green-lo px-6 py-[13px] font-semibold text-[14.5px] text-on-accent tracking-[-0.01em] shadow-green transition-transform duration-180 ease-np hover:-translate-y-0.5"
    >
      Download for {platform.os}
    </a>
  )
}

/** The subset of User-Agent Client Hints this reads; not yet in TypeScript's DOM types. */
interface UserAgentData {
  readonly platform?: string
  getHighEntropyValues?(hints: string[]): Promise<{ architecture?: string }>
}

function useVisitorPlatform() {
  const [platform, setPlatform] = useState<Platform>(defaultPlatform)
  const [arm, setArm] = useState<boolean | undefined>(undefined)

  useEffect(() => {
    // `userAgentData` is Chromium-only and absent from `Navigator`'s type; the cast names its shape.
    const hints = (navigator as Navigator & { userAgentData?: UserAgentData }).userAgentData
    setPlatform(platformFor(hints?.platform || navigator.platform))
    let live = true
    hints
      ?.getHighEntropyValues?.(["architecture"])
      .then(({ architecture }) => {
        if (live && architecture) setArm(architecture === "arm")
      })
      .catch(() => undefined)
    return () => {
      live = false
    }
  }, [])

  return {
    platform,
    arm,
    // Picking another platform says nothing about its architecture; fall back to its default build.
    choose: (next: Platform) => {
      setPlatform(next)
      setArm(undefined)
    },
  }
}

const defaultPlatform = PLATFORMS[0] as Platform // `PLATFORMS` is a non-empty literal in site.ts.

/** `navigator.platform` reads "MacIntel", "Win32", "Linux x86_64"; client hints read "macOS", "Windows", "Linux". */
export function platformFor(name: string): Platform {
  const os = /win/i.test(name) ? "Windows" : /linux|x11/i.test(name) ? "Linux" : "macOS"
  return PLATFORMS.find((p) => p.os === os) ?? defaultPlatform
}
