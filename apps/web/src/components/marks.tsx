/**
 * The three brand marks, inline.
 *
 * `.claude/DESIGN.md` §10: "Inline the GitHub, npm and Cloudflare marks as SVG with
 * `fill="currentColor"`." The site drew none of them — its GitHub and npm links were text, and the
 * Cloudflare line the footer is built around did not exist at all (defect 70).
 *
 * Inline rather than files for the reason the rule gives: a mark that inherits `currentColor` follows
 * the theme and the hover state for free, where an `<img>` would need a second asset and a swap.
 * Cloudflare's own orange is the exception, and is the one place §2 permits it.
 *
 * Paths transcribed verbatim from `docs/mockup/site/index.html`.
 */

type MarkProps = { readonly className?: string }

export function GitHubMark({ className }: MarkProps) {
  return (
    <svg
      viewBox="0 0 16 16"
      width="15"
      height="15"
      fill="currentColor"
      aria-hidden="true"
      className={className}
    >
      <path d="M8 0C3.58 0 0 3.58 0 8c0 3.54 2.29 6.53 5.47 7.59.4.07.55-.17.55-.38 0-.19-.01-.82-.01-1.49-2.01.37-2.53-.49-2.69-.94-.09-.23-.48-.94-.82-1.13-.28-.15-.68-.52-.01-.53.63-.01 1.08.58 1.23.82.72 1.21 1.87.87 2.33.66.07-.52.28-.87.51-1.07-1.78-.2-3.64-.89-3.64-3.95 0-.87.31-1.59.82-2.15-.08-.2-.36-1.02.08-2.12 0 0 .67-.21 2.2.82.64-.18 1.32-.27 2-.27s1.36.09 2 .27c1.53-1.04 2.2-.82 2.2-.82.44 1.1.16 1.92.08 2.12.51.56.82 1.27.82 2.15 0 3.07-1.87 3.75-3.65 3.95.29.25.54.73.54 1.48 0 1.07-.01 1.93-.01 2.2 0 .21.15.46.55.38A8.01 8.01 0 0 0 16 8c0-4.42-3.58-8-8-8Z" />
    </svg>
  )
}

export function NpmMark({ className }: MarkProps) {
  return (
    <svg
      viewBox="0 0 27.23 27.23"
      width="15"
      height="15"
      fill="currentColor"
      aria-hidden="true"
      className={className}
    >
      <path d="M0 0v27.23h27.23V0H0zm21.78 21.78h-2.72V8.16h-5.45v13.62H5.45V5.45h16.33v16.33z" />
    </svg>
  )
}

/** Cloudflare's mark keeps Cloudflare's orange — §2 lists `--np-cloudflare` for this and nothing else. */
export function CloudflareMark({ className }: MarkProps) {
  return (
    <svg
      viewBox="0 0 256 116"
      width="17"
      height="17"
      fill="currentColor"
      aria-hidden="true"
      className={className}
    >
      <path d="M202.36 49.31c-.86 0-1.72.02-2.57.07C198.24 21.7 175.36 0 147.4 0c-22.9 0-42.5 14.55-49.94 34.9a28.1 28.1 0 0 0-17.5-6.06c-15.2 0-27.6 12-28.3 27.03A34.3 34.3 0 0 0 0 89.05c0 3.2.44 6.3 1.26 9.24.3 1.08 1.3 1.82 2.42 1.82h195.4c.13 0 .25 0 .38-.02 16-1.36 28.54-14.9 28.54-31.24 0-11.06-5.74-20.78-14.4-26.36a31.9 31.9 0 0 0-11.24-3.18Zm38.8 12.34a29 29 0 0 0-3.32.2c-.55.06-1 .45-1.2.98l-3.13 10.82c-1.34 4.65-.85 8.94 1.4 12.1 2.07 2.94 5.5 4.66 9.66 4.86l11.6.7c.34.02.65.19.84.46.2.28.24.63.14.95a3.7 3.7 0 0 1-3.2 2.57l-12.05.7c-6.55.3-13.6 5.6-16.07 12.05l-.87 2.27c-.17.45.15.9.63.9h41.45a2.2 2.2 0 0 0 2.12-1.6 30.6 30.6 0 0 0 1.15-8.3c0-16.9-13.7-30.6-30.6-30.6h-.05Z" />
    </svg>
  )
}
