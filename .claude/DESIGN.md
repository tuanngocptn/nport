# NPort — Design System & Implementation Spec

Reference for building the NPort desktop app and marketing site.
Source of truth: `docs/mockup/desktop/index.html`, `docs/mockup/site/index.html`.

**Aesthetic:** macOS 26 "Tahoe" / Liquid Glass. Translucent layered surfaces over a
blurred backdrop, specular top edges, concentric radii, capsule controls, system accents.
Everything below is what those two files actually do — match it, don't approximate it.

---

## 1. Architecture context

A **control plane** holds the registry of **relay nodes**. Each node is an independent
Cloudflare account with its own capacity. The control plane never carries traffic — it
collects what each node reports and serves the list to clients, which pick the fastest node
with a free slot.

**Two different numbers, and the UI shows both** (ADR-0052 — this section previously
conflated them as "Free = 3 tunnels, Pro = 25", which is neither):

| Number | What it is | Typical value |
|---|---|---|
| **Your** slots | `maxConcurrentPerSource` — NPort's per-caller cap on a shared service | 3 |
| The **node's** capacity | `min(MAX_ACTIVE_TUNNELS, zone DNS-record budget)`, and past ~1,000 the account's tunnel limit | ~190 |

Neither is a Cloudflare *plan* tier. The 3 is ours and applies per caller, so adding accounts
does not lift it; the node's is a real Cloudflare ceiling and is what adding a node lifts.

UI consequences: capacity is **per node**, never a global constant. Any string that names a
count must derive it from the server — `maxConcurrentPerSource` for a person's own slots,
`maxActiveTunnels` for a node's headroom. Never show one and label it the other.

---

## 2. Color

### Accents (Apple system palette)

| Token | Hex | Use |
|---|---|---|
| green | `#30D158` | primary accent, success, live, GET |
| green-hi / green-lo | `#3ADB63` / `#28B84C` | filled-button gradient stops |
| blue | `#0A84FF` | POST, Pro plan badge, links on light |
| orange | `#FF9F0A` | PUT, 4xx, at-capacity |
| red | `#FF453A` | DELETE, 5xx, destructive, offline |
| purple | `#BF5AF2` | PATCH, wallpaper bloom |
| yellow | `#FFDD00` | Buy Me a Coffee brand only |
| yellow-ink | `#E0B400` | readable yellow text on dark |
| star | `#FFD60A` | GitHub star glyph |
| cloudflare | `#F6821F` | Cloudflare mark only |

Traffic lights: `#FF5F57` `#FEBC2E` `#28C840`.

### Glass surfaces

Never use opaque panel fills. Every surface is an alpha over the blurred backdrop.

**Dark**
```
window   rgba(30,30,34,.62)      sidebar  rgba(255,255,255,.045)
content  rgba(20,20,24,.40)      detail   rgba(255,255,255,.035)
toolbar  rgba(255,255,255,.05)   card     rgba(255,255,255,.07)
field    rgba(0,0,0,.26)         chip     rgba(120,120,128,.22)
seg      rgba(0,0,0,.24)         hair     rgba(255,255,255,.11)
rim      rgba(255,255,255,.18)   spec     rgba(255,255,255,.22)
sheet    rgba(24,24,28,.88)      tray     rgba(34,34,38,.72)
text     rgba(255,255,255,.94)   muted    rgba(235,235,245,.54)
```

**Light**
```
window   rgba(250,250,252,.70)   sidebar  rgba(255,255,255,.34)
content  rgba(255,255,255,.55)   detail   rgba(255,255,255,.42)
toolbar  rgba(255,255,255,.50)   card     rgba(255,255,255,.72)
field    rgba(255,255,255,.90)   chip     rgba(120,120,128,.14)
seg      rgba(120,120,128,.14)   hair     rgba(0,0,0,.10)
rim      rgba(255,255,255,.65)   spec     rgba(255,255,255,.85)
sheet    rgba(248,248,250,.92)   tray     rgba(252,252,254,.80)
text     rgba(0,0,0,.88)         muted    rgba(60,60,67,.58)
```

### Blur recipes

```
window  blur(64px) saturate(190%)
panel   blur(50px) saturate(180%)
bar     blur(40px) saturate(180%)
chip    blur(30px) saturate(180%)
```

Always ship the `-webkit-` prefix alongside `backdrop-filter`.

---

## 3. Typography

