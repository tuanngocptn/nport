"use client"

import { useEffect, useState } from "react"

import type { Platform } from "../content/site"
import { downloadUrl, LINKS, PLATFORMS } from "../content/site"

/**
 * The hero's download: **one button for the visitor's own build of the desktop app**, and a dropdown
 * beside it holding every other choice — the other builds and each platform's CLI (owner, 2026-12-04).
 * The page sends people to the app; the CLI is there for whoever goes looking.
 *
 * **`"use client"` with a reason, per `apps/web/CLAUDE.md` rule 5.** Which platform and chip a visitor
 * has is only known in their browser. The server renders macOS on Apple silicon, so the prerendered
 * HTML is a working download without JavaScript, and the browser swaps in the visitor's after hydration.
 *
 * **The chip is a guess where the browser will not say.** Chromium answers through User-Agent Client
 * Hints; Safari and Firefox do not, and an Apple-silicon Mac reports itself as "MacIntel". So a platform
 * gets its first build (Apple silicon, x64 — the common one) unless the browser said otherwise, and the
 * dropdown is one click away when the guess is wrong.
 *
 * The dropdown is a native `<select>` laid over the chevron: keyboard, screen readers and the phone's
 * own picker all work without a line of code here.
 */
export function Downloads() {
  const [picked, setPicked] = useState<string | undefined>(undefined)
  const detected = useDetected()
  const choice = CHOICES.find((c) => c.id === (picked ?? detected)) ?? DEFAULT

  return (
    <div id="download" className="flex flex-col items-center gap-3">
      <div className="flex items-stretch rounded-lg shadow-green">
        {choice.command ? (
          <CopyPrimary command={choice.command} copy={choice.copy ?? choice.command} />
        ) : (
          <a href={choice.href} className={`${PRIMARY} rounded-l-lg`}>
            Download for {choice.platform.os}
          </a>
        )}
        <div className="relative flex w-11 items-center justify-center rounded-r-lg border-l border-on-accent/30 bg-linear-to-b from-green-hi to-green-lo text-on-accent">
          <svg viewBox="0 0 12 12" width="12" height="12" fill="none" aria-hidden="true">
            <path d="M2.5 4.5 6 8l3.5-3.5" stroke="currentColor" strokeWidth="1.6" />
          </svg>
          <select
            aria-label="Other downloads"
            value={choice.id}
            onChange={(event) => setPicked(event.target.value)}
            className="absolute inset-0 cursor-pointer appearance-none opacity-0"
          >
            {PLATFORMS.map((platform) => (
              <optgroup key={platform.os} label={platform.os}>
                {CHOICES.filter((c) => c.platform === platform).map((c) => (
                  <option key={c.id} value={c.id}>
                    {platform.os} · {c.label}
                  </option>
                ))}
              </optgroup>
            ))}
          </select>
        </div>
      </div>
      <p className="text-[12.5px] leading-none text-muted">
        {choice.caption}
        {choice.command && (
          <>
            {" · "}
            <a href="/docs/install" className="font-link underline hover:text-text">
              all commands
            </a>
            {" · "}
            <a
              href={CLI_RELEASES}
              target="_blank"
              rel="noopener noreferrer"
              className="font-link underline hover:text-text"
            >
              download the binary
            </a>
          </>
        )}
      </p>
    </div>
  )
}

/**
 * The closing CTA's button: the design's `Download for {os}`, pointing back up at `#download`.
 * A client component for the same reason as the one above; it renders "macOS" until hydration.
 */
export function DownloadFor() {
  const id = useDetected()
  const detected = CHOICES.find((c) => c.id === id) ?? DEFAULT
  return (
    <a href="#download" className={`${PRIMARY} rounded-lg shadow-green`}>
      Download for {detected.platform.os}
    </a>
  )
}

/** GitHub has no fixed link to the newest CLI (the desktop's releases share the repository), so: a search. */
const CLI_RELEASES = `${LINKS.github}/releases?q=cli-v&expanded=true`

