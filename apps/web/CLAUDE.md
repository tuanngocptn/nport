# apps/web

## Scope

The public site at `nport.link`: marketing page, user documentation, and generated error-code pages. Next.js App Router source, built by **vinext** on Vite and deployed as a Cloudflare Worker (ADR-0081). There is no `next` package: `next/*` imports resolve to vinext's implementations.

**Not responsible for:** any runtime API calls — except `/download/<target>`, a redirect read from the desktop updater's manifest (ADR-0088), and `/api/nodes`, the directory cached for the demo (ADR-0121) — any dashboard, any authenticated surface. There are no accounts (ADR-0007), so this is a static-ish content site and should stay one.

**This is the only place user-facing documentation lives** — `apps/web/src/content/docs/*.mdx`. `docs/` at the repo root is contributor-only.

**The approved design is `docs/mockup/site/index.html`.** Read `docs/mockup/README.md` before building or changing anything visual — that file is what UI, UX, and behaviour are checked against. It is reference only: never imported, never hand-edited, excluded from every check.

**Status: 2c is code-complete.** `/errors/[code]` (one generated page per code in the registry), the marketing page with `#compare` and `#faq`, the SEO surface including a build-time OpenGraph card, MDX doc pages with a **generated CLI reference**, and Playwright driving the built Worker, covering the 404 in the gotcha below, the copy rules, type, geometry and SEO — with the **visual baselines armed on Linux** (the home baseline needs re-recording after the vinext move). **The spec count that used to be here is gone rather than corrected**: it was stale by half once, was stale again the day SITE-7 landed, and a number no check verifies drifts the moment anyone adds a test (defect 38). Read `ls apps/web/e2e`. **What is left is the deploy**, which is an ops step, not code. **The embedded demo (SITE-7) is back** as the egui app compiled to WebAssembly (ADR-0084), so building the site needs Rust.

**The design's copy is not shippable as written, and that is recorded rather than worked around.** `docs/mockup` was drawn for the finished product, so its hero and four of its eight features advertise a desktop app (Phase 4), a request inspector (Phase 4), and request replay (**Deferred**). `src/content/site.ts` keeps every one of those claims with a `ships` tag and the reason it is held back; the page renders only what is true, and `site.test.ts` fails if it ever renders more. Phase 4 is a status flip. The mockup's own README rule 4 is what licenses this — the design is not the authority on behaviour.

## Layout

```
src/app/layout.tsx page.tsx globals.css sitemap.ts robots.ts llms.txt/route.ts llms-full.txt/route.ts download/[target]/route.ts api/nodes/route.ts
src/components/sections/              navbar, hero, live-demo, how-it-works, features, compare, closing-cta, faq, footer
src/content/site.ts                   the copy as data + which claims are true yet. site-design.test.ts diffs it against the mockup
src/app/errors/page.tsx               the index; src/app/errors/[code]/page.tsx one page per code
src/app/docs/[[...slug]]/page.tsx     the docs. /docs is the `""` slug — index and first page are one
src/content/docs.ts src/content/docs/*.mdx  the registry — slugs, nav order, loader, `docs.test.ts` —
                                      and the USER docs it lists: `export const meta`, no front-matter
src/mdx-components.tsx mdx.d.ts       how MDX renders — passed in by the docs route, no provider finds it — and its types; inline-markdown.tsx does the
                                      registry's two prose constructs
src/lib/error-codes.ts                slug ↔ code, in a lib so it is testable without a route
src/lib/seo.ts llms.ts directory.ts   JSON-LD (TechArticle + breadcrumbs on docs and error pages) + canonical/OG per page; /llms.txt from the same shipping claims; the directory /api/nodes caches for the demo
src/app/opengraph-image.tsx           the social card, rendered at build time from site.ts's HERO; icon.png apple-icon.png the favicon
src/lib/cli-reference.ts              reads schema/cli.json; src/components/cli-table.tsx renders it
src/components/marks.tsx copy-command.tsx downloads.tsx  §10's marks; the docs' copy blocks; the download button + dropdown
scripts/embed.mjs screens.mjs e2e/ playwright.config.ts  the demo's wasm → public/embed/ (gitignored); every page × 2 themes × 2 widths to look at, and Playwright, both against the built Worker (ADR-0048)
e2e/__screenshots__/linux/            visual baselines: recorded in CI, compared in CI only
vite.config.ts next.config.ts postcss.config.mjs vitest.config.ts wrangler.jsonc
# Planned, parenthesised so this block is not read as the tree as it stands:
(public/.well-known/security.txt)
```