```
UI      -apple-system, BlinkMacSystemFont, "SF Pro Text", "Geist", system-ui, sans-serif
Display -apple-system, BlinkMacSystemFont, "SF Pro Display", "Geist", system-ui, sans-serif
Mono    "SF Mono", "Geist Mono", ui-monospace, SFMono-Regular, Menlo, monospace
Coffee  "Cookie", cursive   ← Buy Me a Coffee labels ONLY. **Bundled** since UI-17
```

**Cookie is the one webfont NPort ships** (UI-17, 2026-08-14). It is a committed WOFF2 in
`packages/design-tokens/fonts/`, under the SIL Open Font License recorded beside it — not a CDN
request, and not `next/font`, which would have fixed the site and left the desktop app on the system
cursive. Everything else in the stacks above is a system face; `packages/design-tokens/tokens.test.ts`
fails on a second `@font-face`, so adding one is a decision rather than a commit.

Weights are **510** (medium) and **590** (semibold), not 500/600 — these hit SF Pro's true
optical weights. 400 for body, 700 only for logo marks.

**Two more exist, and this section used to imply they did not** (defect 67). `docs/mockup/site/index.html`
sets nav and footer links at **450**, fourteen times, and both mockups set mono counts at **500** —
a monospace face's optical weights are not the sans's. Tokenising from the two weights named above
would have missed both. The five live in `packages/design-tokens/tokens.css` as `--font-weight-*`,
where **`medium` and `semibold` deliberately override Tailwind's 500 and 600**, so `font-medium` is
510 here. Reach for a token, never a literal, and read the mockup rather than this paragraph when
the two disagree.

Sizes: screen title 22/600, panel title 18/600, toolbar title 14/590, body 13/400,
label 12/590, caption 11.5/400, eyebrow 10.5/590 uppercase `letter-spacing:.07em`.

**The eyebrow's tracking is `.07em` in the app and `.09em` on the site** (defect 68) — the value above
is the desktop's, and quoting it as a single number is what made the difference look like a mistake.
The site's are also 11px rather than 10.5px, and green rather than muted. Check the surface's own
mockup before copying an eyebrow across.
Negative tracking on display sizes: `-.02em` to `-.04em`.

Mono carries every technical value — URLs, ports, hosts, counts, latency, timers, headers.
Never set a URL in the UI face.

---

## 4. Geometry & motion

Concentric radii, outer to inner: **26 → 18 → 16 → 14 → 11 → 9 → 7**, plus `999px` capsules.
A child inside a 14px card gets 9 or 11, never 14.

**§6's field radius of 10 is not on that scale, and the two disagreeing is what hid it** (defect 85):
the token sheet carried every step except 16, fields rendered at 11 because that was the nearest one
that existed, and nothing said otherwise. Both now exist as `--np-r-panel` (16) and `--np-r-field`
(10) in `packages/design-tokens/tokens.css`. When this scale and a §6 component disagree, the
component wins — it is the number the mockup actually draws.

Spacing on a 4px base: 4, 8, 12, 16, 20, 24, 32, 40, 52, 72, 104.

Borders are hairlines — `.5px solid var(hair)`, never 1px. **The width lives in
`--default-border-width`**, so Tailwind's bare `border` is a hairline and no component carries the
number; only the colour is named at a call site. Every border in both apps was 1px until it did
(defect 121), because a rule that names a colour token and leaves the width to a framework default
gets the framework's default. Do not check this in a browser: `getComputedStyle` reports a border's
*used* width rounded to a whole pixel, so `.5px` reads back as `1px` and a passing check would be
measuring Chromium.

Motion: `cubic-bezier(.32,.72,0,1)` for anything that moves or scales; plain `ease` for
color and opacity. Durations 180ms (hover), 220ms (state), 350ms (theme).

**The design uses six durations, not three** (defect 87). Beside those, `.26s` times the switch, `.2s`
the sidebar coffee card's lift and the nav row, and `.16s` an inspector row — the fastest thing in the
window, because a list row has to feel like selection rather than animation. Take the number from the
element in the mockup, not from the three above. **And the easing split is load-bearing**: Tailwind's
default for `transition-colors` is `cubic-bezier(0.4, 0, 0.2, 1)`, which is neither of the two curves
here, so a colour transition needs `ease-plain` named as explicitly as a transform needs `ease-np`.

