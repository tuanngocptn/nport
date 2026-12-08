"use client"

import { useEffect, useId, useRef, useState } from "react"

import type { Platform } from "../content/site"
import { downloadUrl, LINKS, PLATFORMS } from "../content/site"
import type { DownloadLabels } from "./download-labels"

/**
 * The hero's download: **one button for the visitor's own build of the desktop app**, and a menu
 * beside it holding every other choice — the other builds and each platform's CLIs (owner, 2026-12-04).
 * The page sends people to the app; the CLI is there for whoever goes looking, and picking one shows
 * its command in a small terminal underneath.
 *
 * **`"use client"` with a reason, per `apps/web/CLAUDE.md` rule 5.** Which platform and chip a visitor
 * has is only known in their browser. The server renders macOS on Apple silicon, so the prerendered
 * HTML is a working download without JavaScript, and the browser swaps in the visitor's after hydration.
 *
 * **The chip is a guess where the browser will not say.** Chromium answers through User-Agent Client
 * Hints; Safari and Firefox do not, and an Apple-silicon Mac reports itself as "MacIntel". So a platform
 * gets its first build (Apple silicon, x64 — the common one) unless the browser said otherwise, and the
 * menu is one click away when the guess is wrong.
 *
 * **The menu is drawn, not a native `<select>`** (owner, 2026-12-04: the OS picker looked out of place).
 * So it carries the keyboard itself: arrows and Home/End move, Escape and a click outside close, and
 * focus goes back to the chevron.
 *
 * **Twice on the page**: here in the hero, and `inRow` in the closing CTA (owner, 2026-12-04: "like
 * the top one"). There the wrapper is `display: contents`, so the split button sits in the CTA's row of
 * buttons and a CLI's terminal breaks onto a line of its own beneath the whole row.
 */
