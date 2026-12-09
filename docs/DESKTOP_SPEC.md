# NPort Desktop — egui/eframe porting spec

Target: a pure-Rust (egui + eframe) desktop app that looks and behaves like the Tauri v2 + React app
at `nport/main` (commit `ce13b61`), `apps/desktop/`. This document is the only reference; every value
below was read from that commit. Sources are cited as `old:<path>` (read with
`git show nport/main:<path>`) or `core:<path>` (the working tree, `crates/…`).

## 0. How to read this

- **"Old app"** = what the React/Tauri app actually rendered and did. That is the target.
- **"Mockup"** = `old:docs/mockup/desktop/index.html` + `styles.css` + `app.js`. The old app followed
  it except for recorded, deliberate deviations (listed per screen). Where the old app and the mockup
  disagree, **match the old app** unless a section says otherwise.
- Units: CSS `px` = egui points (logical pixels). Tailwind classes are translated to numbers throughout.
- `hair` etc. are token names from §1. `510`/`590` are font weights (§1.4).
- "Hover" in this app is **light, not colour**: a fill brightens and a specular top edge appears. Never a
  green outline on hover.
- Everything marked **AMBIGUITY** or **DEFECT** is collected again in §9.

Sources read: `old:packages/design-tokens/{tokens.css,fonts.css,fonts/README.md,README.md}`,
`old:apps/desktop/src/{styles.css,App.tsx,main.tsx,components/*,views/*,lib/*,ipc/*}`,
`old:apps/desktop/src-tauri/{src/*,tauri.conf.json,tauri.e2e.conf.json,Cargo.toml,capabilities/default.json}`,
`old:apps/desktop/{CLAUDE.md,e2e/*,scripts/*,wdio.conf.ts,package.json}`, `old:.claude/DESIGN.md`,
`old:docs/mockup/*`, `old:docs/CONTRIBUTING.md`, `core:crates/core/src/*`, `core:crates/contract/src/*`,
`core:crates/cli/tests/fixtures/lang-tags.json`, `core:crates/core/tests/fixtures/backends.json`.

---

## 1. Design tokens

Aesthetic: macOS 26 "Tahoe" / Liquid Glass. Translucent layered surfaces, specular top edges, concentric
radii, capsule controls, Apple system accents. **Dark is the default theme.**

### 1.1 Accents (theme-independent)

| Token | Value | Use |
|---|---|---|
| green | `#30D158` | primary accent, success, live, GET, Reopen link, `$` prompt |
| green-hi | `#3ADB63` | filled-button gradient **top** stop |
| green-lo | `#28B84C` | filled-button gradient **bottom** stop |
| on-accent | `#FFFFFF` | ink on any filled green button, switch knob — **never flips with theme** |
| blue | `#0A84FF` | POST |
| orange | `#FF9F0A` | PUT, 4xx status, node `degraded` dot |
| red | `#FF453A` | DELETE, 5xx, failures, errors, node `down` dot |
| purple | `#BF5AF2` | PATCH |
| yellow | `#FFDD00` | Buy Me a Coffee fill; **also the tunnel card's `degraded` dot** (see §3.1) |
| yellow-ink | `#E0B400` | (defined, unused in app) |
| star | `#FFD60A` | the ★ glyph on GitHub pills |
| cloudflare | `#F6821F` | Cloudflare mark only |
| coffee-ink | `#0B0C0A` | text on the coffee yellow |
| traffic lights | `#FF5F57` `#FEBC2E` `#28C840` | mockup only; real app uses native ones |

### 1.2 Surfaces and text (switch with theme)

All are alpha colours. **The window is opaque** (ADR-0050): paint `page` first, then every surface
composites over it in the order the layout nests them. No OS vibrancy.

| Token | Dark | Light |
|---|---|---|
| page (opaque base) | `#07070A` | `#E9E9EE` |
| window | `rgba(30,30,34,.62)` | `rgba(250,250,252,.70)` |
| sidebar | `rgba(255,255,255,.045)` | `rgba(255,255,255,.34)` |
| content | `rgba(20,20,24,.40)` | `rgba(255,255,255,.55)` |
| detail | `rgba(255,255,255,.035)` | `rgba(255,255,255,.42)` |
| toolbar | `rgba(255,255,255,.05)` | `rgba(255,255,255,.50)` |
| card | `rgba(255,255,255,.07)` | `rgba(255,255,255,.92)` |
| field | `rgba(0,0,0,.26)` | `rgba(255,255,255,.90)` |
| chip | `rgba(120,120,128,.22)` | `rgba(120,120,128,.20)` |
| seg (segmented track) | `rgba(0,0,0,.24)` | `rgba(120,120,128,.20)` |
| seg-on (active segment) | `rgba(255,255,255,.22)` | `#FFFFFF` |
| hair (hairline border) | `rgba(255,255,255,.11)` | `rgba(0,0,0,.16)` |
| rim | `rgba(255,255,255,.18)` | `rgba(255,255,255,.65)` |
| spec (specular edge) | `rgba(255,255,255,.22)` | `rgba(255,255,255,.85)` |
| dash (dashed slot border) | `rgba(255,255,255,.18)` | `rgba(0,0,0,.28)` |
| sheet | `rgba(24,24,28,.88)` | `rgba(248,248,250,.92)` |
| tray | `rgba(34,34,38,.72)` | `rgba(252,252,254,.80)` |
| idle (inactive dot/ring) | `rgba(255,255,255,.12)` | `rgba(0,0,0,.22)` |
| text | `rgba(255,255,255,.94)` | `rgba(0,0,0,.92)` |
| muted | `rgba(235,235,245,.54)` | `rgba(0,0,0,.80)` |
| placeholder (empty field hint) | same as muted | `rgba(60,60,67,.58)` |
| track (switch off) | `rgba(120,120,128,.34)` | `rgba(120,120,128,.32)` |
| rail (lease bar track) | `rgba(120,120,128,.20)` | `rgba(120,120,128,.28)` |
| selected (tinted glass) | `rgba(48,209,88,.26)` | `rgba(48,209,88,.26)` |
| radio-bd | `rgba(255,255,255,.26)` | `rgba(0,0,0,.36)` |
| headline-echo | `rgba(255,255,255,.42)` | `rgba(0,0,0,.42)` (unused in app) |

Hover tokens:

| Token | Dark | Light |
|---|---|---|
| hover-fill | `rgba(255,255,255,.18)` | `rgba(120,120,128,.26)` |
| hover-strong | `rgba(255,255,255,.20)` | `rgba(120,120,128,.32)` |
| hover-row | `rgba(255,255,255,.08)` | `rgba(0,0,0,.07)` |
| hover-spec (edge) | inset top `0 .5px 0 rgba(255,255,255,.32)` | `rgba(255,255,255,.60)` |
| hover-row-spec | inset top `0 .5px 0 rgba(255,255,255,.20)` | **none** |
| hover-text | `rgba(255,255,255,.98)` | `rgba(0,0,0,.96)` |
| hover-dash (border) | `rgba(255,255,255,.36)` | `rgba(0,0,0,.44)` |
| hover-dash-fill | `rgba(255,255,255,.08)` | `rgba(0,0,0,.04)` |
| hover-danger (fill) | `rgba(255,69,58,.24)` | `rgba(255,69,58,.16)` |
| hover-danger-text | `#FF9A90` | `#C8281C` |

Selected recipe (sidebar nav active row, selected inspector row): fill `selected` + inset top edge
`0 .5px 0 rgba(255,255,255,.32)` (light `.8`) + inset 0.5px ring `rgba(48,209,88,.40)` (light `.60`).
Text colour unchanged. Semantic colours (method, status) survive selection.

**Accent as text in light** (`Tokens::ink`): an accent used for text (method, status, error lines,
green labels) is darkened to 62% of its RGB in light, which puts every accent at ≥4:1 on a white card
— the raw green is under 2:1. Dots, fills, strokes and dark mode keep the accent unchanged.

Gradients:
- Filled green button: vertical, top `#3ADB63` → bottom `#28B84C`, ink `#FFF`.
- `rail-fill` (tunnel lease bar): horizontal `rgba(48,209,88,.4)` → `#30D158`.
- `meter-fill` (capacity meters): horizontal `rgba(48,209,88,.5)` → `#30D158`.

### 1.3 Radii (points)

window 26 · xl 18 · cta 24 · sheet 20 · panel 16 · lg 14 · md 11 · **field 10** · sm 9 · xs 7 · pill 999.
Concentric rule: a child inside a 14 card gets 9 or 11, never 14.

### 1.4 Typography

Families (CSS stacks, in priority order):
- UI: `-apple-system, BlinkMacSystemFont, "SF Pro Text", "Geist", system-ui, sans-serif`
- Display: same with `"SF Pro Display"` (used for the onboarding headline only; app otherwise uses UI)
- Mono: `"SF Mono", "Geist Mono", ui-monospace, SFMono-Regular, Menlo, monospace`
- Coffee: `"Cookie", cursive` — **Buy Me a Coffee labels only**.

Weights: regular 400 · **medium 510** · **semibold 590** · title 600 · link 450 · numeric (mono counts) 500 ·
bold 700 (coffee CTA only). 510/590 are SF Pro optical weights; Tailwind `font-medium`/`font-semibold`
were overridden to these.

**AMBIGUITY (fonts)**: egui cannot load system fonts by family and cannot synthesize weights. The
old app shipped **no** UI webfont: macOS rendered SF Pro, Windows Segoe UI, Linux Cantarell/system.
Options: (a) load the platform's system font file at runtime (e.g. `font-kit`/`fontdb`) per weight;
(b) bundle Geist + Geist Mono (OFL, named in the stacks; not in the repo — must be downloaded and
licence-recorded). SF Pro cannot be redistributed. Decide before building. Weights 510/590 need
either a variable font instance or nearest static (500/600).

Type scale used (size / line-height / weight / tracking):
- Screen/toolbar title 14 / 1.0 / 590 / −0.015em
- Toolbar subtitle mono 12 / normal / 400, muted, ellipsis
- Body 13 · labels 12/590 · caption 11.5 · eyebrow 10.5/590 UPPERCASE tracking .07em muted
- Stat value mono 21 / 1.0 / 590 / −0.02em
- Onboarding headline 30 / 1.12 / 590 / −0.03em
- Tunnel URL mono 15 / 1.0 / 500 / −0.02em
- Mono carries every technical value (URLs, ports, hosts, counts, latency, timers, headers).

### 1.5 Spacing

4px base. Scale: 4, 8, 12, 16, 20, 24, 32, 40, 52, 72 (104 named in DESIGN.md). Per-component numbers
in §3 are authoritative.

### 1.6 Borders, elevation, focus

- **Borders are 0.5pt hairlines in `hair`**, everywhere (`--default-border-width: 0.5px`). Never 1px.
- Specular top edge (**the identity detail**): `inset 0 .5px 0 spec` on every raised glass surface —
  paint a 0.5pt line in `spec` along the inside top edge of the rounded rect.
- Shadows (CSS box-shadow; egui `Shadow{offset,blur,spread,color}` for drops; insets must be painted):
  - card: inset top `spec` + drop `0 1px 3px rgba(0,0,0,.14)`
  - card-hover: inset top `rgba(255,255,255,.3)` + drop `0 12px 28px -10px rgba(0,0,0,.4)`
  - window: inset top 1px `spec` + `0 44px 100px -24px rgba(0,0,0,.72)` + `0 0 0 .5px rgba(0,0,0,.35)` (mockup only)
  - popover: inset top `spec` + `0 30px 70px -18px rgba(0,0,0,.75)` (tray, unbuilt)
  - field (inset): dark `inset 0 1px 2px rgba(0,0,0,.10)`, light `.06` — a soft inner top shadow
  - knob (active segment): dark `inset 0 .5px 0 rgba(255,255,255,.24), 0 1px 3px rgba(0,0,0,.4)`;
    light `0 1px 3px rgba(0,0,0,.16), 0 0 0 .5px rgba(0,0,0,.05)`
  - switch-knob: `0 1px 3px rgba(0,0,0,.28)` both themes
  - green (Start tunnel): inset top 1px `rgba(255,255,255,.32)` + `0 4px 14px -4px rgba(40,184,76,.7)`
  - green-sm (sidebar New Tunnel): inset top 1px `rgba(255,255,255,.32)` + `0 2px 8px -2px rgba(40,184,76,.6)`
  - dot (live status halo): `0 0 8px rgba(48,209,88,.7)`; dot-warn `0 0 8px rgba(255,159,10,.7)`
  - coffee (sidebar card): inset top 1px `rgba(255,255,255,.5)` + `0 2px 8px -3px rgba(255,221,0,.5)`
  - coffee-pill (Settings): inset top 1px `rgba(255,255,255,.5)` + `0 3px 12px -3px rgba(255,221,0,.7)`
- **Focus ring** (keyboard focus only): 3.5pt outline `rgba(48,209,88,.28)` at offset 0, plus the
  control's border turns `green`. On every focusable control.

### 1.7 Blur / vibrancy

Recipes (CSS `backdrop-filter`): window `blur(64) saturate(190%)`, panel `blur(50) saturate(180%)`,
bar `blur(40) saturate(180%)`, chip `blur(30) saturate(180%)`. Applied in the old app only to the
window root (`window`) and the toolbar (`bar`); over an opaque page they have no visible effect
(nothing is behind them). **Port: skip blur; composite alpha over the page.** egui has no backdrop
blur; the old app's look is the composited flat result (ADR-0050). `[data-glass="on"]` (transparent
window + OS vibrancy) was never enabled — keep the window opaque, on all platforms.

### 1.8 Motion

- Curves: spring `cubic-bezier(.32,.72,0,1)` for anything that moves/scales; plain `ease` for colour/opacity;
  `linear` for the lease bar (a clock).
- Durations: 160ms (inspector row, history row), 180ms (capsule/button hover), 200ms (nav row,
  sidebar coffee lift, input focus, node card lift), 220ms (segment/state, dashed slot, card lift),
  260ms (switch), 300ms (connection step marker), 350ms (theme colour transition, sheet entrance),
  400ms (meter width), 1000ms linear (lease bar width).
- Keyframes:
  - `np-pulse` 2s ease-in-out infinite: 0%/100% opacity 1 scale 1; 50% opacity .3 scale .75 (live dots).
  - `np-ring` 2.4s ease-out infinite: ring grows 0→16px, colour `rgba(48,209,88,.5)`→transparent
    (onboarding logo).
  - `np-in` .35s spring: from opacity 0, translateY(6px) scale(.995) → none (onboarding overlay entrance).
  - (mockup-only) `np-tray` from opacity 0 translateY(−12) scale(.96); `np-row` (deliberately not used).
- **Honour reduced motion**: when the OS asks, disable `np-pulse`, `np-ring`, `np-in` and all
  transitions (snap). egui: animate with `ctx.animate_value_with_time`; gate on a reduced-motion
  flag (read OS setting if available, else a config/env override).

### 1.9 Fonts to embed

| File (in git at `nport/main`) | Size | Licence |
|---|---|---|
| `packages/design-tokens/fonts/cookie-400-latin.woff2` | 14,436 B | SIL OFL 1.1 — `packages/design-tokens/fonts/OFL.txt` (copy verbatim, ship beside binary/in about) |