Elevation
```
window   inset 0 1px 0 0 <spec>, 0 44px 100px -24px rgba(0,0,0,.72), 0 0 0 .5px rgba(0,0,0,.35)
popover  inset 0 .5px 0 <spec>, 0 30px 70px -18px rgba(0,0,0,.75)
card     inset 0 .5px 0 <spec>, 0 1px 3px rgba(0,0,0,.14)
inset    inset 0 1px 2px rgba(0,0,0,.10)
green    inset 0 1px 0 rgba(255,255,255,.32), 0 4px 14px -4px rgba(40,184,76,.7)
focus    0 0 0 3.5px rgba(48,209,88,.28)  + border-color green
```

**That `green` is one of three, and printing it alone cost defect 113.** The desktop mockup draws a
different glow on each size of filled button, and the difference is the *drop*, not the specular:

| where | drop | built |
|---|---|---|
| Start tunnel, the menu bar's Reopen window | `0 4px 14px -4px rgba(40,184,76,.7)` | `--np-sh-green` — the line above |
| the sidebar's smaller New Tunnel | `0 2px 8px -2px rgba(40,184,76,.6)` | `--np-sh-green-sm` |
| the supporter OTP buttons | `0 3px 12px -4px rgba(40,184,76,.7)` | **no token** — §11 is unbuilt behind DEC-3, and a token with no consumer is an orphan `tokens.test.ts` would be right to flag |

Read the element's own line in the mockup, as §3 says for weights and §5 says for hovers. Four
sections have now undercounted their own values this way.

Every raised glass surface carries a specular top edge (`inset 0 .5px 0 <spec>`). This is
the single most identity-defining detail — omit it and the surface reads flat.

---

## 5. Interaction states — read this before styling any control

**Hover is light, not color.** The fill brightens and a specular edge appears. Never draw a
green outline on hover.

```
--np-hover-fill        dark rgba(255,255,255,.18)   light rgba(120,120,128,.26)
--np-hover-strong      dark rgba(255,255,255,.20)   light rgba(120,120,128,.32)
--np-hover-row         dark rgba(255,255,255,.08)   light rgba(0,0,0,.05)
--np-hover-spec        dark inset 0 .5px 0 rgba(255,255,255,.32)
                       light inset 0 .5px 0 rgba(255,255,255,.60)
--np-hover-row-spec    dark inset 0 .5px 0 rgba(255,255,255,.20)   light none
--np-hover-text        dark rgba(255,255,255,.98)   light rgba(0,0,0,.92)
--np-hover-danger      dark rgba(255,69,58,.24)     light rgba(255,69,58,.16)
--np-hover-danger-text dark #FF9A90                 light #C8281C
--np-hover-dash        dark rgba(255,255,255,.36)   light rgba(0,0,0,.32)
--np-hover-dash-fill   dark rgba(255,255,255,.08)   light rgba(0,0,0,.04)
```

**The last two were missing from this list and are in the mockup** (defect 83) — they are the dashed
"Start another tunnel" slot's border and fill, the only hover rule in the window that moves a border
colour. Tokenising from the eight above would have left that control with no hover at all, which is
what §3's two omitted weights did (defect 67). Read the design's own `:root` block, not this table.

Declare these under `:root, [data-theme="dark"]` and `[data-theme="light"]`. They live in
`packages/design-tokens/tokens.css`, and **`--np-hover-row-spec` is `none` in light** — a value, not
an omission: a specular edge on a light row would be white on near-white.

**Selected is tinted glass, not a solid fill.**
```
                dark                                          light
background      rgba(48,209,88,.26)                           rgba(48,209,88,.22)
box-shadow      inset 0 .5px 0 rgba(255,255,255,.32),         inset 0 .5px 0 rgba(255,255,255,.8),
                inset 0 0 0 .5px rgba(48,209,88,.4)           inset 0 0 0 .5px rgba(48,209,88,.42)
color           unchanged — text keeps its normal color
```
**This block printed only the dark column, and reading it as theme-blind is what left both surfaces
grey** (defect 102) — the same omission this section made about the dashed slot's hover (defect 83).
Light is a *lighter* green under a *much* stronger specular, because .26 green over a white panel
reads weaker than the same green over a dark one. `--np-selected` and `--np-sel-spec` in
`packages/design-tokens/tokens.css`; the mockup's `selTint`/`selSpec` are the source.

Applies to sidebar nav, selected inspector rows, node radio rows. Semantic colors
(HTTP method, status) **survive selection** — do not flatten them to white.

Cards lift on hover: `translateY(-2px)` plus a deeper shadow. Buttons lift 1px.
Filled green buttons and the coffee pill stay solid — they are true accent buttons, not glass.

Honour `prefers-reduced-motion`.

---

## 6. Components

