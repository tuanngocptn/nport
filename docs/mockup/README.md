# NPort — Handoff Package

Vanilla HTML / CSS / JS for the NPort desktop app and marketing site. No build step,
no dependencies, no framework. Open either `index.html` directly in a browser.

```
handoff/
├── shared/
│   └── tokens.css        Design tokens: colour, glass, type, radii, motion, hover/selected states
├── desktop/
│   ├── index.html        Semantic markup, one <section> per screen
│   ├── styles.css        All component styling
│   ├── app.js            State + render + events
│   └── data.js           Stub data — replace every export with real calls
├── site/
│   ├── index.html        Marketing page
│   ├── styles.css
│   └── app.js
├── assets/               Logos (dark/light) + Buy Me a Coffee cup
├── DESIGN.md             The design system in prose. Read before styling anything.
└── FEATURES.md           What still needs building, by area.
```

## Run it

Serve the folder over HTTP — the site's preview loads the app in an iframe, which
`file://` blocks:

```
cd handoff && python3 -m http.server 8000
# → http://localhost:8000/desktop/   and   http://localhost:8000/site/
```

## Architecture

A **control plane** holds a registry of **relay nodes**. Each node is an independent
Cloudflare account with its own subdomain quota (Free = 3 tunnels, Pro = 25). The
control plane never carries traffic — it health-checks nodes, collects quotas, and
serves the list to clients, which pick the fastest node with a free slot.

**Capacity is per node, never a global constant.** Anything that shows a count derives
it from the registry. `desktop/app.js` does this in `freeOf` / `usable` / `netFree`.

## Desktop app

`app.js` is one `S` state object, pure render functions, and one delegated click
handler. There is no virtual DOM — `render()` rewrites the bits that changed.

- **Screens** are sibling `<section class="screen">`; `S.screen` toggles `.is-on`.
- **Bindings** are `data-bind="key"`, looked up with `bind('key')`.
- **Actions** are `data-act`, `data-nav`, `data-copy`, `data-stop` — all handled by the
  single document listener, so injected HTML needs no wiring.
- **Theme** is `data-theme="dark|light"` on `<html>`; every colour is a token.
- **Embed mode**: load `desktop/index.html?embed`. Adds `body.is-embed`, which hides
  demo chrome *and every monetisation surface*. The site's preview uses this.

### Replacing the stubs

`data.js` is the whole data layer. Each export is the shape the UI renders against:

| Export | Replace with |
|---|---|
| `NPORT_NODES` | `GET {controlPlane}/nodes` |
| `NPORT_TUNNELS` | local tunnel state from the daemon |
| `NPORT_REQUESTS` | live capture stream (add a ring buffer) |
| `NPORT_PRESETS` / `NPORT_HISTORY` | persisted local store |
| `NPORT_STARS` | GitHub API, cached |

Two timers are fake and must become real: the countdown `setInterval` at the bottom of
`app.js` (authoritative time comes from the node), and `startTunnel()`'s stepped
`setTimeout` (should follow real provisioning progress, with a failure state per step).

## Site

Static except for three things in `app.js`: OS detection driving the download buttons
and install command, clipboard copy, and `scaleFrame()`.

`scaleFrame()` is the important one. The preview is the **real app** in an iframe at its
true 1200 × 756, CSS-scaled to the container — so the ratio always matches the shipping
window and the preview can never drift from the app.

## Conventions worth keeping

Read `DESIGN.md §5` and `§7` before touching styles. In short:

- **Hover is light, not colour.** The fill brightens and a specular top edge appears.
  Never draw a green outline on hover.
- **Selected is tinted glass**, not a solid fill — and semantic colours (HTTP method,
  status) survive selection rather than flattening to white.
- Every flex child holding text needs `min-width: 0`.
- In a column, `flex-basis` sizes *height*. Use `width` + `align-self`.
- Scroll regions need `min-height: 0` on every ancestor up to the fixed-height box.
- Never say "free" as a pricing claim — the 3-tunnel cap is a Cloudflare quota, not a
  paywall, and the copy says so.

## Known gaps

`FEATURES.md` is the full list. The ones that will bite soonest:

1. **Own-Cloudflare onboarding is undesigned** — first run offers it, but there is no
   token entry, zone selection, or validation screen.
2. **"Follow system" theme is missing** — only light and dark exist.
3. **Supporter verification is possession-of-email only.** Check the address against the
   Buy Me a Coffee supporter list server-side *before* sending an OTP.
4. **Inspector scope is ambiguous** — the sidebar count implies global, the per-tunnel
   Inspect button implies scoped. Pick one.
5. **CLI flags are assumed** — `-h <host>` and `--node <id>`. Confirm the real ones.
6. **Windows and Linux shells** are not designed; this is macOS Tahoe only.