The parenthesised entries are what 2c still owes (`docs/ROADMAP.md`). `cargo xtask verify-docs` checks the unparenthesised ones exist, so a rename that misses this block fails CI — and un-parenthesising an entry as you build it is what keeps that check meaningful.

## Commands

```bash
pnpm dev:web                          # vite dev on :3000, RSC running in workerd
pnpm --filter @nport/web build        # embed (also alone, once before dev:web), then vite build into dist/
pnpm --filter @nport/web preview      # build, then serve dist/server in wrangler dev
pnpm test:e2e                         # Playwright, against that same Worker
pnpm --filter @nport/web screens       # render every page to apps/web/screens/, and look at them
pnpm --filter @nport/web deploy       # normally CI does this
```

## Rules

1. **Section order is fixed**, carried from v2 because it converts: navbar → hero → how-it-works → features → CTA → footer. Reordering needs a reason beyond taste. **`#compare` is settled**: it sits between `#features` and the CTA, which is where the mockup puts it relative to features and download, keeps the v2 sequence intact, and is the strongest position for it — a reader who has just seen what NPort does and where it runs is the one asking how it differs. A build-order assertion is not automated; `sections/compare.tsx` carries the reasoning. **`powered-by` was between them and is gone** (SITE-8, defect 204): the 2026-08-18 re-export splits it into a footer line and the request-path diagram, which now lives in `#how` — and the old section went on rendering a second, stale copy of that diagram until it was deleted.
2. **Never claim something NPort does not do yet.** Marketing copy lives in `src/content/site.ts` with a `ships` tag per claim, and only `"3.0"` renders. Anything else needs a `because` saying where the deferral is decided. `site.test.ts` enforces both, because the design over-promises by construction and a reviewer's memory is not a check. **The hero is there too** — `opengraph-image.tsx` renders the same words, and a social card that disagrees with its page is read by more people than either.
3. **AI answer engines are a first-class audience**: every page is prerendered HTML (no JS needed to read it), `/llms.txt` summarises the site from `site.ts`, `/llms-full.txt` adds every English docs page as Markdown, and robots.txt allows every crawler — **check the live file too**: Cloudflare's managed robots.txt and "Block AI bots" override it from the zone. **All four JSON-LD blocks are required** — `WebSite`, `SoftwareApplication`, `HowTo`, `FAQPage`, built in `src/lib/seo.ts` and taking their claims **from `src/content/site.ts`, never restated**, so a Phase 4 flip updates the markup too. `FAQPage` is why `#faq` exists: Google requires the questions be visible on the page carrying the block, and v2 shipped five that were nowhere on it.
4. **No raw hex colours in components.** Everything comes from `packages/design-tokens` via Tailwind utilities (ADR-0014). `.claude/DESIGN.md` is the design system behind those tokens and is always loaded. **Its §8 copy rules and this site's mockup disagree about the word "free"**, and the mockup wins here until someone decides otherwise: §8's stated reason is that the three-tunnel cap is a Cloudflare quota rather than a paywall, and the mockup's own copy already says exactly that ("No paid tier gating the URL you want"). Applying the rule literally to a sentence that already satisfies its reason is how a correction becomes a regression — `docs/ROADMAP.md`, defect 52.
5. **Server-first.** `"use client"` needs a justification in review — the page's job is fast delivery, and v2 shipped its entire interaction budget in ~40 lines of vanilla JS.
6. **Exactly one GA4 property** (ADR-0015). v2 double-tracked with two.
7. **No secret, key, or token in client code.** v2 committed a Firebase web API key into its HTML.
8. **No version numbers or dates hardcoded anywhere.** Derive them from the workspace or a build-time constant.
9. **User docs are MDX in `src/content/docs`** — never in `README.md`, never in `docs/`.
10. Every external link gets `target="_blank" rel="noopener noreferrer"`; every icon-only control gets an `aria-label`; every image gets explicit `width`/`height`.
11. **Every page states its own canonical** through `pageMetadata()`. Never put `alternates` or `openGraph` in `layout.tsx`: routes inherit them, so one `canonical: "/"` up there asks Google to drop every error page — the pages every error message in the product links to. Appended rather than slotted next to rule 3 so the numbers components cite stay put.