**Window** — 1200 × 756, radius 26. Traffic lights inline at the top of the sidebar (not a
separate title bar); the red light is the close control. Sidebar 224px, then content column.

**Sidebar** — New Tunnel (filled green, radius 11) → nav list → coffee card (`margin-top:auto`)
→ capacity meter → version row. Nav items: 16px glyph, label, right-aligned mono count.

**Toolbar** — 52px, hairline bottom, blurred. Title (590/14, `flex:none`), subtitle
(mono 12, muted, `flex:1 min-width:0`, ellipsis — this is the element that truncates),
then right-side pills, all `flex:none; white-space:nowrap`.

**Segmented control** — capsule track (`seg`), 2px padding. Active pill gets a white/22%
fill in dark, `#fff` in light, plus the knob shadow. Used for filters, tabs, theme, language.

**Switch** — 38 × 22, knob 18, `translateX(16px)` when on, track green when on. **The knob is
`#fff` in both themes** and the off track is the system grey — `rgba(120,120,128,.34)` dark,
`.22` light — not a white-or-black wash. This line used to stop at "track green when on", and the
knob was built from the text colour, so it inverted: a black puck on a green track in light
(defect 103, the same shape as defect 66). Which tokens are theme-aware is a design decision, not a
default: `--np-on-accent` is declared once and deliberately never overridden in the light block.

**Field** — radius 10, hairline, `field` background, inset shadow. Focus: green border +
3.5px ring. Combined fields (host : port, subdomain + suffix) are one bordered row with
borderless inputs inside and a hairline divider.

**Sheet** — drops from the top edge, centered, over a `rgba(0,0,0,.34)` scrim, radius 20.
Buttons in a divided footer row, the affirmative on the right in green.

**Popover** — radius 18, tray glass, `np-tray` entry animation.

---

## 7. Layout rules that were bugs before

- Every flex child that holds text needs `min-width:0`, or it refuses to shrink and pushes
  the parent past its bounds.
- In a **column**, `flex-basis` sizes height. Use `width` + `align-self:flex-start` to
  constrain a field's width.
- Scroll regions need `min-height:0` on every ancestor up to the fixed-height box, or the
  content grows the container instead of scrolling.
- Meta rows (target · node · count · timer) wrap as a whole: `flex-wrap:wrap; gap:4px 14px`,
  each span `flex:none; white-space:nowrap`. Never let them squeeze word-by-word.
- The full-bleed backdrop lives in its own absolutely-positioned, `overflow:hidden` layer —
  putting `overflow-x:hidden` on the page root makes it a scroll container and breaks
  `position:sticky` in the nav.
- Use flex/grid + `gap` for every sibling group. Never whitespace or per-element margins.

---

## 8. Copy rules

- **Never explain the 3-tunnel cap with the word "free".** The cap is not a paywall — there is no
  paid tier to buy your way past it — so say why it exists: **"a shared-service limit, not a
  paywall"**.

  **This rule is about the cap, and it used to read as a ban on the word anywhere** — which put it in
  conflict with the sidebar coffee card, whose *"NPort is free. Your support pays for the servers
  that keep it running."* is verbatim from the approved mockup and correct: there is no tier to be
  outside of, and the sentence states the reason with the ask exactly as the last bullet here
  requires. Adjudicated by the owner, 2026-08-19: **the mockup wins and the card is unchanged.**
  Scoped rather than deleted, because the sentence the rule actually exists to prevent is one that
  tells a user their limit would lift if they paid somebody.
  This rule used to say "a Cloudflare account quota, not a paywall", and that sentence is false:
  the 3 is `MAX_CONCURRENT_PER_SOURCE`, NPort's own per-caller cap. Cloudflare's real quotas are
  200 DNS records per zone and 1,000 tunnels per account — neither of which is 3, and neither of
  which a user is anywhere near. **Never print the old sentence**; it tells a user their limit
  comes from someone else and that a bigger Cloudflare plan would lift it. Neither is true (§1).
- Counts read "1 of 3 slots remaining", never "1 slot free". Singular/plural must be handled.
- Users read **server**, never *node* or *relay node*: "NPort server" where it could be mistaken for
  their own dev server, "server list" for the node directory, "run your own server" for operating
  one. *Node* stays the word in code, config (`node`), the `--node` flag and error codes, which users
  type but do not read as prose (ADR-0105). Say **control plane**, not master/slave.
- Sponsored placeholder sells the slot: "Your message here / One sponsored card per screen,
  no tracking." CTA "Sponsor NPort".