Cookie, Google Fonts v23 latin subset, © 2011 Ania Kruk, Reserved Font Name "Cookie". **egui needs
TTF/OTF**: decompress the WOFF2 to TTF once (e.g. `woff2_decompress`) and embed the TTF via
`include_bytes!`; the OFL allows this unmodified-format conversion only if the name is kept — keep
"Cookie" and ship OFL.txt. Add Cookie as a separate `FontFamily::Name("coffee")`, never in the UI stack.

---

## 2. Window and shell

### 2.1 Window (`old:src-tauri/tauri.conf.json`)

- productName/title `NPort`, identifier `link.nport.desktop`, version `3.0.0-dev`.
- Inner size **1200 × 756**, min **720 × 480**, resizable, **not transparent** (a test asserted this).
- macOS: `titleBarStyle: "Overlay"`, `hiddenTitle: true` — native traffic lights float over the top-left
  of the sidebar; no title text. eframe: `ViewportBuilder::with_fullsize_content_view(true)
  .with_title_shown(false).with_titlebar_shown(false)` (verify names in the pinned egui version).
  The sidebar has **40pt top padding** to clear the lights.
- Windows: native title bar (ADR-0061). Linux: opaque, native decorations.
- Root layout: horizontal — sidebar (224 fixed) | main column (flex). Window background `page`, then the
  whole window painted `window`. Main column painted `content`. Theme colour changes animate 350ms ease.
- The content column below the toolbar is the only scroll area; the window itself never scrolls
  (a check asserted that focusing a control never scrolls the toolbar off-screen).
- Icons (bundle): see §8.

### 2.2 Theme

- **Settings' Appearance: System / Light / Dark, default System** (ADR-0106, superseding ADR-0061's
  OS-only rule). System follows the OS live; when the OS cannot answer, **dark**. A choice applies at
  once and is saved as the data dir's `theme` file.
- egui: `ThemePreference`, synced from the shell each frame; read `ctx.theme()`; map to the §1.2 table.
- The mockup's Dark/Light buttons are stage chrome, not product.

### 2.3 Sidebar (`old:src/components/sidebar.tsx`), top to bottom

Container: width 224, vertical, gap 16, padding 12 (top 40), right hairline, fill `sidebar`.

1. **New Tunnel** button — full width, row centered, gap 7, radius 11, padding 9, label 13/590 line 1.0,
   ink `#FFF`, vertical green gradient, shadow green-sm, hover opacity .9 (180ms ease). Leading icon: a
   **drawn plus** (SVG 15×15, stroke 1.6 currentColor, round caps, path `M7.5 3.75v7.5M3.75 7.5h7.5`,
   nudged up 1px) — **never the U+FF0B glyph** (defect 211: boxes on Linux). Label `newTunnel`.
   Click → screen `new`.
2. **Nav** (gap 2), five rows in this order:

   | id | label key | glyph | count |
   |---|---|---|---|
   | tunnels | navTunnels | `◉` | number of tunnel rows |
   | inspector | navInspector | `◫` | number of captured exchanges held (0 shows `0`) |
   | nodes | navNodes | `⬡` | `network.nodesOnline` or `—` if unknown |
   | history | navHistory | `◷` | none |
   | settings | navSettings | `⚙` | none |

   Row: gap 10, radius 9, padding 8×10, label 13/510 line 1.0 tracking −0.01em, colour 200ms ease.
   Inactive: `muted` text, hover → `hover-text` (no fill). Active: `selected` recipe, `text`.
   Glyph column 16 wide centred, 12pt, opacity .85 (glyphs need a font that has them — **AMBIGUITY**:
   same Linux tofu risk as defect 211; consider drawing them or confirming font coverage).
   Count: pill, fill `chip`, padding x6, mono 10, `muted`, right-aligned. **Exactly** these three rows
   have counts (tested).
3. **Coffee card** (hidden in embed) — pushed to the bottom (`margin-top:auto`). Link to
   `https://buymeacoffee.com/tuanngocptn`. Vertical gap 9, radius 14, padding 13, solid `#FFDD00`, ink
   `#0B0C0A`, shadow coffee, hover lift −2px (200ms spring). Head row gap 9: cup image 14×20 (contain) +
   `coffeeTitle` in Cookie 21 line 1.0. Body `coffeeBody` 10.5 / 1.45, ink 70%. CTA `coffeeCta`
   10.5 bold(700) line 1.0, ink 85%.
4. **Network capacity meter** — card: vertical gap 9, radius 14, hairline, `card`, padding 12, shadow card.
   Header (baseline, space-between): `networkCapacity` 11/510 muted · value mono 11/590 `text`:
   `slotsCount{used,total}` = "U of T" or `—`. Track: height 5, radius 3, fill `chip`; bar: `meter-fill`,
   width `min(100, used/total*100)%`, animated 400ms spring. Known iff `activeTunnels` and
   `maxActiveTunnels` present **and total > 0** (zero capacity = unknown, bar 0%, value `—`).
   Note `networkNote` 10.5/1.45 muted. Data: `network_capacity` (the network's headroom — **never**
   label `maxConcurrentPerSource` as this).
5. **Version row** — gap 9, padding x2: logo 24×24 (dark mark in dark theme, light mark in light) +
   column gap 2: "`version` {APP_VERSION}" 11.5/510 `text` (version = app version, `3.0.0-dev`), and
   below it the updater's state, 10.5 muted (ADR-0082): `updateUpToDate`, `updateDownloading`,
   `updateWaiting` (staged, tunnels running), `updateInstalling`; `updateManual` as a blue link to the
   release page; otherwise `—` with tooltip `updateStatusUnknown` (no updater) or `updateFailed`.

### 2.4 Toolbar (`old:src/components/toolbar.tsx`, `lib/toolbar-state.ts`)

Height 52, horizontal gap 12, padding x20, bottom hairline, fill `toolbar`.
- Title (no shrink) 14/590 line 1 tracking −0.015em `text`: per screen `titleTunnels|titleNew|titleInspector|titleNodes|titleHistory|titleSettings`.
- Subtitle (flex 1, min width 0, single-line ellipsis — **the element that truncates**) mono 12 muted:
  - tunnels: `"{subtitlePooled} · {cleanup}"` where cleanup = `autoCleanup{count:h,hours:h}`
    if `h = round(tunnelDurationMs / 3_600_000)` is known, else `subtitleTunnelsUnknown`.
    e.g. "Pooled across relay nodes · auto-cleanup after 4 hours" / "… after 1 hour" /
    "Pooled across relay nodes · the server closes each tunnel when its lease ends".
  - new: `subtitleNew` "Port, name, go" · inspector: `subtitleInspector` "Live traffic through your
    tunnels" (deliberately not naming a tunnel) · nodes: `subtitleNodes` · history: `subtitleHistory`
    "Reopen a tunnel with the same settings" · settings: literal `~/.nport/config.toml` (same in every language).
- Right group (no shrink) gap 8:
  - **Star pill** (hidden in embed) link `https://github.com/tuanngocptn/nport`, tooltip
    `starOnGithubTitle`. Pill, hairline, `chip`, `text`; hover `hover-fill` + hover-spec (180ms).
    Left segment padding 5×10, gap 6, 11.5/510: GitHub mark 12px + `★` (11, `star`) + `star` ("Star").
    Right segment: left hairline, padding 5×10, mono 11.5/590: star count formatted **en-US grouping in
    every language** (`1,204`) or `—`.
  - **Live pill**: pill, hairline, `chip`, padding 5×11, gap 6: dot 6×6 (live>0 → green with
    `np-pulse`; else `idle`), then mono 11/500 `"{n} {live}"` e.g. "2 live". n = rows whose status is
    `live` or `degraded`.

GitHub stars (`lib/stars.ts`, `use-stars.ts`): GET `https://api.github.com/repos/tuanngocptn/nport`,
header `Accept: application/vnd.github+json`, **no credential**. Parse `stargazers_count` (must be an
integer ≥ 0, else null). Cache `{count, at}` (key `nport-stars`, was localStorage → persist in app data
dir) with TTL 6h: fresh (`now − at < 6h`, a negative difference counts as fresh) → use, no fetch; stale →
show stale immediately, refetch, keep stale on failure. Malformed cache → null. One in-flight request
shared by both pills. Never substitute 0 for unknown.

### 2.5 Screen routing and state lifetime

Screens: `tunnels` (default), `new`, `inspector`, `nodes`, `history`, `settings`. `new` is reached by
the sidebar button, the Tunnels dashed slot, and History "Reopen"; it is not a nav row.

State owned by the shell (survives navigation): tunnel rows + error, exchanges + Live flag, server
limits, network capacity, language, onboarding flag, `reopening` form prefill.
State owned by a screen (**reset every time the screen is opened**, React unmount): New Tunnel form,
starting flag, copy-on-start toggle; Inspector filter (→ All), selection, detail tab (→ Request);
History list (re-read on open); Nodes directory (re-fetched on open), pinned node (re-read);
Settings (re-read on open), saved/error status.

Startup sequence (all fire-and-forget, failures silent unless stated):
1. Apply theme.
2. Read settings → language = `parseLang(settings.lang ?? "")` or `en`.
3. `needs_onboarding` → show overlay if true (failure → don't show).
4. Subscribe to tunnel events, **then** list tunnels and merge (subscribe first so nothing is missed).
   Failure → tunnels `error` string.
5. Subscribe to exchange events.
6. Fetch `server_limits` once and `network_capacity` once (failure → null, nothing shown). Never refetched
   while the window is open.

### 2.6 Embed mode

The old app had a second bundle for the marketing site (`isEmbed()`), hiding the coffee card, the
toolbar star pill and Settings' Support section. **Not applicable to a native app — drop it**, but
those three are exactly the monetisation surfaces; nothing else depends on the flag.

### 2.7 Close / quit, menu bar, tray

**Since ADR-0090** (macOS and Windows; Linux since ADR-0092, while a panel hosts StatusNotifierItems): an icon sits in the menu bar / notification area / panel, a dot in
its bottom-right corner for the worst tunnel (`state::tunnels::overall`: green, yellow, red; none
when nothing runs). Its menu opens with `☕  coffeeTitle` (opens `COFFEE_URL`) and `⭐  starOnGithub`
(opens `REPO_URL`) and a separator, then lists each running tunnel as `host  :port` behind its own
dot (click opens the URL in the browser) with an indented `copy` item under it — clicked, `copied`
shows beside the icon (macOS) and on the item for 2s — or a disabled `menuBarNone`, then
`menuBarOpen` and `menuBarQuit`. Settings' "Keep the menu bar icon" is live
there and **on by default**: the red traffic light hides the window and tunnels keep serving, and
Quit from the icon drains every tunnel exactly as below. Off (the `quit-on-close` marker in the data
dir), or on a Linux desktop with no tray host, the old behaviour stands. The sheet and popover below are still unbuilt.

**Old app behaviour (the target):** there is **no tray, no menu-bar popover and no close sheet**.
Closing the window quits the app. On the final exit event the app **synchronously drains every
running tunnel** (`shutdown_all`): for each tunnel, write its request count into history, then
`Tunnel::shutdown().await` (drain up to 10s grace, release lease). Do this on `eframe::App::on_exit`
(block on the runtime) — never leave a lease claimed. Use the non-cancellable exit, not a cancellable
"close requested".

**Mockup only (task UI-5, never built; deliberately absent):**
- Red traffic light → if tunnels > 0 and "ask again" → **sheet** "Keep your tunnels running?"; else hide to
  menu bar. Sheet: drops from top edge centred, width 420 (max 92%), radius 18, `sheet` fill, rim border,
  shadow `inset 0 .5px 0 spec, 0 40px 90px -20px rgba(0,0,0,.8)`, `np-tray` .26s, over scrim
  `rgba(0,0,0,.34)`. Head padding 26/24/20 column centred gap 12: logo 44, h2 16/590 −.02em, body
  12.5/1.55 muted: 1 tunnel → "One tunnel is still serving traffic. NPort can stay in the menu bar and
  keep it alive, or shut it down now."; n → "{n} tunnels are still serving traffic. NPort can stay in
  the menu bar and keep them alive, or shut them down now." Checkbox row "Don't ask me again" (15×15,
  radius 4, border radio-bd, checked → green fill + white ✓ 9/700). Footer two equal buttons split by a
  hairline, 13/510, padding 13, hover row: left "Quit" / "Stop 1 tunnel and quit" / "Stop {n} tunnels
  and quit"; right "Keep in menu bar" green 590.
- Keep → window hidden, popover shown. Quit → stop all and quit. Popover (tray glass, width 312,
  radius 18): head "● {n} tunnels running" + ×; rows (sub+suffix mono 11.5/500, ":{port} · {time} left"
  mono 10.5 muted, "Copy"/"Copied" green 10.5); foot "New tunnel" / "Open inspector". Hidden state card:
  "1 tunnel still running" / "{n} tunnels still running" / "All tunnels stopped", body "The window is
  closed but the tunnels are not. NPort keeps serving from the menu bar — click the icon above to copy
  a URL, or reopen the full window.", buttons "Reopen window" (filled green) / "Stop everything and quit".
- Settings' "Keep the menu bar icon" and "Notify before auto-cleanup" switches are drawn **inert**
  pending this work (§3.6). "Launch at login" is live without a tray: it opens the window (ADR-0089). None of these strings is in the i18n catalogue.
- **AMBIGUITY**: "exactly like the old one" means *no* tray; building the mockup's tray is new scope.

### 2.8 First-run onboarding overlay (`old:src/components/onboarding.tsx`)

Shown iff `needs_onboarding()` is true (marker file `onboarded` absent in the app data dir; if the dir
cannot be resolved → **not shown**). Covers the **whole window** (sidebar included), blocks all input
behind it.
- Backdrop `sheet`. Content sits in a **panel**: width 420, padding 36, radius 20, `popover` fill,
  hairline `popover_edge`, shadow `0 24 64` black @55% (dark) / @16% (light). Column centred.
- Logo: the mark 38×38 on a 64×64 tile radius 18, `card` fill over an opaque `popover` base (so the glow cannot show through), hairline `rim`, green glow
  `0 6 36` green @27% (dark) / @20% (light), and the `np-ring` pulse as a 1.5pt green ring drifting
  0 → 14pt out and fading. Headline `onboardHeadline` "Free forever. No account." 24/590/−.6pt `text`;
  body `onboardBody` 13.5 muted.
- Primary: a full-width **green button** (`Button::green`, padding 16×11) labelled `onboardCard`
  "Start a tunnel"; under it `onboardCardNote` 11.5 muted, centred.
- Below: text button `onboardSkip` "Skip for now" 12/510 muted, transparent.
- Start **and** Skip both: hide overlay immediately, then write the marker (fire-and-forget; failure =
  overlay again next launch). Neither navigates.
- Deviations from mockup (deliberate, ADR-0055): one card not two; headline/body/card copy changed.
  Since 2026-12-07 the card is a green button inside a floating panel; the old floating text and
  green-tinted card read as unfinished over the dimmed app.

