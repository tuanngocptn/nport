# Desktop app port — tracker

The old desktop app (Tauri v2 + React, removed from this tree on 2026-12-03, source at nport-link
`main` @ `ce13b61` under `apps/desktop/`) is being ported to **pure Rust: egui + eframe, no WebView**.
It must look and behave like the old app, and ship with full end-to-end tests.

This file is the working tracker. Tick items as they land, with the commit. When the port is done,
fold what is still true into `docs/ARCHITECTURE.md` and `docs/TESTING.md` and delete this file.

## Decisions

| # | Decision | Why |
| --- | --- | --- |
| D1 | egui + eframe, no WebView, no JS | Owner's call (2026-12-03): the app is fully Rust |
| D2 | Structure follows [storytold/photocraft](https://github.com/storytold/photocraft) | Owner's call: a large egui app to copy layout, theming and testing patterns from |
| D3 | Behaviour and look match the old app | The old React source, tokens and mockup are the reference; see the spec below |
| D4 | E2E runs the real app against deployed staging (`scripts/desktop-e2e.mjs`) | Only Cloudflare's real edge carries traffic; the local stack fakes Cloudflare (ADR-0077) |
| D5 | Links `crates/core` in-process; the app renders `TunnelEvent`s, core stays headless | Invariant 5 |
| D6 | egui's bundled fonts are off; Geist / Geist Mono / Cookie are embedded, SF Pro read from `/System/Library/Fonts` on macOS | egui's defaults are OFL + Ubuntu-font, which `deny.toml` rejects; variable fonts give the exact 510/590 weights |
| D7 | Tests always use the bundled fonts | Deterministic layout on every OS |
| D8 | Keep the old app's shell: no close sheet; quitting drains every tunnel. **A menu bar icon** (ADR-0090, ADR-0092), macOS, Windows and Linux with a tray host: closing hides the window and tunnels keep serving unless Settings' "Keep the menu bar icon" is turned off | Match the old app (spec §2); the tray was the owner's call on 2026-12-04 |
| D9 | Known old-app defects are fixed, not copied: the countdown repaints every second; error codes are always shown; the reopen prefill clears on navigation; the preferred node is passed through; self-ended tunnels settle their request count; only validated settings are written; the language highlight compares through `Lang::parse` | Spec §9 |
| D11 | Every symbol is drawn, never typeset: nav glyphs, `★`, `❤️`, the plus, the brand marks | Defect 211; kittest panics on a missing glyph, so a test catches a regression |
| D12 | Marks are rasterized with `vello_cpu` + `kurbo`, PNGs decoded with `vello_cpu` | Already linked by epaint; egui's own fill is convex-only, so the octocat needs a real rasterizer |
| D13 | The UI talks to a `Backend` trait (`Request` in, `Msg` out, drained each frame); `Fake` answers from the old `stub.mjs` fixtures synchronously | One seam for unit, kittest and e2e tests; the real one runs core on a tokio thread |
| D14 | Local time through `jiff` (`TimeZone::try_system`) | History's day buckets and the inspector's clock need the OS zone; `std` has none, and `jiff` is permissively licensed with no C |
| D15 | `png` as a dev-dependency only, for the screenshot pass | `vello_cpu` decodes PNGs but does not encode them |
| D16 | Stars through core's own client: one public `Api::get` | Owner's call (2026-12-03); no second HTTP/TLS stack in the UI |
| D17 | The default control plane is a build-time choice (`NPORT_DESKTOP_BACKEND`) | A staging build that works on a machine with no config; ADR-0074 |
| D18 | Every error is a sentence in the window's language, with the code beneath it in small mono (`i18n::errors`, `screens::error_card`); the inspector's `failed CODE` keeps the code and explains it on hover | Owner's call (2026-12-03): a bare `LOCAL_PORT_CLOSED` tells a user nothing. Overrules spec §3.2 item 4 and §4's "UI shows the code". The desktop's own words, not the CLI's: a window has no flags to suggest |
| D10 | Kept as the old app had them: the yellow `degraded` dot, language from config only, locale formatting from hand tables, stars cached in the data dir | Spec §9 |

## Reference material

- Old app: `git show nport/main:apps/desktop/<path>` (screens in `src/views/`, behaviour rules in `src/lib/*-state.ts` and their tests, Rust shell in `src-tauri/src/`, e2e in `e2e/`).
- Old design: `nport/main:packages/design-tokens/`, `nport/main:docs/mockup/`, `nport/main:.claude/DESIGN.md`.
- Porting spec (extracted from the above): `docs/DESKTOP_SPEC.md` — tokens, shell, six screens, backend, i18n, tests, rules, assets, ambiguities.
- photocraft patterns: "Patterns adopted" below.

## Patterns adopted from photocraft

photocraft's shell sits on a private framework (`craft`) and a forked egui, so its components cannot be
copied — its *patterns* can. Studied at commit `3d9e063` (2026-12-02).

| Pattern | photocraft | Here |
| --- | --- | --- |
| Thin binary, UI in a library | `apps/photocraft` (platform glue) → `crates/ui-egui` | `apps/desktop` (bin `nport-desktop`: eframe boot, icon, window) → `crates/ui` (lib `nport_ui`: app, theme, screens, i18n) |
| Injected services | `Services` struct of `Option<Arc<dyn Fn>>` slots; tests pass `Services::default()` | the `Backend` trait instead (D13): `Fake` in tests, `Real` with `Options { config_path, data_dir }` in the e2e and the binary |
| Routing | plain state in `UiState`, no router | `enum Screen` |
| Tokens | `theme::Tokens` (Copy) applied onto `Visuals`/`Style`, stored in `ctx.data`; widgets read tokens, never hard-code | same, values from the old `tokens.css` (light + dark only) |
| Async → UI | worker thread + `mpsc`, `ctx.request_repaint()` on send; UI drains with `try_recv` each frame; workers never touch UI state | core's tokio runtime on its own thread, events forwarded over a channel + repaint |
| i18n | `tl!("English")` macro, English text is the key | keyed catalogue for en/vi/es (the old app's keys), behind one `t!` macro |
| Lints | `[workspace.lints]`, crate roots deny `unwrap_used`/`expect_used`/`panic`; `clippy.toml` allows them in tests | same deny set in `crates/ui` and `apps/desktop` |
| UI tests | egui_kittest everywhere: `get_by_role`/`get_by_label`, `.click()`, `key_press`, `Event::Text`; sibling `foo_tests.rs` + one `tests/it` binary per crate; whole-app harness via `build_eframe`, single panel via `build_ui_state` | same layout; accessibility roles and labels on every control so tests (and screen readers) can find them |
| Pixel checks | no golden PNGs; `h.render()` and assert relations | no baseline images; an ignored screenshot pass (`crates/ui/tests/it/shots.rs`) writes every screen × theme × language to `target/tmp/desktop-shots/` to look at |
| Real-binary tests | exit code / startup without a display | not done: the e2e drives the real `App` on the real backend in-process instead |

Skipped as overkill: the forked egui/winit, `craft`, 14 themes, external translation catalogues,
nextest sharding, the scorecard, the JSON control channel (revisit only if kittest cannot reach something).
photocraft uses egui 0.37 from a fork; this port uses crates.io **egui/eframe/egui_kittest 0.38**.

## Phases

Status: ☐ not started · ◐ in progress · ☑ done

### 0. Research — ☑
- [x] Porting spec from the old app (screens, states, IPC, i18n, e2e scenarios, tokens)
- [x] photocraft study (layout, theming, async → UI, testing) — "Patterns adopted" above
- [x] Phase plan below refined from both

### 1. Scaffold — ☑
- [x] `apps/desktop` crate (`nport-desktop`), workspace member, `[lints] workspace = true`, `#![forbid(unsafe_code)]`
- [x] eframe boot: window size/min size, icon, default renderer; no persistence (nothing the old app kept is window state)
- [x] `cargo deny check` clean — 40 advisories fixed by `cargo update`, five Linux-only ones from eframe ignored with reasons (ADR-0073)
- [x] Root `CLAUDE.md`, `crates/CLAUDE.md` and README updated: the desktop app is back in scope

### 2. Design system — ☑
- [x] Tokens module: colours (light/dark), radii, hairline, focus ring; paint recipes (glass, shadow, gradient, hairlines) — `crates/ui/src/theme/`
- [x] Bundled fonts embedded (licence noted in `LICENSE`), exact weights via the `wght` axis — `theme/fonts.rs`
- [x] Theme: follows the OS, dark fallback (`ThemePreference::System`)
- [x] Shared widgets: `Button` (chip / green / text), card, switch, segmented, meter, dot, count pill, vector art — `crates/ui/src/widgets/`
- [x] Text field recipe and the focus ring — `widgets::{field_frame, input}`

### 3. Shell — ☑
- [x] Sidebar (New Tunnel, nav rows + counts, coffee card, capacity meter, version) — `shell/sidebar.rs`
- [x] Toolbar (title, subtitle, star pill, live pill) — `shell/toolbar.rs`
- [x] First-run onboarding overlay — `shell/onboarding.rs`
- [x] Quit drains every tunnel (`on_exit` → `Backend::shutdown`); no close sheet (D8)
- [x] Menu bar icon, macOS, Windows and Linux (ADR-0092): running tunnels with status dots, Open / Quit, close-to-menu-bar on by default — `apps/desktop/src/menu_bar.rs`, ADR-0090
- [x] Window: 1200×756, min 720×480, opaque, macOS overlay title bar — `nport_ui::viewport`
- [x] GitHub stars: `Request::Stars`, cached six hours in `<data dir>/stars.json`, through `Api::get` (D16)

### 4. Core bridge — ☑
- [x] Tunnel lifecycle via `nport_core` (start, stop, events → UI, repaint) — `backend/real/`
- [x] Inspector feed (`core::inspector`) — `backend/real/sink.rs`
- [x] History file (location, format, cap of 50) — `backend/history.rs`
- [x] Settings ↔ `~/.nport/config.toml` (`nport_core::config`)
- [x] Node directory / discovery — `backend/real/registry.rs`

### 5. Screens — ☑
- [x] Tunnels
- [x] New tunnel
- [x] Inspector (virtualised list, filters, detail tabs, body rendering)
- [x] History
- [x] Nodes
- [x] Settings
- [x] Screenshot pass read through in dark, light, vi and es; three layout faults fixed (`cb0ec8b`)

### 6. i18n — ☑
- [x] English, Vietnamese, Spanish; same 174 keys as the old app — `crates/ui/src/i18n/catalogue.rs`
- [x] Language resolution shares `crates/cli/tests/fixtures/lang-tags.json`
- [x] Every key is used by some screen — `every_key_is_used_outside_the_catalogue`, four exempt with reasons

### 7. Tests — ☑
- [x] Whole-app kittest harness on `Fake` — `crates/ui/tests/it/` (shell: startup requests, nav, counts, unknown-is-dash, onboarding, live count, quit drains, window config)
- [x] Unit tests for every state rule ported from `src/lib/*-state.test.ts` — `crates/ui/src/state/*_tests.rs`
- [x] UI tests per screen (egui_kittest: accessibility-tree queries, clicks, typing) — `crates/ui/tests/it/`
- [x] E2E harness: `pnpm desktop:e2e` drives the real app against deployed staging — `scripts/desktop-e2e.mjs`
- [x] E2E scenarios ported from the old `e2e/smoke`, `e2e/tunnels` — `crates/ui/tests/e2e.rs`, one scenario: first run, every screen, start, a visitor through the tunnel, the inspector, stop, history, nodes, quit
- [x] Screenshot pass — `crates/ui/tests/it/shots.rs`, ignored by default
- [x] CI: `rust-cli`'s `cargo test --all-targets` already runs `crates/ui` on three OSes (not yet seen green there); the e2e stays on demand like `pnpm smoke`; the hook covers `crates/ui` through `crates/*/src/*`, and `apps/desktop` is boot glue with nothing to test

### 8. Release — ◐
- [x] macOS `.app` + zip, ad-hoc signed: `pnpm desktop:package` (production) and `pnpm desktop:package:staging` (`api.nport.online`) — `scripts/desktop-package.mjs`
- [x] The staging bundle driven by hand through its own window: start, 31 requests, Inspector, Stop, quit, History — every count exact
- [x] Developer ID signing with the hardened runtime, when the keychain holds the identity (the company team, owner's call 2026-12-04)
- [x] Notarised and stapled when the keychain holds the `nport` notarytool profile; the zip, unpacked under quarantine, is accepted as `Notarized Developer ID` (2026-12-04)
- [x] Auto-update on macOS, Windows and Linux from GitHub Releases, verified with NPort's own ed25519 key, installed only when no tunnel runs (ADR-0082)
- [x] Six builds: macOS Apple silicon and Intel (packaged on the release Mac), Windows and Linux x86_64 and ARM (`desktop-build.yml`); production published with `pnpm desktop:release`; staging builds attached to every `Release` run, never published
- [ ] First real update observed end to end: needs two published versions

## Log

| Date | Change | Commit |
| --- | --- | --- |
| 2026-12-03 | Tracker created; D1–D5 recorded | — |
| 2026-12-04 | The zip carries no xattrs: this Mac's `com.apple.provenance` rode along as `._` entries and another M2 refused to open the app | `fix(desktop): zip the app without this machine's xattrs` |
| 2026-12-04 | Package script signs with Developer ID and notarises when it can | `feat(desktop): sign with Developer ID and notarise` |
| 2026-12-03 | App icon on a dark squircle | `fix(desktop): give the app icon a dark ground` |
| 2026-12-03 | D18: errors read as sentences in en/vi/es, all 34 codes, code kept beneath | `feat(desktop): say what an error means` |
| 2026-12-03 | Stars, build-time backend, macOS packaging, inspector phantom fix, staging check, advisories, ADR-0073/0074 | `59ed336` |
| 2026-12-03 | Staging serves 60/60: `start` waits for every connection (defect 205); shutdown joins the dispatcher so a last Stop releases its lease; node registers on the free plan (defect 208) | `fix(core)`, `fix(desktop)`, `fa4fc54` |
| 2026-12-03 | i18n: every key used, four exempt with reasons; tracker caught up | `test(desktop): check every i18n key is drawn` |
| 2026-12-03 | Nodes stat cards and rows, the vi capacity title, the support card's attribution row | `cb0ec8b` |
| 2026-12-03 | Screenshot pass; input hints in the field's font | `c8fa89c` |
| 2026-12-03 | E2E passes end to end; old sources cited by revision for `verify-docs` | `fd5cfcf` |
| 2026-12-03 | Inspector (agent C) | `caa33fa`, merged `eb7e850` |
| 2026-12-03 | Tunnels, New Tunnel (agent B) | `b2fd34f`, merged `cc163a6` |
| 2026-12-03 | History, Nodes, Settings (agent D); Cookie falls back to Geist for Vietnamese | `ea57bc1`, `c964477`, merged `c8c5efb` |
| 2026-12-03 | E2E test and `scripts/desktop-e2e.mjs` | `cf07bd7` |
| 2026-12-03 | Real backend on `nport_core` (agent A) | `7cd9c74` |
| 2026-12-03 | `format` module; field widget | `11a9e51` |
| 2026-12-03 | Backend seam + `Fake`; tunnel row reducer; widgets and vector art; shell (sidebar, toolbar, onboarding); kittest harness | `cc6841d` |
| 2026-12-03 | Spec; scaffold (`apps/desktop`, `crates/ui`); theme tokens, fonts, paint recipes; i18n catalogue; D6–D10 | `7dc17d6` |

## Deviations from the spec

Each was a judgement call while porting; none changes what the old app promised a user.

- **Backend**: `Real::spawn` returns `io::Result`; resolvers read only the saved config; the sink, not
  core, numbers exchanges; `shutdown` waits for in-flight starts and stops, so quitting can take up
  to 30s; history writes are serialized.
- **Tunnels**: `selectIt` never shows, because `copy_text` reports no failure; cards do not lift on
  hover; card height is remembered across frames.
- **New Tunnel**: the mirror panel sits flush right and narrows to 45%; the copy-on-start choice is
  kept in the form.
- **Inspector**: the filter pills handle arrow keys themselves (the shared `segmented` does not yet);
  the failure code shows next to `failed`; the selected row has square corners. **JSON bodies are
  re-indented with keys sorted**: `serde_json` sorts without `preserve_order`. The owner accepted
  this on 2026-12-03; it is not to be "fixed".
- **App icon**: the white logo on a dark squircle (macOS grid: 412 of 512, inset 50), not on a
  transparent ground, which macOS filled light gray. Owner's call, 2026-12-03.
- **Settings**: a field saves on blur only when its value changed; disabled buttons draw at 40%;
  `check_backend` also rejects `:+80`.
- **Nodes**: rows are top-aligned like a table rather than centred; the `directory-state` node is an
  empty sibling of the list.

## Found while porting

- **The inspector recorded streams that carried no request** — the edge's per-connection RPC stream
  and streams cut before their head — as `failed 0 ms` rows with no method, and the History count
  included them (36 shown for 31 sent, 47 by the time the tunnel stopped). Fixed at the root in
  `nport_core::inspector::Recorder`; `streams_without_a_request_are_not_recorded`.
- **Staging's 522s were ours, in every client** (defect 205): a URL requested before all four connections registered poisoned edge machines. `Tunnel::start` now waits for them; the staging test serves 60/60.
  `crates/ui/tests/staging.rs` asserts what the desktop owns and reports the rest.
- **Staging's node directory is empty** (node self-registration, ROADMAP), so a staging build does
  no discovery.

## Open questions

None open. (1, the star fetch, was decided as D16.)