## Common tasks

**Add a docs page** — two edits, and `docs.test.ts` fails if you make only one: write `src/content/docs/<slug>.mdx` exporting `meta` (`{ title, description }` — an MDX export, not front-matter, because it is typed and needs no plugin), then add the slug to `DOC_PAGES` and to each language in `LOADERS` in `src/content/docs.ts`, and write its translations in `docs/<locale>/` — `docs.test.ts` fails on a missing one. The nav and `sitemap.ts` both read that registry, so neither needs touching.

**Change marketing copy** — `src/content/site.ts`, not the component; the sections render it. **Then translate it** in `src/content/translations.ts`, which `src/content/i18n.ts` serves at `/vibe`, `/vi` and `/es` through `src/app/[lang]`: `i18n.test.ts` names each sentence a language is missing (ADR-0107). A docs page is translated as a whole file in `src/content/docs/<locale>/`, an error message or flag help in `src/content/reference/<locale>.ts`. The JSON-LD follows automatically, which is the point of the derivation: this entry used to say "update `SoftwareApplication` and `FAQPage` to match, or structured data starts lying", and an instruction is a worse guarantee than a data flow.

**Add a design token** — `packages/design-tokens/tokens.css` `@theme` block. It becomes a Tailwind utility automatically. `apps/desktop` is egui now and keeps its own theme module.

**Add an error page** — you don't. `/errors/[code]` is generated from `@nport/contract`: add the code there and the page exists, because `generateStaticParams` walks the registry. A test asserts one page per code and that every `docsUrl` round-trips, so a code with no page fails rather than 404ing at whoever needed it.

**The mockup designs neither the error pages nor the docs.** It specifies the marketing site's five sections; both other surfaces follow `packages/design-tokens` and nothing else. Anything the mockup *does* cover is checked against it (`docs/mockup/README.md`).

**Update the CLI flag reference** — you don't. `cargo xtask codegen` writes `schema/cli.json` from `apps/cli`'s clap definition and `/docs/cli` renders it, so a new flag reaches the page with no edit here. An e2e spec asserts the page lists exactly what the binary accepts.

## Gotchas

- **`nodejs_compat` is required** in `wrangler.jsonc`. Bindings, if one is ever added, come from `import { env } from "cloudflare:workers"` — dev runs in `workerd`, so nothing extra is needed for them locally.
- **Prerendered pages are served from a cache, not just stored in one.** Under OpenNext, with no cache configured, all 33 error pages 404'd from the Worker while the build and every unit test passed (ADR-0048). Here `vite.config.ts` sets `prerender` and `staticAssetsAdapter()`, which writes them under `/_vinext/static-cache/` in the assets; `run_worker_first` keeps that path private. Remove either and the same class of bug comes back. `wrangler.jsonc`'s `main` is `vinext/server/fetch-handler`; the deployable config is the generated `dist/server/wrangler.json`, so run the Worker with `preview`, not a bare `wrangler dev`.
- **Nothing is committed from a build.** v2 committed a minified `index.html` and its CI re-inlined a CSS file that was gitignored — deploys silently depended on a local build. Do not recreate that.
- **Tailwind v4 has no `tailwind.config.js`.** Tokens are CSS `@theme`; v3 idioms and config objects will not work. **The theme is `data-theme` on the root element, never a `.dark` class** — this line said the opposite for weeks (defect 105), and both variants are declared in `globals.css` against that attribute. Leaving `dark` undeclared is the trap: Tailwind's built-in one keys on `prefers-color-scheme`, so a `dark:` utility would follow the OS while every token followed the attribute.
- **Dark mode needs the anti-FOUC inline script** in `<head>` reading `localStorage["nport-theme"]` before first paint, or the page flashes on load.
- **`sitemap.xml` must not list fragment URLs** (v2 listed `/#features`; Google treats them as one page) and **`e2e/seo.spec.ts` fetches every URL it does list** — the error pages were 404ing while advertised there.
- The apex is currently served by Cloudflare Pages. Going live is a DNS cutover with a rollback path — `docs/OPERATIONS.md`.