export function Downloads({
  labels,
  inRow = false,
}: {
  readonly labels: DownloadLabels
  readonly inRow?: boolean
}) {
  const [picked, setPicked] = useState<string | undefined>(undefined)
  const [open, setOpen] = useState(false)
  const detected = useDetected()
  const choice = CHOICES.find((c) => c.id === (picked ?? detected)) ?? DEFAULT
  const wrapper = useRef<HTMLDivElement>(null)
  const trigger = useRef<HTMLButtonElement>(null)
  const [copied, copy] = useCopy()
  const menuId = useId()

  useEffect(() => {
    if (!open) return
    wrapper.current?.querySelector<HTMLElement>('[aria-current="true"]')?.focus()
    const outside = (event: PointerEvent) => {
      if (!wrapper.current?.contains(event.target as Node)) setOpen(false) // a DOM event's target is a Node
    }
    document.addEventListener("pointerdown", outside)
    return () => document.removeEventListener("pointerdown", outside)
  }, [open])

  const close = () => {
    setOpen(false)
    trigger.current?.focus()
  }

  const onMenuKey = (event: React.KeyboardEvent<HTMLDivElement>) => {
    const items = [...event.currentTarget.querySelectorAll<HTMLElement>("[data-choice]")]
    const at = items.indexOf(document.activeElement as HTMLElement) // only compared, never dereferenced
    const to = { ArrowDown: at + 1, ArrowUp: at - 1, Home: 0, End: items.length - 1 }[event.key]
    if (event.key === "Escape") close()
    else if (to === undefined) return
    else items[(to + items.length) % items.length]?.focus()
    event.preventDefault()
  }

  return (
    <div
      id={inRow ? undefined : "download"}
      className={inRow ? "contents" : "flex flex-col items-center gap-3"}
    >
      {/* biome-ignore lint/a11y/noStaticElementInteractions: focus leaving the button and its menu closes the menu; nothing here is clicked */}
      <div
        ref={wrapper}
        className="relative flex items-stretch rounded-lg shadow-green"
        onBlur={(event) => {
          if (!event.currentTarget.contains(event.relatedTarget)) setOpen(false)
        }}
      >
        {choice.copy ? (
          <button
            type="button"
            className={`${PRIMARY} rounded-l-lg`}
            onClick={() => copy(choice.copy ?? "")}
          >
            {copied ? labels.copied : labels.installWith.replace("{manager}", choice.detail)}
          </button>
        ) : (
          <a href={choice.href} className={`${PRIMARY} rounded-l-lg`}>
            {labels.downloadFor.replace("{os}", choice.platform.os)}
          </a>
        )}
        <button
          ref={trigger}
          type="button"
          aria-label={labels.otherDownloads}
          aria-haspopup="true"
          aria-expanded={open}
          aria-controls={menuId}
          onClick={() => setOpen(!open)}
          onKeyDown={(event) => {
            if (event.key === "ArrowDown") {
              event.preventDefault()
              setOpen(true)
            }
          }}
          className="flex w-11 cursor-pointer items-center justify-center rounded-r-lg border-l border-on-accent/30 bg-linear-to-b from-green-hi to-green-lo text-on-accent"
        >
          <svg
            viewBox="0 0 12 12"
            width="12"
            height="12"
            fill="none"
            aria-hidden="true"
            className={`transition-transform duration-180 ease-plain ${open ? "rotate-180" : ""}`}
          >
            <path d="M2.5 4.5 6 8l3.5-3.5" stroke="currentColor" strokeWidth="1.6" />
          </svg>
        </button>

        {open && (
          // biome-ignore lint/a11y/noStaticElementInteractions: the keys are handled for the buttons inside, which bubble here
          <div
            id={menuId}
            onKeyDown={onMenuKey}
            className="absolute top-full left-1/2 z-50 mt-2 w-[min(320px,calc(100vw-32px))] -translate-x-1/2 rounded-xl border border-rim bg-sheet p-1.5 text-left shadow-popover backdrop-blur-[40px] backdrop-saturate-[190%]"
          >
            {PLATFORMS.map((platform) => (
              <fieldset key={platform.os} className="m-0 min-w-0 border-0 p-0">
                <legend className="px-2.5 pt-2 pb-1 font-semibold text-[11.5px] text-muted">
                  {platform.os}
                </legend>
                {CHOICES.filter((c) => c.platform === platform).map((c) => (
                  <button
                    key={c.id}
                    type="button"
                    data-choice={c.id}
                    aria-current={c.id === choice.id ? "true" : undefined}
                    onClick={() => {
                      setPicked(c.id)
                      close()
                    }}
                    className="flex w-full cursor-pointer items-center gap-2.5 rounded-md px-2.5 text-left py-[7px] text-[13px] text-text outline-none hover:bg-hover-row focus-visible:bg-hover-row aria-[current]:bg-selected"
                  >
                    <span className="flex w-4 justify-center text-muted">
                      {c.copy ? <TerminalGlyph /> : <WindowGlyph />}
                    </span>
                    <span className="flex-1">{c.copy ? "CLI" : labels.desktopApp}</span>
                    <span className="text-muted">{c.detail}</span>
                    <span className="flex w-3.5 justify-center text-green">
                      {c.id === choice.id && <CheckGlyph />}
                    </span>
                  </button>
                ))}
              </fieldset>
            ))}
          </div>
        )}
      </div>

      {choice.lines && choice.copy && (
        <div className={inRow ? "order-last flex basis-full justify-center" : "contents"}>
          <Terminal lines={choice.lines} copy={choice.copy} labels={labels} />
        </div>
      )}

      <p className={inRow ? "hidden" : "text-[12.5px] leading-none text-muted"}>
        {choice.copy
          ? labels.cliCaption
              .replace("{os}", choice.platform.os)
              .replace("{manager}", choice.detail)
          : labels.appCaption.replace("{os}", choice.platform.os).replace("{build}", choice.detail)}
        {choice.copy && (
          <>
            {" · "}
            <a href="/docs/install" className="font-link underline hover:text-text">
              {labels.allCommands}
            </a>
            {" · "}
            <a
              href={CLI_RELEASES}
              target="_blank"
              rel="noopener noreferrer"
              className="font-link underline hover:text-text"
            >
              {labels.downloadBinary}
            </a>
          </>
        )}
      </p>
    </div>
  )
}

/** GitHub has no fixed link to the newest CLI (the desktop's releases share the repository), so: a search. */
const CLI_RELEASES = `${LINKS.github}/releases?q=cli-v&expanded=true`

const PRIMARY =
  "cursor-pointer bg-linear-to-b from-green-hi to-green-lo px-6 py-[13px] font-semibold text-[14.5px] text-on-accent tracking-[-0.01em]"

