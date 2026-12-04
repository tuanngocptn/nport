# Bundled fonts

**`Cookie` is the only webfont NPort ships**, and it is here because `.claude/DESIGN.md` §3 and §8
set every Buy Me a Coffee label in it — five labels across the two apps, which fell back to the
system cursive until UI-17 was decided.

| | |
| --- | --- |
| File | `cookie-400-latin.woff2`, 14,436 bytes |
| Version | Google Fonts `v23`, latin subset |
| Licence | SIL Open Font License 1.1 — `OFL.txt`, verbatim from `google/fonts` |
| Copyright | 2011 Ania Kruk, with Reserved Font Name "Cookie" |
| Source | `fonts.gstatic.com/s/cookie/v23/syky-y18lb0tSbf9kgqS1NDNpg.woff2` |

## What the OFL requires of us

Two things, and both are satisfied here rather than by remembering:

- **The licence travels with the font.** `OFL.txt` sits beside the binary and is published with the
  package, so anyone who receives the font receives its terms.
- **The Reserved Font Name is not reused.** We ship the font unmodified under its own name. A
  modified copy would have to be renamed; there is no modified copy.

The OFL does **not** require attribution in the UI, and NPort makes none — the coffee labels are set
in Cookie because the design says so, not as credit.

## Why a committed binary rather than `next/font`

Decided by the owner on 2026-08-14 (UI-17). `next/font/google` would have self-hosted it for
`apps/web` at build time with no runtime third-party request, but it does nothing for
`apps/desktop`, which runs in a WebView with no build step of its own — and two of the five labels
would have stayed wrong. A committed binary fixes both surfaces, works offline, and adds no
build-time dependency on anyone else's servers.

## Proving it ships

Two surfaces, two bundlers, and **only one of them has a check that would notice** (defect 154).

- `apps/web` — `pnpm test:e2e` fetches the served stylesheet, follows the `src` to the hashed file
  and asserts a 200. That drives the built Worker (ADR-0048), so it is the artifact that deploys.
- `apps/desktop` — `pnpm --filter @nport/desktop check:bundle`, added straight after this went wrong.
  It builds for production and asserts every asset reference in `dist/` resolves. The older harnesses
  (`screens`, `check:tokens`, `check:inspector`) all run the **dev** server, which resolves through
  `node_modules` and passes whether or not a bundle would — which is exactly how this shipped.

That asymmetry is why the first version of this font shipped a desktop bundle with the `@font-face`
intact and no file behind it: the URL was relative to `fonts.css`, Tailwind v4 inlines the `@import`
before Vite's asset pass, and the rule survived verbatim into `dist/assets/` pointing at nothing.

## Adding another

Don't, without a decision. `packages/design-tokens/tokens.test.ts` fails on any `@font-face` whose
family is not on its allowlist, which is the check defect 141 put there to make this a conversation
rather than a commit.