---

## 3. Screens

Common content padding is 24 unless stated. "Card" = radius 14, hairline, `card`, shadow card.
"Eyebrow" = 10.5/590 uppercase tracking .07em `muted`.

### 3.1 Tunnels (`views/tunnels.tsx`, `components/tunnel-card.tsx`, `lib/tunnel-state.ts`)

Vertical stack, gap 16, padding 24:
1. **Error banner** (if tunnels error ≠ null): radius 11, hairline, `card`, padding 12, mono 12 `red`.
2. **Tunnel cards** (if any), gap 12, in row order (§4.5: summaries sorted by subdomain, events append).
3. **Dashed slot** — shown iff `free == null || free > 0`, `free = max(0, maxConcurrentPerSource − rows)`.
   Button, column centred gap 5, radius 16, **0.5pt dashed** border `dash`, transparent, padding 24;
   hover border `hover-dash`, fill `hover-dash-fill`, row-spec (220ms ease). Title 13/510 `text`:
   `startFirstTunnel` if 0 rows else `startAnotherTunnel`. Sub mono 11.5 muted: limits unknown →
   `portNameGo` "port, name, go"; else `slotsRemaining{free,total}` "1 of 3 slots remaining". Click → `new`.
4. **Stat grid**: 3 equal columns gap 12, always drawn. Each: card, padding 14×16, gap 6, tooltip hint.
   Label 11 muted; value mono 21/590/−.02em `text`.
   - Requests today (`requestsTodayHint`): count of held exchanges with `at ≥ local midnight` (rule:
     `requestsToday`); **0 renders `—`**; else grouped in the app language.
   - Median latency (`medianLatencyHint`): median of `durationMs` over all held exchanges (even count →
     round mean of middle pair); empty → `—`; else "{n} ms".
   - Edge region (`edgeRegionHint`): distinct non-null `colo` across rows in row order joined " · ",
     or `—`.