- Buy Me a Coffee labels are always set in Cookie with the cup icon and `#FFDD00`.
- Attribution: "Created by Nick — Ngoc Pham", "Made with ❤️ in Vietnam", footer only.
- State the reason with the ask: "No paid tier. Coffees cover the server bill."

### Voice (ADR-0105)

Every word a user reads — site, docs, CLI, desktop app, in all four languages — is written the way
a developer explains NPort to a colleague. The first draft read like generated text and the owner
rejected it, so these are the tells to remove:

- **No em dash (—) in prose.** Use a full stop, a comma or a colon. An en dash in a range (3–63) is fine.
- **No slogan rhythm.** No three-part lists for cadence ("your X, your Y, your Z"), no "No X, ever.",
  no "It's not X, it's Y", no "whether you… or…", no rhetorical questions, no hype exclamations.
- **No filler adjectives**: seamless, effortless, powerful, robust, blazing, simply, just works,
  supercharge, unlock, leverage — and their translations (liền mạch, mạnh mẽ, dễ dàng, chỉ với,
  đảm nhận, trải nghiệm; sin esfuerzo, potente, simplemente).
- **Say what happens.** The command, the number, the result. Short sentences. Drop a sentence that
  exists only for rhythm.
- **Write each language from the meaning, not from the English sentence.** Structure may differ;
  a sentence may split in two. `vi` is how a Vietnamese dev says it plainly, `vibe` the same in a
  dev group chat (slang where it lands, not in every line), `es` neutral Spanish with *tú*.
- **Technical terms stay in English** in every language (ADR-0104): tunnel, subdomain, domain,
  node, control plane, request, header, port, token, lease, server, edge and the like.
- Facts do not change in a rewrite: numbers, limits, and which claims ship (`site.ts`).

---

## 9. Monetisation gating

The site embeds the real app component with `embed: true`, which must hide **all**
monetisation and demo chrome: wallpaper, theme toggle, demo buttons, sidebar coffee card,
toolbar star pill, sponsored slot, and the Supporter/Support sections in Settings.

The sponsored card is additionally hidden when: the user is a verified supporter, they
dismissed it, the current screen is Settings, onboarding is open, or the window is in the
menu-bar state. Never advertise on the screen where someone is paying you.

Supporter verification is email-OTP. **Check the address against the Buy Me a Coffee
supporter list server-side before sending a code** — otherwise anyone who guesses a donor's
email gets ad-free.

---

## 10. Assets

```
assets/nport-logo-dark.png    white mark  → dark theme
assets/nport-logo-light.png   black mark  → light theme
assets/buy-me-a-coffee.png    cup glyph
```

Ship both logo variants with literal `src` and toggle `display` — a templated `src` 404s
during render. Inline the GitHub, npm and Cloudflare marks as SVG with `fill="currentColor"`.

---

## 11. Accessibility

Contrast: muted text is the floor — do not go below `rgba(235,235,245,.54)` on dark.
The dark coffee cup needs a `#FFDD00` chip behind it on dark surfaces to stay legible.

Hit targets 44px on touch, 28px minimum on desktop. Visible focus rings on every control
(the green 3.5px ring). Full keyboard navigation — not yet designed, needs doing.
Semantic roles on segmented controls (`radiogroup`/`radio`, `tablist`/`tab`) and
`aria-pressed` on switches.

---

## 12. Still undesigned

- ~~Own-Cloudflare onboarding~~ and ~~registering a private relay node from the app~~ — **withdrawn,
  not owed** (ADR-0055). Both assumed a user's own Cloudflare account would carry their tunnels and
  lift their limit. It does not: the 3 is ours and per caller (§1), a node is a deployment rather
  than a setting, and listing one needs an issued key
- ~~"Follow system" theme~~ and ~~the Windows shell~~ — **decided, ADR-0061.** The theme follows the
  OS through one `prefers-color-scheme` query writing `data-theme`, with **no in-window control**,
  because the mockup draws none: its `Dark`/`Light` buttons are stage chrome (line 65), the window
  starts at line 72, and Settings has no Theme section. Windows keeps its **native title bar** —
  which breaks the 26px glass window, and is chosen over paying for a custom one per platform. Linux
  was never open: ADR-0050 already fixed it opaque as a product decision
- ~~Linux shell~~ — see ADR-0050; this design is macOS-only by intent, not by omission
- Keyboard shortcuts and focus order
- Inspector: search, copy-as-cURL, empty and error states
- Per-tunnel vs global inspector scope — pick one before building