const PRIMARY =
  "bg-linear-to-b from-green-hi to-green-lo px-6 py-[13px] font-semibold text-[14.5px] text-on-accent tracking-[-0.01em]"

/** Primary-styled, for a CLI choice: there is nothing to download, so the button copies the command. */
function CopyPrimary({ command, copy }: { command: string; copy: string }) {
  const [copied, setCopied] = useState(false)
  return (
    <button
      type="button"
      className={`${PRIMARY} flex items-center gap-3 rounded-l-lg`}
      onClick={() => {
        void navigator.clipboard.writeText(copy).then(() => {
          setCopied(true)
          setTimeout(() => setCopied(false), 1600)
        })
      }}
    >
      <span className="font-mono text-[13.5px] font-medium">{command}</span>
      <span className="rounded-[6px] bg-on-accent/20 px-2 py-0.5 text-[11px]">
        {copied ? "Copied" : "Copy"}
      </span>
    </button>
  )
}

interface Choice {
  readonly id: string
  readonly platform: Platform
  /** In the dropdown, after the platform's name. */
  readonly label: string
  /** Under the button. */
  readonly caption: string
  readonly href?: string
  readonly command?: string
  /** What the button copies, when more than `command`: apt's repository setup comes first. */
  readonly copy?: string
  readonly arm?: boolean
}

/** Every choice, in dropdown order: each platform's two app builds, then its CLIs. */
export const CHOICES: readonly Choice[] = PLATFORMS.flatMap((platform) => [
  ...platform.builds.map((build) => ({
    id: build.target,
    platform,
    label: `Desktop app · ${build.label}`,
    caption: `Desktop app for ${platform.os} on ${build.label}`,
    href: downloadUrl(build.target),
    arm: build.arm,
  })),
  ...platform.clis.map((cli) => ({
    id: `cli-${platform.os.toLowerCase()}-${cli.manager.toLowerCase()}`,
    platform,
    label: `CLI · ${cli.manager}`,
    caption: cli.setup
      ? `The command-line tool, from ${cli.manager} — copies the repository setup too`
      : `The command-line tool, from ${cli.manager}`,
    command: cli.install,
    copy: cli.setup ? `${cli.setup}\n${cli.install}` : undefined,
  })),
])

const DEFAULT = CHOICES[0] as Choice // `PLATFORMS` is a non-empty literal, so this is macOS on Apple silicon.

/** The subset of User-Agent Client Hints this reads; not yet in TypeScript's DOM types. */
interface UserAgentData {
  readonly platform?: string
  getHighEntropyValues?(hints: string[]): Promise<{ architecture?: string }>
}

/** The id of the visitor's desktop build: the default on the server, theirs after hydration. */
function useDetected(): string {
  const [id, setId] = useState(DEFAULT.id)

  useEffect(() => {
    // `userAgentData` is Chromium-only and absent from `Navigator`'s type; the cast names its shape.
    const hints = (navigator as Navigator & { userAgentData?: UserAgentData }).userAgentData
    const name = hints?.platform || navigator.platform
    setId(appFor(name).id)
    let live = true
    hints
      ?.getHighEntropyValues?.(["architecture"])
      .then(({ architecture }) => {
        if (live && architecture) setId(appFor(name, architecture === "arm").id)
      })
      .catch(() => undefined)
    return () => {
      live = false
    }
  }, [])

  return id
}

/**
 * The desktop build for a platform name — `navigator.platform` reads "MacIntel", "Win32", "Linux
 * x86_64", client hints read "macOS", "Windows", "Linux" — and, when known, whether the chip is ARM.
 */
export function appFor(name: string, arm?: boolean): Choice {
  const os = /win/i.test(name) ? "Windows" : /linux|x11/i.test(name) ? "Linux" : "macOS"
  const apps = CHOICES.filter((c) => c.platform.os === os && c.href)
  return apps.find((c) => arm !== undefined && c.arm === arm) ?? apps[0] ?? DEFAULT
}