**Tunnel card**: radius 16, hairline, `card`, shadow card, clips children; hover lift −2px + card-hover
shadow (220ms spring).
- Row: gap 16, padding 17×18, centred vertically.
  - Status dot 9×9: starting → `idle`; live → `green` + dot halo; degraded → **`yellow` (#FFDD00)** +
    dot-warn halo; stopping → `idle`. Status label for a11y: `statusStarting|Live|Degraded|Stopping`.
  - Body column (flex, min width 0) gap 7:
    - URL row gap 10: URL as a link (opens browser) mono 15/500/−.02em line 1 `text`, ellipsis, hover
      underline; **Copy** pill: hairline, `chip`, padding 4×10, 10.5/510 muted; hover `hover-strong`,
      `hover-text`, hover-spec (180ms). Click copies `url`: label → `copied` "Copied" on success,
      `selectIt` "Select it" on failure, back to `copy` after **1400ms**.
    - Meta row: wrap as whole items, gap 4×14, mono 11.5/1.5 muted: `localhost:{localPort}` ·
      `⬡ {colo}` (only if known; tooltip `edgeLocation`) · `connections{up,total:4}` "3 of 4 connections"
      · time left.
    - Operator's line (only if the node published one, ADR-0114): `“{message}”` 11.5 regular muted,
      wraps; tag `operator-message`. From `Provisioned.message`.
  - Actions gap 8: **Inspect** (radius 9, hairline, `chip`, padding 7×14, 12/510 muted; hover fill+spec)
    → screen `inspector`. **Stop** (same, `text` colour; hover `hover-danger` fill, `hover-danger-text`,
    spec; disabled at 40% while stopping; label `stopping` "Stopping…" else `stop`). Stop calls
    `stop_tunnel(subdomain)`; the row stays until the `stopped` event. Stop error → tunnels error banner.
- **Lease bar** under the row, full width, height 3, `rail`, fill `rail-fill` width
  `clamp((expiresAt − now)/tunnelDurationMs, 0, 1)`, 1s linear. **Not drawn** if `tunnelDurationMs` unknown or ≤ 0.
- Time left (`expiresAt` is server-authoritative epoch ms; display only): `remaining ≤ 0` → `expired`;
  else minutes = floor(remaining/60000), hours = floor(minutes/60): hours>0 → "{h}h {m%60}m" else
  "{m}m", wrapped `timeLeft` "{time} left".
- **AMBIGUITY**: the old card recomputed time only when something re-rendered (no timer). Repaint at
  least once a minute (once a second for the bar) — recommended.

**Row reducer rules** (`tunnel-state.ts`, tested; port verbatim):
- Row = {subdomain, url, expiresAt, localPort, connectionsUp, status, colo}. CONNECTIONS = 4.
- `upsertSummary(rows, summary)`: absent → append {…, connectionsUp 0, status starting, colo null};
  present → update url, expiresAt, localPort only (idempotent; command result and `provisioned` race).
- `applyEvent(rows, subdomain, event)`:
  - provisioned → upsertSummary with localPort = existing row's port or **0** (fixed later by the command result).
  - stopped → remove the row.
  - any other event for an unknown subdomain → no change (never resurrect).
  - connectionUp → up = min(up+1, 4); colo = existing colo ?? event.colo (**first colo wins**); status recomputed.
  - connectionLost / connectionGaveUp → up = max(up−1, 0); status recomputed.
  - shuttingDown → status stopping.
  - connectionRetrying → no change (not a second loss).
  - status recompute: stopping is **sticky**; up 0 → starting; up 4 → live; else degraded.
- `liveCount` = rows with status live or degraded (starting and stopping excluded).
- Test cases to port: idempotent provisioned+summary → 1 row with port 3000; event-only row has port 0;
  1–3 up → degraded, 4 → live; lost from 4 → 3 degraded; gave-up counts like lost; retry not counted;
  extra connectionUp capped at 4; colo null until up; first colo kept (hkg09 then fra05 → hkg09);
  shuttingDown then 4 losses → stays stopping; stopped removes; stopped for unknown → []; event applies
  only to named subdomain; event for unknown subdomain → unchanged; liveCount starting 0, degraded 1,
  live 1, stopping 0; all seven variants in sequence → [].

### 3.2 New Tunnel (`views/new-tunnel.tsx`, `lib/new-tunnel.ts`)

Layout: horizontal, gap 24, padding 24, full height.
**Left column** (flex, min width 0), vertical gap 20:

1. **Forward to** — label `forwardTo` 12/590 `text` (all three field labels share this). Combined field
   (max width 400, left-aligned): radius 10, hairline, `field`, field inset shadow; inside, borderless:
   - host input (id `host`), placeholder `localhost`, mono 15 `text`, padding 8×12, a11y `forwardHost`.
     Initial empty (or the History prefill). Trimmed empty or `localhost` sends no host (ADR-0093);
   - `:` mono 15 muted;
   - port input (id `port`), width 78, mono 15 `text`, padding 8 / right 12 / left 4. Initial `"3000"`
     (or the History prefill).
   Hint under it: `forwardHostHint` 11 muted.
   Target chips, gap 8, pill, padding 6×12, mono 11.5/510 line 1, `chip`:
   | label | host | port | tooltip |
   |---|---|---|---|
   | `localhost:3000` | (empty) | 3000 | targetThisMachine |
   | `localhost:5173` | (empty) | 5173 | targetThisMachine |
   | `127.0.0.1:8080` | `127.0.0.1` | 8080 | targetLoopback |
   | `192.168.1.42:80` | `192.168.1.42` | 80 | targetLan |
   Active chip (host and port fields equal its own, empty and `localhost` alike): border green @50%,
   text green; else hairline, muted. Hover strong+text+spec. Click sets both fields.
   Port error (only when the trimmed field is non-empty and invalid): 12 `red`: out-of-range →
   `portOutOfRange`, otherwise `portNotANumber`.
2. **Public subdomain** — label `publicSubdomain`. Combined field (max width 470): input (id
   `subdomain`), placeholder `autoGenerated` (muted), mono 15/510 line 1.2, padding 9×13. **Initial value
   is a suggested name** (`suggested_subdomain`: 13 base32 characters, 64 bits from `aws-lc-rs`, no
   reserved `nport-` prefix), so the URL is known before Start and sent as an ordinary request; the
   History prefill replaces it, and clearing it falls back to server generation; suffix segment
   left hairline, padding 9×13, mono 15 muted, no wrap: a **dropdown** of domains, shown even with one
   entry. The whole segment is the trigger (role ComboBox, hover/open fill `hover_fill` with the field's
   right corners, text muted → `text`, a 1.5px chevron 17 from the right that flips while open); the
   list opens below, end-aligned, gap 6, min width 220, `popover` (dark `#2C2C31`, light white), hairline
   `popover_edge`, radius 11, padding 5, shadow 0/8/24 (black 110 dark, 40 light); rows 34 high, hover
   `hover_row` radius 7, the chosen one always washed `hover_row` with a green check and green name, mono 13 `.domain`; when the server reported any limit, a second line ui 11 muted, 3 below, `limitDuration` (or `noTimeLimit` for 0) · `limitAtOnce` · `limitPerHour`, leaving out what it did not report, and the row is 48 high (the same text is the row's AccessKit description). A node's numbers come from the directory, the self-hosted entry's from its `/v1/meta`; min width fits the longest domain or line. Entries — one per domain among directory nodes not `down` (the first listed serves it), preceded by `server_limits.domain` when
   no node serves it (a self-hosted backend). Default: the user's pick, else the domain of the node
   `config.toml` prefers (`node`, set on Nodes), else the self-hosted entry, else the domain of the node
   with the lowest ping (Nodes §, shared; ties go to the first listed), else the entry serving
   `server_limits.domain`, else the first. A node entry is sent as
   `StartTunnel.backend = node.url`, provisioning there directly (no discovery, so the domain shown is
   the domain issued), and adds `--node {id}` to the equivalent command; the self-hosted entry sends
   `None`. No directory and no domain → a plain `—` label (tooltip `domainUnpublished`).
   Hint row (gap 7, 11.5 line 1, 220ms colour), colour = state (rejected `red`, ok `green`, generated
   `muted`), leading 5×5 dot in the same colour:
   - generated (field blank after trim) → `nameWillBeGenerated`;
   - ok → `willBeClaimedAs` + mono `{normalized}{.domain if known}` + `serverDecidesIfFree`;
   - rejected → reason key: empty→rejectEmpty, too-short→rejectTooShort, too-long→rejectTooLong,
     invalid-characters→rejectInvalidCharacters, leading-or-trailing-hyphen→rejectLeadingOrTrailingHyphen,
     double-hyphen-prefix→rejectDoubleHyphenPrefix, reserved→rejectReserved,
     reserved-prefix→rejectReservedPrefix, other→notAValidName.
   Validation = `nport_contract::subdomain::check_subdomain(input)` (Rust twin of the TS rules: NFKC,
   lowercase, strip `.nport.link` suffixes, length 3–63, DNS label, no `xn--`-style `--` at 3–4,
   reserved list/prefixes). Advisory only.
3. **Options** — label `options`; one card (radius 14, hairline, `card`, shadow card), rows divided by
   hairlines (none after last). Row = button, gap 14, padding 12×15; text column: title 12.5 `text`,
   second line 11 muted (= the unavailable reason if inert, else the description); trailing switch.
   Enabled rows hover `hover-row` + row-spec. Inert rows 45% opacity, tooltip = reason.
   1. `optCopyUrl` / `optCopyUrlBody` — **on by default**, toggles.
   2. `optOpenInspector` — off, inert, reason `optOpenInspectorSoon`.
   3. `optBasicAuth` — off, inert, reason `optBasicAuthSoon`.
   (Mockup order differed; this is the old app's.)
   **Switch**: 38×22 pill, padding 2, field inset shadow; on → `green`, off → `track`; knob 18×18 **white
   in both themes**, switch-knob shadow, slides 16 when on; 260ms (track ease, knob spring).
4. **Error card** (after a failed start): radius 11, hairline, `card`, padding 12, mono 12 `red`,
   content = the error **code** (e.g. `LOCAL_PORT_CLOSED`), not prose. *The port does not keep this:
   `DESKTOP_PORT.md` D18.*
5. **Buttons** row gap 8:
   - **Start tunnel** (`startTunnel`, while starting `starting` "Starting…"): radius 11, vertical green
     gradient, padding 8×16, 14/510 `#FFF`, shadow green; disabled (40%) unless `canStart(form) && !starting`.
   - **Cancel** (`cancel`): radius 11, hairline, `chip`, padding 8×16, 14 `text`; hover fill+spec.

**Right panel** ("mirror"): basis 326, shrinkable, min width 0, left hairline, fill `sidebar`,
padding 26×22, vertical gap 16:
- Eyebrow `equivalentCommand`.
- Code block: radius 11, hairline, `field`, padding 13×15, mono 12.5 line 1.7 `text`, wraps anywhere
  (`break-all`): green `$ ` then `equivalentCommand(form)`.
- `equivalentCommandBody` 12/1.6 muted.
- Hairline rule.
- Eyebrow `connection`; list gap 12 of four steps `stepClaiming`, `stepLocating`, `stepRegistering`,
  `stepEstablished`, driven by `Msg::Starting(StartPhase)` from `Tunnel::start_reporting`: `Claiming`
  (and before any phase arrives) → step 1, `Locating` → 2, `Registering` → 3. Each: gap 11; marker
  17×17 circle with border: **active** → fill green @15%, border `idle` with a green 1.8px arc of
  135° turning once a second (under reduced motion: border `green`, no arc); **done** (before the
  active one) → solid green with a white check; else border `idle`, transparent; label 12/1.35 wrap
  anywhere, active or done `text` else `muted`; 300ms ease. Step 4 is never active: on `Started(Ok)`
  step 3 shows done, step 4 0.45s later, and the screen leaves at 2.2s (at once under reduced motion). The node creates the Cloudflare tunnel and its DNS record inside the claim
  request, so those are not steps of their own — the client cannot see them apart.

**Behaviour**:
- `checkPort(s)`: trim; "" → empty; must parse as an integer with nothing else (`"3000abc"`, `"80.5"`,
  `"abc"` → not-a-number); `<1` or `>65535` → out-of-range (`"0"`, `"65536"`, `"-1"`); else ok.
  `"  8080 "` → 8080.
- `checkRequestedSubdomain(s)`: trimmed "" → generated; else contract check → ok(normalized) /
  rejected(reason). `"MyApp"` → ok `myapp`; `"myapp.nport.link"` → ok `myapp`; `"ab"` → too-short;
  `"-nope"` → leading-or-trailing-hyphen; `"my app"` → invalid-characters; `"www"` → rejected.
- `canStart` = port ok && subdomain state ≠ rejected.
- `equivalentCommand`: `nport {port | "<port>"}` + ` -s {raw trimmed subdomain}` if non-empty
  (raw, **not** normalized: `MyApp` stays `MyApp`) + ` --backend X` / ` --registry Y` only if set
  (the form never sets them). Cases: `nport 3000`; `nport 3000 -s myapp`; `nport <port> -s myapp`;
  `nport 3000 --backend http://localhost:8787`; `nport 3000 -s myapp --registry https://gw.nport.online`.
- Start: set starting, clear error → `start_tunnel(local_port, subdomain = trimmed or None)` (raw) →
  on success, if copy-on-start, copy `summary.url` (failure ignored) → clear `reopening` → screen
  `tunnels`. On error → show code, stay. Finally starting = false.
- Cancel → clear `reopening`, screen `tunnels`.
- Not built, deliberately: mockup's "Relay node" radio group, host forwarding.

### 3.3 Inspector (`views/inspector.tsx`, `lib/exchange-state.ts`, `lib/use-exchanges.ts`)

Layout: vertical, full height.
- **Bar**: space-between, gap 12, padding 12×24, bottom hairline.
  - Filter segmented control (radio group, keyboard arrows): pill, hairline, fill `seg`, padding 2,
    gap 2. Segments `All/API/Errors/Mutations` (keys `filterAll|filterApi|filterErrors|filterMutations`),
    padding 5×13, 11.5/510 line 1, 220ms spring; active `seg-on` + knob shadow + `text`; else `muted`,
    hover `hover-text`. Filter values stay English internally.
  - **Live toggle**: pill, hairline, `chip`, padding 6×13, gap 7, 11.5/510 `text`; hover fill+spec.
    Dot 6×6, **no halo**: live → green pulsing; paused → `muted` static. Label `liveToggle`/`pausedToggle`.
    Live state lives in the shell (persists across screens), default **on**. **Paused drops** incoming
    exchanges (no buffering, no replay on resume).
- If **no exchanges held at all** → empty state centred, padding 24, max width 320, centred text:
  `noTrafficYet` 13 `text`; `noTrafficBody` 12/1.625 muted, 6 above.
- Else body: horizontal, fills remaining height.
  - **List pane**: width **46%**, min width 0, right hairline, vertical scroll.
    - Filtered list empty → `nothingMatches{filter: <localized label>}` 12 muted centred, padding 24×16.
    - Rows (newest first), **virtualized** (egui `ScrollArea::show_rows`, est. row height 34 — rows
      are single-line so uniform). Row = button, gap 10, padding 8×16, bottom hairline, 160ms ease;
      selected → `selected` recipe; else hover `hover-row` + row-spec.
      Columns: method (fixed 48 wide, mono 10.5/590 line 1, colour by method) · path (flex, mono 11.5
      `text`, ellipsis) · status (mono 10.5: null → `failed` in red; ≥500 red; ≥400 orange; else green)
      · duration mono 10.5 muted "{ms} ms".
    - Method colours: GET green, POST blue, PUT orange, DELETE red, PATCH purple, anything else muted.
      Uppercased.
    - **Selection**: stored id; current = filtered.find(id) ?? filtered[0] ?? none. So with nothing
      clicked the newest row is selected, and a filter that hides the selection falls back to the top.
    - **Scroll anchoring** (tested): on a filter change → scroll to 0. When the newest id changes under
      the same filter: let `moved` = index in the filtered list of the previous newest id; inserted
      height = offset of row `moved` (= moved × row height) if moved > 0, else 0 (−1 = burst bigger than
      the ring: leave offset). `anchoredScrollTop(top, h)`: top ≤ 0 → 0 (follow live); else
      `top + max(0, h)`. Must hold even when the ring is full (list length constant).
  - **Detail pane** (if a current row): flex, min width 0, fill `detail`.
    - Header: padding top 16, x 20, vertical gap 13, no bottom border.
      - Row gap 10: method chip (radius 7, `chip`, padding 5×9, mono 11/590, method colour) · path
        mono 12.5 `text` ellipsis · **Replay** (`replay`) inert: pill, border green @45%, fill green @14%,
        padding 6×13, 11.5/510 green, 45% opacity, tooltip `replayDeferred`.
      - Meta row: wrap, gap 4×18, mono 11 **muted, one colour**, exactly five items: status number (or
        `failed` + " {failure}" if any) · "{ms} ms" · formatBytes(response body total) · `—` (tooltip
        `visitorIpUncaptured`) · local time of `at` in the app language.
      - Tabs (tablist): pill, fill `seg` (no border), padding 2; tabs padding 4×10, 11pt 400; active
        `seg-on` + knob + `text`; else muted, hover text. `tabRequest|tabResponse|tabTiming`, default
        Request. Tab state persists while the pane stays open (also across selection changes).
    - Body: vertical scroll, padding 16.
      - Key/value list gap 4, mono 11.5/1.5; row wraps, baseline, gap 14: key (min width 96, basis 130)
        muted; value (basis 150, grows, breaks long words) `text`.
        Request → request headers; Response → response headers; Timing → rows
        [`timingTotal` "{ms} ms", `timingRequestBody` bytes, `timingResponseBody` bytes,
        `timingStarted` local date-time in app language]. No rows → `noHeaders` muted.
      - Body block (Request/Response only, if that body's `total > 0`): margin-top 16, horizontal
        scroll, radius 12, hairline, `field`, field inset, padding 14×16, mono 11.5 line 1.75 `text`.
        Text = pretty-printed JSON (2-space indent) if it parses, else as received (lossy UTF-8). If
        `truncated`: append muted "\n\n" + `bodyTruncated{total: formatBytes(total)}`.
- `formatBytes(n)`: `<1024` → "{n} B"; `<1048576` → "{n/1024 .1f} KB"; else "{n/1048576 .1f} MB".
- `path(url)`: parsed URL path (no query); unparsable → the raw string unchanged (never throw).
  `https://myapp.nport.link/api/users?page=2` → `/api/users`.
- Filters (`matches`): All → true; API → `path(url).starts_with("/api")`; Errors → `failure != null ||
  (status ?? 0) >= 400` (302 is not an error; failure with null status is); Mutations → method
  (case-insensitive) ≠ GET.
- Limits: UI keeps **1000** newest (`KEEP`, prepend then truncate), equal to core
  `inspector::DEFAULT_CAPACITY`. Bodies are previews ≤ `MAX_BODY_PREVIEW` = 32 KiB with true `total`.
- Scope is **global** (all tunnels' exchanges in one list; subtitle doesn't name a tunnel).

### 3.4 History (`views/history.tsx`, `lib/history-state.ts`)

Vertical, gap 22, padding 24. Two sections, each gap 10 with an eyebrow:
1. Eyebrow `pinnedPresets`; a card (padding 16, 12/1.625 muted) with `nothingPinned`. Presets are
   never populated (no way to pin exists; mockup draws 4).
2. Eyebrow `recent`. Empty → same card style with `noTunnelsYet`. Else one card (clips) holding rows:
   gap 16, padding 12×16, bottom hairline **including the last row**, hover `hover-row` + row-spec (160ms):
   - URL without `http(s)://` — flex, mono 12.5 `text`, ellipsis;
   - `:{localPort}` — width 70, mono 11.5 muted;
   - requests — min width 92, no wrap, mono 11.5 muted: `requestsLabel`;
   - when — width 104, 11.5 muted (UI font): `whenLabel`;
   - **Reopen** — text button, padding 4, 11.5/510 `green` → set `reopening = {port: String(localPort),
     subdomain}` and go to `new` (prefill, does not start).
Data: `list_history()` once per open; failure → empty list.

Rules (tested):
- `whenLabel(at, now, running, lang)`: running (subdomain is in the current tunnel rows) → `runningNow`;
  `at ≥ local midnight today` → `today`; `at ≥ midnight − 24h` → `yesterday` (calendar days: 23:00 last
  night is Yesterday at 14:00); else short month + day in the **app** language, no year
  (en "Aug 1", vi "1 thg 8", es "1 ago").
- `requestsLabel(n, lang)`: null → `—`; else `reqs{n}` with n grouped in the app language: en
  "1,204 reqs", vi "1.204 yêu cầu", es "1204 reqs" (Spanish does not group 4 digits), 0 → "0 reqs",
  vi 12 → "12 yêu cầu". Use ICU-style locale formatting (e.g. `icu_decimal`/`num-format` with es rule
  "min grouping 2") — **AMBIGUITY**: replicating `Intl` exactly needs CLDR data.

### 3.5 Nodes (`views/nodes.tsx`, `lib/nodes-state.ts`)

Vertical gap 16, padding 24. Exposes `directory-state` = loading|unreachable|empty|listed for tests.
1. Run-a-node card, first so it is seen first; same frame as the explainer (no shadow, padding 16,
   gap 7): `runNode` 12.5/510 `text`; `runNodeBody` 11.5 muted; a chip button `runNodeGuide` (tag `action:run-node-guide`) opening the site's `/docs/operator` in the window's
   language (`shell::docs_url`). The mockup's "Run your own relay node →" link was withdrawn while no
   self-hosting path existed; `pnpm operator` (PR #57) is that path, so it is back as a card.
2. Stat grid 3 cols gap 12 — card **without shadow** (old class `shadow-spec` resolved to nothing),
   padding 16, gap 6: label 11 muted; value mono 21/590/−.02em or `—`.
   `nodesOnline` = `network.nodesOnline`; `slotsAvailable` = `max(0, maxActiveTunnels − activeTunnels)`;
   `bestLatency` = the lowest ping below, `{n} ms`, or `—` while none has answered.
3. Head row (wrap, gap 12): eyebrow `relayNodes`; 11 muted text = first node's URL without scheme, or
   `—`; right-aligned pill button padding 6×14, 11.5/510 `text`, hairline, `chip`, hover fill+spec:
   `recheckAll` "Re-check all" / while fetching `rechecking` "Checking…" (disabled). Click → refetch.
4. List gap 10:
   - State (`directoryState(directory, unreachable)`): **unreachable checked first** (a failed refresh
     after a success still reports unreachable), then null → loading, empty list → empty, else listed.
   - loading/unreachable/empty → one panel (radius 14, hairline, `card`, padding 16, 11.5 muted, no
     shadow) with `nodesLoading` / `nodesUnreachable` / `nodesNone`.
   - listed → node rows: card radius 14 + shadow card, padding 16×18, wrap, gap 16, hover lift −1px (200ms):
     - status dot 9×9: up green, degraded orange, down red (no halo);
     - name column (flex, basis 210, gap 5): `domain` 13.5/510 `text` (ADR-0111) + if preferred a badge `preferred`
       (radius 5, green @18% fill, padding 3×6, 9/590 uppercase .07em green); URL mono 11 muted ellipsis;
       then the operator's line, as on the tunnel card, if the node has one;
     - column (basis 92, gap 5) `latency`: label 10 muted, value mono 12/510 `{n} ms` or `—`. Each
       fetched list (`ListNodes`, from any screen) pings every node not down once: one timed `GET /v1/health` on a fresh
       connection, so handshakes included; no answer → `—`;
     - capacity column (basis 130, gap 6): row label `capacity` 10 muted + mono `slotsCount{used,cap}`
       or `—`; 5px meter (same as sidebar; known iff both present and cap > 0);
     - button (radius 9, hairline, `chip`, padding 8×15, 12/510 `text`, hover fill+spec; disabled 50%):
       down → `nodeOffline` disabled; preferred → `unpreferNode` "Preferred" (click un-prefers);
       else `preferNode` "Prefer".
5. Explainer card (no shadow, padding 16, gap 7): `howNodesWork` 12.5/510 `text`; `howNodesWorkBody`
   11.5/1.55 muted.
- Fetch on open: `list_nodes()`; success → unreachable=false, directory=it; failure → unreachable=true,
  directory={nodes:[]}.
- Prefer: optimistic local update, then read settings, set `node = id|None`, write whole settings
  (merge, never write only `node`). Failure silent. **AMBIGUITY/DEFECT**: `start_tunnel` passes
  `node: None`, so the preference never reached tunnels in the old app.

### 3.6 Settings (`views/settings.tsx`, `lib/settings-state.ts`)

Before settings load: padding 24, 12 muted `readingSettings` (or the error). Loaded: centred column,
max width 576, gap 24, padding 24. Sections gap 8:

1. **Control plane** — eyebrow label `backend`; input (id `backend`): radius 10, hairline, `field`, field
   inset, padding 10×14, mono 13 line 1.2 `text`, placeholder `https://gw.nport.link` (muted), focus
   ring. Below, 11.5/1.625 muted: if the current text is rejected → red `"{english reason} — {notSaved}"`;
   else `backendHint` with `{file}` = mono `text` `~/.nport/config.toml` and `{cmd}` = mono `nport`
   (placeholders interleaved per translation via `parts`).
   **Save on blur** only if not rejected: value = validated trimmed string, or `None` if blank.
2. **Node directory** — same with key `registry`, id `registry`, hint `registryHint`, same validator.
   (Added beyond the mockup: defect 207.)
3. **Preferences** — eyebrow; one card with three rows. **Launch at login is live** when the backend
   answers `LaunchAtLogin(Some(on))`: full opacity, second line = `prefLaunchAtLoginBody`, no tooltip,
   the switch shows `on` and a click sends `SetLaunchAtLogin(!on)`; the switch moves only when the
   answer arrives. `None` (no installed app, the web demo) leaves it inert like the other two.
   **Inert** rows (whole row 45% opacity, tooltip = reason, gap 14, padding 12×15; title 12.5 `text`; second line 11 muted shows the **reason**, the
   description is screen-reader only; switch off). Rows: `prefLaunchAtLogin`/`arrivesWithMenuBar`;
   `prefKeepMenuBar`/`arrivesWithMenuBar`; `prefNotify`/`arrivesWithNotifications`. The mockup's
   "Anonymous analytics" switch is never drawn, and no line explains its absence: an ADR number is
   not something to show a user (ADR-0015 is why there is no switch).
4. **Support** (eyebrow `support`) — card, clips:
   - Row 1 (wrap, gap 20, padding 18, bottom hairline): text column (flex, basis 260, gap 6):
     `supportTitle` 13.5/590/1.3 `text`; `supportBody` 11.5/1.5 muted. Coffee pill → BMC link: pill,
     `#FFDD00`, ink `#0B0C0A`, padding 8 / right 18 / left 13, gap 9, shadow coffee-pill, hover −1px
     (180ms spring): cup 14×20 + Cookie 22 `coffeeTitle`.
   - Row 2 (wrap, gap 10, padding 14×18): three pills (hairline, `chip`, padding 7×13, gap 7, 12/510
     `text`, hover fill+spec): (a) GitHub mark 14 + `★` star colour + `starOnGithub` + count segment
     (margin-left 2, left hairline, padding-left 9, mono 12/590, en-US grouping or `—`) → repo; (b) npm
     mark 14 + "npm" → `https://www.npmjs.com/package/nport`; (c) `reportIssue` →
     `https://github.com/tuanngocptn/nport/issues`.
   - Row 3 (top hairline, padding 12×18, wrap gap 8×16, 11.5 line 17 muted), **not translated**:
     [Cloudflare mark 16 in `#F6821F`] "Powered by Cloudflare" · "Free forever" · "Created by Nick — Ngoc
     Pham" · "Made with ❤️ in Vietnam", separators `·` at 50% opacity. (The mockup's licence line is removed,
     ADR-0068: never print a licence claim.) Emoji ❤️ needs an emoji-capable font.
5. **Appearance** — eyebrow `theme`; the same segmented control as Language: `themeSystem` /
   `themeLight` / `themeDark` (translated). Active = the saved choice, System when none. Select →
   `SetTheme` and the window's theme changes at once (ADR-0106). No hint, no status line.
6. **Language** — eyebrow `language`; segmented (pill, `seg`, padding 2, no border, fit width) segments
   padding 4×12, 11.5: `English` / `Tiếng Việt` / `Español` (codes en/vi/es; labels never translated).
   Active = `settings.lang ?? "en"` compared **as a raw string**. Select → save `{…settings, lang:code}`
   and switch the whole window's language immediately. Hint `languageHint` with `{cmd}`,`{cmd2}` =
   mono `nport`.
7. Status line (fixed height 16, 11.5 muted): error in red, or `saved` "Saved" for 1400ms after a
   successful write, else empty.
- `save(next)`: set local state, clear error, `write_settings(next)` (whole file) → "Saved"; error →
  show code.
- **checkBackend** (mirrors `Backend::parse` in `core:crates/core/src/api.rs`; shared corpus
  `core:crates/core/tests/fixtures/backends.json`): trim; "" → default; no `://` → no-scheme; scheme
  not `http`/`https` → unsupported-scheme (`ftp://`, `wss://`); authority = up to first `/`; empty →
  no-host (`https://`, `https:///v1`); if starts with `[`: no `]` → bad-address; `]` at index 1 → no-host
  (`http://[]:80`); after `]` empty → ok; not `:` → bad-address (`http://[::1]x`); else port check. Else
  last `:`: none → ok; at 0 → no-host (`http://:8787`); else port must be all digits ≤ 65535 → else
  bad-port (`:port`, `:65536`; `:65535` ok). OK values: `https://gw.nport.link`,
  `http://localhost:8787`, `https://example.test/nport`, `http://[::1]:8787`, `http://[::1]`,
  `https://[2001:db8::1]/nport`.
  Reason text (**English only**, never translated in the old app): no-scheme "Needs a scheme —
  https://gw.nport.link"; unsupported-scheme "Only http:// and https:// work"; no-host "Needs a host
  after the scheme"; bad-port "That port is not a number between 0 and 65535"; bad-address "That IPv6
  address is missing its closing bracket".
  Port suggestion: call `nport_core::api::Api::new(trimmed)` for the verdict (it *is* the parser), keep
  this table only for the reason text.

---

## 4. Backend (was IPC; now direct calls)

There is no WebView. Replace every command with a function on an app-owned service object running on
a tokio runtime; deliver events through a channel the UI drains each frame (`ctx.request_repaint()`
on arrival). **Never block the UI thread on network or tunnel work.**

### 4.1 Commands (`old:src-tauri/src/commands.rs`, `lib.rs`)

| Command | Args | Returns | Does |
|---|---|---|---|
| `health` | — | `"nport-desktop {ver} · ipc ok"` | IPC probe; never called by UI. Drop. |
| `start_tunnel` | `local_port: u16, subdomain: Option<String>, backend: Option<String>, registry: Option<String>` | `TunnelSummary` or `{code}` | See 4.2 |
| `stop_tunnel` | `subdomain` | `()` or `TUNNEL_NOT_FOUND` | remove from registry (release lock first) → `settle` history count → `tunnel.shutdown().await` |
| `list_tunnels` | — | `Vec<TunnelSummary>` sorted by subdomain | |
| `server_limits` | `backend: Option` | `MetaResponse` | `Api::new(effective_backend(arg, saved()))?.meta()`; not cached |
| `network_capacity` | `registry: Option` | `Option<NetworkCapacity>` | `Api::new(resolve_registry(arg, saved()))?.nodes()` → `.network` |
| `list_nodes` | `registry: Option` | `NodeListResponse` | same client → `.nodes()` |
| `needs_onboarding` | — | bool | data dir resolvable **and** `onboarded` absent |
| `finish_onboarding` | — | — | write empty `onboarded`; ignore errors |
| `read_settings` | — | `Config` | `config::path(env)`; missing path or NotFound → `Config::default()`; unreadable/unparsable → `CONFIG_UNREADABLE` |
| `write_settings` | `Config` | `()` | create parent dirs, write `config::to_toml`; failure → `CONFIG_UNWRITABLE` |
| `list_history` | — | `Vec<Session>` | `history::load(data_dir/history.json)`; never errors |

Errors are `{ code: ErrorCode }` — the registry spelling (`LOCAL_PORT_CLOSED`), never prose. The old UI showed
the code; the port shows a sentence above it (`DESKTOP_PORT.md` D18).

Resolution helpers (tested; port verbatim):
- `saved()` = parse config file at `config::path(|k| env::var(k).ok())` (honours `NPORT_HOME`, then
  `HOME`, `USERPROFILE` → `<home>/.nport/config.toml`); any failure → `Config::default()`. Read per call.
- `effective_backend(arg, saved)` = arg ‖ saved.backend ‖ `nport_core::api::DEFAULT_BACKEND`
  (`https://gw.nport.link`).
- `effective_registry(arg, saved)` = arg ‖ saved.registry ‖ **None** (None = no discovery for tunnels).
- `resolve_registry(arg, saved)` = effective_registry ‖ `nport_core::discovery::DEFAULT_REGISTRY`
  (`https://gw.nport.link`) — for the Nodes screen and meter only.
- A saved backend alone does **not** move the directory.
- Test rule: every `Api::new(` must go through one of these resolvers (defects 202, 207).

### 4.2 `start_tunnel` sequence

1. `TunnelConfig { local_port, subdomain (raw), backend: effective_backend, registry:
   effective_registry, nodes_cache: Some(data_dir/"nodes.json") (create dir; None if no data dir),
   node: None, shutdown_grace: 10s }`.
2. `Sink::spawn()` → (sink, name_sender, served counter).
3. `Tunnel::start(config, ClientKind::Desktop, Some(Arc::new(sink))).await` → on error
   `StartError::code()`.
4. Send the claimed name to the sink task. **Synthesize nothing**: `start` returns once every
   connection is up, and the first `tunnel.events()` receiver (step 6) already holds `Provisioned`
   and those `ConnectionUp`s (defect 205).
5. Counters.insert(subdomain, served). History: `upsert(load, Session{url, subdomain, local_port,
   requests: None, at: now_ms})` and save — **written at start**.
6. `events = tunnel.events()`; `registry.insert(tunnel, local_port)` → (summary, id, displaced);
   if displaced → `displaced.shutdown().await`.
7. Spawn the pump; return summary.

Pump: loop `recv`: Ok(event) → emit; if `Stopped` → `registry.remove_if(subdomain, id)` and stop;
`Lagged` → continue; `Closed` → stop. (**DEFECT**: a tunnel that ends on its own never `settle`s its
request count; only explicit stop and quit do.)

### 4.3 State (`state.rs`) — `Registry<T: Described>`

`Mutex<HashMap<subdomain, Entry{inner, local_port, id}>>` + `AtomicU64 next_id` (starts 1). Never hold
the lock across `.await`.
- `insert(t, port)` → (summary, fresh id, displaced Option<T>) — same subdomain replaces.
- `remove_if(sub, id)` removes only when ids match (stale pump can't evict a successor).
- `remove(sub)` → Option; `list()` sorted by subdomain; `drain()` → all.
- `TunnelSummary { url, subdomain, expires_at: i64 (epoch ms), local_port: u16 }` — never a token.
Tests: insert lists; same subdomain returns displaced (len 1, new port); remove_if own id; stale id
can't evict; ids never reused; remove missing → None; list sorted (alpha, mid, zeta); drain empties.

### 4.4 History (`history.rs`)

- File: `<app data dir>/history.json`, pretty JSON array of
  `Session { url, subdomain, localPort: u16, requests: u64|null, at: u64 epoch ms }` (camelCase).
- App data dir (Tauri `app_data_dir` for `link.nport.desktop`): macOS
  `~/Library/Application Support/link.nport.desktop/`, Windows `%APPDATA%\link.nport.desktop\`, Linux
  `$XDG_DATA_HOME/link.nport.desktop/` (`~/.local/share/…`). **Keep this path** so existing history, the
  `onboarded` marker and `nodes.json` carry over.
- Cap **50**, newest first; `upsert` removes same subdomain then inserts at 0 then truncates.
- `set_requests(sub, n)` sets on the matching row only; never resurrects.
- `load`: unreadable/malformed → empty. `save`: best effort, silent.
- `Counters`: Mutex<HashMap<sub, Arc<AtomicU64>>>; `take` returns once then None.
- Tests: newest first; reopen moves row (len unchanged, new `at`); cap 50 drops oldest; count to matching
  row only; unlisted count no-op; missing file empty; counter take once.

### 4.5 Events (`events.rs`)

Old channel `nport://tunnel`, payload `TunnelMessage { subdomain, event }` (the subdomain envelope is
required — connection indices 0..3 repeat per tunnel). `UiEvent` (tag `type`, camelCase):
`provisioned{url, subdomain, expiresAt}` · `connectionUp{index, colo}` · `connectionLost{index}` ·
`connectionRetrying{index, attempt, delayMs}` (Duration→ms saturating) ·
`connectionGaveUp{index, code}` · `shuttingDown{reason: requested|leaseExpired|connectionsExhausted}` ·
`stopped{drained}`. Unknown core variants (non_exhaustive) → dropped, but a test must enumerate every
known variant and fail when core grows one. In the native port, feed `nport_core::event::TunnelEvent`
straight into the §3.1 reducer (keyed by the pump's subdomain); keep the exhaustive-variant test.

### 4.6 Inspector sink (`inspector.rs`)

Implements `nport_core::inspector::Observer`. `record()` runs on the connection task and **must not
block**: increment `served` (before sending), convert, push into an **unbounded** channel. A task waits
for the claimed subdomain (oneshot), then forwards each as `ExchangeMessage{subdomain, exchange}`.
`UiExchange { id, at (epoch ms), durationMs, kind: http|websocket|tcp, method, url, status:
Option<u16>, requestHeaders/responseHeaders: [{name,value}], requestBody/responseBody: {text (lossy
UTF-8), total, truncated}, failure: Option<String> }`; failure = registry code spelling
(`LOCAL_REQUEST_FAILED`) or `"streamEnded"` for `Failure::CutShort`. Tests: camelCase payload; non-UTF-8
body lossy (`[ff fe 'h' 'i']` contains "hi"); truncated keeps real total; failure code spelling.
Native port: the UI can hold `UiExchange`-equivalent structs directly; same fields.

### 4.7 `nport_core` / `nport_contract` APIs used (current working tree)

```rust
// core::tunnel
pub struct Tunnel;  // no public ctor
impl Tunnel {
  pub async fn start(config: TunnelConfig, client: ClientKind, inspector: Option<Arc<dyn Observer>>) -> Result<Self, StartError>;
  pub fn url(&self) -> &str; pub fn subdomain(&self) -> &str; pub fn expires_at(&self) -> i64;
  pub fn events(&self) -> tokio::sync::broadcast::Receiver<TunnelEvent>;
  pub async fn shutdown(self);
}
impl StartError { pub fn code(&self) -> ErrorCode; } // probes local port first → LOCAL_PORT_CLOSED
pub async fn probe_local_port(port: u16) -> std::io::Result<()>;
// core::manager
pub struct TunnelConfig { pub local_port: u16, pub subdomain: Option<String>, pub backend: String,
  pub registry: Option<String>, pub nodes_cache: Option<PathBuf>, pub node: Option<String>,
  pub shutdown_grace: Duration }
pub const DEFAULT_SHUTDOWN_GRACE: Duration = 30s; // desktop used 10s
// core::event  (#[non_exhaustive])
pub enum TunnelEvent { Provisioned{url,subdomain,expires_at:i64,limits:Option<ServerLimits>}, ConnectionUp{index:u8,colo:String},
  ConnectionLost{index}, ConnectionRetrying{index,attempt:u32,delay:Duration},
  ConnectionGaveUp{index,code:ErrorCode}, ShuttingDown{reason:ShutdownReason}, Stopped{drained:bool} }
pub enum ShutdownReason { Requested, LeaseExpired, ConnectionsExhausted } // #[non_exhaustive]
// core::inspector
pub const MAX_BODY_PREVIEW: usize = 32*1024; pub const DEFAULT_CAPACITY: usize = 1000;
pub trait Observer: Send+Sync+'static { fn record(&self, exchange: Exchange); }
pub struct Exchange { pub id: u64, pub at: SystemTime, pub duration: Duration, pub kind: Kind,
  pub method: String, pub url: String, pub request_headers: Vec<(String,String)>,
  pub request_body: BodyPreview, pub status: Option<u16>, pub response_headers: Vec<(String,String)>,
  pub response_body: BodyPreview, pub failure: Option<Failure> }
pub struct BodyPreview { pub bytes: Vec<u8>, pub total: u64 } // fn truncated(&self) -> bool
pub enum Kind { Http, Websocket, Tcp }  pub enum Failure { Code(ErrorCode), CutShort }
// core::api
pub const DEFAULT_BACKEND: &str = "https://gw.nport.link";
impl Api { pub fn new(base: &str) -> Result<Self, ApiError>; pub async fn meta(&self) -> Result<MetaResponse, ApiError>;
  pub async fn nodes(&self) -> Result<NodeListResponse, ApiError>; }
impl ApiError { pub fn code(&self) -> ErrorCode; }
// core::discovery
pub const DEFAULT_REGISTRY: &str = "https://gw.nport.link";
// core::config
#[serde(deny_unknown_fields)] pub struct Config { subdomain, backend, registry, node, lang: Option<String>, port: Option<u16> }
pub fn parse(text: &str) -> Result<Config, ParseError>; pub fn to_toml(&Config) -> String;
pub fn path(env: impl Fn(&str)->Option<String>) -> Option<PathBuf>; // <NPORT_HOME|HOME|USERPROFILE>/.nport/config.toml
// contract
MetaResponse { max_concurrent_per_source: u64, tunnel_duration_ms: u64, domain: Option<String>,
  heartbeat_interval_ms, max_creates_per_hour_per_source, min_client_version, pow_difficulty,
  active_tunnels/max_active_tunnels/max_bytes_per_lease/max_requests_per_lease: Option<u64> }
NodeListResponse { network: Option<NetworkCapacity>, nodes: Vec<Node>, refresh_after_ms: u64 }
NetworkCapacity { active_tunnels, max_active_tunnels, nodes_online: u64 }
Node { id, url, domain, version: String, status: NodeStatus /*Up|Degraded|Down*/,
  active_tunnels/max_active_tunnels: Option<u64>, last_seen_at: u64 }
ClientKind::Desktop; ErrorCode (TunnelNotFound, ConfigUnreadable, ConfigUnwritable, LocalRequestFailed, …)
contract::subdomain::{check_subdomain(&str) -> Result<String, RejectionReason>, RejectionReason::as_str()}
```
UI fields used from `MetaResponse`: `maxConcurrentPerSource`, `tunnelDurationMs`, `domain`.

---

## 5. i18n (`old:src/lib/i18n.ts`)

- Languages `en`, `vi`, `es` (same three as the CLI). English is the source of keys; **a missing key must
  be a compile error** (Rust: an enum `Key` + exhaustive `match` per language, or a `[&str; N]` table
  per language indexed by the enum).
- 174 keys; full table in Appendix A. Interpolation `{name}`; a phrase may be `{one, other}` chosen by
  `vars.count == 1`. Plural keys: `autoCleanup` only (vi forms identical). A placeholder with no
  value is **left visible** (`"1 of {total} slots remaining"`).
- `parts(lang, key, nodes)`: splits a rendered phrase on `{name}` and interleaves caller-supplied
  widgets (used for `backendHint` {file,cmd}, `languageHint` {cmd,cmd2}); unknown names stay literal.
- `parseLang(tag)`: take everything before the first `.` or `@`, then before the first `-` or `_`,
  trim, lowercase; exact match en|vi|es else **None**. Shared corpus
  `core:crates/cli/tests/fixtures/lang-tags.json` (21 cases: `vi_VN.UTF-8`→vi, `en_GB.UTF-8@euro`→en,
  `es_ES@euro`→es, `EN`→en, `Vi-vn`→vi, `"  VI  "`→vi, `de`/`fr-FR`/`""`/`"   "`/`eng`/`e`/`envy`/
  `.vi`/`-vi` → None, `vi.es`→vi). The CLI's `Lang::parse` in `crates/cli/src/i18n.rs` implements it (the
  desktop cannot depend on the CLI crate — copy or move to a shared crate, and test against the corpus).
- **Desktop resolution**: config `lang` → parseLang → else `en`. No env/OS fallback in the old app
  (the CLI's chain is `--lang` → `NPORT_LANG` → config → `LC_ALL`/`LC_MESSAGES`/`LANG` → en).
  **AMBIGUITY** whether the native app should adopt the CLI chain.
- Number/date formatting always uses the **app** language (not OS): History dates/counts, Requests
  today, inspector times. Exception: star counts always en-US grouping.
- Catalogue tests to keep: vi/es entries equal to English only for the allow-lists
  (vi: navTunnels, titleTunnels, filterApi, targetLoopback; es: navInspector, titleInspector, filterApi,
  timingTotal, backend, targetLoopback, reqs); `networkCapacity` label must not contain availability
  words (en available/remaining/free/left; vi còn/trống/khả dụng; es disponible(s)/restante(s)/libre(s));
  es `slotsRemaining` does contain "disponibles"; every key is used by some UI code.
- Untranslated by design: Settings attribution row, language names, `npm`, backend rejection reasons
  (English only — **AMBIGUITY**: probably should be translated), the config path subtitle.

---

## 6. Tests to re-implement

### 6.1 Unit (pure logic) — port as Rust `#[test]`s
All rules in §3.1 (tunnel reducer), §3.2 (checkPort, subdomain hint, equivalentCommand, canStart),
§3.3 (KEEP ring prepend+truncate: 1049 adds → len 1000, first id 1049; filters; path; requestsToday
uses local midnight; median odd 30 / even 25 / empty None; anchoredScrollTop (400,68)→468, (0,68)→0,
(5000,34)→5034, (400,0)→400, (−20,68)→0), §3.4 (whenLabel, requestsLabel), §3.5 (directoryState:
(EMPTY,true)→unreachable, (EMPTY,false)→empty, (None,false)→loading, (LISTED,true)→unreachable,
(LISTED,false)→listed; three distinct empty messages; listed → none), §3.6 (checkBackend + corpus
`backends.json`), §2.4 (formatStars 752/"1,204"/"1,204,567"/"0"; starsFromResponse rejects null,
string, "752", −1, 7.5, NaN, missing; cache fresh/stale/boundary-is-stale/clock-backwards-fresh/
malformed→None), toolbar subtitle cases (§2.4, incl. every language has two non-empty clauses and no
`{`/`}`), theme (fallback dark, follows changes), §4.3–4.6 Rust tests, i18n (§5). Also: the window
config must not be transparent.

### 6.2 E2E in the real window → `egui_kittest`
Give widgets stable accesskit labels/ids equivalent to the old `data-*` hooks: nav rows
`screen:<id>`, counts `nav-count:<id>`, onboarding `onboarding:overlay` / `onboarding:skip`, Start
`action:start-tunnel`, Stop `action:stop-<subdomain>`, Nodes container state `directory-state:<kind>`,
field ids `port`, `subdomain`, `backend`, `registry`. Run with a temp `NPORT_HOME` and temp data dir.

**smoke.e2e.ts** (CI gate; provisions nothing):
1. Launch; the `tunnels` nav row is displayed (≤60s).
2. If the onboarding overlay exists: click Skip; overlay disappears. (Absent is a legitimate state — log it.)
3. For each of tunnels, inspector, nodes, history, settings: click its nav row; window text length
   (whitespace-collapsed) > **200** chars within 30s.
4. Click the button labelled "New Tunnel"; text > 200 chars.
5. The New Tunnel button contains exactly **one** drawn icon and its text does not contain U+FF0B.
6. Counts exist and are non-empty for tunnels, inspector, nodes; absent for history, settings.
7. Settings renders (> 200 chars) — proves `read_settings` works.

**tunnels.e2e.ts** (opt-in; claims real leases):
- Setup: dismiss onboarding. Three local HTTP origins on `127.0.0.1:<ephemeral>` each answering 200
  `text/plain` body `"nport desktop e2e {run}-{i}\n"` (`run` = base36 unix seconds).
- T1: read backend from `~/.nport/config.toml` (`backend = "…"`, default `https://gw.nport.link`);
  GET `{backend}/v1/meta` with header `user-agent: nport/<crates/core version>`; assert
  `maxConcurrentPerSource == 3`.
- T2–T4 (one test each): click New Tunnel; set `port` to origin port; set `subdomain` to
  `e2e-{run}-{i}`; wait for Start to be enabled; click; wait ≤60s until window text matches
  `https://{sub}\.[a-z0-9.-]+`; record URL.
- T5: exactly 3 started, 3 distinct URLs, each (without `https://`) visible in the window.
- T6: for each URL, GET up to 20 times, 3s apart (UA header) until 200 and body == its origin's body.
- Teardown: for each subdomain click `stop-<sub>` and **wait until it disappears** (≤30s; best effort);
  close origins.
- Environment: whatever `~/.nport/config.toml` points at — the recorded passing run (2026-08-18, 6
  passing) was **staging**. Local stack (`pnpm dev` in the working tree): gateway **:8787** (point
  `backend`/`registry` here; node and registry run in the same process, ADR-0083), inspector 9227;
  `apps/node/.dev.vars` (from `.dev.vars.example`) sets `FAKE_CLOUDFLARE="1"` (in-memory Cloudflare,
  provisioning succeeds with no credentials), `CF_DOMAIN="nport.test"`, `MIN_CLIENT_VERSION="3.0.0-dev"`.
  Against the fake, T1–T5 can pass but **T6 cannot**: the real Cloudflare edge refuses the fake token
  (`EDGE_REGISTRATION_REFUSED` → retries → gives up). Carrying traffic needs a real scoped token in
  `.dev.vars` or staging. Set `NPORT_HOME` to isolate the config instead of editing the real one.

**staging.e2e.ts** (opt-in; reads, never writes, config):
1. Open Settings: fields `backend` and `registry` displayed; if config has `registry`, field equals it;
   if config has `backend`, field equals it (else log default).
2. Fetch `{registry or https://gw.nport.link}/v1/nodes` (UA header), classify: not-JSON/fetch error,
   empty, or nodes. Open Nodes and wait until directory state ≠ loading (≤30s). nodes → each node
   hostname present; not-JSON → text contains "The node directory did not answer" and not "No nodes are
   listed right now"; empty → the reverse.
3. Sidebar contains "Network capacity"; if registry `network.maxActiveTunnels` is 0/absent → sidebar
   contains `—`; else matches `\d+\s*of\s*\d+`.

**shots-{dark,light}.e2e.ts** (on demand): force theme; wait 900ms; if onboarding is up, photograph it
once (dark only) as `<platform>-onboarding.png`, then skip; for each nav screen click, wait for >200
chars, wait 500ms, save `<platform>-<screen>-<theme>.png`; same for New Tunnel (`new-tunnel`).
kittest: use snapshot tests per screen × theme (× language).

### 6.3 Chromium harness scripts → kittest/fixture tests
- **stub.mjs** fixtures (use as the fake backend for snapshot tests): `server_limits` =
  `{maxConcurrentPerSource:3, tunnelDurationMs:14_400_000, domain:"nport.link"}`; `network_capacity` =
  `{nodesOnline:2, activeTunnels:47, maxActiveTunnels:380}`; `list_nodes` = nodes hk1 (up, apac,
  41/190, `https://gw.nport.link`, domain nport.link, v3.0.0), fra1 (degraded, eu, 6/190,
  `https://api.fra.nport.link`), syd1 (down, apac, no counts, v2.9.0, `https://api.syd.nport.link`),
  same network, refreshAfterMs 300000; `needs_onboarding` from a flag; `__seed` brings each tunnel to 4
  connections (colo `fra05`) then fires exchanges in order.
- **screens.mjs**: 1200×756 @2x, dark; tunnels northloop (:3000, expires now+3.2h) and webhooks-dev
  (:5173, now+1.1h); exchanges id 9 POST `/api/webhooks/stripe` 200 38ms (JSON bodies 48/17 B,
  headers content-type, stripe-signature / content-type, x-powered-by), 8 GET `/api/users?page=2` 200
  12ms resp 1204 B, 7 DELETE `/api/sessions/abc` 500 512ms, 6 GET `/assets/app.css` 304 3ms; settings
  `{backend:"https://gw.nport.link", lang:"en"}`; history northloop (null reqs, now−2s), webhooks-dev
  (null, now−9s), ui-lab (1204, now−26h), admin-preview :8000 (63, now−11d), demo-acme :3000 (2881,
  −14d), user-4471 :8080 (12, −15d). Shots: all six screens, then vi and es (selected via Settings
  segmented control) of settings, tunnels, inspector, history; light pass; focus-ring shot.
- **inspector-scroll.mjs** (1000 exchanges id 1..1000, method cycles GET/POST/PUT/DELETE/PATCH by
  id%5, `/api/items/{id}`, status 500 when id%7==0, duration 10+id%90): exactly one list; rendered
  rows < 60; after scrolling to bottom the last row path is `/api/items/1` and rows < 60; at scroll 5000
  pushing one row → the row under a fixed point moves **0px**; a burst of 5 → 0px; at scroll 0 pushing
  one → offset stays 0 and top row is `/api/items/4001`.
- **check-tokens.mjs** (computed-style assertions; translate to geometry/colour assertions in kittest
  where measurable): sidebar 224 wide; toolbar 52 tall; window/toolbar carry blur recipes (N/A);
  dashed slot radius 16; meter track 5px, radius 3, one continuous fill, labelled "Network capacity",
  green gradient; in both themes the New Tunnel and Start buttons have a gradient and pure-white ink;
  sidebar coffee card is `#FFDD00` with `#0B0C0A` ink; star pill hover fill/spec; title weight 590,
  live count 500, History eyebrows 590; Settings carries "Powered by Cloudflare", "Created by Nick —
  Ngoc Pham", "Made with ❤️ in Vietnam" (and no licence line); segmented track and segments are
  capsules; switch knob 18×18; field radius 10; capsule hover 180ms plain ease; segment 220ms; switch
  260ms; card carries the specular edge; field carries the inset; inspector meta row has 5 facts,
  11px, one colour; selected nav row is green glass with spec+ring; switch knob white in both themes;
  on-track green; lease rail 3px on grey track with gradient; Settings has ≥3 uppercase eyebrows at
  .07em and 590; subdomain input borderless, divided from the suffix, suffix shows the node's domain,
  15px; the window does not scroll as a document and the toolbar stays at y=0 after a language radio
  takes focus; no focusable control outside the window; Tab reaches >1 distinct control; every screen
  in en/vi/es fits without horizontal overflow and history/inspector rows are one height in each
  language; surfaces carry the 350ms theme transition; reduced motion collapses it.
- **check-bundle.mjs**: every referenced asset exists in the production bundle (defect 154: Cookie
  404'd). Native equivalent: assets via `include_bytes!` fail at compile time — no runtime test needed;
  add one test that the Cookie font loads into egui.
- **mockup-screens.mjs**: photographs the mockup for side-by-side comparison; reference only.
- `design.test.ts`: every mockup string is either rendered or listed as owed with a reason (groups:
  ADR-0068's licence line; scaffolding; demo data; UI-5 tray/sheet strings; UI-8 nodes explainer +
  link; the "Relay node" picker; UI-7 old onboarding copy; DEC-3 supporter account; ADR-0015 analytics;
  SITE-8 doc title, old hint, `~/.nport/config.json`, "Warn 10 minutes…"; DEC-4 sponsored card; "Up to
  date"). Optional to port.

---

## 7. Rules and gotchas that still apply

1. **No telemetry, no analytics, nothing leaves the machine** except: tunnel traffic itself, control-plane
   / registry calls through `nport_core`, and the anonymous GitHub stars GET (ADR-0062). Captured
   traffic is never sent anywhere (ADR-0015). No analytics switch, ever.
2. **Never render a tunnel token or `ownerToken`** — neither is reachable through `Tunnel`'s API; keep it so.
3. **All tunnel logic lives in `crates/core`**; the app is a view over `TunnelEvent`s plus a few calls.
   Core is headless (no prints/exits); the app is linked in-process, so a core panic kills the app.
4. **The UI never talks to the API directly**; everything goes through `nport_core::api::Api`.
5. **Settings file is shared with the CLI** (`~/.nport/config.toml`, `deny_unknown_fields`): write the
   whole `Config`, merge before writing, never invent keys. App-only state (history, onboarding marker,
   node cache, stars cache) goes in the app data dir, not the config.
6. **Server is authoritative for time**: display `expiresAt`, never enforce it client-side.
7. **Quitting must release leases** (drain all tunnels on exit).
8. **Inspector must stay bounded** (1000 in UI, bodies previewed ≤32 KiB) and the sink must never
   block the connection task.
9. **Long-running work off the UI thread**, pushed as events; do not poll.
10. **Capacity**: two different numbers — your slots (`maxConcurrentPerSource`, "1 of 3 slots
    remaining") and the network's (`network.*`, sidebar meter, Nodes). Never label one as the other.
11. **Copy rules**: never explain the 3-slot cap with "free"; "relay node"/"control plane"; counts as
    "N of M slots remaining"; never print a licence line (ADR-0068).
12. **Unknown is `—`, never 0**, for every server-derived or unmeasured number (stars, capacity, nodes
    online, requests today when 0, latency, update status, visitor IP, history reqs when null).
13. **Inert-not-deleted**: a drawn control whose backend does not exist is drawn, disabled/45% opacity,
    with the reason as tooltip (host field, two chips, two options, three preferences, Replay).
14. **Do not rely on font glyphs for primary affordances** (defect 211, U+FF0B on Linux).
15. **Window stays opaque** on every platform (ADR-0050); Linux will never get vibrancy.
16. Text-holding flex children need min-width 0 / ellipsis; meta rows wrap as whole items; scroll
    regions need bounded ancestors — in egui: give truncating labels `.truncate()` and size columns explicitly.
17. Signing/notarisation required for release; auto-update must be tested from the previous version
    (no updater exists yet — "Up to date" is not shown).

---

## 8. Assets to copy (all at `nport/main`)

| Path | What | Notes |
|---|---|---|
| `apps/desktop/src/assets/nport-logo-dark.png` | white mark, for **dark** theme | 747×747 PNG, 10,512 B (identical to `docs/mockup/assets/…`) |
| `apps/desktop/src/assets/nport-logo-light.png` | black mark, for **light** theme | 747×747 PNG, 10,512 B |
| `apps/desktop/src/assets/buy-me-a-coffee.png` | coffee cup glyph | 33×48 PNG, drawn at 14×20 |
| `packages/design-tokens/fonts/cookie-400-latin.woff2` + `OFL.txt` + `README.md` | Cookie font | convert to TTF for egui (§1.9) |
| `apps/desktop/src-tauri/icons/` | app icons | `32x32.png`, `64x64.png`, `128x128.png`, `128x128@2x.png` (256), `icon.png` (512), `icon.icns`, `icon.ico`, `Square{30,44,71,89,107,142,150,284,310}x…Logo.png`, `StoreLogo.png` (Windows Store). Bundle used 32, 128, 128@2x, icns, ico. Window icon: `icon.png`. |

Inline marks (paint as vector shapes, `currentColor`; paths verbatim from `old:src/components/marks.tsx`):
- GitHub (viewBox 0 0 16 16, 12 in toolbar, 14 in Settings): the standard octocat path
  `M8 0C3.58 0 0 3.58 0 8c0 3.54 2.29 6.53 5.47 7.59.4.07.55-.17.55-.38 0-.19-.01-.82-.01-1.49-2.01.37-2.53-.49-2.69-.94-.09-.23-.48-.94-.82-1.13-.28-.15-.68-.52-.01-.53.63-.01 1.08.58 1.23.82.72 1.21 1.87.87 2.33.66.07-.52.28-.87.51-1.07-1.78-.2-3.64-.89-3.64-3.95 0-.87.31-1.59.82-2.15-.08-.2-.36-1.02.08-2.12 0 0 .67-.21 2.2.82.64-.18 1.32-.27 2-.27s1.36.09 2 .27c1.53-1.04 2.2-.82 2.2-.82.44 1.1.16 1.92.08 2.12.51.56.82 1.27.82 2.15 0 3.07-1.87 3.75-3.65 3.95.29.25.54.73.54 1.48 0 1.07-.01 1.93-.01 2.2 0 .21.15.46.55.38A8.01 8.01 0 0 0 16 8c0-4.42-3.58-8-8-8Z`
- npm (viewBox 0 0 27.23 27.23, 14): `M0 0v27.23h27.23V0H0zm21.78 21.78h-2.72V8.16h-5.45v13.62H5.45V5.45h16.33v16.33z`
- Cloudflare (viewBox 0 0 256 116, 16, fill `#F6821F`): `M202.36 49.31c-.86 0-1.72.02-2.57.07C198.24 21.7 175.36 0 147.4 0c-22.9 0-42.5 14.55-49.94 34.9a28.1 28.1 0 0 0-17.5-6.06c-15.2 0-27.6 12-28.3 27.03A34.3 34.3 0 0 0 0 89.05c0 3.2.44 6.3 1.26 9.24.3 1.08 1.3 1.82 2.42 1.82h195.4c.13 0 .25 0 .38-.02 16-1.36 28.54-14.9 28.54-31.24 0-11.06-5.74-20.78-14.4-26.36a31.9 31.9 0 0 0-11.24-3.18Zm38.8 12.34a29 29 0 0 0-3.32.2c-.55.06-1 .45-1.2.98l-3.13 10.82c-1.34 4.65-.85 8.94 1.4 12.1 2.07 2.94 5.5 4.66 9.66 4.86l11.6.7c.34.02.65.19.84.46.2.28.24.63.14.95a3.7 3.7 0 0 1-3.2 2.57l-12.05.7c-6.55.3-13.6 5.6-16.07 12.05l-.87 2.27c-.17.45.15.9.63.9h41.45a2.2 2.2 0 0 0 2.12-1.6 30.6 30.6 0 0 0 1.15-8.3c0-16.9-13.7-30.6-30.6-30.6h-.05Z`
- Plus (15×15): §2.3.
Use `resvg`/`usvg` to rasterize, or egui `Shape::Path` with tessellated beziers.

External links (open in the default browser): `https://buymeacoffee.com/tuanngocptn`,
`https://github.com/tuanngocptn/nport`, `https://github.com/tuanngocptn/nport/issues`,
`https://www.npmjs.com/package/nport`, each tunnel URL.

---

## 9. Ambiguities and known defects (decide or preserve deliberately)

1. **No tray / close sheet in the old app** (§2.7). Closing quits and drains. The mockup's tray, sheet,
   "Keep in menu bar" and the three inert Preferences are owed by UI-5; their strings are not in i18n.
2. **Fonts** (§1.4): system SF Pro vs bundled Geist; 510/590 weights; glyph coverage for `◉ ◫ ⬡ ◷ ⚙ ★ ❤️ —`.
3. **Countdown refresh**: old card only updated on re-render (§3.1). Recommend a 1s/60s repaint.
4. **Tunnels error banner showed `[object Object]`** for a `{code}` error from `stop_tunnel`/`list_tunnels`
   (`String(cause)`), and Settings' load error the same. New Tunnel and Settings saves showed the code
   properly. Recommend: always show the code.
5. **`reopening` prefill not cleared on navigation**: only Start/Cancel clear it, so leaving New Tunnel via
   the sidebar and coming back via "New Tunnel" re-prefills.
6. **Preferred node is never used**: Nodes writes `node` to config but `start_tunnel` passes `node: None`.
7. **Self-ended tunnels don't record request counts** (pump never settles; only stop/quit do).
8. **Settings language save can persist an invalid backend**: typing an invalid URL (not saved on blur)
   then choosing a language writes the whole settings object including the raw invalid text.
   Native: only write validated values.
9. **Language segment highlight uses raw string compare** (`settings.lang ?? "en"`): a config with
   `vi-VN` highlights nothing though the window is Vietnamese. Compare `parseLang(...)`.
10. **Backend rejection reasons are English-only**; probably should join the catalogue.
11. **Degraded tunnel dot is `yellow` (#FFDD00) with an orange halo**; DESIGN.md says degraded is orange.
    Old app: yellow — preserve unless redesigned.
12. **Nodes stat cards, empty panel and explainer have no shadow** (old class `shadow-spec` didn't exist);
    the equivalent-command block had no inset (`shadow-inset` didn't exist); onboarding
    `backdrop-blur-sheet` did nothing. Preserve the rendered result or fix deliberately.
13. **Dashed slot border is 0.5pt** in the app vs 1px in the mockup — app wins.
14. **Requests today shows `—` for a genuine 0** (implementation), though comments claim zero is real.
15. **Inspector "empty" checks all exchanges**, not the filtered list (filtered-empty has its own message).
16. **E2E comment says Start is gated on a port probe**; it is not — the probe happens inside
    `Tunnel::start` and surfaces as `LOCAL_PORT_CLOSED`.
17. **Language resolution**: the config, else the OS locale, else English (ADR-0103). No `NPORT_LANG`.
18. **Locale formatting**: reproduce `Intl` output for en/vi/es (dates "Aug 1"/"1 thg 8"/"1 ago";
    grouping incl. es min-grouping) — needs CLDR-backed formatting or hand tables.
19. **Stars cache location**: was WebView localStorage; must move to a file (app data dir) — the old
    cache won't migrate.
20. Inspector scope is global; per-tunnel scope (mockup subtitle names a tunnel) is undecided (DESIGN §12).

---

## Appendix A — i18n catalogue (en / vi / es), verbatim from `old:apps/desktop/src/lib/i18n.ts`

Placeholders in `{braces}`. Plural entries show `one:`/`other:`. Order = source order.

| key | en | vi | es |
|---|---|---|---|
| `navTunnels` | Tunnels | Tunnel | Túneles |
| `navInspector` | Inspector | Giám sát | Inspector |
| `navNodes` | Nodes | Node | Nodos |
| `navHistory` | History | Lịch sử | Historial |
| `navSettings` | Settings | Cài đặt | Ajustes |
| `newTunnel` | New Tunnel | Tunnel mới | Nuevo túnel |
| `coffeeTitle` | Buy me a coffee | Mời tôi ly cà phê | Invítame un café |
| `coffeeBody` | NPort is free. Your support pays for the servers that keep it running. | NPort miễn phí. Ủng hộ của bạn trả tiền máy chủ để nó tiếp tục chạy. | NPort es gratis. Tu apoyo paga los servidores que lo mantienen en marcha. |
| `coffeeCta` | Support the project → | Ủng hộ dự án → | Apoyar el proyecto → |
| `networkCapacity` | Network capacity | Dung lượng mạng lưới | Capacidad de la red |
| `networkNote` | Across every relay node that is online. | Trên tất cả relay node đang hoạt động. | En todos los nodos de relay en línea. |
| `titleNodes` | Nodes | Node | Nodos |
| `subtitleNodes` | Registered with the control plane · presumed gone when they go silent | Đã đăng ký với control plane · coi như đã mất khi ngừng liên lạc | Registrados en el plano de control · se dan por perdidos si dejan de responder |
| `nodesOnline` | Nodes online | Node đang hoạt động | Nodos en línea |
| `slotsAvailable` | Slots available | Chỗ còn trống | Cupos libres |
| `bestLatency` | Best latency | Độ trễ tốt nhất | Mejor latencia |
| `relayNodes` | Relay nodes | Các relay node | Nodos de relay |
| `recheckAll` | Re-check all | Kiểm tra lại | Volver a comprobar |
| `rechecking` | Checking… | Đang kiểm tra… | Comprobando… |
| `nodesLoading` | Asking the control plane… | Đang hỏi control plane… | Consultando el plano de control… |
| `nodesNone` | No nodes are listed right now. Tunnels still work — the control plane routes them. | Hiện chưa có node nào được liệt kê. Tunnel vẫn hoạt động — control plane sẽ định tuyến. | Ahora mismo no hay nodos en la lista. Los túneles siguen funcionando — el plano de control los enruta. |
| `nodesUnreachable` | The node directory did not answer. Check its address in Settings — tunnels still work either way. | Danh bạ node không phản hồi. Hãy kiểm tra địa chỉ trong Cài đặt — tunnel vẫn hoạt động bình thường. | El directorio de nodos no respondió. Comprueba su dirección en Ajustes — los túneles siguen funcionando. |
| `latency` | Latency | Độ trễ | Latencia |
| `capacity` | Capacity | Sức chứa | Capacidad |
| `onboardHeadline` | Free forever. No account. | Miễn phí mãi mãi. Không cần tài khoản. | Gratis para siempre. Sin cuenta. |
| `onboardBody` | NPort runs on Cloudflare's edge. Nothing to sign up for, nothing to pay for — start a tunnel and share the URL. | NPort chạy trên hạ tầng biên của Cloudflare. Không phải đăng ký, không phải trả phí — tạo một tunnel và chia sẻ đường dẫn. | NPort funciona sobre la red de Cloudflare. Nada que registrar, nada que pagar — crea un túnel y comparte la URL. |
| `onboardCard` | Start a tunnel | Tạo tunnel | Crear un túnel |
| `onboardCardNote` | Free, no account, no signup. | Miễn phí, không tài khoản, không đăng ký. | Gratis, sin cuenta, sin registro. |
| `onboardSkip` | Skip for now | Bỏ qua | Ahora no |
| `preferNode` | Prefer | Ưu tiên | Preferir |
| `unpreferNode` | Preferred | Đang ưu tiên | Preferido |
| `nodeOffline` | Offline | Ngoại tuyến | Sin conexión |
| `preferred` | Preferred | Đang ưu tiên | Preferido |
| `howNodesWork` | How node selection works | Cách chọn node | Cómo se elige un nodo |
| `howNodesWorkBody` | Each relay node is an independent Cloudflare account with its own capacity. The control plane keeps the directory and decides which node carries a tunnel, so there is nothing to pick and nothing to measure here. | Mỗi relay node là một tài khoản Cloudflare độc lập với dung lượng riêng. Control plane giữ danh bạ và quyết định node nào tải tunnel, nên ở đây không có gì để chọn và không có gì để đo. | Cada nodo de relay es una cuenta de Cloudflare independiente con su propia capacidad. El plano de control mantiene el directorio y decide qué nodo lleva cada túnel, así que aquí no hay nada que elegir ni nada que medir. |
| `version` | Version | Phiên bản | Versión |
| `live` | live | đang chạy | activos |
| `titleTunnels` | Tunnels | Tunnel | Túneles |
| `titleNew` | New Tunnel | Tunnel mới | Nuevo túnel |
| `titleInspector` | Inspector | Giám sát | Inspector |
| `titleHistory` | History | Lịch sử | Historial |
| `titleSettings` | Settings | Cài đặt | Ajustes |
| `subtitlePooled` | Pooled across relay nodes | Gộp chung trên các relay node | Repartido entre nodos de relevo |
| `subtitleTunnelsUnknown` | the server closes each tunnel when its lease ends | máy chủ đóng mỗi tunnel khi hết hạn | el servidor cierra cada túnel cuando termina su plazo |
| `subtitleNew` | Port, name, go | Cổng, tên, chạy | Puerto, nombre, listo |
| `subtitleInspector` | Live traffic through your tunnels | Lưu lượng đang chạy qua tunnel của bạn | Tráfico en vivo por tus túneles |
| `subtitleHistory` | Reopen a tunnel with the same settings | Mở lại một tunnel với cùng thiết lập | Reabre un túnel con los mismos ajustes |
| `autoCleanup` | one: auto-cleanup after {hours} hour<br>other: auto-cleanup after {hours} hours | one: tự động đóng sau {hours} giờ<br>other: tự động đóng sau {hours} giờ | one: cierre automático tras {hours} hora<br>other: cierre automático tras {hours} horas |
| `startFirstTunnel` | Start your first tunnel | Tạo tunnel đầu tiên | Crea tu primer túnel |
| `startAnotherTunnel` | Start another tunnel | Tạo thêm tunnel | Crear otro túnel |
| `slotsRemaining` | {free} of {total} slots remaining | Còn {free} trên {total} lượt | {free} de {total} túneles disponibles |
| `portNameGo` | port, name, go | Cổng, tên, chạy | Puerto, nombre, listo |
| `requestsToday` | Requests today | Yêu cầu hôm nay | Peticiones hoy |
| `requestsTodayHint` | Captured through this app's tunnels since midnight | Ghi nhận qua tunnel của ứng dụng này từ nửa đêm | Capturadas por los túneles de esta app desde medianoche |
| `medianLatency` | Median latency | Độ trễ trung vị | Latencia mediana |
| `medianLatencyHint` | The typical round trip, including your server's own time | Thời gian đi và về điển hình, tính cả thời gian máy chủ của bạn | El viaje de ida y vuelta típico, incluido el tiempo de tu servidor |
| `edgeRegion` | Edge region | Khu vực edge | Región del edge |
| `edgeRegionHint` | The Cloudflare colo your connections landed on | Điểm Cloudflare mà kết nối của bạn đi vào | El centro de Cloudflare donde entraron tus conexiones |
| `statusStarting` | starting | đang khởi động | arrancando |
| `statusLive` | live | đang chạy | activo |
| `statusDegraded` | degraded | chập chờn | inestable |
| `statusStopping` | stopping | đang dừng | deteniéndose |
| `copy` | Copy | Sao chép | Copiar |
| `copied` | Copied | Đã sao chép | Copiado |
| `selectIt` | Select it | Hãy bôi đen | Selecciónalo |
| `edgeLocation` | Edge location | Vị trí edge | Ubicación del edge |
| `connections` | {up} of {total} connections | {up} trên {total} kết nối | {up} de {total} conexiones |
| `inspect` | Inspect | Xem | Inspeccionar |
| `stop` | Stop | Dừng | Detener |
| `stopping` | Stopping… | Đang dừng… | Deteniendo… |
| `timeLeft` | {time} left | còn {time} | quedan {time} |
| `expired` | expired | đã hết hạn | expirado |
| `slotsCount` | {used} of {total} | {used} trên {total} | {used} de {total} |
| `pinnedPresets` | Pinned presets | Mẫu đã ghim | Ajustes fijados |
| `recent` | Recent | Gần đây | Reciente |
| `nothingPinned` | Nothing pinned yet. Pinning is not built — when it is, the tunnels you start often will sit here, one click from running again. | Chưa ghim mẫu nào. Tính năng ghim chưa được làm — khi có, những tunnel bạn hay dùng sẽ nằm ở đây, chỉ một cú nhấp là chạy lại. | Nada fijado todavía. Fijar aún no existe — cuando exista, los túneles que abres a menudo estarán aquí, a un clic de volver a arrancar. |
| `noTunnelsYet` | No tunnels yet. Every one you start is listed here, ready to reopen with the same settings. | Chưa có tunnel nào. Mỗi tunnel bạn tạo sẽ được liệt kê ở đây, sẵn sàng mở lại với cùng thiết lập. | Aún no hay túneles. Cada uno que abras aparecerá aquí, listo para reabrirse con los mismos ajustes. |
| `reopen` | Reopen | Mở lại | Reabrir |
| `runningNow` | Running now | Đang chạy | En marcha |
| `today` | Today | Hôm nay | Hoy |
| `yesterday` | Yesterday | Hôm qua | Ayer |
| `reqs` | {n} reqs | {n} yêu cầu | {n} reqs |
| `filterAll` | All | Tất cả | Todo |
| `filterApi` | API | API | API |
| `filterErrors` | Errors | Lỗi | Errores |
| `filterMutations` | Mutations | Thay đổi | Mutaciones |
| `liveToggle` | Live | Trực tiếp | En vivo |
| `pausedToggle` | Paused | Tạm dừng | En pausa |
| `nothingMatches` | Nothing matches {filter}. | Không có gì khớp với {filter}. | Nada coincide con {filter}. |
| `noTrafficYet` | No traffic captured yet. | Chưa ghi nhận lưu lượng nào. | Aún no se ha capturado tráfico. |
| `noTrafficBody` | Every request through a running tunnel appears here — method, path, status and timing, with headers and bodies beside them. | Mọi yêu cầu đi qua tunnel đang chạy sẽ hiện ở đây — phương thức, đường dẫn, trạng thái và thời gian, kèm nội dung và header. | Cada petición que pase por un túnel activo aparecerá aquí — método, ruta, estado y tiempos, con el cuerpo y las cabeceras al lado. |
| `failed` | failed | thất bại | falló |
| `tabRequest` | Request | Yêu cầu | Petición |
| `tabResponse` | Response | Phản hồi | Respuesta |
| `tabTiming` | Timing | Thời gian | Tiempos |
| `replay` | Replay | Gửi lại | Reenviar |
| `visitorIpUncaptured` | The visitor's address is not captured yet | Địa chỉ của khách truy cập chưa được ghi lại | La dirección del visitante aún no se registra |
| `replayDeferred` | Deferred | Đã hoãn | Aplazado |
| `noHeaders` | No headers. | Không có header. | Sin cabeceras. |
| `bodyTruncated` | … truncated · {total} total | … đã cắt bớt · tổng {total} | … truncado · {total} en total |
| `timingTotal` | total | tổng | total |
| `timingRequestBody` | request body | nội dung yêu cầu | cuerpo de la petición |
| `timingResponseBody` | response body | nội dung phản hồi | cuerpo de la respuesta |
| `timingStarted` | started | bắt đầu | iniciado |
| `forwardTo` | Forward to | Chuyển tới | Reenviar a |
| `forwardHost` | Host | Máy chủ | Anfitrión |
| `forwardHostHint` | localhost, an IP, or a name this machine can reach | localhost, một IP, hoặc tên máy mà máy này kết nối được | localhost, una IP o un nombre al que este equipo llegue |
| `targetThisMachine` | This machine | Máy này | Esta máquina |
| `targetLoopback` | Loopback | Loopback | Loopback |
| `targetLan` | Another machine on your LAN | Máy khác trong mạng LAN của bạn | Otra máquina de tu red local |
| `publicSubdomain` | Public subdomain | Tên miền phụ công khai | Subdominio público |
| `autoGenerated` | auto-generated | tự động tạo | generado automáticamente |
| `portOutOfRange` | Ports run from 1 to 65535 | Cổng nằm trong khoảng 1 đến 65535 | Los puertos van del 1 al 65535 |
| `portNotANumber` | Not a port number | Không phải số cổng | No es un número de puerto |
| `nameWillBeGenerated` | A name will be generated for you | Một tên sẽ được tạo cho bạn | Se generará un nombre por ti |
| `domainUnpublished` | This node did not say which domain it issues tunnels on | Node này không cho biết nó cấp tunnel trên tên miền nào | Este nodo no indicó en qué dominio emite túneles |
| `willBeClaimedAs` | Will be claimed as | Sẽ được đăng ký là | Se reservará como |
| `serverDecidesIfFree` | — the server decides if it is free | — máy chủ quyết định tên còn trống hay không | — el servidor decide si está libre |
| `notAValidName` | Not a valid name | Tên không hợp lệ | No es un nombre válido |
| `rejectEmpty` | Enter a name, or leave it blank for a generated one | Nhập một tên, hoặc để trống để hệ thống tự tạo | Escribe un nombre, o déjalo en blanco para generar uno |
| `rejectTooShort` | Too short — at least 3 characters | Quá ngắn — ít nhất 3 ký tự | Demasiado corto — al menos 3 caracteres |
| `rejectTooLong` | Too long — at most 63 characters | Quá dài — nhiều nhất 63 ký tự | Demasiado largo — como mucho 63 caracteres |
| `rejectInvalidCharacters` | Letters, numbers and hyphens only | Chỉ gồm chữ, số và dấu gạch ngang | Solo letras, números y guiones |
| `rejectLeadingOrTrailingHyphen` | Cannot start or end with a hyphen | Không được bắt đầu hoặc kết thúc bằng dấu gạch ngang | No puede empezar ni terminar con un guion |
| `rejectDoubleHyphenPrefix` | Cannot start with two hyphens in the third and fourth position | Không được có hai dấu gạch ngang ở ký tự thứ ba và thứ tư | No puede llevar dos guiones en la tercera y cuarta posición |
| `rejectReserved` | That name is reserved | Tên đó đã được giữ chỗ | Ese nombre está reservado |
| `rejectReservedPrefix` | That prefix is reserved | Tiền tố đó đã được giữ chỗ | Ese prefijo está reservado |
| `options` | Options | Tuỳ chọn | Opciones |
| `optCopyUrl` | Copy URL to clipboard | Sao chép URL vào clipboard | Copiar la URL al portapapeles |
| `optCopyUrlBody` | Ready to paste into Stripe or GitHub. | Sẵn sàng để dán vào Stripe hoặc GitHub. | Lista para pegar en Stripe o GitHub. |
| `optOpenInspector` | Open inspector on start | Mở giám sát khi bắt đầu | Abrir el inspector al arrancar |
| `optOpenInspectorBody` | Jump straight to live traffic. | Vào thẳng lưu lượng trực tiếp. | Directo al tráfico en vivo. |
| `optOpenInspectorSoon` | Arrives with the inspector | Sẽ có cùng phần giám sát | Llega con el inspector |
| `optBasicAuth` | Require basic auth | Yêu cầu xác thực cơ bản | Exigir autenticación básica |
| `optBasicAuthBody` | Ask visitors for a username and password. | Hỏi người truy cập tên đăng nhập và mật khẩu. | Pedir usuario y contraseña a quien visite. |
| `optBasicAuthSoon` | Not in 3.0 | Không có trong 3.0 | No en la 3.0 |
| `startTunnel` | Start tunnel | Chạy tunnel | Arrancar el túnel |
| `starting` | Starting… | Đang chạy… | Arrancando… |
| `cancel` | Cancel | Huỷ | Cancelar |
| `equivalentCommand` | Equivalent command | Lệnh tương đương | Comando equivalente |
| `equivalentCommandBody` | Every control maps to a CLI flag. Copy this into CI, a Makefile, or a teammate's terminal. | Mỗi tuỳ chọn tương ứng một cờ dòng lệnh. Sao chép vào CI, Makefile, hoặc máy của đồng nghiệp. | Cada control equivale a una opción del CLI. Cópialo en CI, en un Makefile o en la terminal de un compañero. |
| `connection` | Connection | Kết nối | Conexión |
| `stepClaiming` | Claiming the subdomain | Đang đăng ký tên miền phụ | Reservando el subdominio |
| `stepLocating` | Finding a Cloudflare edge | Đang tìm máy chủ Cloudflare | Buscando un servidor de Cloudflare |
| `stepRegistering` | Registering connections | Đang đăng ký kết nối | Registrando las conexiones |
| `stepEstablished` | Connection established | Đã kết nối | Conexión establecida |
| `readingSettings` | Reading your settings… | Đang đọc cài đặt… | Leyendo tus ajustes… |
| `backend` | Control plane | Trung tâm điều khiển | Plano de control |
| `backendHint` | The control plane keeps the relay-node registry and their quotas. Point it at your own instance. Saved to {file}, the same file the {cmd} command reads. | Control plane giữ danh bạ relay node và hạn mức của chúng. Hãy trỏ tới instance của riêng bạn. Lưu vào {file} — cũng chính là tệp mà lệnh {cmd} đọc. | El plano de control mantiene el directorio de nodos de relevo y sus cuotas. Apúntalo a tu propia instancia. Se guarda en {file}, el mismo archivo que lee el comando {cmd}. |
| `registry` | Node directory | Danh bạ node | Directorio de nodos |
| `registryHint` | Where the app asks which relay nodes exist. Usually the same address as the control plane — leave it empty and the built-in one is used, which is not the address above. | Nơi ứng dụng hỏi xem có những relay node nào. Thường cùng địa chỉ với control plane — để trống thì dùng địa chỉ mặc định, và đó không phải địa chỉ ở trên. | Donde la app pregunta qué nodos de relevo existen. Normalmente la misma dirección que el plano de control — si lo dejas vacío se usa el integrado, que no es la dirección de arriba. |
| `notSaved` | not saved | chưa lưu | no guardado |
| `preferences` | Preferences | Tuỳ chọn | Preferencias |
| `prefLaunchAtLogin` | Launch at login | Khởi động cùng máy | Abrir al iniciar sesión |
| `prefLaunchAtLoginBody` | Open NPort when you log in. | Mở NPort khi bạn đăng nhập. | Abre NPort al iniciar sesión. |
| `prefKeepMenuBar` | Keep the menu bar icon | Giữ biểu tượng trên thanh menu | Mantener el icono en la barra de menús |
| `prefKeepMenuBarBody` | Close the window without stopping tunnels. | Đóng cửa sổ mà không dừng tunnel. | Cierra la ventana sin detener los túneles. |
| `prefNotify` | Notify before auto-cleanup | Báo trước khi tự động dọn | Avisar antes del cierre automático |
| `prefNotifyBody` | Warn before the lease ends. | Nhắc trước khi hết hạn. | Avisa antes de que termine el plazo. |
| `arrivesWithMenuBar` | Arrives with the menu bar | Sẽ có cùng thanh menu | Llega con la barra de menús |
| `arrivesWithNotifications` | Arrives with notifications | Sẽ có cùng phần thông báo | Llega con las notificaciones |
| `menuBarOpen` | Open NPort | Mở NPort | Abrir NPort |
| `menuBarQuit` | Quit NPort | Thoát NPort | Salir de NPort |
| `menuBarNone` | No tunnels running | Không có tunnel nào đang chạy | Ningún túnel en marcha |
| `language` | Language | Ngôn ngữ | Idioma |
| `languageHint` | Three, not two: the {cmd} command already speaks all three, and the window offering fewer would be a step back. This also sets the language {cmd2} uses. | Ba chứ không phải hai: lệnh {cmd} đã nói cả ba thứ tiếng, và cửa sổ mà ít hơn thì là một bước lùi. Đây cũng là ngôn ngữ mà {cmd2} sẽ dùng. | Tres, no dos: el comando {cmd} ya habla los tres, y que la ventana ofreciera menos sería un paso atrás. Esto también fija el idioma que usa {cmd2}. |
| `support` | Support | Ủng hộ | Apoyo |
| `supportTitle` | No paid tier. Coffees cover the server bill. | Không có bản trả phí. Cà phê trả tiền máy chủ. | Sin plan de pago. Los cafés pagan el servidor. |
| `supportBody` | One developer maintains NPort and pays for the infrastructure out of pocket. | Một người phát triển NPort và tự bỏ tiền túi trả cho hạ tầng. | Una sola persona mantiene NPort y paga la infraestructura de su bolsillo. |
| `starOnGithub` | Star on GitHub | Gắn sao trên GitHub | Dar una estrella en GitHub |
| `reportIssue` | Report an issue | Báo lỗi | Informar de un problema |
| `saved` | Saved | Đã lưu | Guardado |
| `star` | Star | Gắn sao | Destacar |
| `starOnGithubTitle` | Star NPort on GitHub | Gắn sao cho NPort trên GitHub | Dar una estrella a NPort en GitHub |
| `updateStatusUnknown` | This build doesn't update itself | Bản này không tự cập nhật | Esta versión no se actualiza sola |
| `updateUpToDate` | Up to date | Đã là bản mới nhất | Actualizado |
| `updateDownloading` | Downloading {version}… | Đang tải {version}… | Descargando {version}… |
| `updateWaiting` | {version} installs when tunnels stop | Cài {version} khi các tunnel dừng | {version} se instala cuando paren los túneles |
| `updateInstalling` | Installing {version}… | Đang cài {version}… | Instalando {version}… |
| `updateManual` | Get {version} | Tải {version} | Descargar {version} |
| `updateFailed` | Couldn't check for updates | Không kiểm tra được bản cập nhật | No se pudo buscar actualizaciones |