/** A CLI's command as a small terminal: a green `$` per line, outside what is copied, and a copy icon. */
function Terminal({
  lines,
  copy: text,
  labels,
}: {
  lines: readonly string[]
  copy: string
  labels: DownloadLabels
}) {
  const [copied, copy] = useCopy()
  return (
    <div className="flex max-w-[min(640px,calc(100vw-32px))] items-start gap-2 rounded-md border border-hair bg-field py-2 pr-2 pl-4 text-left shadow-field">
      <pre className="min-w-0 flex-1 overflow-x-auto py-0.5 font-mono text-[13px] text-text leading-[1.7]">
        {lines.map((line) => (
          <div key={line}>
            <span className="select-none text-green">$ </span>
            {line}
          </div>
        ))}
      </pre>
      <button
        type="button"
        aria-label={copied ? labels.copied : labels.copyCommand}
        onClick={() => copy(text)}
        className="shrink-0 cursor-pointer rounded-[6px] p-1.5 text-muted transition-colors duration-180 ease-plain hover:bg-hover-fill hover:text-hover-text"
      >
        {copied ? <CheckGlyph /> : <CopyGlyph />}
      </button>
    </div>
  )
}

/** `[copied, copy]`: writes to the clipboard and reads `true` for a moment afterwards. */
function useCopy(): readonly [boolean, (text: string) => void] {
  const [copied, setCopied] = useState(false)
  const copy = (text: string) => {
    void navigator.clipboard.writeText(text).then(() => {
      setCopied(true)
      setTimeout(() => setCopied(false), 1600)
    })
  }
  return [copied, copy]
}

const glyph = {
  width: 14,
  height: 14,
  fill: "none",
  stroke: "currentColor",
} as const

function WindowGlyph() {
  return (
    <svg viewBox="0 0 16 16" strokeWidth="1.4" aria-hidden="true" {...glyph}>
      <rect x="1.5" y="2.5" width="13" height="11" rx="2" />
      <path d="M1.5 5.5h13" />
    </svg>
  )
}

function TerminalGlyph() {
  return (
    <svg viewBox="0 0 16 16" strokeWidth="1.4" aria-hidden="true" {...glyph}>
      <path d="m3 4.5 3.5 3.5L3 11.5M8.5 12h4.5" />
    </svg>
  )
}

function CopyGlyph() {
  return (
    <svg viewBox="0 0 16 16" strokeWidth="1.3" aria-hidden="true" {...glyph}>
      <rect x="5.5" y="5.5" width="8.5" height="8.5" rx="1.8" />
      <path d="M10.5 3.5V3A1.5 1.5 0 0 0 9 1.5H3A1.5 1.5 0 0 0 1.5 3v6A1.5 1.5 0 0 0 3 10.5h.5" />
    </svg>
  )
}

function CheckGlyph() {
  return (
    <svg viewBox="0 0 16 16" strokeWidth="1.8" aria-hidden="true" {...glyph}>
      <path d="m3 8.5 3.2 3L13 4.5" />
    </svg>
  )
}

interface Choice {
  readonly id: string
  readonly platform: Platform
  /** In the menu and the caption: which build or package manager. Words around it are `labels`'. */
  readonly detail: string
  readonly href?: string
  /** A CLI's install command. */
  readonly command?: string
  /** What the terminal shows, one per line: apt's repository setup comes before the install. */
  readonly lines?: readonly string[]
  /** What a CLI's buttons copy: `lines`, joined. */
  readonly copy?: string
  readonly arm?: boolean
}

/** Every choice, in menu order: each platform's two app builds, then its CLIs. */
export const CHOICES: readonly Choice[] = PLATFORMS.flatMap((platform): Choice[] => [
  ...platform.builds.map((build) => ({
    id: build.target,
    platform,
    detail: build.label,
    href: downloadUrl(build.target),
    arm: build.arm,
  })),
  ...platform.clis.map((cli) => {
    const lines = [...(cli.setup?.split("\n") ?? []), cli.install]
    return {
      id: `cli-${platform.os.toLowerCase()}-${cli.manager.toLowerCase()}`,
      platform,
      detail: cli.manager,
      command: cli.install,
      lines,
      copy: lines.join("\n"),
    }
  }),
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
