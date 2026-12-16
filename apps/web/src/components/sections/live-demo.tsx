/**
 * The embedded app, from `docs/mockup/site/` — `.preview` in `styles.css`, `scaleFrame()` in
 * `app.js` (SITE-7).
 *
 * The design imports the whole desktop component with `embed: true` and captions it *"The real app,
 * running right here. Click anything."* — the page shows the product before it explains it, and until
 * now there was nothing between the hero and `#how`.
 *
 * # An iframe over the app's own build
 *
 * ADR-0084. `scripts/embed.mjs` compiles `apps/desktop` to WebAssembly into `public/embed/` during
 * `pnpm build`, so what a visitor clicks is the egui app at this commit, drawing into a canvas. It runs
 * on `nport_ui`'s `Demo` backend: the servers and the capacity meter are the real directory, read
 * from `/api/nodes` (ADR-0121), and everything else is invented. `.claude/DESIGN.md` §9 is why the coffee
 * card, the star pill and Settings' Support section are absent inside it (`Shell::embed`).
 *
 * # Scaled with container units, so this stays a server component
 *
 * The app is a fixed 1200×756 window and the design scales it down rather than reflowing it: a 900px
 * desktop layout is a different layout, not a smaller one. The mockup does that with a ref, a resize
 * listener and `Math.min(1, w / 1200)`.
 *
 * `min(1, 100cqw / 1200px)` is the same arithmetic, in CSS. It keeps every section on this page a
 * server component, which rule 5 of `apps/web/CLAUDE.md` states as a property rather than an accident.
 * The `min` is not decoration — without it a container wider than 1200px would scale the window *up*,
 * which the mockup explicitly refuses.
 *
 * # One deviation, and it is this site's existing one
 *
 * The caption is drawn at `rgba(235,235,245,.4)`, below `.claude/DESIGN.md` §11's stated floor of
 * `.54` for muted text. The site mockup goes under that floor at eleven different alphas and every
 * section already built collapses them to `text-muted`; doing it again here is consistency, not a new
 * decision. `docs/mockup/README.md` rule 4.
 */
import type { Locale } from "../../content/i18n"
import { t } from "../../content/i18n"

export function LiveDemo({ locale }: { readonly locale: Locale }) {
  return (
    // `.preview`: `max-width:1180px; margin:0 auto; padding:56px 24px 0`, and the design's own
    // `@media (max-width:760px)` override — which *raises* the top padding to 72px rather than
    // lowering it. That is what the sheet says: the query is shared with `.sec`, where 104 → 72 is a
    // reduction, and `.preview` starts at 56 so the same rule pushes it up. Transcribed rather than
    // corrected; 760px is the design's breakpoint, not one of Tailwind's.
    <div className="relative z-[1] mx-auto max-w-[1180px] px-6 pt-14 max-[760px]:px-5 max-[760px]:pt-18">
      {/* `container-type: inline-size` is what gives the child a `cqw` to divide by. */}
      <div className="@container relative w-full">
        {/* The design's `scaledH`: the box the scaled window occupies, so the section takes the right
            height in flow. A `transform` does not affect layout, so without this the frame would
            overlap `#how` rather than push it down. */}
        <div className="relative h-[calc(756px*min(1,100cqw/1200px))] w-full">
          <iframe
            // `title`, not an `aria-label`: a frame's accessible name is what a screen reader
            // announces before entering it, and "NPort" alone would not say it is a demonstration.
            title={t(locale, "A working demo of the NPort desktop app")}
            // The file, not the directory: `html_handling` is `"none"` in `wrangler.jsonc`.
            src={`/embed/index.html?lang=${locale}`}
            // `.preview__box iframe`, transcribed. `overflow-hidden` is load-bearing rather than
            // tidy: the framed document paints its own opaque window background to the frame's edges,
            // so without it the app's square corners sit on top of this element's 26px radius and the
            // rounding is invisible.
            className="absolute top-0 left-0 block h-[756px] w-[1200px] origin-top-left overflow-hidden rounded-window border-0 shadow-[0_50px_110px_-30px_rgba(0,0,0,.8)] [transform:scale(min(1,100cqw/1200px))]"
            // **Not `lazy`.** This is the first thing below the fold on most screens; a placeholder
            // filling in as someone scrolls past is the wrong impression for a section captioned
            // "running right here".
            loading="eager"
            // **`allow-same-origin` is required, not lax.** Without it the frame gets an *opaque*
            // origin, and then its own `/embed/app.js` and `.wasm` — same host, same scheme, same
            // port — are cross-origin fetches that CORS-block, so the frame renders blank. The Tauri
            // version shipped `sandbox="allow-scripts"` first and was an empty rounded rectangle.
            //
            // The usual objection is that a frame with both flags can remove its own sandbox. That
            // objection is about *untrusted* content; this bundle is built from `apps/desktop` in
            // the same commit. What the attribute still buys is real and worth keeping: no
            // top-level navigation, no popups, no form submission, no downloads, no pointer lock.
            sandbox="allow-scripts allow-same-origin"
            // The design's own attribute. The framed app is a fixed 756px window that never scrolls,
            // so a scrollbar here could only be a rendering artefact of the scale.
            scrolling="no"
          />
        </div>
      </div>
      {/* `.preview__cap`: `margin:16px 0 0; text-align:center; font-size:12px`. */}
      <p className="mt-4 text-center text-[12px] leading-none text-muted">
        {t(
          locale,
          "The desktop app, running in your browser. The servers are live; the tunnels are demo data. Click around.",
        )}
      </p>
    </div>
  )
}
