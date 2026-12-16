# Decisions

> **The frontend was removed from this tree on 2026-12-03 and has since come back in a new form.** The
> site is `apps/web` again, built by vinext (ADR-0081), and the desktop app is being ported to pure
> Rust (`docs/DESKTOP_PORT.md`). Entries that mention Tauri, OpenNext or `next build` describe the old
> frontend, which is recoverable from nport-link `main` @ `ce13b61`.

Append-only log of architecture decisions. **Read this before proposing a change to anything it covers** — these are settled, and re-litigating them wastes time.

Format: one screen maximum per entry. Anything longer becomes its own document that the entry links to. Never edit a decision's Context or Decision after it is accepted; supersede it with a new entry instead.

New entries: next number, status `Accepted`, and a one-line entry in the index.

| # | Decision | Status |
| --- | --- | --- |
| 0001 | Rewrite as v3 from scratch | Accepted |
| 0002 | Reimplement the connector protocol in Rust; ship no `cloudflared` | Accepted |
| 0003 | Rust for the CLI | Accepted |
| 0004 | Tauri v2 for the desktop app | Superseded by 0074 |
| 0005 | Hono on Workers for the API | Accepted |
| 0006 | Next.js + OpenNext on Workers, retiring Pages | Superseded by 0081 |
| 0007 | Account-free forever | Accepted |
| 0008 | One monorepo: pnpm + Cargo workspaces | Accepted |
| 0009 | zod-first API contract, generated into Rust | Accepted |
| 0010 | No shared React UI package; share design tokens only | Accepted |
| 0011 | Durable Objects with SQLite for lease state | Accepted |
| 0012 | Distribute through every channel; npm via optional platform packages | Accepted, amended by 0102 |
| 0013 | Biome replaces ESLint + Prettier | Accepted |
| 0014 | Tailwind v4, CSS-first tokens | Accepted |
| 0015 | One GA4 property; no CLI analytics by default | Accepted |
| 0016 | Delete `TODO.md`; GitHub Issues + ROADMAP replace it | Accepted |
| 0017 | HTTP/2 transport as protocol fallback; `cloudflared` shim as last resort | Accepted |
| 0018 | Machine-readable error codes; never match on message strings | Accepted |
| 0019 | Locale auto-detection; never prompt | Accepted |
| 0020 | Datagrams out of scope for 3.0 | Accepted |
| 0021 | shadcn/ui + TanStack Virtual for the desktop frontend | Superseded by 0074 |
| 0022 | Phase 0 toolchain: exact pins, lefthook, root-level Biome | Accepted |
| 0023 | Frontend e2e with visual regression; tests enforced by a Stop hook | Accepted |
| 0024 | Confine `capnp-rpc`'s non-`Send` region behind a thread boundary | Accepted |
| 0025 | A purpose-built Rust emitter instead of `typify` | Accepted |
| 0026 | Derived tunnel names are the saga's idempotency key | Accepted |
| 0027 | Redeemed proof-of-work challenges are recorded | Accepted |
| 0028 | Proof-of-work difficulty escalates per source, not globally | Accepted |
| 0029 | The control-plane client speaks HTTP itself, rather than adding an HTTP stack | Accepted |
| 0030 | Tauri's transitive licences and advisories, scoped rather than blanket-allowed | Accepted |
| 0031 | A registry of independent nodes, rather than one control plane | Accepted, refined by 0049, amended by 0054 |
| 0032 | The connector token is fetched from its own endpoint, and an inline one still accepted | Accepted |
| 0033 | Source identity is keyed on an IPv6 prefix, not a full address | Accepted |
| 0034 | Resource bounds on request input live in the contract, not in callers | Accepted |
| 0035 | DNS-over-TLS discovery fallback, on the workspace's single crypto provider | Accepted |
| 0036 | The deny list answers two questions; cleanup gets the narrower one | Accepted |
| 0037 | The heartbeat interval is discovered from `/v1/meta`, not hardcoded | Accepted |
| 0038 | Staging is a separate Cloudflare account, not a separate zone | Accepted |
| 0039 | Terraform manages infrastructure; it never mints a credential CI could use | Accepted |
| 0040 | Terraform owns every runtime secret; CI holds only the keys to the state | Accepted |
| 0041 | A bootstrap root creates the state bucket, so only one credential is human-made | Accepted |
| 0042 | State lives in HCP Terraform, not in an object store | Superseded by 0120 |
| 0043 | Terraform generates secrets, but never a Cloudflare credential | Accepted |
| 0044 | Federation comes next, ahead of the website and the desktop app | Accepted |
| 0045 | The subdomain mirror is hand-written logic over generated constants | Accepted |
| 0046 | The registry gets its own OpenAPI document, and capacity is probed rather than claimed | Superseded in part by 0049 |
| 0047 | Worker plumbing shared in a package, rather than imported across deployables | Accepted |
| 0048 | Prerendered pages are served from Workers Static Assets, and e2e drives the Worker | Accepted |
| 0049 | One hostname per deployment: a gateway Worker, service bindings, and heartbeat registration | Accepted |
| 0050 | The desktop glass is opt-in per platform; opaque is the default | Accepted |
| 0051 | The config file's schema lives in `crates/core`; each consumer owns its own I/O | Accepted |
| 0052 | Capacity is measured against the zone, not configured | Accepted |
| 0053 | `docs/TASKS.md` is the work queue, amending ADR-0016 | Accepted |
| 0054 | Node enrolment is authenticated, because the relay makes the directory load-bearing | Accepted |
| 0055 | Nodes are ours alone: no third-party node, and no account to connect | Superseded by 0076 |
| 0056 | The Tauri IPC boundary stays hand-typed, with a test instead of a generator | Accepted, amends 0009 |
| 0057 | CI runs in a public repository; the private tree keeps only what holds a secret | Superseded by 0080 |
| 0058 | The deploy pipeline moves to the public repository too, credentials and all | Superseded by 0080 |
| 0059 | The self-service node path is deleted, not just uninvited | Superseded by 0076 |
| 0060 | Deploying is a versioned release, not a consequence of pushing | Accepted, amends 0057 |
| 0061 | The theme follows the OS, and Windows keeps its own title bar | Accepted, closes DEC-5 · theme half superseded by 0106 |
| 0062 | The GitHub star count is fetched; it was never invariant 1's question | Accepted, refines 0015 |
| 0063 | An in-flight streaming `Response` keeps a Durable Object resident | Accepted, answers REL-1 |
| 0064 | 3.0 ships unsigned; the installer is drag-to-Applications | Accepted, answers OPS-8 |
| 0065 | Supporter accounts are not built; DEC-3 closes for invariant 1 | Accepted, closes DEC-3 |
| 0066 | Invariant 7 covers the HTTP API; the relay frame format is a second authority | Superseded by 0077 |
| 0067 | A sponsored card may be fetched; it carries no identity | Accepted, answers DEC-4 |
| 0068 | NPort is not open source; the MIT licence is withdrawn | Accepted, closes DEC-6 |
| 0069 | `crates/core` gets a WebSocket client, which `crates/protocol` is still forbidden | Superseded by 0077 |
| 0070 | The site embeds the desktop app as a built bundle in an iframe, not as imported components | Superseded by 0074 — there is no web bundle to embed |
| 0071 | Provisioning pushes an ingress config; tunnels stay remotely managed | Accepted, fixes defect 199 |
| 0072 | Desktop browser tier is WebdriverIO; its WebDriver server never ships | Superseded by 0074, found defect 206 |
| 0073 | Dependencies refreshed for 40 advisories; MSRV 1.88 | Accepted |
| 0074 | The desktop app is pure Rust: egui + eframe, no WebView | Accepted, supersedes 0004, 0021, 0070, 0072 |
| 0075 | Two repositories: everything private in `nport-server`, the node and the client app published | Superseded by 0080 |
| 0076 | Anyone may run a node and list it, by proving their domain; the registry stays private | Accepted, **supersedes 0055 and 0059** · decided by the project owner |
| 0077 | The relay is removed; the Cloudflare connector is the only data plane | Accepted, **supersedes 0066 and 0069** · decided by the project owner |
| 0078 | The whole repository is published, under one licence | Accepted, **amends 0068, 0075 and 0076** · **amended by 0080** · decided by the project owner |
| 0079 | One machine stays at three tunnels: IPv4 only, mapped addresses folded, PoW priced by load | Accepted, **amends 0028 and 0033** · decided by the project owner |
| 0080 | One public repository: work, CI and deploys all happen in `tuanngocptn/nport` | Accepted, **supersedes 0057, 0058 and 0075**, **amends 0078** · decided by the project owner |
| 0081 | The site comes back into this tree, built by vinext instead of Next + OpenNext | Accepted, **supersedes 0006**, **refines 0048** · decided by the project owner |
| 0082 | The desktop app updates itself from GitHub Releases, verified with NPort's own ed25519 key | Accepted · decided by the project owner |
| 0083 | Local dev runs the three backend Workers in one process on one port | Accepted, **refines 0049** · decided by the project owner |
| 0084 | The site's live demo is the desktop app compiled to WebAssembly | Accepted, **refines 0074** · decided by the project owner |
| 0085 | The CLI wears v2's look when a person is watching, and stays plain everywhere else | Accepted, **refines 0019** · decided by the project owner |
| 0086 | The CLI ships through GitHub Releases, a Homebrew tap, winget and an apt repository on R2 | Accepted · decided by the project owner |
| 0087 | The CLI is a library in `crates/cli` and a thin binary in `apps/cli`, like the desktop app | Accepted · decided by the project owner |
| 0088 | The site's download buttons are `/download/<target>`, a redirect read from the desktop updater's manifest | Accepted |
| 0089 | Launch at login is a per-user OS entry, and Windows writes it through `windows-registry` | Accepted · decided by the project owner |
| 0090 | The desktop app keeps an optional menu bar icon, through `tray-icon` | Accepted · decided by the project owner |
| 0091 | CI credentials live in HCP Terraform; GitHub holds only the token that opens it | Superseded by 0120 · decided by the project owner |
| 0092 | The menu bar icon reaches Linux as a StatusNotifierItem, through `ksni` | Accepted · decided by the project owner |
| 0093 | A tunnel can forward to any host the user's machine reaches, chosen with `--host` | Accepted · decided by the project owner |
| 0094 | A node reads its record budget from the zone's plan, and reports its per-source limits | Accepted, **amends 0052** · decided by the project owner |
| 0095 | The gateway's hostname is the operator's choice; tunnels stay one label under the zone | Accepted · decided by the project owner |
| 0096 | A node's id is derived from its domain, never configured | Accepted · decided by the project owner · amended by 0117 |
| 0097 | Nodes update themselves from a signed release, on by default | Accepted · decided by the project owner |
| 0098 | A node release reaches `node-stable` only through a staging canary | Accepted, **amends 0097** · decided by the project owner |
| 0099 | One HCP workspace per environment, in remote execution mode | Superseded by 0120 · decided by the project owner |
| 0100 | The updater is a Worker of its own, and never updates itself | Accepted, **amends 0097, 0098** · decided by the project owner |
| 0101 | The CLI updates from a signed manifest, and replaces itself only where no package manager owns it | Accepted · decided by the project owner |
| 0102 | npm as built: six platform packages, a shim that forwards no Ctrl+C, no download fallback | Accepted, **amends 0012, 0101** |
| 0103 | Two Vietnamese voices, and the OS locale for whoever has not chosen | Accepted · decided by the project owner |
| 0104 | A node describes itself and reserves its own names | Accepted · decided by the project owner |
| 0105 | `nport --mcp`: an MCP server in the CLI, hand-written, crediting under every URL | Accepted · decided by the project owner |
| 0106 | Settings gets an Appearance choice; the default still follows the OS | Accepted · decided by the project owner |
| 0107 | The site in all four languages, one URL per page each | Accepted · decided by the project owner |
| 0108 | The gateway is `gw.<zone>`, and v3 production is rehearsed beside v2 before the launch | Accepted · decided by the project owner |
| 0109 | Every user-facing word rewritten in a plain voice | Accepted · decided by the project owner |
| 0110 | A node may set no time limit, and `0` on the wire says so | Accepted · requested by the project owner |
| 0111 | A server is described by its domain: no name, no region | Accepted · decided by the project owner |
| 0112 | One API token for an operator's node and updater | Accepted · decided by the project owner |
| 0113 | The desktop app ships installers: a DMG, an Inno Setup installer and a .deb in the apt repository | Accepted · decided by the project owner, **amends 0064, 0082, 0086** |
| 0114 | An operator leaves one line for the people using their server | Accepted · decided by the project owner, **amends 0104** |
| 0115 | Staging is also a node in production's directory | Accepted · decided by the project owner |
| 0116 | Two NPort servers can share a Cloudflare account | Accepted · decided by the project owner, **supersedes 0115 once node.nport.online serves** |
| 0117 | The registry refuses a node id that is not its domain's hash; `--node` takes the domain too | Accepted · decided by the project owner |
| 0118 | Windows builds carry the C runtime inside the exe | Accepted · requested by the project owner |
| 0119 | On macOS, the desktop app leaves the Dock while it sits in the menu bar | Accepted · requested by the project owner |
| 0120 | State in R2, credentials in Infisical, CI signs in with OIDC | Accepted · decided by the project owner |
| 0121 | The site's demo shows the real servers, through a cached `/api/nodes` | Accepted · requested by the project owner |

---

## ADR-0001 — Rewrite as v3 from scratch

**Date** 2026-08-03 · **Status** Accepted

**Context.** v2 (`main`) worked and had 668 stars, but its foundations were wrong in ways that could not be patched incrementally: the backend had no storage, so ownership, timing, and liveness were all inferred from the Cloudflare API; the error taxonomy was string prefixes inside HTTP 500; and the CLI was a Node wrapper supervising a Go binary by scraping its stderr. Fixing any one of these meant changing all of them.

**Decision.** Rewrite all four surfaces on the `v3-new-architect` branch. Keep the product promise (one command, custom subdomain, free, no account) and the brand; keep nothing else.

**Consequences.** A long period with no shippable artifact, mitigated by the phased roadmap and gates in `docs/ROADMAP.md`. v2 stays deployed and supported until the Phase 6 sunset. Existing users keep `npm i -g nport` working (ADR-0012).

**Rejected.** Incremental migration — the storage and error-taxonomy changes are breaking and touch every component, so incrementalism buys nothing.

---

## ADR-0002 — Reimplement the connector protocol in Rust; ship no `cloudflared`

**Date** 2026-08-03 · **Status** Accepted

**Context.** v2 downloaded a ~50 MB Go binary from `releases/latest` with **no checksum verification**, cached it inside the npm package directory, and accreted five layers of permission workarounds across 2.1.3–2.1.5 (Windows `spawn UNKNOWN`, Linux `EACCES`, root-owned files after `sudo npm i -g`). It inferred tunnel health by substring-matching stderr and passed the tunnel token in argv, where any local user could read it via `ps`. Traffic inspection was impossible because the tunnel was opaque.

**Decision.** Implement the Cloudflare Tunnel connector protocol natively in `crates/protocol`. No `cloudflared` binary is shipped or downloaded by the default build.

**Consequences.** The highest-risk decision in v3, made deliberately. Deletes an entire class of bugs, yields a single static binary, and makes traffic inspection free — but we now own a protocol Cloudflare can change without notice, and a break affects every installed client at once (`docs/ARCHITECTURE.md` §5). Mitigated by `protocol-canary.yml`, the ADR-0017 fallback ladder, and gate G1.

**Accepted legal risk.** cloudflared is Apache-2.0, which permits reimplementation and copying its `.capnp` schema with attribution and NOTICE. The *edge service*, however, is governed by [cloudflare.com/terms](https://www.cloudflare.com/terms/), and the client licence does not by itself authorize connecting a non-Cloudflare client to Cloudflare's edge. No technical measure against third-party clients exists in the source. This is a maintainer's business decision, knowingly accepted, and noted in the README so contributors are not surprised.

**Rejected.** Continuing to supervise `cloudflared` (not a native app, keeps every bug above); CGO-linking it (worst of both).

---

## ADR-0003 — Rust for the CLI

**Date** 2026-08-03 · **Status** Accepted

**Context.** v2's CLI needed Node ≥20, shipped an esbuild bundle plus a downloaded binary, and paid Node's startup cost on every invocation.

**Decision.** Rewrite the CLI in Rust as a single static binary.

**Consequences.** No runtime dependency, fast startup, and the same language as the connector — so `crates/core` is shared with the desktop app instead of reimplemented. Cross-compilation for 8 targets becomes a release-pipeline concern (`docs/RELEASE.md`). Contributors need a Rust toolchain.

---

## ADR-0004 — Tauri v2 for the desktop app

**Date** 2026-08-03 · **Status** Superseded by ADR-0074, 2026-12-03

**Context.** Not every user wants a terminal, and the native connector makes a traffic inspector nearly free — `crates/core` already sees every request.

**Decision.** Build `apps/desktop` with Tauri v2: Rust backend linking `crates/core` directly, React frontend in the system WebView.

**Consequences.** Small installers, no bundled Chromium, and zero duplicated tunnel logic. Costs per-platform signing and notarization, and WebView differences across platforms. Deliberately built last (`docs/ROADMAP.md` Phase 4) so it consumes a stable `core` API.

**Rejected.** Electron (bundle size, and it would not share `core`).

---

## ADR-0005 — Hono on Workers for the API

**Date** 2026-08-03 · **Status** Accepted

**Context.** v2's Worker had no router at all — it dispatched on HTTP method, so `POST /` created a tunnel and `POST /anything` did too. No versioning, no `/health`.

**Decision.** Hono on Cloudflare Workers, with real path routing under `/v1`, and `@hono/zod-validator` wired to the ADR-0009 contract.

**Consequences.** Proper routing, middleware, and per-route validation. Stays on Workers, so Durable Objects (ADR-0011) are available. A legacy shim keeps v2's method dispatch alive until sunset.

---

## ADR-0006 — Next.js + OpenNext on Workers, retiring Pages

**Date** 2026-08-03 · **Status** Superseded by ADR-0081 (the build tool; Next.js App Router source stays) · **Refined by** ADR-0048

ADR-0048 adds the piece this one got wrong by omission: OpenNext needs an incremental cache to *serve*
prerendered pages, not only to revalidate them. Without one, every `generateStaticParams` route 404s on
the deployed Worker while building and testing clean.

**Context.** v2's site was `home.html` minified into a **committed** `index.html` artifact by a custom `minify.js`. CI ran `npm run minify` but never `build:css`, and the CSS it inlined was gitignored — so deploys depended on a file that had to have been built locally.

**Decision.** Next.js deployed to a Worker via `@opennextjs/cloudflare`. Retire the `nport-site` Pages project.

**Consequences.** Real component structure, MDX user docs, and generated error-code pages. No committed build output. Both surfaces now run on Workers, so one deploy story. Requires an apex DNS cutover — checklist in `docs/OPERATIONS.md`.

---

## ADR-0007 — Account-free forever

**Date** 2026-08-03 · **Status** Accepted · **Refined by** ADR-0065

**Context.** Accounts would enable reserved subdomains, longer tunnels, and a dashboard. They would also require a user database, auth, password resets, GDPR obligations, and would break the `npx nport 3000` pitch the project is known for.

**Decision.** No accounts, no auth, no signup — ever. The site stays marketing plus docs; the desktop app is local-only.

**Consequences.** Abuse control must work without identity, which forces the proof-of-work and `ownerToken` design in `docs/ARCHITECTURE.md` §7. No reserved subdomains, no premium tier, no dashboard. Zero user data to leak and no auth code to get wrong.

**Rejected.** Optional accounts — every "optional" auth system becomes load-bearing, and it would put a user database in a project whose main privacy property is not having one.

---

## ADR-0008 — One monorepo: pnpm + Cargo workspaces

**Date** 2026-08-03 · **Status** Accepted

**Context.** Four deliverables share an API contract and a brand; two share `crates/core`.

**Decision.** One repository. pnpm workspace over `apps/*` and `packages/*`; Cargo workspace over `crates/*` and `apps/desktop/src-tauri`. Turborepo kept thin — five tasks.

**Consequences.** One CLAUDE.md set, one CI, atomic cross-language changes. `apps/desktop` belongs to **both** workspaces, which surprises people and is called out in `apps/desktop/CLAUDE.md`. Turbo's real payoff is `--filter=...[origin/main]`, replacing v2's hand-maintained `paths:` blocks.

**Rejected.** Separate repos — the wire contract would need cross-repo versioning, and there would be no single entry point for an agent.

---

## ADR-0009 — zod-first API contract, generated into Rust

**Date** 2026-08-03 · **Status** Accepted · **Amended by** ADR-0025, ADR-0056

**Context.** Three consumers must agree on the API: the Rust CLI, the TS Worker, and the website. v2 had no shared definition, so the CLI matched error strings the server produced by convention.

**Decision.** `packages/contract` is the single authority: zod schemas, route definitions, and the error registry. It generates `schema/nport-node.openapi.json`, which generates `crates/contract` via `typify`. CI fails on drift.

The general rule: **the authority for a boundary is whichever side owns the invariants.** The server validates input, so the API contract is TS-first. Rust owns Tauri IPC command signatures, so that boundary generates the other way (`tauri-specta`). The connector wire protocol is Rust-only and hand-written — TS never speaks it.

**Consequences.** One definition yields runtime validation, TS types, OpenAPI, and Rust types. Two codegen tools, justified because the rule picking between them is one sentence.

**Rejected.** `ts-rs`/`schemars`/`specta` as the API authority — they emit types only, leaving hand-written validators to drift from generated types, which is exactly the bug class v2 shipped. TypeSpec — a third toolchain for six endpoints.

---

## ADR-0010 — No shared React UI package; share design tokens only

**Date** 2026-08-03 · **Status** Accepted

**Context.** `apps/web` and `apps/desktop` are both React, which suggests a `packages/ui`.

**Decision.** No `packages/ui`. Share `packages/design-tokens` — plain CSS holding the palette as a Tailwind v4 `@theme` block plus font declarations.

**Consequences.** Brand stays in lockstep with zero component coupling and no build step. The two targets have almost nothing genuinely in common: the site is RSC/SSR on workerd, SEO-critical, preferring zero client JS, with marketing sections that will never be reused; the desktop app is a CSR SPA in a WebView whose components are a virtualized request table and a JSON tree viewer. A shared library would impose a build step and a lowest-common-denominator API to share perhaps three primitives. Promoting a shared package later is cheap; untangling a premature one is not.

---

## ADR-0011 — Durable Objects with SQLite for lease state

**Date** 2026-08-03 · **Status** Accepted

**Context.** v2 stored nothing. Ownership was "a tunnel with this name exists", expiry was the CF API's `created_at`, and liveness was CF's `status` field. This caused subdomain takeover, concurrent-create races, a bypassable client-side time limit, and a cleanup ceiling of ~480 teardowns/day.

**Decision.** A `SubdomainLease` Durable Object per normalized subdomain (`idFromName`), plus a singleton `Registry` DO, both SQLite-backed.

**Consequences.** A DO is single-threaded, so concurrent claims for one subdomain serialize by construction — no locking protocol, no CAS loop, no race. Per-object alarms make expiry self-driven, so teardown scales with tunnel count. SQLite-backed DOs are free-plan eligible (Apr 2025). Requires a migration entry in `wrangler.jsonc`, and DO alarms are at-least-once, so handlers must be idempotent.

**Rejected.** KV — eventually consistent with no compare-and-set, so it cannot prevent a double-claim. D1 alone — `UNIQUE` gives atomicity but D1 has no timers, putting expiry back on the cron and reintroducing the ceiling.

---

## ADR-0012 — Distribute through every channel; npm via optional platform packages

**Date** 2026-08-03 · **Status** Accepted

**Context.** `npm i -g nport` is how every existing user installs, and the npm listing is a real discovery channel. But v2's postinstall downloaded a binary, which is why its own CI had to run `npm ci --ignore-scripts`.

**Decision.** Ship through npm, crates.io, a Homebrew tap, Scoop, and GitHub Releases with build-provenance attestation. On npm, publish eight `@nport/cli-<platform>` packages and list them as `optionalDependencies` of `nport`, whose `bin` is a small shim resolving and spawning the right one. **No postinstall.**

**Consequences.** `npm i -g nport` keeps working unchanged, install needs no network beyond the registry, `--ignore-scripts` works, and results cache. This is the esbuild/swc model. Costs a nine-package publish ordering (platforms before shim), generated by `cargo xtask npm-packages`. One deliberate fallback: if no platform package resolves, fetch from Releases with SHA-256 verification **on first invocation, not at install** — confining the failure to exotic platforms and never breaking CI.

**Rejected.** `cargo-dist` for the npm layer — its npm installer uses a postinstall downloader, the exact thing being escaped. Still reasonable for shell/PowerShell installers later.

---

## ADR-0013 — Biome replaces ESLint + Prettier

**Date** 2026-08-03 · **Status** Accepted

**Decision.** Biome as the sole formatter and linter for all TS/TSX/JSON/JSONC.

**Consequences.** One binary, one config, fast, with native JSONC support (needed for `wrangler.jsonc`). `useImportType` and import organization encode v2's conventions mechanically instead of in prose. Loses `@next/eslint-plugin-next`, an acceptable trade for a marketing site rather than running two Node linting toolchains.

---

## ADR-0014 — Tailwind v4, CSS-first tokens

**Date** 2026-08-03 · **Status** Accepted

**Decision.** Tailwind v4 via `@tailwindcss/postcss`, no `tailwind.config.js`. v2's palette moves verbatim into `packages/design-tokens/tokens.css` as `@theme`; v3's `darkMode: 'class'` becomes `@custom-variant dark (&:where(.dark, .dark *))`.

**Consequences.** Both React targets share **one plain-CSS token file** instead of importing a JS config object across a workspace boundary — no duplicated theme config, and no build-order dependency between `packages/design-tokens` and its consumers. Requires Tailwind v4 idioms rather than v3 config objects.

> Corrected by ADR-0021. This entry originally claimed the token format let `apps/desktop` consume the palette *with no Tailwind build*. That is wrong: the desktop app runs its own Tailwind v4 build. The CSS-first choice is still right, for the reason stated above.

---

## ADR-0015 — One GA4 property; no CLI analytics by default

**Date** 2026-08-03 · **Status** Accepted · **Refined by** ADR-0062, ADR-0067

**Context.** v2's site loaded **two** GA4 properties (gtag `G-JJHG4DP1K9` and Firebase `G-8MYXZL6PGD`), double-counting every visit, with a Firebase web API key committed in HTML. The CLI sent analytics **on by default with no notice**, and shipped both the GA4 measurement ID *and its API secret* in the published bundle, with a `client_id` derived from hostname and home directory.

**Decision.** One GA4 property on the website. The CLI ships **no** analytics. If usage counting is ever wanted, it is a coarse opt-in `NPORT_TELEMETRY=1` counter with no machine identifier.

**Consequences.** Less usage data, which for an account-free privacy-oriented tool is the right trade. Retires one GA4 property; note the retirement in `docs/OPERATIONS.md`. No secret ever lives in a client artifact (invariant 4).

---

## ADR-0016 — Delete `TODO.md`; GitHub Issues + ROADMAP replace it

**Date** 2026-08-03 · **Status** Accepted · **Amended by** ADR-0053

**Context.** v2's `TODO.md` had multi-hundred-line entries duplicating `docs/`, and referenced paths like `packages/cli/src/tunnel.ts` and `server/src/index.js` that did not exist in the tree.

**Decision.** No `TODO.md`. `docs/ROADMAP.md` holds phases and gates only; individual work is GitHub Issues labelled `phase-N`.

**Consequences.** A flat markdown task file in a repo with an issue tracker always rots. Issues give assignment, discussion, and PR links for free.

---

## ADR-0017 — HTTP/2 transport as protocol fallback; `cloudflared` shim as last resort

**Date** 2026-08-03 · **Status** Accepted

**Context.** ADR-0002 is high-risk, and gate G1 might fail. Discovering that with no fallback would sink the release.

**Decision.** A two-rung ladder, designed in from the first commit so no rung is a rewrite.

1. **HTTP/2 transport.** cloudflared's own automatic fallback from QUIC, so the edge supports it. It shares the entire registration, capnp, and metadata layer with QUIC but needs no QUIC stack — sidestepping post-quantum TLS, datagrams, and `quinn`↔`quic-go` interop at once. `crates/protocol/src/h2.rs` implements the same `Transport` trait.
2. **`CloudflaredConnector`.** `crates/core::connector::Connector` is a trait from the first commit, with `NativeConnector` and a feature-gated `CloudflaredConnector` that downloads and spawns the Go binary.

**Consequences.** If G1 fails, 3.0 ships with `CloudflaredConnector` as default and `--experimental-native` opt-in, and **everything else in v3 — the Rust CLI, Hono API, Next.js site, Tauri app, and every v2 fix — ships on schedule.** The trait boundary costs roughly 80 lines and buys the entire release. `h2.rs` must keep compiling even while unused.

**Rejected.** CGO-linking cloudflared; a self-hosted non-Cloudflare data plane (both change the cost model and the value proposition).

---

## ADR-0018 — Machine-readable error codes; never match on message strings

**Date** 2026-08-03 · **Status** Accepted

**Context.** v2 returned **HTTP 500 for everything** — including "subdomain in use", "subdomain reserved", and malformed JSON — with the taxonomy encoded as prefixes inside the human-readable message. The CLI matched with `String.includes` against `'SUBDOMAIN_PROTECTED:'`, `'currently in use'`, `'already exists and is currently active'`, and `'[1013]'`. Changing any message broke the client, and `api.ts` built chalk-coloured English help text inside `Error.message`, bypassing i18n entirely.

**Decision.** Every error is `{error:{code, message, details?, requestId, docsUrl}}` with a correct HTTP status. Codes are one enum in `packages/contract`, generated into Rust and into `docs/ERRORS.md`. **Clients match the code, never the message.** All presentation and translation happen in `apps/cli`; `crates/core` never formats for humans.

**Consequences.** Messages become freely editable and translatable. Every error gets a stable documentation anchor the CLI can link to.

---

## ADR-0019 — Locale auto-detection; never prompt

**Date** 2026-08-03 · **Status** Accepted · **Refined by** ADR-0085

**Context.** v2 blocked first run on an interactive `readline` language prompt with **no TTY check**, so it hung in CI, Docker, and any non-interactive pipeline. Worse, it ran *before* the `--version` check, so `nport -v` hung on a fresh install.

**Decision.** Keep en/vi/es. Resolve in order: `--lang` → `NPORT_LANG` → config file → `$LC_ALL`/`$LC_MESSAGES`/`$LANG` on Unix, `GetUserDefaultLocaleName` on Windows → `en`. **Never prompt.** Nothing blocks `--help` or `--version`.

**Consequences.** Keeps the multilingual reach the README advertises while deleting a whole class of hangs. Language becomes a config value users set explicitly, not something the tool interrogates them about.

---

## ADR-0020 — Datagrams out of scope for 3.0

**Date** 2026-08-03 · **Status** Accepted

**Context.** The connector protocol carries UDP and ICMP over QUIC datagrams, in two incompatible framings (v2 suffixes metadata; v3 prefixes a type byte) plus a `SessionManager` RPC surface.

**Decision.** HTTP and WebSocket only. Advertise `support_datagram_v2` and never send or expect a datagram.

**Consequences.** Removes a large fraction of the protocol from the Phase 1 spike, materially improving the odds at gate G1. NPort has never supported TCP/UDP tunnelling, so nothing regresses. Revisit only after the native connector is proven in production.

---

## ADR-0021 — shadcn/ui + TanStack Virtual for the desktop frontend

**Date** 2026-08-03 · **Status** Superseded by ADR-0074, 2026-12-03 · **Refined by** ADR-0050

ADR-0050 settles what this one left open by omission: the design it dresses those components in is
built on `backdrop-filter`, and that decides the app's appearance on Linux.

**Context.** ADR-0004 chose Tauri v2 with a React frontend and ADR-0014 chose Tailwind v4, but no component library was named — leaving the two hardest pieces of `apps/desktop` unspecified. Its real UI is not a marketing page: a virtualized request table over a ring buffer that can hold thousands of exchanges, a JSON tree viewer, keyboard-driven navigation, and a tray menu.

**Decision.** React with **shadcn/ui** (Radix primitives, components copied into the repo as source) and **TanStack Virtual** for the request table. The JSON tree viewer is hand-written. `apps/desktop` runs its own Tailwind v4 build over `packages/design-tokens`.

**Consequences.**

- shadcn components are **vendored source, not a dependency**, styled with Tailwind utilities that read our `@theme` tokens directly. Nothing to reconcile against a third-party theme provider, and no runtime CSS-in-JS in a WebView.
- Radix gives accessible primitives and keyboard navigation, which the app's design already promises rather than treats as optional.
- `src/components/ui/` is vendored upstream code. It is exempt from the usual "don't vendor" instinct but **not** from review — upgrades are manual and deliberate.
- **This corrects ADR-0014**, which claimed the CSS-first token format let the desktop app skip a Tailwind build. It does not; shadcn components are Tailwind utility classes. The token file is still shared as plain CSS and each target builds Tailwind over it.
- WebKitGTK is the oldest of the three engines we ship against, so very recent CSS needs checking on Linux before release. shadcn's output is conservative enough that this rarely bites.

**Rejected.** *Mantine, MUI, Chakra* — each ships a theming system that would have to be made to agree with `packages/design-tokens` instead of simply consuming it, plus a runtime styling cost (ADR-0010). *Svelte 5* — genuinely smaller and faster in a WebView, but a second framework alongside the Next.js site doubles the idiom surface for a solo maintainer, and the desktop app is Phase 4, so it is the code touched least often and remembered worst. *Off-the-shelf JSON viewers* — all bring styling that would be overridden anyway, for a recursive component over a value whose shape we already control.

---

## ADR-0022 — Phase 0 toolchain: exact pins, lefthook, root-level Biome

**Date** 2026-08-03 · **Status** Accepted

**Context.** Earlier ADRs named tools (Biome, Turborepo, pnpm, Tailwind v4) but not versions, and Phase 0 has to choose several things no ADR covers. Left unrecorded, the next contributor re-derives them or drifts.

**Decision.** Versions are pinned exactly, not by range:

| | Version | Where |
| --- | --- | --- |
| pnpm | `10.34.5` | `packageManager`, via Corepack |
| Node | `24` for dev and CI | `.nvmrc`; `engines` floor is `>=22.12.0` |
| Rust | `1.97.1` exact, MSRV `1.88` (was `1.85`; ADR-0073) | `rust-toolchain.toml` |
| TypeScript | `7.0.2` | `pnpm-workspace.yaml` catalog |
| Biome | `2.5.6` | root `devDependencies` |
| Turborepo | `2.10.8` | root `devDependencies` |
| Vitest | `4.1.10` | catalog; matches `@cloudflare/vitest-pool-workers` 0.20's peer range |
| lefthook | `2.1.10` | root `devDependencies` |

Plus six calls worth writing down:

- **`engines.node` is `>=22.12.0`, not `>=24`.** 24 is what `.nvmrc` and CI use; the floor is the oldest version that actually works, so a contributor on the previous LTS is not blocked by a number rather than a real incompatibility.
- **`pnpm lint` is one root-level Biome pass, not a Turborepo task.** One process over every file beats orchestrating several and needs no per-package config, so Turbo owns four tasks — `build`, `typecheck`, `test`, `codegen`.
- **pnpm `catalog:` is the JS analogue of `[workspace.dependencies]`.** Same rule in both languages: a version is declared once at the root.
- **`minimumReleaseAge: 1440`.** No dependency is installed within a day of publication. A compromised release is usually yanked within hours, and nothing here needs a package the day it ships.
- **lefthook, and it enforces the commit format.** One Go binary, no Node startup per hook, and it runs Biome and `cargo fmt` jobs in parallel from one config. A `commit-msg` job checks `type(scope): description` because `git-cliff` builds `CHANGELOG.md` from those subjects, so the format is load-bearing rather than a style preference. The `cargo fmt` job is guarded on `cargo` existing, so a docs- or web-only contributor needs no Rust toolchain to commit.
- **`crates/core` denies `clippy::print_stdout`, `print_stderr`, and `exit` in its crate root.** Invariant 5 was previously a rule someone had to remember; now the build enforces it.

**Consequences.** Every crate carries `publish = false` until Phase 3, so an empty stub cannot reach crates.io by accident. The rustls crypto provider is deliberately *not* pinned — offering `X25519MLKEM768` needs aws-lc-rs but the two musl release targets are where that linkage breaks, so Phase 1 decides it with evidence (`docs/PROTOCOL.md` §5, risk P3). TypeScript 7 is the current release and nothing consumes it yet; if Next.js or OpenNext disagree in Phase 2c, that is a catalog edit, not a decision to revisit.

**Rejected.** *Version ranges* — a caret range means CI and a contributor's machine can run different linters, and "works on mine" is the failure this repo can least afford. *husky* — a Node process per hook, and its config is shell scripts in a directory rather than one file. *Per-package Biome configs* — nothing to configure differently, and four more files to keep in sync.

---

## ADR-0023 — Frontend e2e with visual regression; tests enforced by a Stop hook

**Date** 2026-08-03 · **Status** Accepted · **Supersedes** part of `docs/TESTING.md` § Deliberately untested · **Refined by** ADR-0048 · **Amended by** ADR-0057, ADR-0072

ADR-0048 pins down what "asserting a deployed route end to end" has to mean for `apps/web`: the e2e
tier drives the **built Worker**, not `next dev`. No tier that reads `.next/` can see a fault in how
the Worker reads its own output, which is the fault that prompted it.

**Context.** `docs/TESTING.md` covers the API, the connector, and shared validators well, but `apps/web` had no test tier at all — its only entry under "Deliberately untested" read *"Marketing page visual appearance. No screenshot tests; the churn cost exceeds the value."* That reasoning was about **appearance**, and it quietly left **behaviour** uncovered too: whether `/docs/[slug]` resolves, whether `/errors/[code]` renders for a real code, whether the dark-mode toggle works, whether the four JSON-LD blocks are actually emitted. Those are load-bearing for a site whose entire job is discovery and self-service support.

Separately, the testing policy existed only as prose. Nothing made it happen.

**Decision.** Two parts.

1. **`apps/web` gets Playwright e2e, including visual regression.** Behavioural assertions plus `toHaveScreenshot()`. One tool covers both, and Playwright pins its own browser builds, which is what makes a visual baseline stable enough to be worth having.

2. **A `Stop` hook enforces the policy.** `.claude/hooks/require-tests.sh` blocks a turn that changed source in an area without touching that area's tests. Per-area granularity, not per-file. It blocks **once** per unique set of untested areas per session, so a legitimate exception costs one message instead of an unbreakable loop. The area→tier mapping lives in `.claude/skills/testing-policy/SKILL.md`.

**Consequences.**

- The churn objection was real and is answered by constraint, not by optimism: visual snapshots run on **one** OS in CI, because font rasterisation differs across platforms and a baseline that drifts per-runner is the exact failure the original decision feared. Dynamic regions get masked rather than tolerated.
- `apps/desktop` is **not** in scope. Playwright cannot drive a Tauri WebView; that needs `tauri-driver` with WebdriverIO. The app has since gained a Vitest tier over its pure state and `cargo test` over its Rust half, but **neither renders anything** — `docs/TESTING.md`'s "Tauri WebView rendering is manual per platform" still stands, and by Phase 4's fourth screen it is the largest untested surface in the repository.
- Enforcement is a proxy — it checks that a test artifact changed, not that coverage improved. Stated plainly in the skill, because a proxy people game is worse than no proxy.
- Playwright is a new dependency for `apps/web`, landing with Phase 2c. It is not installed yet; the hook's requirement for `apps/web` is inert until that app exists.
- **Test authoring is delegated to the `test-writer` subagent, pinned to Sonnet.** Tests are well-specified work against an existing spec, which is where a smaller model is a good trade. The cost is that the agent does not inherit the calling conversation's context, so the brief has to carry the change, the tier, and any history of what broke before — a vague delegation produces tests that assert the code does what it does.

**Rejected.** *Cypress* — heavier, and its visual comparison needs a paid service or a plugin. *Vitest browser mode* — good for component tests, not for asserting a deployed route end to end. *A `PostToolUse` hook on Write|Edit* — fires mid-edit, before the test could plausibly have been written, so it would train everyone to ignore it. *A lefthook pre-commit check instead* — commits are not the unit of work an agent produces; a turn is.

## ADR-0024 — Confine `capnp-rpc`'s non-`Send` region behind a thread boundary in `crates/core`

**Date.** 2026-08-03. **Status.** Accepted; implemented 2026-08-04 as `core::local_runtime`.

**Context.** `capnp-rpc` holds `Rc` internally, so `RpcSystem` and every future derived from it are `!Send`. `crates/protocol`'s `register_connection` awaits one, which makes *its* future `!Send`, which makes any future awaiting *that* `!Send`. `tokio::spawn` requires `Send` and rejects the lot.

`rpc.rs` predicted this but scoped it too narrowly: it framed the problem as one about keeping the control stream open for `unregisterConnection` (§12), implying that a client which drops the control stream after registering avoids it. It does not. Registration alone is enough.

Phase 1's `examples/pool.rs` hit this the moment it tried to `tokio::spawn` a per-connection supervisor, and worked around it by putting all four supervisors on a single `LocalSet`. That is acceptable for a spike — the supervisors only register and accept streams, and each exchange is `tokio::spawn`ed onto the multi-threaded runtime — but it is the wrong shape to ship.

**Decision.** `crates/core` confines the non-`Send` region rather than propagating it. The registration RPC (and later the long-lived control stream) runs on a dedicated current-thread runtime, or a `LocalSet` on its own thread, communicating with the rest of `core` over channels. `ConnectionDetails` is `Send`, so what crosses the boundary is plain data.

`TunnelManager` then spawns per-connection tasks with ordinary `tokio::spawn`, and neither `apps/cli` nor `apps/desktop` ever learns that a `!Send` type exists in the dependency tree.

**Consequences.**

- One extra thread per process (not per connection) plus a channel hop on the registration path. Registration happens once per connection per reconnect and costs ~300 ms of network time, so the hop is unmeasurable.
- The control stream can stay open for the connection's whole life, which §12's graceful shutdown requires and which a multi-threaded runtime cannot host at all. The decision that makes the pool work is the same one that makes clean shutdown possible.
- `crates/protocol`'s public API does not change. The confinement is `core`'s, because the layering puts lifecycle policy there (`crates/CLAUDE.md`).
- If it ever becomes a problem, the escape hatch is the one `docs/PROTOCOL.md` §16 already records for risk P1: the registration surface is one bootstrap plus three methods, so hand-encoding the RPC frames removes `capnp-rpc` entirely. Not worth doing pre-emptively.

**Rejected.** *Everything on a `LocalSet`* — pushes a library's implementation detail into every consumer, and serialises unrelated per-connection work onto one thread for the sake of one RPC. *`unsafe impl Send`* — forbidden by `#![forbid(unsafe_code)]`, and it would be a lie: the `Rc`s are genuinely shared. *Forking `capnp-rpc` to use `Arc`* — a maintenance burden for a dependency whose interop is the thing we most want to keep boring.

## ADR-0025 — A purpose-built Rust emitter instead of `typify`

**Date.** 2026-08-03. **Status.** Accepted. **Amends** ADR-0009.

**Context.** ADR-0009 fixed the contract direction — zod is the authority, everything generates outward — and named the pipeline as `zod → openapi.json → typify → crates/contract`. That direction is unchanged and correct. The tool is not.

`typify` generates Rust types from JSON Schema. Two things went wrong when Phase 1.5 came to use it:

1. **The error registry is not expressible in JSON Schema.** The document can say a response body has a `code` field with 30 allowed string values. It cannot say `SUBDOMAIN_IN_USE` is a 409, or that retrying it cannot succeed. Both facts are exactly what a Rust client needs — `apps/cli` branches on retryability — so `typify` could produce at most half of `crates/contract`, and a second generator would have to produce the rest.
2. **zod inlines reused schemas.** `z.toJSONSchema` emits `CreateTunnelRequest.client` as `{type: "string", enum: ["cli", "desktop"]}` rather than a `$ref` to `ClientKind`. A generator that takes JSON Schema at face value emits `String` there, which is the stringly-typed matching ADR-0018 exists to eliminate — arriving through the very pipeline meant to prevent it.

**Decision.** `cargo xtask codegen` reads two files and emits `crates/contract/src/generated.rs`:

- `schema/nport-node.openapi.json` for request and response types
- `schema/errors.json`, a new output of `pnpm codegen`, carrying each code's origin, status, retryability, slug, and default message

The emitter resolves inlined enums back to their named component by value set, and **fails rather than guessing** on any construct it does not recognise. An unnamed inline enum is a codegen error telling the author to name it, not a silent `String`.

**Consequences.**

- One pipeline instead of two, and the emitter is ~300 lines of `serde_json` walking with no new dependency. `typify` and its tree stay out of the build.
- The schemas it supports are narrow by construction: flat objects of string, integer, boolean, string-enum, `$ref`, and one open map for `details`. That is all the contract uses. Anything else stops codegen with a message naming the file to extend.
- **The emitter runs `rustfmt` on its output.** Discovered the hard way: raw output was one newline away from canonical, which would have failed `codegen-drift.yml` on a tree nobody had touched.
- `ErrorCode` is `#[non_exhaustive]`, so adding a code is not a breaking change for downstream matches.
- The error envelope stays **hand-written** in `lib.rs` rather than generated, because `code` must be a typed `ErrorCode`. A generated `code: String` would hand every caller the problem the registry exists to solve.
- If the contract ever grows genuinely complex schemas — nested objects, unions, discriminated variants — `typify` is still the escape hatch and this ADR should be revisited rather than the emitter grown to match it.

**Rejected.** *`typify` plus a second generator for the registry* — two pipelines, two failure modes, and the registry generator would still be hand-written. *Reading `packages/contract/src/errors.ts` from Rust* — that means parsing TypeScript. *Duplicating status and retryability by hand on the Rust side* — precisely the drift the contract exists to prevent.

## ADR-0026 — Derived tunnel names are the saga's idempotency key

**Date.** 2026-08-04. **Status.** Accepted.

**Context.** The provisioning saga journals each step before its side effect, so on replay an entry means "this *may* have happened" (`docs/ARCHITECTURE.md` §3a). Compensation therefore has to answer a question the journal cannot: did the `createTunnel` call that was in flight when the isolate died actually create a tunnel?

The Cloudflare API offers no idempotency key for tunnel creation, so a naive answer is impossible. If the tunnel got created but its ID was never journaled, there is nothing to delete by — and that leaves an orphan tunnel with no DNS record, which is defect R3 reappearing through the mechanism designed to prevent it.

**Decision.** Every tunnel NPort creates is named **`nport-<normalized subdomain>`**, derived rather than random. Compensation and teardown look a tunnel up by that name when they have no ID, and delete what they find.

**Consequences.**

- The orphan window closes without an idempotency key: the name *is* the key, and it is knowable before the call that creates the thing it names.
- The `nport-` prefix is what makes deleting-by-name safe. A self-hoster's account may hold tunnels NPort did not create, and reconciliation must be able to tell them apart before it deletes anything. `nport-` is already a reserved prefix in `packages/contract`, so no user-chosen subdomain can produce a colliding tunnel name.
- One extra Cloudflare call on the compensation path, and only there — the happy path still has the ID.
- **This is a weaker guarantee than the DNS one, deliberately.** Invariant 8 requires *proving* ownership of a DNS record by its content before deleting it. For a tunnel there is no equivalent content to check, so the name prefix is the whole proof. That asymmetry is acceptable because a tunnel with no DNS record routes nothing, while a DNS record can point at somebody else's live service.

**Rejected.** *A random tunnel name journaled before creation* — the journal write and the API call still cannot be atomic, so a crash between them leaves a name nothing will look up. *Listing all tunnels and diffing against leases* — that is reconciliation's job, running every five minutes; compensation needs an answer now and bounded to one name. *Treating the ambiguous case as unrecoverable* — it would mean `PROVISION_FAILED` sometimes lies about having left nothing behind.

## ADR-0027 — Redeemed proof-of-work challenges are recorded, though issuing stays stateless

**Date.** 2026-08-04. **Status.** Accepted. **Amends** the abuse-control design in `docs/ARCHITECTURE.md` §7. **Amended by** ADR-0028.

**Context.** The proof-of-work gate is described as stateless: `GET /v1/challenge` returns an HMAC over its own parameters, nothing is stored, and so issuing costs one HMAC and cannot be exhausted. That property is real and worth keeping.

But it was load-bearing for a claim it does not actually support. A challenge is valid for 120 seconds, and nothing stopped one solved challenge from being presented to `POST /v1/tunnels` repeatedly inside that window. The cost of a solve was therefore amortised over unlimited tunnels, and §7's "the only control that raises attacker cost without an account" carried no load at all.

**Decision.** The `Registry` Durable Object keeps a ledger of redeemed challenge MACs. `POST /v1/tunnels` spends a challenge before provisioning; a second presentation is `POW_INVALID`. Rows are pruned on every write and expire well after the challenge does.

**Consequences.**

- Proof of work becomes a cost **per tunnel** rather than per two-minute window, which is what makes raising difficulty under load a meaningful lever.
- **Issuing is still stateless and still unexhaustible.** The distinction is the point: nothing is written until a caller has already paid for a solve, so the ledger cannot be filled by anyone who has not done the work. A table of *outstanding* challenges — the thing §7 rejects — would itself be the attack surface.
- Two Durable Object round trips on create, both to the same singleton `Registry`: one for the global cap, one to spend. Ordered so the cap is checked first, because a 503 must not consume the caller's work.
- The ledger is on the create path only, so its cost scales with creates rather than with heartbeats.

**Rejected.** *A nonce range bound to the challenge* — it limits how many solutions exist, not how many times one is presented. *Making the challenge single-use by encoding a counter* — stateless verification cannot know whether a counter was already used. *Accepting the replay* — the alternative to a ledger is that difficulty is not a lever, and difficulty is the documented response to an abuse event (`docs/OPERATIONS.md`).

## ADR-0028 — Proof-of-work difficulty escalates per source, not globally

**Date.** 2026-08-04. **Status.** Accepted. **Amends** ADR-0027 and the abuse-control design in `docs/ARCHITECTURE.md` §7. **Amended by** ADR-0079

**Context.** §7 says difficulty is "raised dynamically under load", and `docs/OPERATIONS.md` calls it the lever to pull during an abuse event. Both readings imply a **global** load signal — and a global signal is a problem for the endpoint that would have to read it.

`GET /v1/challenge` is designed to be the cheapest thing in the system: one HMAC, nothing stored, so it cannot be exhausted. Reading a global load figure means reading the singleton `Registry` on every challenge, which does two unwanted things. It puts a shared serialization point on the cheapest path, and it hands an attacker a way to make us do Durable Object work for free — the exact property the stateless design was protecting.

There is also a fairness problem with a global dial. Under attack it raises the price for *everyone*, so the first-time user trying one tunnel pays for the botnet.

**Decision.** Difficulty escalates **per source**, from the source's own recent create attempts, held in that source's `SourceQuota` object. `GET /v1/challenge` reads its own caller's object: one Durable Object read, sharded by source. Every four attempts in the trailing hour adds one bit — a doubling — capped by `POW_MAX_DIFFICULTY_BITS`.

The **global** lever remains manual: raise `POW_DIFFICULTY_BITS` and deploy. `docs/OPERATIONS.md` already documents that as the incident response.

**Consequences.**

- A first-time caller pays the ~100 ms floor. A source on its twentieth tunnel in an hour pays roughly 32x that. The price lands on whoever is generating the load.
- Hammering `/v1/challenge` now loads only the attacker's own object and raises only the attacker's own price. The endpoint is no longer strictly "nothing stored" — it is one read — but it is *more* self-defending than before, not less.
- Escalation is committed to inside the challenge's MAC, so it cannot be negotiated down. There is a test that tampers with the difficulty and expects `bad-signature`.
- `GET /v1/meta` advertises the **floor**, not what the next challenge will cost. A client sizes its solver from the floor and reads the actual difficulty off each challenge.
- The ceiling exists because unbounded escalation would eventually price out a legitimate heavy user permanently, and with no accounts there is nobody for them to appeal to.
- Escalation counts **attempts**, not successes, so failing on purpose does not dodge it.

**Rejected.** *A global signal read per challenge* — a hot singleton on the cheapest path, and free Durable Object work for an attacker. *Caching the difficulty in the isolate* — module-level mutable state, which rule 10 forbids and which is per-isolate rather than per-anything-meaningful. *Escalating on challenge issuance rather than on creates* — it would make issuing a write, which is the property worth keeping; the rate limiter already bounds issuance. *Leaving difficulty static* — then it is not a lever, and §7's claim about it is false.

## ADR-0029 — The control-plane client speaks HTTP itself, rather than adding an HTTP stack

**Date.** 2026-08-04. **Status.** Accepted. **Affects** `crates/core/src/api.rs`, and by extension the size of every artifact in `docs/RELEASE.md`.

**Context.** `crates/core` has to call five JSON endpoints on `api.nport.link` (`docs/API.md`). The obvious answer is `reqwest`, and the obvious answer costs more here than it usually does.

`reqwest` brings `hyper`, `http`, `h2`, `tower`, and a TLS integration — and the TLS integration is the part that bites. This workspace pins `rustls` to `aws-lc-rs` deliberately, because offering `X25519MLKEM768` requires it (`docs/PROTOCOL.md` §5). A second crypto provider in the graph makes `rustls` refuse to pick one at runtime, which is a failure that shows up as a panic in a released binary rather than as a compile error — the same trap that already forced `default-features = false` on `tokio-tungstenite`. Getting `reqwest`'s feature flags to land on exactly one provider is possible and it is a standing maintenance obligation on every dependency bump.

The size matters too. The CLI ships to npm, Homebrew, Scoop, and GitHub Releases, and a general HTTP client is a large fraction of a binary whose entire job is one protocol we implement ourselves.

Against that, what is actually needed: five endpoints on our own server, request bodies that are small JSON, responses that are a few hundred bytes, `connection: close` so end-of-socket delimits every body, and no redirects, no cookies, no keep-alive pool, no multipart, no compression. `crates/core` **already** parses HTTP/1.1 response heads and chunked bodies — `crate::proxy` exists for the origin side of the tunnel and is tested against real servers.

**Decision.** The API client is written against `tokio-rustls`, `rustls-native-certs`, `aws-lc-rs`, and `serde_json` — every one of which the binary already links for the connector. It reuses `crate::proxy::ResponseHead` and `decode_chunked` rather than reimplementing them.

`aws-lc-rs` also becomes a direct dependency for one thing: SHA-256, for solving the proof of work. It is already compiled in through `rustls`, so this adds no code to the binary and no third-party crate to the audit.

**Consequences.**

- Zero new crates in the dependency graph, and no second TLS or crypto stack to keep aligned on every bump.
- The client is about 300 lines and every line of it is ours to debug. It handles exactly the shapes the API produces, which means an API that starts issuing redirects, or keep-alive without `content-length`, would need work here — both are changes to our own server, made by us, with a test in this file.
- Plaintext `http://` is supported because `wrangler dev` serves it and `--backend` points at it. It is opt-in through the URL scheme and never a fallback: a silent downgrade would put a tunnel token on the wire in the clear.
- If a future need arrives that genuinely wants an HTTP client — streaming uploads to something that is not the tunnel, OAuth, an SDK — this decision should be revisited rather than extended. The argument here is "five small endpoints on our own server", and it stops being true the moment that is not the shape.

**Rejected.** *`reqwest`* — the provider-alignment obligation and the binary size, for five endpoints. *`hyper` directly* — most of the dependency weight and most of the API surface, without the ergonomics that make `reqwest` worth it. *`ureq` or another blocking client* — blocking I/O inside an async runtime that is also serving a tunnel, which `docs/conventions/rust.md` forbids for good reason. *A `sha2` crate for the proof of work* — a second SHA-256 implementation in a binary that already links a certified one.

---

## ADR-0030 — Tauri's transitive licences and advisories, scoped rather than blanket-allowed

**Date** 2026-08-04 · **Status** Accepted

**Context.** Scaffolding `apps/desktop` put `tauri` in the Cargo workspace, and `cargo deny check` went from clean to eighteen failures. None come from code anyone here wrote; all are transitive through Tauri, and they fall into three groups.

**Five crates are MPL-2.0** — `cssparser`, `cssparser-macros`, `dtoa-short`, `option-ext`, `selectors`. `deny.toml`'s allowlist is permissive-only, with a comment stating that copyleft in a statically linked MIT binary "is a decision, not an accident — it needs an ADR". This is that ADR. MPL-2.0 is **file-level** copyleft: the obligation is to publish modifications to the MPL-licensed files themselves, and it explicitly permits combining those files with code under any other licence. NPort modifies none of them, so the obligation is discharged by not doing the thing that would trigger it.

**Sixteen unmaintained advisories** — ten for the gtk-rs GTK3 bindings, one for `proc-macro-error`, five for the `unic-*` family. Unmaintained is not a vulnerability. GTK3 in particular is not a Tauri choice that can be waited out: WebKitGTK, the only Linux WebView, is a GTK3 library, and the bindings are unmaintained because GTK3 itself is. There is no GTK4 path until WebKitGTK has one.

**Two vulnerabilities in `quick-xml` 0.38.4**, RUSTSEC-2026-0194 and RUSTSEC-2026-0195, both denial of service in XML parsing — quadratic time on duplicate attribute names, and unbounded allocation on namespace declarations. `plist` requires `0.38`, and `0.38.4` is the newest release on that line, so there is nothing to upgrade to; the fix has to come from `plist` moving to `0.41`.

A third vulnerability, RUSTSEC-2026-0009 in `time`, **was** fixable and is fixed: `time 0.3.55` patches it and needs Rust 1.88, which the pinned 1.97.1 toolchain satisfies. Upgrading is always preferred to ignoring, and it was tried first for all three.

**Decision.** Accept all three groups, each **scoped to the exact crates involved** rather than relaxed globally.

MPL-2.0 goes in `[licenses.exceptions]` naming those five crates, not into `allow`. A sixth MPL dependency, arriving anywhere, still fails the gate and still needs a decision.

The sixteen unmaintained advisories and the two `quick-xml` vulnerabilities go in `[advisories] ignore` with a comment each, per that section's existing rule.

The `quick-xml` ignore rests on reachability, not on severity. `plist` parses the application's **own** `Info.plist` — a file inside the signed bundle we ship. It is not attacker-controlled, not remote input, and not on any path a tunnel's traffic reaches. A denial of service against a parser whose only input is a file the attacker would already have had to replace is not a denial of service. **If `plist` ever parses something a user supplies, this ignore is wrong and must go.**

**Consequences.**

- `cargo deny check` is green again, and still fails on anything new. The scoping is the whole point: a blanket `allow = ["MPL-2.0"]` would have been one line and would have silently accepted every future MPL crate in the CLI, which ships to npm and Homebrew and has no GUI excuse.
- Every entry carries its reason in the file, so the next person deciding whether to remove one has the argument rather than a bare identifier.
- The `quick-xml` entries are the ones to revisit. Watch `plist` for a `quick-xml 0.41` bump and delete them when it lands.
- Linux desktop builds inherit an unmaintained GTK3 stack for as long as WebKitGTK does. That is a known cost of shipping a Linux desktop app at all, and `apps/desktop/CLAUDE.md` already treats WebKitGTK as the oldest engine we ship against.
- None of this touches `apps/cli`. The advisories and licences here are reachable only from `apps/desktop/src-tauri`, and the CLI's graph is unchanged — which is why scoping matters more than the count.

**Rejected.** *Blanket `allow = ["MPL-2.0"]`* — accepts an unbounded future set to fix a bounded present one. *Dropping `cargo deny` for the desktop crate* — the desktop app ships signed installers to end users; it needs supply-chain review more than the CLI does, not less. *Waiting for GTK4* — WebKitGTK has no GTK4 release, so this is waiting for someone else's project to finish a port with no date. *Vendoring or patching `plist`* — a fork to dodge a DoS in a parser reading our own bundle metadata is more risk than it removes.

---

## ADR-0031 — A registry of independent nodes, rather than one control plane

**Date** 2026-08-05 · **Status** Accepted · **Refined by** ADR-0049 · **Amended by** ADR-0054, ADR-0055

**Two sentences below are no longer true, and the design they describe is otherwise intact.** ADR-0049
gave a deployment one hostname instead of two, so the registry has no `registry.nport.link` and no
hostname of its own — it answers `/v1/nodes*` behind the same gateway as node #1. And the third
enrolment gate, "a liveness probe of its `/v1/meta`", is now the node's own check of its public URL
before it registers; nothing here fetches a node. Left as written, because what this ADR argues for —
a directory that holds no credentials and is advisory rather than load-bearing — is unchanged and is
the part worth reading.

**Context.** The control plane is one Worker bound to one Cloudflare account and one zone — `docs/SELF_HOSTING.md` states it outright: "One zone per deployment." Three ceilings bind at once and every one of them is per-account or per-zone.

**DNS records per zone.** Each active tunnel is one CNAME, so a zone's record budget is a hard cap on concurrent tunnels. **Tunnels per account**, since `cfd_tunnel` objects are account-scoped. And the **Cloudflare API rate limit**, per-account, which `docs/ARCHITECTURE.md` §6 already names as "the real ceiling on provisioning throughput".

Adding accounts alone does not help, because of a constraint that shapes everything below: **a zone lives in exactly one Cloudflare account, and a `<tunnel-id>.cfargotunnel.com` CNAME only routes when the DNS record and the tunnel are in the same account.** `*.nport.link` therefore cannot be served by more than one account. A shard needs its own domain as well as its own account.

**Decision.** Split the control plane in two.

A **registry** at `registry.nport.link` that is only a directory: it accepts registrations, probes what it has listed, and answers `GET /v1/nodes`. It holds no Cloudflare credentials and provisions nothing.

Many **nodes**, each on its own Cloudflare account and its own domain, each doing exactly what `apps/node` does today. `api.nport.link` becomes node #1 and keeps serving `*.nport.link`, so no existing URL shape changes.

Enrolment is **anonymous and open**: any node self-registers, with no shared secret. The gate is proof of work (reusing `apps/node/src/domain/pow.ts`), a DNS TXT proof that the node controls the domain it claims, and a liveness probe of its `/v1/meta`.

**Selection is the client's.** The registry returns the list; `crates/core` probes a handful in parallel and picks the fastest with capacity, caching the list at `~/.nport/nodes.json`. A registry that is down therefore costs nothing — which is the property that lets a directory be a single point of listing without being a single point of failure.

**Consequences.**

- Capacity becomes additive. A new domain plus a new account is a new shard, and anyone can contribute one.
- **A node operator can read and modify traffic through the tunnels they issue**, and the tunnel's owner cannot detect it. The hostname is in the operator's zone, Cloudflare terminates TLS there, and a Worker route on that zone sees full request and response bodies. This is accepted because NPort's purpose is exposing a local dev server for testing and demos, not production traffic. Hardening it is in `docs/ROADMAP.md` § Deferred, unscheduled.
- **A privacy claim stops being true and had to be withdrawn.** `README.md` and §1 of `docs/ARCHITECTURE.md` said tunnel traffic "never passes through NPort's own servers". With third-party nodes that is wrong, and both now say what is actually true. Correcting the sentence is not optional in the way the hardening is: shipping a claim we know to be false is a different kind of decision from declining to defend against a threat.
- `--backend` keeps working and skips discovery entirely, so a self-hoster and `pnpm dev:cli` are untouched. A node with no `REGISTRY_URL` never registers, which is the private deployment `docs/SELF_HOSTING.md` already describes.
- Three new error codes and a discovery step are additive to `contract-v1`; nothing existing changes shape.

**Rejected.** *One shared zone across accounts* — does not route, per the constraint above; this is a property of Cloudflare Tunnel, not a configuration we could fix. *Subdomain zones per node* (`*.hk.nport.link`) — keeps one brand domain, but Cloudflare's subdomain setup has historically been Enterprise-gated and universal SSL does not cover a third label, so it trades a domain purchase for a plan dependency and a certificate problem. *Secret-based enrolment* — a shared secret that every prospective operator must obtain is a manual gate that defeats the point of open contribution, and a leaked one is worth no more than no secret at all. *Registry-assigned selection* — makes the registry load-bearing at provision time; client-side selection with a cached list keeps it advisory.

## ADR-0032 — The connector token is fetched from its own endpoint, and an inline one still accepted

**Status.** Accepted, 2026-08-05.

**Context.** `POST /v1/tunnels` is worthless unless it can return a connector credential, so where that credential comes from is the load-bearing question in the whole provisioning saga. v2 read it straight off the create response — `POST /accounts/{id}/tunnels` → `result.token` — and did so in production for years. 2a moved to `cfd_tunnel`, the current name for the same resource, and kept reading `result.token`.

Checking that against Cloudflare's published OpenAPI schema and its generated Go SDK found no such field. A create answers with the shared tunnel object — `id`, `name`, `status`, `config_src`, `created_at` and the rest — and the credential has an endpoint of its own, `GET /accounts/{id}/cfd_tunnel/{tunnel_id}/token`, whose `result` is a bare string rather than an object.

That does not settle it, because the same schema documents **no POST at all** on the legacy `/accounts/{id}/tunnels` that v2 demonstrably posts to. The two paths are one handler with the schema describing one of them, so a create-only field could exist and simply not be written down. The question cannot be answered without the live API, and nothing here has met it.

**Decision.** Accept both. Use `result.token` when the create response carries one; otherwise fetch it from the token endpoint. A response that yields neither is a failed create, compensated by the existing `create-tunnel` step, which finds the orphan by its derived name (ADR-0026) and deletes it.

**Consequences.**

- Provisioning makes three Cloudflare calls rather than two, against a free-plan budget of fifty — and two whenever the inline field is present, because the second call is conditional. `test/tunnels.test.ts` asserts the exact list, so the number stops being a comment.
- **Both branches are tested, and that is not optional.** Whichever shape production turns out to answer with, the other becomes dead code — so a suite that covered only one would be exercising the path that never runs. `test/fake-cloudflare.ts` defaults to the documented shape and has a switch for v2's; `src/cloudflare/dev-fake.ts` takes the documented path, so `pnpm dev` exercises it by hand.
- A failure fetching the token is a new way to end up holding an orphan tunnel with no credential. It compensates identically to a failed create, which is why the token fetch lives inside `createTunnel` rather than beside it: the saga sees one operation either way.
- **The branch not taken must be deleted once the live API answers.** A permanently dead path in the most important call in the system is worse than either half of it, and the first successful provision is the observation that resolves it.

**Rejected.** *Betting on the schema alone* — if the field is in fact returned, an unnecessary subrequest on every provision, which is the cheap mistake. *Betting on v2 alone* — if it is not, **every** provision fails on first deploy, which is the expensive one, and the failure would look like a Cloudflare outage rather than a wrong assumption. *Reverting to the legacy `/tunnels` alias* to match v2 exactly — it is the undocumented path of the two, and building on the alias Cloudflare has stopped describing trades a known unknown for an unknown one.

## ADR-0033 — Source identity is keyed on an IPv6 prefix, not a full address

**Status.** Accepted, 2026-08-05. **Amended by** ADR-0079

**Context.** With no accounts, "who is this" is `HMAC(ip, IP_HASH_SECRET)` and nothing else, and three of the five abuse controls in `docs/ARCHITECTURE.md` §7 are keyed on it: the Workers rate limiter, the per-source concurrency cap, and the hourly create quota. The lease's stored `ip_hash` is the same value.

Keyed on the **full** client address, all three are free to bypass over IPv6. A residential or mobile allocation is a 64-bit prefix at the very smallest — commonly a /56 or /48 — so the client owns at least 2^64 addresses and can present a different one on every request. Each becomes a different hash, a different `SourceQuota` Durable Object, and a different rate-limiter bucket. No botnet, no cost, no configuration: just use the addresses you were given. A test confirmed it before the fix — three tunnels against a cap of three, then a fourth accepted from the same /64.

IPv4 never had this problem, which is why it went unnoticed: a client controls exactly one address, so the address *is* the identity.

**Decision.** Narrow the address to the part the client does not choose before hashing it. IPv4 addresses are used whole. IPv6 addresses are truncated to their leading four groups. IPv4-mapped addresses (`::ffff:a.b.c.d`) are keyed on all 32 bits of the embedded IPv4, because they are IPv4 clients. An address that does not parse is hashed unchanged.

The comparison is on **values**, not on the text: `2001:db8::1` and `2001:0db8:0:0:0:0:0:1` are one address, and a string compare would call them two identities and reopen the hole.

**Consequences.**

- The per-source caps mean something over IPv6 for the first time. Nothing changes for IPv4.
- **A few unrelated customers can share a cap.** Some providers hand out single addresses from a shared /64, and those now key together — three concurrent tunnels between them. Accepted deliberately: the trade-off runs one way only, since grouping too finely means there is no cap at all. A /64 is also the smallest block anyone is guaranteed to have, and what Cloudflare's own rate limiting keys IPv6 on.
- Existing `ip_hash` values change meaning, which costs nothing here: no lease outlives its own hash, and rotating `IP_HASH_SECRET` already invalidates every stored value by design.
- **The v2 shim's delete gets wider, and it is the one place that matters.** `releaseAsLegacy` authorizes on the source hash, because a 2.x client never had an `ownerToken` to present — so for an IPv6 caller the delete is now authorized to a /64 rather than to one machine, and another host on the same home network could release the tunnel. Accepted: it is the weakest authorization in the system by design, it is still strictly stronger than v2's, which accepted a delete from anyone, and `/v1` is untouched because it proves ownership with a token and never consults a source hash. `docs/RELEASE.md` sunsets the shim, which is the real fix.
- **A claim in the code was wrong and had to be withdrawn.** The ASN was documented as being in the key "so that a botnet spread across one network cannot present as thousands of unrelated sources". It does the opposite of that: extra key material can only split one identity into two, never merge two into one. The ASN stays — it is harmless and is the documented design — but the reason given for it was backwards, and a wrong reason in a comment is how the next person builds on a property that was never there.

**Rejected.** *Keying on the ASN alone* — this is what the old comment's justification actually describes, and it would put an entire ISP on one bucket of 60 requests a minute. *A longer prefix (/128, /96)* — leaves the hole open for anyone with more than a handful of addresses, which is everyone on IPv6. *A shorter prefix (/48, /32)* — bounds a determined attacker with a large allocation, at the price of capping large numbers of unrelated customers against each other; if abuse from single allocations is ever observed, the right response is a manual measure in `docs/OPERATIONS.md`, not a permanently coarser key for everybody.

## ADR-0034 — Resource bounds on request input live in the contract, not in callers

**Status.** Accepted, 2026-08-05.

**Context.** `requestedSubdomainSchema` has carried a length bound since Phase 1.5, with a comment saying exactly why: "to stop a megabyte of text reaching the normalizer". Three things then turned out not to have one.

`normalizeSubdomain` strips the zone suffix in a loop, and it did so by re-slicing — each pass copying the whole remaining string. That is O(n·k) for k suffixes, and since every suffix is eleven characters, k grows with n. Measured: `"a"` followed by `".nport.link"` repeated took 4 ms at 11 KiB, 87 ms at 54 KiB, and **12.5 s at 645 KiB**.

The `/v1` path was bounded by its schema. **The v2 shim was not**, because v2's request shape is not in the contract and the shim therefore reads its own body — so it passed whatever arrived straight into normalization. That is the endpoint with no proof of work, so its cost per request is bounded by nothing else. Its rejection message also interpolated the raw value into the response, making a megabyte in a megabyte out.

Separately, `challenge`, `nonce` and `ownerToken` were unbounded strings. Each is hashed before anything about it is trusted, so an unbounded one buys proportional server CPU for the price of bandwidth.

**Decision.** Two independent layers, because either alone would be enough only until someone adds a third caller.

1. **`normalizeSubdomain` is linear.** It walks an index instead of re-slicing. A function that looks linear should be linear, whatever its input.
2. **The bound lives at the contract's entry points.** `MAX_INPUT_LENGTH` is exported, `requestedSubdomainSchema` uses it, and `checkSubdomain`, `checkSubdomainShape` and `isReserved` each refuse longer input before normalizing — reusing the existing `too-long` reason, so no new error code. A caller cannot forget a check it does not have to make.

`challenge`, `nonce` and `ownerToken` get bounds sized two to five times their actual shapes, and the shim truncates what it echoes.

**Consequences.**

- The contract accepts slightly less than it did at `contract-v1`, which is a narrowing after a freeze. Compatible in practice: our own client sends a 43-character `ownerToken` and a decimal nonce, and no legitimate caller is near any of these numbers. The OpenAPI document gains four `maxLength` keywords; `crates/contract` gains a doc comment and no type change.
- These are resource bounds and not format checks, and the distinction matters for anyone tightening them later: the format is enforced by verifying the value, so a bound exists only to cap what verification may cost.
- `isReserved` now answers `false` for absurd input rather than normalizing it. Its caller is the reconciliation sweep, whose input comes from Cloudflare rather than from a request, so nothing changes in practice — it is bounded because it is the third entry point, not because it was reachable.

**Rejected.** *Bounding only in the zod schemas* — the shim cannot use them, which is how this happened. *Bounding only in the shim* — leaves the next hand-written caller to remember. *A new `input-too-long` rejection reason* — `too-long` is already accurate, and a code in a frozen registry is not worth spending on a distinction no client can act on differently. *Relying on the platform's body-size limit* — it is two orders of magnitude above anything legitimate here, and a quadratic function turns any of it into CPU time.

## ADR-0035 — DNS-over-TLS discovery fallback, on the workspace's single crypto provider

**Status.** Accepted, 2026-08-05.

**Context.** `docs/PROTOCOL.md` §4 specifies three ways to find an edge address and two were implemented: the A/AAAA shortcut and the SRV lookup cloudflared actually does. The DoT fallback was deferred through Phase 1 with the note "needs a hickory TLS feature", and `crates/protocol/CLAUDE.md` had been describing `src/edge.rs` as doing "SRV / DoT / A-AAAA discovery" the whole time — a claim ahead of the code.

It is not a nicety. The networks that break edge discovery break **SRV lookups specifically**: captive portals, hotel Wi-Fi, and corporate resolvers that answer A records happily and `SERVFAIL` anything unusual. For those users there is no working path at all, and the failure looks like Cloudflare being down rather than like their network.

The reason it was deferred is real. This workspace pins rustls to **`aws-lc-rs`**, because offering `X25519MLKEM768` requires it, and a second crypto provider in the graph makes rustls refuse to choose one **at runtime** rather than at compile time — a failure that appears as a panic in a released binary, not as a build error. `hickory-resolver` offers `tls-ring` and `tls-aws-lc-rs`, and taking the wrong one would have been exactly that mistake.

**Decision.** Enable `hickory-resolver`'s `tls-aws-lc-rs`, and retry both discovery functions over DoT when the system resolver fails.

Four properties are load-bearing, and each is the opposite of the obvious implementation:

- **SNI is `cloudflare-dns.com`, never `1.1.1.1`.** No certificate is issued for the address. Getting this wrong makes the fallback a permanent TLS failure that appears *only* on the networks where it is the only path — so normal use would never reveal it.
- **The DoT resolver is built from an empty `ResolverConfig`**, not the system's. The reason to be there is that the system configuration is unusable.
- **Its trust anchors are the platform roots only.** `quic.rs`'s config adds Cloudflare's Origin CA and pins ALPN `argotunnel` because it dials the tunnel edge; reusing it here would widen the trust anchors used to resolve names.
- **The system resolver is tried first**, because it is faster and respects split-horizon DNS. A fallback that always runs is a hard dependency on `1.1.1.1` wearing a fallback's clothes, and a test asserts it does not.

When both fail, the **system** resolver's error is what surfaces.

**Consequences.**

- All three of §4's discovery paths now exist, and the layout comment that claimed so is true.
- **One dependency feature, no new crate and no second provider.** Verified: `cargo tree` shows one `rustls` and zero `ring` in `nport-protocol`'s graph.
- DoT reaches port 853 directly, so it survives broken DNS but not filtered TCP egress. A fallback, not a guarantee.
- The fallback policy is **testable without a network**, because the primary resolver is a parameter: which resolver wins, and which error survives, are asserted hermetically. Only "does `1.1.1.1:853` actually answer" needs the live tier, and it drives the DoT resolver directly — through the fallback, a working system resolver would answer first and the test would pass without exercising what it names.
- `aws-lc-rs` linkage on the two musl targets is now load-bearing for DNS as well as for QUIC. `Cargo.toml` already flags that as the thing to watch at release time (Phase 3).

**Rejected.** *`tls-ring`* — the second-provider trap above, and the failure mode is a runtime panic in a shipped binary. *DoH instead of DoT* — cloudflared uses DoT and §4 pins it; matching upstream costs nothing and diverging would need its own justification. *Always resolving over DoT* — discards split-horizon DNS, is slower, and turns a fallback into a hard dependency on one IP address. *A hardcoded edge IP list as the real fallback* — forbidden by §4 and by the module's own invariant: upstream has none, and inventing one means shipping an address that will one day route somewhere else.

## ADR-0036 — The deny list answers two questions; cleanup gets the narrower one

**Status.** Accepted, 2026-08-05.

**Context.** Writing `scripts/smoke.mjs` — a local end-to-end smoke test — turned up two defects in ten minutes that eleven review passes had not, because both live in code no other tier runs.

The first was a contradiction in `docs/TESTING.md`. It said the smoke tests "create real tunnels under `smoke-*`" *and* that "the `smoke-*` prefix is reserved so reconciliation can identify them". Both halves are wrong. `smoke-` is a reserved prefix, so a claim for it is `403 SUBDOMAIN_RESERVED` — the planned `smoke-<os>-<runid>` name could never have been created, and Phase 3 would have discovered that while writing the workflow. And the stated reason is backwards: `docs/ARCHITECTURE.md` §7 shares the deny list with the sweeper **so cleanup can never delete a reserved record**, so reserving a prefix makes reconciliation *skip* it. A leaked `smoke-` lease would have been the one orphan cleanup refused to touch.

Following that inversion found the real bug. A generated name is `nport-<base32>`, so its Cloudflare tunnel is `nport-nport-<base32>`, and the subdomain `reconcile.ts` extracts begins with `nport-` — reserved, therefore skipped. **Generated names are what every `nport 3000` without `-s` gets**, so the sweep was structurally unable to reap most orphans. R8's family for the fourth time.

**Decision.** Split the predicate by purpose, not the list.

`RESERVED_PREFIXES` is unchanged, so claim behaviour and `contract-v1` are untouched. `isReserved` remains the claim-time question. A new `isProtectedFromCleanup` answers the sweeper's: reserved **and not** one of the two `NPORT_OWNED_PREFIXES` (`nport-`, `smoke-`). `reconcile.ts` uses that one.

Smoke tests ask for a generated name rather than a `smoke-` one. That loses nothing: a generated name is unguessable, already carries the `nport-` prefix reconciliation recognises, and is now reapable.

**Consequences.**

- Orphaned generated-name tunnels are reaped. Infrastructure names are still untouchable, and three tests pin both halves rather than one.
- **The invariant is unchanged and the mechanism is narrower.** Invariant 8 is about proving ownership of a *record* before deleting it, and that proof — a `CNAME` whose content is exactly `<tunnel_id>.cfargotunnel.com` — is untouched. This changes only which names are exempt from being examined at all.
- `_` stays protected, because `_dmarc` and `_acme-challenge` are real records in the zone.
- Two predicates that differ subtly are a drift risk, so a test asserts the containment: anything protected must also be reserved. The reverse must not hold, and that asymmetry is the point — a name a stranger may claim but cleanup may not delete would be an unreapable-orphan factory.
- **`pnpm smoke` is now a tier** (`docs/TESTING.md`), because the two defects above were both invisible to `pnpm test`: it runs `workerd` but never `wrangler dev`, never the `nport` binary, and never `src/cloudflare/dev-fake.ts`.

**Rejected.** *Unreserving `smoke-` so smoke tests can claim it* — it would let a stranger take `smoke-anything` and lose the "recognisably ours" signal, to buy a nicer hostname in CI logs. *Dropping `nport-` from the deny list* — it is what stops a user claiming a name the generator might later hand out, which is a collision with real consequences. *Teaching the sweep to special-case the two prefixes inline* — the distinction belongs beside the list it refines, where the next person reading `RESERVED_PREFIXES` will see it, rather than in one caller that happens to have got it right.

## ADR-0037 — The heartbeat interval is discovered from `/v1/meta`, not hardcoded

**Status.** Accepted, 2026-08-05.

**Context.** `GET /v1/meta` publishes `heartbeatIntervalMs` as a quarter of `HEARTBEAT_GRACE_SECONDS`, and it exists for one reason: `apps/node/CLAUDE.md` says a limit is surfaced there "so clients discover rather than hardcode it". `core::tunnel` hardcoded 30 s and never called `Api::meta()` — which was therefore dead code in a client that had a method for it.

The consequence is that **the server could not shorten its own grace period**. Drop it from 120 s to 60 s, a plausible response to abuse, and a client still beating every 30 s has one miss of headroom instead of four. Drop it to 30 s and every tunnel dies on schedule with nothing anywhere explaining why. Invariant 3 makes the server authoritative for time limits, and a client choosing its own beat rate is a client enforcing one.

**Decision.** Fetch `/v1/meta` in `Tunnel::start`, before the claim, and use `heartbeatIntervalMs` clamped to 1–300 s. A failure to read it falls back to the 30 s constant rather than propagating, because a discovery endpoint hiccuping must not refuse a tunnel that would otherwise provision.

**Consequences.**

- One extra `GET` per tunnel start, on our own server, on a path that already makes two requests.
- The relationship the fallback rests on is now asserted for *any* grace rather than only the default: at a quarter of the window there are four beats per grace and three misses of room, checked across 30 s to 600 s.
- **The end-to-end beat rate is not provable locally, and `pnpm smoke` says so rather than pretending.** The obvious check — "is the lease alive past its grace?" — cannot work while the credential is fake: the connector exhausts its retries within about twenty seconds and deletes its own lease, so a later query returns 404 for the wrong reason. A check that goes green when beats land and red when the pool gives up measures neither, and this one did exactly that until it was caught by reverting the fix and watching it pass anyway. What the smoke test asserts instead is the *endpoint*: a heartbeat is accepted, it does not move `expiresAt` (defect R6), and one from the wrong holder is refused. The client's rate is covered by unit tests, and proving it end to end is step 3 of `docs/ROADMAP.md` § The critical path.

**Rejected.** *Publishing the grace period itself and letting the client divide* — the server already did the division, and two places computing the same headroom is how they drift. *No clamp* — a zero would spin the loop and an hour would silently disable renewal, which looks exactly like the lease expiring on its own. *Failing the tunnel when `/v1/meta` is unreachable* — it makes a discovery endpoint load-bearing for provisioning, which is the coupling ADR-0031 spent an ADR avoiding for the registry.

## ADR-0038 — Staging is a separate Cloudflare account, not a separate zone

**Status.** Accepted, 2026-08-06.

**Context.** Nothing has ever been deployed. The first deployments this project makes will be run by people learning the deploy path, against a control plane that creates and deletes DNS records at runtime and holds a credential that can provision tunnels on the whole account. The obvious cheap option — one account, `staging.nport.link` delegated as a second zone — shares three things that matter: the account's tunnel quota, the account-scoped API token, and the blast radius of any account-level mistake. `docs/ARCHITECTURE.md` §1 is explicit that the design assumes one Cloudflare account per deployment, and ADR-0031 exists because that assumption has a ceiling.

**Decision.** Staging runs in its own Cloudflare account on its own domain, `nport.online`. Production keeps `nport.link`. The two share no token, no zone, no tunnel quota, and no state.

**Consequences.**

- A staging mistake cannot reach production, including one made by CI holding a token. This is the property that makes it acceptable to give Actions a deploy credential at all.
- Two accounts to pay for and two to keep in the runbook. Both are free-plan eligible.
- `wrangler.jsonc` names no account id; `CLOUDFLARE_ACCOUNT_ID` in the deploy environment selects it. Editing a constant cannot send a deploy to the wrong account.
- The staging zone gets the *same* subdomain deny list, so `api`, `www` and the rest stay unclaimable there too. `staging` is already on that list, which is why `staging.nport.link` would have been an odd name to hand to a real tunnel.
- **The Worker names are identical in both accounts** — `nport-node` and `nport-web` at the time of writing, `nport-gateway` and `nport-registry` since ADR-0049, and never a `-staging` variant. Once the account is the isolation, a name suffix isolates nothing and only makes the two deployments differ in a way nothing else does; dashboards, log queries and runbooks then read the same in both places. Wrangler defaults an environment's `name` to `<name>-<env>`, so each environment states its name explicitly and `pnpm deploy:check` fails if one drifts — an unset `name` is a silent rename, not an error, and the symptom is a second Worker that nothing routes to.

## ADR-0039 — Terraform manages infrastructure; it never mints a credential CI could use

**Status.** Superseded by ADR-0040, 2026-08-06. Kept because the argument it makes is still the cost of the decision that replaced it.

**Context.** `docs/OPERATIONS.md` § Secrets states that the Worker's runtime secrets "are set with `wrangler secret put` and never pass through Actions". The Cloudflare provider can create `cloudflare_api_token`, and doing so is genuinely attractive: the token needs exact scopes (Account → Cloudflare Tunnel → Edit, Zone → DNS → Edit), getting them right by hand is error-prone, and the runbook currently asks a human to do it.

But a stack that CI applies is a stack CI can make emit anything it declares. If `terraform apply` can create a Tunnel-Edit token, then compromising the Actions runner yields the authority to provision tunnels on the account — which is precisely the authority the "never in CI" rule withholds. The token value would also land in state, where it is readable by anything holding the R2 keys.

**Decision.** Terraform owns zone settings and the edge rate-limit ruleset. It does not create API tokens, and it does not manage Worker secrets. Both are bootstrap steps performed by a person, documented in `infra/terraform/README.md`.

**One configuration serves both environments**, not a directory each. The resources are identical by design — the whole value of staging is that it is the same infrastructure — so the only per-environment inputs are `account_id`, `zone_name`, and the backend `key`. A directory per environment invites exactly the drift that makes a staging deploy stop predicting a production one. The same reasoning applies to `.github/workflows/deploy.yml`, which both environments call.

Terraform also does not manage the Workers, their routes, or their custom domains: `custom_domain: true` in `wrangler.jsonc` creates the DNS record, and two tools on one record fight on every deploy. The zone is a `data` source rather than a resource, so `terraform destroy` cannot take the zone with it.

**Consequences.**

- The stack is small. Its value is the rate-limit rule — which `docs/OPERATIONS.md` § Cloudflare setup step 7 had carried as "_TBD_ threshold" — plus settings that are otherwise dashboard clicks, and a frame production can copy.
- Bootstrap is not fully automated, deliberately. The manual steps are exactly the ones whose automation would hand CI more authority than it should hold.
- If tunnel records ever need to be *audited* rather than managed, that is a read-only job for the reconciliation cron, which already does it — not an import into this stack.

## ADR-0040 — Terraform owns every runtime secret; CI holds only the keys to the state

**Status.** Accepted, 2026-08-06. Supersedes ADR-0039.

**Context.** ADR-0039 kept secret material out of Terraform so that compromising CI could not yield a token that provisions tunnels. The cost it accepted was a manual step: six `wrangler secret put` invocations per environment, performed from a laptop, with values a person had to invent, store somewhere, and remember to rotate.

That cost is larger than it looks. A secret typed by hand once is a secret nobody rotates, kept in whatever the operator had to hand. Two environments double it. There is no record of which value is deployed where, so "is staging using the same HMAC key as production" is unanswerable without going and looking. And the step is the kind that gets skipped, leaving a Worker deployed and refusing every request for a reason that takes a while to find.

**Decision.** Terraform generates and owns all six runtime secrets. `random_password` produces `POW_SECRET` and `IP_HASH_SECRET`; `cloudflare_api_token` mints the Worker's `CF_API_TOKEN` with exactly two permission groups; the remaining three are identifiers Terraform already knows. A single sensitive output carries them as JSON, and the deploy pipes it into `wrangler secret bulk`. No value is ever typed by a person or stored outside the state file.

GitHub Actions holds four values, none of which is a Worker secret: the Cloudflare API token Terraform authenticates with, the account id, and the two R2 keys for the state backend.

**Consequences.**

- **The Terraform state is now the most sensitive object in the deployment**, and this is the real price. `random_password` keeps its result in state and `cloudflare_api_token` keeps the minted token there, because Terraform must know a value to detect drift. Anyone who can read the state can read every secret, so the R2 bucket and its two keys are the thing to protect — they are what ADR-0039 was protecting by spreading the risk instead.
- ADR-0039's objection is not answered, it is accepted: CI *can* mint a Tunnel-Edit token, because it runs the apply. The mitigation is that staging and production are separate accounts (ADR-0038), so a compromised staging pipeline reaches only staging.
- **Partly superseded by ADR-0043, 2026-08-06**, on the point below: Terraform no longer mints the Worker's Cloudflare token. It still owns the two generated HMAC keys and still syncs the whole set with `wrangler secret bulk`, which is the part of this decision that survives.
- **Amended 2026-08-06, after the first apply.** The cost is larger than written above. The provider creates the Worker's token through `POST /user/tokens`, so the CI credential needs **User → API Tokens → Edit** — and a token holding that can mint *any* token the user could, including a full-access one. CI's authority is therefore not "can grant Tunnel-Edit" but "can grant anything". Accepted for staging on the same isolation argument, and flagged in `docs/DEPLOYMENT.md` as a decision to re-make rather than copy when production is set up. The alternative, had it been chosen, was to create that one token by hand and pass it as a fourth GitHub secret, leaving Terraform to generate only the two HMAC keys.
- Rotation becomes `terraform apply -replace`, which is a command rather than a runbook.
- `docs/OPERATIONS.md` § Secrets no longer says "never in CI" for the runtime set. It says what is true now: they live in Terraform state, and the state's credentials are the boundary.
- The permission-group names are upstream strings this project does not control, so they are variables with preconditions that fail the plan with the API call that lists the real ones — rather than minting a token with no permissions, which fails much later and much less clearly.

## ADR-0041 — A bootstrap root creates the state bucket, so only one credential is human-made

**Status.** Superseded by ADR-0042, 2026-08-06, before it was ever run. Kept because the constraint it wrestles with is real and the next person to consider an object store will meet it again.

**Context.** ADR-0040 moved every runtime secret into Terraform, leaving four manual steps: the Cloudflare account and zone, the CI API token, the R2 state bucket with its S3 keys, and the GitHub Environment. The bucket was the odd one out. It is not something a person needs to decide — it is a container with a name — and creating it by hand meant a dashboard visit, a second token creation flow, and two credentials copied out of a UI that shows them once.

It stayed manual for a real reason: Terraform's state cannot live in a bucket Terraform has not created. `terraform init -backend=false` does not resolve it, because a configuration with a backend block refuses to apply until that backend is initialised.

**Decision.** A second root, `infra/terraform/bootstrap`, with **no backend and local state**. It creates the R2 bucket and an API token scoped to R2 alone, and outputs the S3 key pair the main root's backend needs — the key id being the token's id and the secret the SHA-256 of its value, which is Cloudflare's own derivation for the R2 S3 API.

The main root is unchanged. It still expects a bucket and credentials to exist; it simply no longer expects a person to have made them.

**Consequences.**

- One human-created credential remains: the Cloudflare API token Terraform authenticates with. Everything else is generated.
- **This is a second directory, and it is not the split ADR-0038's environments were kept out of.** That split was per-environment, and would have drifted. This one is per-*account*, identical for staging and production, and run once.
- Its state is local and disposable. Losing it does not break anything: the bucket and token still exist and nothing depends on the state, so Terraform merely stops tracking them. Re-running against a lost state tries to create an existing bucket and fails, which is recoverable with `terraform import` or by skipping the root entirely.
- `prevent_destroy` on the bucket, because a `terraform destroy` that took it would leave the real infrastructure standing with nothing tracking it — unrecoverable without importing every resource by hand.
- The R2 key derivation is the one part not verified against a live account. If the backend fails to authenticate, that is the first thing to doubt; the fallback is the dashboard's R2 token flow, which shows a pair directly. `docs/DEPLOYMENT.md` says so at the point of use.

## ADR-0042 — State lives in HCP Terraform, not in an object store

**Status.** Accepted, 2026-08-06. Supersedes ADR-0041. Refined by ADR-0091 and ADR-0099. Superseded by ADR-0120.

**Context.** State had to go somewhere remote, because CI applies and a runner keeps nothing between runs. R2 was the obvious choice — same vendor, one credential already present — and it worked, but every version of it carried a bootstrap: the bucket has to exist before `terraform init` can run, and Terraform cannot create the store its own state lives in.

Three attempts at that bootstrap, each less bad and none good. A manual `wrangler r2 bucket create` plus a dashboard token: two credentials to copy and a step to forget. A separate Terraform root with local state (ADR-0041): a second state that is empty on every CI run, so it tries to recreate an existing bucket. A shell script deriving the S3 key pair from the Cloudflare token before Terraform starts: clever, and it made the pipeline self-sufficient, but it depended on an undocumented-in-our-tree derivation and put a bash prologue in front of every apply.

The common factor is that an object store is a *thing that must already exist*. A managed state backend is not.

**Decision.** HCP Terraform (`app.terraform.io`). The `cloud` block names neither the organization nor the workspace — `TF_CLOUD_ORGANIZATION` and `TF_WORKSPACE` supply both — so one configuration still serves every environment, the same property the backend `key` was carrying before. Workspaces are created on first `init`.

**Consequences.**

- Nothing has to exist before `terraform init`. The bootstrap problem is not solved, it is deleted.
- State locking, run history and a diff view come with it, none of which the bucket had. Concurrent applies were previously prevented only by the workflow's `concurrency` group.
- **One more vendor and one more credential.** GitHub holds three secrets instead of two, and the state — which since ADR-0040 holds every runtime secret — now sits with HashiCorp rather than in the same Cloudflare account as everything else. That is the real cost, and it is the argument someone may want to reverse later; ADR-0041 is kept for them.
- Workspaces must be in **local execution mode**. HCP defaults to remote, where it runs the plan on its own infrastructure — which would mean duplicating the Cloudflare credentials there as workspace variables, exactly the spreading of secrets ADR-0040 removed. This is a per-workspace setting and the one manual step the change adds.
- The CI Cloudflare token no longer needs R2 permissions.

## ADR-0043 — Terraform generates secrets, but never a Cloudflare credential

**Status.** Accepted, 2026-08-06. Supersedes ADR-0040 on the Worker's API token only.

**Context.** ADR-0040 had Terraform create the Worker's Cloudflare token with `cloudflare_api_token`, so that no human typed a credential and rotation was `terraform apply -replace`. The first apply revealed the price. The provider creates tokens through `POST /user/tokens`, so the CI credential needed **User → API Tokens → Edit** — and a token holding that can mint *any* token its user could, including a full-access one. Cloudflare also refuses to grant permissions the creating token does not itself hold, so CI additionally had to carry **Cloudflare Tunnel → Edit** purely to hand it onward.

The result was a CI credential whose authority was not "deploy this project" but "do anything to this Cloudflare account", in service of automating the creation of a token with two permissions.

**Decision.** `infra/terraform/secrets.tf` generates only the two HMAC keys, which grant no authority anywhere. The Worker's Cloudflare token is created by hand once per account and delivered as the GitHub secret `WORKER_CF_API_TOKEN`; the deploy merges it into the bulk file before calling `wrangler secret bulk`.

**Consequences.**

- The CI token loses two rows and can no longer mint a credential or create a tunnel. Compromising the runner now costs a deploy of arbitrary Worker code and zone-settings changes — bad, but bounded, and no longer an escalation to the whole account.
- One manual step per environment, and rotation of that one token becomes a dashboard task rather than a command. Everything else still rotates with `-replace`.
- The Worker's token no longer lives in Terraform state, so the state's blast radius shrinks to two HMAC keys and three identifiers.
- Two lists now have to agree that are not adjacent: `REQUIRED_SECRETS` in `apps/node/src/env.ts`, and what the deploy actually sets. `pnpm deploy:check` compares them and separately asserts that the workflow really writes the one name Terraform does not emit — a missing secret is otherwise a green deploy that refuses every request.
- ADR-0040's own argument for automation stands and is simply outweighed here: the thing being automated was small, and the permission required to automate it was not.
- **Both tokens become account-owned rather than user-owned**, which was impossible while Terraform minted one: `POST /user/tokens` is reachable only by a user token. With that call gone, every request the pipeline makes is account- or zone-scoped. Account tokens outlive the person who created them and cannot carry a user-scoped permission at all, so the scope-dropdown mistake that produced two failed runs is now unrepresentable. They cannot enumerate their own accounts, so `CLOUDFLARE_ACCOUNT_ID` becomes required rather than merely recommended — every job that runs wrangler already passes it.

## ADR-0044 — Federation comes next, ahead of the website and the desktop app

**Status.** Accepted, 2026-08-06. Reorders ADR-0031's placement; the design in ADR-0031 is unchanged.

**Context.** G2 is closed: a real port is open and a tunnel carries traffic on three operating systems. ADR-0031 put federation at Phase 5, "unblocks at G2, not before — well ahead of Phases 3 and 4, and parallel with them", which leaves the reading order ambiguous about what a person should pick up next. The obvious candidates were 2c (the website) and Phase 4 (the desktop app).

Two facts decide it. **v2 is still what serves users** — `nport.link` runs the old Worker, so nothing downstream of v3 is urgent in the way it would be if v3 were live. And **federation changes the shape of `apps/node`**: it gains `NODE_ID`, `PUBLIC_URL`, `REGISTRY_URL`, self-registration, and a usage field on `/v1/meta`; `crates/core` gains a discovery step in front of the `Api` client it already has; and the contract gains a node schema, two route groups and three error codes.

Building the site and the desktop app first would mean building both against a control plane whose configuration surface and client entry point are about to change. The site's docs describe how a client finds a server; the desktop app's Nodes screen (`docs/FEATURES.md` §3) does not exist yet precisely because discovery does not.

**Decision.** Do federation next: `packages/contract`, then `apps/registry`, then `apps/node`'s node fields, then `crates/core::discovery`. 2c and Phase 4 follow it. The phase keeps the number 5 — it is referenced from `CLAUDE.md`, `docs/ARCHITECTURE.md` §1 and ADR-0031, and renumbering four phases to express a priority the ordering-constraints section can state in a sentence is churn for nothing.

**Consequences.**

- The contract changes once, before anything is written against the parts of it that move. That is the same argument as Phase 1.5, applied a second time and for the same reason.
- 2c's own gate, G2c, gates the 3.0 *announcement* rather than the tunnel, so deferring the site does not defer anything a user can reach.
- Federation is where `apps/node` stops being "the control plane" and becomes "a node". Doing that while there is exactly one deployment, and no users on it, is as cheap as it will ever be.
- The v2 shim keeps serving `nport.link` throughout, so this reordering costs no user anything. It does mean v2 stays in production longer, which is the cost being accepted — Phase 6 moves further out.
- The registry holds no Cloudflare credentials and provisions nothing (ADR-0031), so this adds a deployable without adding a credential to protect. The staging pattern from ADR-0038 and ADR-0043 extends to it unchanged.


## ADR-0045 — The subdomain mirror is hand-written logic over generated constants

**Date** 2026-08-06 · **Status** Accepted

**Context.** `packages/contract/src/subdomain.ts` has said since Phase 1.5 that it is "**Mirrored in Rust** so the CLI can reject a bad name instantly instead of spending a round trip on it", and `packages/contract/fixtures/subdomains.json` has said its cases are exercised "by `subdomain.test.ts` AND by `crates/contract`'s Rust mirror, so the two implementations cannot disagree". Neither was true: `crates/contract` held `generated.rs` and `lib.rs`, nothing in `crates/` normalized or validated a subdomain, and the CLI sent whatever `-s` it was handed and waited for the server's `INVALID_SUBDOMAIN`. `docs/ROADMAP.md` records it as defect 34.

Writing the mirror forces two questions the original claim skipped over. **Where does the duplication go?** `RESERVED_SUBDOMAINS` is 53 names, and a second copy kept by hand is the exact shape of defects 22, 25 and 29 — a list standing behind a guarantee, correct until somebody forgets to add `paypal` twice. And **which unicode library?** NFKC is not in the standard library, and the fixtures require it: `ｍｙａｐｐ` must fold to `myapp`, or a full-width name is a visually identical second claim on one lease.

**Decision.** Split the mirror by kind: **constants are generated, rules are reimplemented.**

`pnpm codegen` emits `schema/subdomain.json` — the bounds, the zone suffix, and the three lists — and `cargo xtask codegen` turns it into consts in `crates/contract/src/generated.rs`. Adding a reserved name in `packages/contract` is therefore sufficient, and the drift gate makes it so. The rules — NFKC, the suffix strip, label validation — are written out in `crates/contract/src/subdomain.rs` and pinned against `fixtures/subdomains.json`, which **both** test suites now read.

NFKC comes from **`icu_normalizer`**, which is already in the `nport` binary's dependency graph: `hickory-resolver` → `idna` → `idna_adapter` → `icu_normalizer`. So this declares something the CLI already links — `Cargo.lock` gains one line and no new package — and its Unicode-3.0 licence is already on `deny.toml`'s allowlist for the same transitive reason.

It is declared `default-features = false, features = ["compiled_data"]`, and that is worth recording because the first attempt got it wrong in the direction this ADR is about. Written as a plain `"2.1"`, the defaults pulled `utf16_iter` and `write16` — support for normalizing UTF-16 in place, which nothing here does — while the comment beside it claimed no crate had been added. **The lockfile diff is the check**, not the reasoning that a crate is already present: "already in the graph" is a statement about the package, and features decide what that package drags in.

Length is counted in **UTF-16 code units**, matching JavaScript's `String.length`, because every length check runs before the charset check and therefore decides the *reason* a name is refused. A mirror that refuses the same input for a different reason is a mirror that misleads whoever reads the two messages side by side.

**Consequences.**

- `nport -s my_app` fails in about a millisecond with `invalid-characters`, instead of after a proof-of-work solve and a round trip.
- **The server stays authoritative** (invariant 3). The client refuses early; it never decides. A name the mirror accepts still has to survive `POST /v1/tunnels`, which normalizes again and owns the reserved list at the moment of the claim — and the CLI sends the user's **raw** input, so there is exactly one authority for the value that becomes a lease key.
- `crates/contract` is no longer wholly generated, and three places said it was. The rule is now per-file: `generated.rs` is off-limits, `lib.rs` and `subdomain.rs` are not.
- Three functions are deliberately **not** mirrored — `checkSubdomainShape`, `isReserved` and `isProtectedFromCleanup` — because their callers are the path parameter and the reconciliation sweeper, both server-side. Mirroring them would be untested surface.
- A per-node zone suffix is now one parameter rather than a rewrite, which matters because ADR-0031 gives every node its own domain. **Taken up in defect 36**: the suffix is a parameter on both sides, a node passes its own `CF_DOMAIN`, and `ZONE_SUFFIX` is only the default the client guesses with before it has discovered a node.

**Rejected.** *`unicode-normalization`* — the reflexive choice, and it adds a second copy of the normalization tables to a binary that ships eight platform packages, to compute an answer the tree can already compute. *Generating the rules too* — a code generator that emits NFKC and a suffix loop into another language is a thing nobody should have to debug, and the fixtures already give agreement without it. *Keeping the lists by hand on both sides with a test asserting they match* — workable, but it needs the lists in three places and makes adding a reserved name a two-language edit. *Skipping the mirror and correcting the two docblocks instead* — cheaper, and it leaves the round trip in place along with a fixture file whose whole purpose is cross-language agreement it was not providing.

## ADR-0046 — The registry gets its own OpenAPI document, and capacity is probed rather than claimed

**Date** 2026-08-06 · **Status** Superseded in part by ADR-0049, 2026-08-07

**Half of this is reversed and half survives on new grounds.** The two OpenAPI documents stay, but not
for the reason argued below: both now carry the same `servers` entry, and the split rests on disjoint
path spaces and per-document component reachability. **Capacity is claimed rather than probed**, which
reverses the second half directly — ADR-0049 accepts the objection this ADR raises and explains why it
is worth accepting. Kept in full because that objection is the cost of the decision that replaced it,
and a reader deciding whether to reintroduce a probe should read the argument for one first.

**Context.** ADR-0031 splits the control plane into many **nodes** and one **registry**, and ADR-0044 made that the next phase, contract first. Writing the contract raised three questions ADR-0031 did not have to answer, because they are about the shape of the description rather than about the architecture.

**One document or two?** `packages/contract` generates one OpenAPI document with one `servers` entry, and `ROUTES` was a single table. The registry is a separate deployable on `registry.nport.link` that holds no Cloudflare credentials.

**What is in a node entry?** `docs/FEATURES.md` §1 asks the registry to "collect per-node quota (plan tier, capacity, current usage)" and §3 draws a Nodes screen showing region, latency, plan tier, usage and health.

**How does a nested schema reach Rust?** `GET /v1/nodes` returns an array of objects — the first nesting in this contract. `z.toJSONSchema` inlines nested schemas by default, and `cargo xtask codegen` had no array support at all.

**Decision.**

**Two documents.** `schema/nport-registry.openapi.json` alongside `schema/nport-node.openapi.json`, from a second route table `REGISTRY_ROUTES`. One `servers` entry cannot describe two hosts, and a client generated from a merged document would call `api.nport.link/v1/nodes` — a path that does not exist there. Each document carries only the components it reaches, computed by walking `$ref`s rather than by a hand-kept list. `cargo xtask codegen` reads both and emits one Rust crate, because `crates/core` is a client of both; a name in both documents must mean one shape, and the emitter **checks** that rather than letting one definition win.

**Capacity is observed, never claimed.** A registration carries no `activeTunnels`, `maxActiveTunnels` or `status`. The registry probes the node's `GET /v1/meta` — which it must fetch anyway to know the node is alive — and stores what it saw. A node that could assert `activeTunnels: 0` would be selected first by every client, which is a free denial of service against whoever runs it, on an endpoint that is anonymous by design.

The two capacity fields on `GET /v1/meta` are **optional**, and that is a compatibility decision rather than laziness: discovery reads `/v1/meta` across third-party nodes that may be running older builds, and `contract-v1` is frozen. A required field would make an older node's meta fail to parse and get it delisted for being out of date rather than for being full. **Absent means unknown, and discovery treats unknown as usable** — a node that does not say is not a node that says no.

**Plan tier and latency are not in the contract.** Plan tier is an unverifiable claim about someone else's Cloudflare account, and the fact a client actually selects on is headroom, which the two capacity numbers give directly. Latency has to be client-measured: the registry's distance to a node says nothing about the user's, and a number measured in one datacentre and shown to someone on another continent is worse than none. Both stay in `docs/FEATURES.md` as UI work over data the client gathers.

**Components are converted through a zod registry**, so a component referencing another emits a `$ref` instead of a copy, and the Rust emitter gained `Vec<T>` by recursing through the same type mapping.

**Consequences.**

- Everything is additive to `contract-v1`. No existing route, schema or code changes shape; the control-plane document gains no node types.
- **Health and fullness stay separate.** `status` is `up | degraded | down` and says nothing about capacity, so a client can tell "try later" from "try elsewhere" — which is the distinction the design already draws by disabling full and offline nodes for different reasons.
- **`POST /v1/nodes` needs no `ownerToken`.** Authority to change an entry is re-proved on every call by the DNS TXT record, which beats a bearer token an operator would have to store: it cannot leak from a config file, and it is revoked by deleting a DNS record. The proof is bound to one node id, so publishing a record does not authorise every listing on that domain.
- It is marked non-idempotent for `POST /v1/tunnels`'s reason. The *effect* is an upsert, but a replay cannot succeed because the challenge is single-use, so a caller re-registers with a fresh challenge rather than retrying.
- The zod registry made the Rust emitter's inline-enum lookup unreachable. It was **replaced with a hard error rather than deleted**: without that branch an inline enum falls through to `String` and silently accepts every value the contract forbids.
- `nodeProofRecordName` puts the proof at `_nport-node.<domain>`, under a label no claim can reach — an underscore never passes `SUBDOMAIN_PATTERN` and `_` is a reserved prefix. The same reasoning `_acme-challenge` rests on, and there is a test asserting it rather than a comment.

**Rejected.** *One document with per-operation `servers`* — legal OpenAPI, and it still titles one document "control-plane API" while describing a service that provisions nothing; a generated client would offer node registration against the node's own host. *A `service` discriminator on `RouteDefinition`* — same problem, plus every consumer then has to filter. *Trusting a node's declared capacity* — cheaper, and it rewards lying with traffic. *A registration bearer token* — one more secret for an operator to store and for us to rotate, replacing a proof that is already re-checked on every call. *Emitting a Rust type per document* — `nport_contract::registry::Node` and `nport_contract::api::MetaResponse` split one contract across two module paths for no gain, since `crates/core` uses both.

## ADR-0047 — Worker plumbing shared in a package, rather than imported across deployables

**Date** 2026-08-06 · **Status** Accepted

**Context.** Phase 5 adds a second Worker. ADR-0031 said the registry's enrolment gate is "proof of work (reusing `apps/api/src/domain/pow.ts`)" — quoted as written, before ADR-0049 renamed that app to `apps/node`. The right instinct, and a path that cannot be imported: one app reaching into another's `src` couples two independently deployable Workers, so a refactor inside one silently breaks the other's build, and neither app's `package.json` would record the dependency.

Two things genuinely must not diverge. **Proof of work**, because the two services issue and verify challenges with the same algorithm — an implementation that drifted would verify something subtly different from what the sibling issues, and the failure would look like a client bug. And **the error envelope**, whose shape is fixed by `docs/ERRORS.md` and parsed by every client, including `crates/core`'s typed refusal reader. A second copy of that is how one service starts answering in a shape nothing is parsing for, which is ADR-0018's whole subject.

**Decision.** `packages/worker-kit` — `ApiError`, `envelope`, `retryAfterSeconds`, and the proof-of-work issue/verify/solve functions, moved out of `apps/node` with their tests. Both Workers depend on it; neither depends on the other.

The boundary is **no bindings, no `env`, no Hono**. That is what keeps the package testable under plain vitest rather than `workerd`, and it is the test for whether something belongs here: anything needing a binding stays in the app that owns the binding. So the middleware did *not* move — `requestId`, `rateLimit`, `clientGate` and `requireBindings` are typed against `apps/node`'s own `Env` and read its bindings, and generalising them over a type parameter to share four small functions would trade clarity for reuse nobody asked for.

**Consequences.**

- `apps/node/src/errors.ts` and `src/domain/pow.ts` are gone; imports point at `@nport/worker-kit`. 25 tests moved with them and run faster, since they never needed `workerd` in the first place — they touch no binding.
- **Sharing the algorithm is not sharing the trust boundary.** Each Worker signs challenges with its own `POW_SECRET`, so a challenge issued by the registry is not solvable for a node and vice versa. Worth stating, because "shared proof of work" reads as if it were one pool of challenges.
- `docs/ERRORS.md`'s generated `applies_to` named `apps/node/src/errors.ts`. Fixed in the generator, since the file is generated (invariant 6) — and it is a reminder that frontmatter is a path claim `verify-docs` does not check, because it only reads fenced layout blocks.
- ADR-0031's text still names `apps/node/src/domain/pow.ts`. Left as written: accepted decisions are superseded, never edited, and this entry is the supersession.
- One more package in the graph, and a real cost: `packages/worker-kit` is a third place a Worker change might need to land. Accepted because the alternative is two copies of the code that decides how every failure looks to every client.

**Rejected.** *Importing across `apps/`* — couples two deployables and records the dependency nowhere. *Duplicating both modules* — the drift this repository has spent thirty-five defects learning to distrust, and the error envelope is the worst possible thing to have two of. *Putting them in `packages/contract`* — the contract is the API's authority, not a runtime library; giving it a crypto implementation and an exception class would make "the contract" mean two different things. *A broader `packages/shared`* — a name that invites everything and explains nothing; the next thing that wants sharing should have to argue for its own boundary, as this did.

## ADR-0048 — Prerendered pages are served from Workers Static Assets, and e2e drives the Worker

**Date** 2026-08-07 · **Status** Accepted · **Refines** ADR-0006, ADR-0023 · **Refined by** ADR-0081 (vinext's `staticAssetsAdapter()` is the same answer)

**Context.** `apps/web` deployed a Worker in which **all 33 `/errors/[code]` pages returned 404**. Nothing local could see it. `next build` prerendered every one, `src/lib/error-codes.test.ts` asserted one page per code and passed, and the two routes anyone would check by hand — `/` and `/errors` — worked throughout, because they are fully static and get inlined into the Worker. The broken routes were exactly the ones nothing on the site links to, and they are the ones the product deep-links users to from a failing terminal.

The cause was a reasoning error recorded in `open-next.config.ts` itself: it configured no incremental cache, on the grounds that "there is no ISR and nothing to revalidate, so a KV or R2 cache would be a binding to provision, pay for, and reason about for no behaviour." True about revalidation. Wrong about serving — OpenNext writes pages produced by `generateStaticParams` **into** the incremental cache at build time and reads them back on every request. With no cache the handler threw `NoFallbackError`.

**Decision.** Two parts, and the second is why this is an ADR rather than a bug fix.

1. **`staticAssetsIncrementalCache`.** Prerendered payloads are served from the `.open-next/assets` directory the Worker already deploys. No namespace, no bucket, no binding — the original intent, now achieved. It is **read-only**: `set` and `delete` log an error rather than writing.

2. **`apps/web`'s e2e tier drives the built Worker, not `next dev`.** `playwright.config.ts` runs `opennextjs-cloudflare build && preview`. ADR-0023 said "asserting a deployed route end to end" and this is what that has to mean here: no tier that reads `.next/` or runs `next dev` can see a fault in how the Worker reads its own output, and `apps/web/CLAUDE.md` already warned that a mistake in this layer "deploys an empty site that returns 200".

**Consequences.**

- The read-only cache is a **constraint kept on purpose**. A route that starts needing real revalidation fails loudly instead of quietly serving a stale page — at which point the honest answer is a KV or R2 cache and its own ADR, not a silent upgrade.
- `preview` is required rather than `wrangler dev`, because `populateCache` is the step that copies the payloads into the assets directory. Running bare `wrangler dev` reproduces the same 404s against a build that is fine — a false alarm that cost an investigation during this work, so `playwright.config.ts` says so where someone would hit it.
- The e2e tier is CI's slowest job by an order of magnitude — a full Next build plus `workerd` boot. It gets its own job so it does not delay lint and typecheck.
- **The generated-page count is now load-bearing in two places**, which is the property worth having: the sitemap lists 35 URLs from the contract, and a spec fetches every one. A code added to `packages/contract` that failed to build a page would fail the e2e run rather than 404 for whoever needed it.
- Visual baselines are **armed, on Linux only**: ADR-0023 pins them there because font rasterisation differs per OS, so `apps/web/e2e/visual.spec.ts` skips on any other platform rather than recording a second baseline that would drift from the first. They were recorded by the `web-e2e` job itself and reviewed by eye before being committed; `docs/TESTING.md` § Frontend e2e has the procedure for replacing them.

**Rejected.** *A KV or R2 incremental cache* — real infrastructure to provision and pay for, for a site with nothing to revalidate; correct only once something genuinely revalidates. *`output: "export"`* — would make the whole app static assets and remove OpenNext, which is ADR-0006 territory and a much larger change than the bug warranted. *Testing `next start` instead* — faster and would not have found this, since the fault is in the Worker's own read path. *Leaving the 404s and asserting them* — a red test in CI is not a fix, and these pages are the entire remedy `apps/cli` offers for seven error codes.

## ADR-0049 — One hostname per deployment: a gateway Worker, service bindings, and heartbeat registration

**Date** 2026-08-07 · **Status** Accepted · **Supersedes** part of ADR-0046 · **Refines** ADR-0031 · **Amended by** ADR-0052 · **Refined by** ADR-0083 (local dev only)

**Context.** Federation gave a deployment two independently-addressed Workers: a node on `api.nport.link` and a registry on `registry.nport.link`. Three things went wrong with that shape before either was deployed.

**Every node operator needs a second hostname** for a service they will almost certainly never run — the registry is one deployment in the world, and `apps/registry` was in neither `deploy.yml` nor Terraform, so nobody had yet paid the cost of wiring even the first one.

**The cross-cutting middleware is duplicated.** `requestId`, `requireBindings`, `clientGate` and `rateLimit` exist in near-identical form in both apps, and each serves its own `GET /v1/challenge`. ADR-0047 moved the pure functions to `packages/worker-kit`, but the middleware could not follow: it reads bindings, and worker-kit's boundary forbids that.

**The registry probes.** Every five minutes it fetched `/v1/meta` from every node it lists, sequentially from one Durable Object — a fan-out that grows with the directory, to learn something each node already knows about itself.

**Decision.** One hostname per deployment, fronted by a **gateway** Worker that dispatches over Cloudflare **service bindings**.

```
api.nport.link ──► gateway (owns the route; the only public Worker)
                     ├──► node      (Cloudflare credentials, the DOs, provisioning)
                     └──► registry  (master deployments only)
```

The internal Workers declare no `routes` and set `workers_dev: false`, so they are unreachable except through the binding. **Role is deployment, not configuration**: a node operator deploys gateway + node, and the registry's code never reaches their account.

**Every registry route lives under `/v1/nodes`.** The gateway dispatches on path prefix, so a route outside that space is one no request can reach. `GET /v1/challenge` forced this: both services had one, and `apps/registry` requires its `POW_SECRET` to differ from the node's precisely so a node's challenge is not redeemable at the registry. Two secrets cannot share one path. The registry's moved to `/v1/nodes/challenge`.

**Liveness inverts.** The registry fetches nothing. A node registers on its cron, having first fetched its own `PUBLIC_URL/v1/health` to confirm the public path works, and carries its capacity in the request. The registry ages what it was told; a node that stops calling is presumed gone.

**Consequences.**

- **Two OpenAPI documents survive on different grounds.** ADR-0046 justified them by "one `servers` entry cannot describe two hosts". Both now carry the same `servers` entry, and the split rests on disjoint path spaces and per-document component reachability — the two properties already under test.
- **Capacity is claimed, not probed**, reversing ADR-0046 directly. Its objection stands and is accepted: a node asserting `activeTunnels: 0` is selected first by every client, a free denial of service against its own operator. The probe was never much of a defence — a node can answer `/v1/meta` with anything — and ADR-0031 already accepts that node operators can read the traffic they carry. A directory of parties trusted with traffic is not made safer by distrusting them about a counter.
- **ADR-0031's third enrolment gate changes.** Proof of work and the DNS TXT proof stay and are re-verified on every registration. The registry's liveness probe is replaced by the node's own check of its public URL, which is strictly closer to what a client experiences — it exercises DNS, the route, the gateway and the node, from outside.

  **Amended 2026-08-08: registration is driven by traffic as well as by the cron.** Cloudflare cron
triggers are best-effort, and staging went two hours without one while serving normally — long enough
for the registry to age node #1 out of the directory and for a fresh client to get `NO_NODE_AVAILABLE`
from a node that was up the whole time. Registration itself was never at fault: a `wrangler tail` caught
four consecutive ticks, five minutes apart, every one succeeding with no exception.

  So `GET /v1/meta` now claims a heartbeat from the Durable Object hop it already makes and re-registers
in `waitUntil` when the last one is over four minutes old. **A node carrying traffic is provably alive**,
which is a better liveness signal than a scheduler tick, and the two mechanisms are independent — either
alone keeps a node listed. A node with *no* traffic still depends on the cron, and that is the right way
round: nobody is affected by an idle node slipping out of a directory nobody is reading it from.

  The claim is atomic, because `/v1/meta` is polled by every client at startup and a plain "is it stale"
check would have all of them registering at once, each paying for a proof-of-work solve.

  **Amended 2026-08-07, after the first federated deploy.** "From outside" is the part that does not hold on a master deployment: `PUBLIC_URL` is the gateway's hostname on the same zone, so the check leaves the Worker and comes straight back into the account. Node #1 dropped out of the directory within ten minutes of every registration while serving traffic the whole time — the check was failing and taking the listing with it. The gate now distinguishes a **refusal** (a status from the edge: real evidence, still fails closed) from **silence** (a timeout or dropped subrequest: no evidence, registers anyway). A node cannot honestly test its own public URL from inside itself, and the honest response to that is to stop pretending the attempt is conclusive. `docs/ROADMAP.md` defect 41.
- **`apps/api` becomes `apps/node`**, `@nport/api` becomes `@nport/node`, `nport-api` becomes `nport-node`, and `api` is removed from the commit-scope list. The name always belonged to the hostname rather than to the Worker, and `api.nport.link` is the gateway's now — leaving the provisioning service called "api" would make every sentence about either one ambiguous. **It costs the staging deployment's Durable Object state**, because DOs cannot follow a script to a new name; staging leases live an hour and the directory has never held a row, and the window to pay nothing for this closed the moment production deployed. `docs/API.md` and `crates/core/src/api.rs` keep their names, because they are about the API a client speaks rather than the service behind it.
- **`sourceHash` crosses the binding as a header.** The gateway computes it and forwards `x-nport-source-hash`; internal services trust it **only because they are not publicly reachable**. That assumption is load-bearing and a stray `routes` entry would silently break it.
- **The gateway is a new single point of failure per deployment.** ADR-0031's "a registry that is down costs nothing" still holds for clients, which cache the list — but registry and node #1 now share a front door where they previously failed independently.
- One more Worker per deployment, one more hop per request. Service bindings avoid DNS and TLS but still count against the subrequest budget.
- An `app` config service is designed for and **not built**. A third binding and a path prefix is all it would take; an empty deployable is a thing to maintain, secure and document for no behaviour (ADR-0047's argument against a speculative `packages/shared`).

**Rejected.** *One Worker with path routing and an env flag* — role becomes configuration, the registry's code ships to every operator's account, and a misconfigured node could serve registry endpoints. *Gateway forwarding over public HTTP* — a full TLS round trip per request, and the internal services stay publicly reachable, which is most of what the split was for. *Keeping two hostnames* — the status quo, and it makes every operator provision DNS for a service they do not run. *Registry-side spot checks alongside heartbeats* — half of both designs: it keeps the fan-out that motivated the change while adding a second source of truth about the same fact.

## ADR-0050 — The desktop glass is opt-in per platform, and opaque is the default

**Date** 2026-08-08 · **Status** Accepted · **Refines** ADR-0021

**Context.** `apps/desktop/CLAUDE.md` has carried an open question since the scaffold: the approved design
is macOS Tahoe "Liquid Glass", every surface in the old mockup's `shared/tokens.css` is a
`backdrop-filter` layer, and `backdrop-filter` is the property that degrades worst on WebKitGTK — the
oldest engine we ship against. The instruction was to *"decide what the app looks like when it is
unsupported or too slow, rather than discovering it in a screenshot"*.

Reading the token sheet answers most of it. **Every glass surface is translucent over `--np-page`, which
is the one opaque value in the file.** `--np-window` is `rgba(30, 30, 34, 0.62)`, `--np-card` is
`rgba(255, 255, 255, 0.07)`, and so on down. Composite that stack over an opaque page and it is a
perfectly legible flat dark interface; all that `backdrop-filter` adds is the blur. The design does not
*depend* on the blur for contrast, which is the thing that would have made this hard.

So the hazard is not "no `backdrop-filter`". It is **a transparent window with nothing blurring behind
it** — surfaces at 62 % and 7 % opacity compositing over whatever wallpaper the user happens to have.
That is unreadable, and it is what the scaffold shipped: `tauri.conf.json` set `transparent: true` on
every platform, `styles.css` set `background: transparent` on `html, body, #root`, and `--np-page` was
never applied anywhere. On macOS a WKWebView often disguises this; on WebKitGTK, with transparency
depending on a compositor and no vibrancy API in the first place, it is the screenshot bug the gotcha
predicted.

**Two things are needed for glass, and they are not the same thing.** Blurring the *desktop behind the
window* is an OS compositor feature — `NSVisualEffectView` on macOS, Mica or Acrylic on Windows 11,
and **nothing at all on Linux**. `backdrop-filter` only blurs what is behind an element *within the
page*. Conflating them is why "does WebKitGTK support `backdrop-filter`" looked like the question; it
is not, because even a perfect implementation cannot reach the wallpaper.

**Decision.** Glass is an enhancement a platform opts into. Opaque is the default, everywhere.

- The window paints `--np-page` and is **not** transparent. The token stack composites over it exactly
  as designed, minus the blur.
- Transparency is enabled per platform, in the same change that installs a real vibrancy layer for that
  platform — never before. `tauri.macos.conf.json`, `tauri.windows.conf.json` and `tauri.linux.conf.json`
  are supported by the CLI we pin (verified against `@tauri-apps/cli` 2.11.4), so this is a config
  override rather than a runtime branch.
- The seam is one attribute: `:root[data-glass="on"]` drops the opaque page so the transparent window
  shows through. Nothing sets it today, which means today's answer to "what does it look like when
  unsupported" is *the same as everywhere else*, and the enhancement is what has to prove itself.
- `backdrop-filter` stays in the component styles unguarded. Where it is unsupported the surface keeps
  its translucent colour over an opaque page and simply is not blurred; there is no fallback to write.

**Linux is expected to stay opaque indefinitely**, and that is a product decision rather than a
temporary gap. There is no portable Linux API for blurring behind a window, so the honest options were
a flat interface or a fake one — a painted pseudo-wallpaper, which is what the mockup itself does and
says in its own comments is scaffolding rather than product.

**Consequences.**

- **The Linux app looks different from the screenshots**, deliberately. The old mockup's `README.md` rule 4
  already says the design is not the authority on behaviour; this is the first case where it is not the
  authority on appearance either, so it is written down rather than left for a bug report.
- **Nobody can see the glass yet**, including on macOS. That is the cost of making the safe state the
  default, and it is the right way round: the previous arrangement made the *unsafe* state the default
  on all three platforms and looked fine on the one machine anybody had run it on.
- **`window-vibrancy` is not a dependency**, and adding it is the macOS half of Phase 4's window work.
  It is deliberately not added here, because a dependency added for an effect nothing yet renders is a
  dependency nobody can evaluate.
- **A settings toggle becomes possible rather than necessary.** `data-glass` is already the shape a
  user preference would take, so "reduce transparency" costs an attribute rather than a refactor — but
  it is not built, because a toggle for an effect that exists on no platform is a control with one
  position.

**Rejected.** *`@supports not (backdrop-filter: …)` with a full set of opaque fallback tokens* — a
second colour system to keep in sync with the first, to solve a problem the translucent-over-opaque
stack does not have. *Detecting WebKitGTK's blur performance at runtime and degrading* — a frame-timing
heuristic that would flicker between two appearances on a machine under load, which is worse than
either appearance. *Painting a wallpaper behind the window on Linux* — an imitation of the user's
desktop that is wrong the moment they change it, and the mockup's own comments call this scaffolding.

## ADR-0051 — The config file's schema lives in `crates/core`, and each consumer owns its own I/O

**Date** 2026-08-08 · **Status** Accepted

**Context.** `~/.nport/config.toml` was `apps/cli`'s: the struct, the parse, the path resolution and
the file read all sat in `crates/cli/src/config.rs`. That was right while the CLI was the only thing
that read it.

`docs/FEATURES.md` §10 puts a Backend field on the desktop app's Settings screen and says it reads and
writes **that same file** — the CLI's format, "TOML, not JSON", correcting the mockup. And
`apps/desktop` cannot depend on `apps/cli`: they are siblings under `core` in the layering graph
(`protocol → core → { cli, desktop }`), and an edge between them is not in it.

So the Settings screen would have had to restate every field. The first time one side gained a key the
other did not know, a user's file would lose a value depending on which of the two last wrote it —
and `deny_unknown_fields` turns that into a *parse failure* rather than a quiet drop, so the CLI would
start refusing a file the app had just written.

**Decision.** The **shape** moves to `nport_core::config`; the **I/O** does not.

- `Config`, `parse` and `to_toml` live in `core`. Both consumers agree on the format by construction.
- Reading and writing bytes stays with whoever owns the environment: `apps/cli` for the terminal,
  `apps/desktop`'s commands for the window. Neither is in `core`.
- `path` and `nodes_path` move too, **as functions that take the environment rather than read it**.

That last point is the one that needed deciding, because `crates/CLAUDE.md` rule 9 says `core` never
reads the environment, and `crates/cli/src/config.rs` carried a note explaining why the resolution
lived there: *"a library reading `HOME` is how a test ends up writing to a developer's real cache,
which is exactly what the first draft of core's failover tests did."*

**That concern is about reading `HOME`, not about knowing the filename.** `path(env: impl Fn(&str) ->
Option<String>)` cannot touch the environment; its caller supplies the reader, and the caller is still
the CLI or the app. What moving it buys is that the two cannot disagree about *where* the file is —
a disagreement that would present to a user with both installed as settings that do not save.

**Consequences.**

- **`toml` gains the `display` feature and `core` gains the dependency.** Nothing in the workspace
  rendered TOML before; the CLI only ever read it.
- **`apps/cli::config` keeps its own `ConfigError`**, because it is the type that knows a *path* and
  a `std::io::Error`, and its variants map to a registry code the CLI renders. `core`'s `ParseError`
  says only what was wrong with the text. The CLI's tests were unchanged by the move, which is the
  evidence that the seam is in the right place.
- **The desktop writes the whole file.** The window shows every field the format has, so writing all
  of them is writing what the user is looking at — and `deny_unknown_fields` means there are no
  unknown keys to preserve, because a file containing one cannot be parsed at all.
- **`NPORT_HOME` is honoured by both**, which keeps `pnpm smoke`'s seam working for the app as well
  as the CLI.

**Rejected.** *A shared `nport-config` crate* — a fourth crate for one struct and two functions, and
`core` is already the thing both depend on. *Leaving the schema in `apps/cli` and having the desktop
depend on it* — the edge is not in the layering graph, and `crates/CLAUDE.md` names `core → cli` as
the most likely architectural regression in the repository; adding `desktop → cli` would make that
sentence harder to hold rather than easier. *A separate desktop settings file* — two files that mean
the same thing, and a user who set a backend in one wondering why the other ignored it.

## ADR-0052 — Capacity is measured against the zone, not configured

**Date** 2026-08-12 · **Status** Accepted · **Amends** ADR-0049

**Context.** `MAX_ACTIVE_TUNNELS` was `1000` in production against a zone that allows **200 DNS
records**, and every active tunnel costs one: `#provision` creates a `CNAME` for
`<subdomain>.<domain>` before the lease goes `ACTIVE`. The configured cap was therefore unreachable by
a factor of 5.1, and nothing said so.

The failure is quiet and lands on the user rather than on the operator who typed the number. Past
~190 live tunnels `createDnsRecord` returns a non-retryable 400; the saga compensates exactly as
designed, deletes the tunnel it had just made, and answers `PROVISION_FAILED`. Meanwhile
`GET /v1/meta` publishes `maxActiveTunnels: 1000` and `register.ts` sends the same figure to the
registry as this node's claimed headroom — so every client selecting a node is told about eight
hundred slots that cannot be filled. ADR-0049 argued that a node overstating its capacity "buys it
nothing, since the node then has to serve that traffic and its own `MAX_ACTIVE_TUNNELS` refuses past
the cap anyway". That reasoning holds only while the configured cap is *reachable*. When it is not,
the refusal comes from Cloudflare instead, in a shape no client can distinguish from a broken node.

The zone's allowance is not discoverable: it is a property of the Cloudflare plan (200 on Free for
zones created on or after 2024-09-01 UTC — `nport.link` was registered 2024-12-12 — 1,000 for zones
created before it, 3,500 on Pro). The *usage* is discoverable, and cheaply.

**Decision.** `MAX_ACTIVE_TUNNELS` demotes from **the** cap to a **ceiling on** the cap.

```
enforced = min(MAX_ACTIVE_TUNNELS, ZONE_RECORD_LIMIT − structural − RECORD_RESERVE)
```

- The `*/5` reconciliation cron makes one extra subrequest, `GET /zones/{id}/dns_records?per_page=1`,
  and reads `result_info.total_count`. `per_page=1` because only the count is wanted.
- The raw total crosses into the `Registry` DO and the arithmetic happens there, because the
  subtraction needs the live lease count and that object is the only thing holding it. What is stored
  is the **structural** remainder — records that are not tunnel `CNAME`s — which is the stable half:
  it moves when an operator adds a hostname, not every time somebody opens a tunnel.
- `ZONE_RECORD_LIMIT` is a new required var. It has to be told to the node.
- **Unmeasured falls back to the configured value.** A fresh Durable Object or a cron that has not run
  yet gets what the operator asked for; guessing a budget from no data would refuse creates on the
  strength of nothing.
- `Registry` also keeps `peak_active`, a high-water mark taken where `record` already counts. Nobody
  knows whether this node's real peak is twelve or a hundred and ninety, and that number is what
  decides whether any further capacity work is worth doing.

**Consequences.**

- **`GET /v1/meta` and the registry now publish the derived number**, so `maxActiveTunnels` in
  production *falls* from 1000 to roughly 186. That will read as a regression and is the opposite: it
  is the first time the field has been true. No contract change — the field already existed.
- **Invariant 3 gets closer to true.** "The server is authoritative for all time limits and ownership"
  was nominal for capacity while the authoritative number was one a human had typed.
- **The reconcile cron's worst case moves from ~25 subrequests to ~30**, against 50 on the free plan.
  Still bounded, and the count's failure is swallowed — reconciliation is the orphan safety net and
  must not stop running because a measurement did not come back.
- **`RECORD_RESERVE = 10` is not a measured number.** The structural figure is a five-minute-old
  sample, and it goes stale in the one direction that matters: an operator adding a hostname makes the
  real figure larger than the stored one, inflating the cap by exactly the amount that then fails to
  provision. Ten is more than anyone adds in five minutes and invisible against any real allowance.
- **`find-dns` and `count-dns` are distinct operations in `test/fake-cloudflare.ts`**, so the extra
  subrequest shows up in the asserted call list rather than hiding inside a listing.

**Rejected.** *Raising `MAX_ACTIVE_TUNNELS` to match the zone by hand* — the same class of number, one
plan change away from being wrong again, and it would still be wrong on every other deployment.
*Reading the limit from the Cloudflare API* — it is not exposed; plan entitlements are not a
zone property. *Counting records on every create* — a subrequest on the hot path to learn something
that changes at the speed of an operator editing DNS. *Deriving the cap in the route instead of the
DO* — the subtraction needs the live lease count, which would mean a second hop on `/v1/meta`, the
most-polled route on the node (rule 13).

## ADR-0053 — `docs/TASKS.md` is the work queue, amending ADR-0016

**Date** 2026-08-12 · **Status** Accepted · **Amends** ADR-0016

**Context.** ADR-0016 deleted v2's `TODO.md` and said individual work lives in GitHub Issues labelled
`phase-N`. Its objection was specific and correct: *"A flat markdown task file in a repo with an
issue tracker always rots."* v2's had multi-hundred-line entries duplicating `docs/` and referenced
paths that did not exist in the tree.

Two things changed on 2026-08-12.

**The repository is going closed.** Whatever issue tracker exists next is not the public one this ADR
was written about, and there is currently none at all — so "file an issue" is not an instruction
anybody can follow today.

**The consumer of the queue is now an agent loop in a fresh session.** It re-reads the queue every
iteration and has no memory of the last one, so the queue has to be *in the repository it is editing*
— visible to the same tools, versioned with the same commit, and correct at the same instant as the
code. An API call to a tracker is a second source of truth that a compaction can silently lose.

**Decision.** `docs/TASKS.md` holds the ordered work queue. `docs/ROADMAP.md` keeps phases, gates and
the defect log; `docs/FEATURES.md` keeps the feature checklist against the mockup. **A task says what
to do and when it is done; the reason it exists stays in ROADMAP or FEATURES and is linked, never
restated** (documentation rule 3).

**What answers ADR-0016's objection.** Rot is not prevented by good intentions here — it is prevented
by the same machinery that already caught defects 34, 36 and 46:

- `cargo xtask verify-docs` runs `check_source_references`, `check_relative_links` and
  `check_adr_references` over `docs/`. A task naming a file, ADR or link that does not exist **fails
  CI**. v2's `TODO.md` had nothing like this and that is exactly how it came to reference
  `server/src/index.js`.
- Tasks carry no rationale, so there is nothing in them to drift out of step with `docs/`.
- The queue is ticked in the same commit as the work, by the same agent, under the same
  definition of done.

**Consequences.**

- **Three files now describe outstanding work and each has one job.** ROADMAP: why, in what order, and
  what has already gone wrong. FEATURES: what the mockup asks for. TASKS: what to do next. A change
  that closes work updates the queue and whichever of the other two made the claim.
- **A task blocked on a human is listed and marked, not omitted.** A loop that cannot tell "nobody has
  bought the certificate" from "nobody has written the code" burns iterations on the first.
- **If a tracker comes back, this ADR is the thing to supersede.** The queue is deliberately plain
  markdown so it can be exported.

**Rejected.** *Re-opening ADR-0016 as wrong* — it was right about v2's file, and the failure mode it
named is real; this amends the circumstances, not the reasoning. *Keeping the queue in
`docs/ROADMAP.md`* — that file is already 1,500 lines of narrative and gate criteria, and burying a
work queue in it makes both harder to read. *Keeping the queue outside the repository* — the loop
edits the repository, and a queue it cannot commit alongside the work is a queue that disagrees with
the tree the moment either moves.

## ADR-0054 — Node enrolment is authenticated, because the relay makes the directory load-bearing

**Date** 2026-08-12 · **Status** Accepted, confirmed by the project owner · **Amends** ADR-0031 ·
Answers DEC-1 in `docs/TASKS.md`

**Context.** ADR-0031 chose enrolment that is open and anonymous, gated by proof of work, a DNS TXT
proof of the claimed domain, and — since ADR-0049 — the node's own reachability check. `docs/FEATURES.md`
§1 asks for signed registration in the same breath, and its open question 6 records that both cannot be
right.

The question stayed open because under the Cloudflare Tunnel data plane either answer was defensible.
**Three properties made anonymity safe there, and the relay reverses all three** (`docs/ROADMAP.md`
§ Phase 7):

- **A node served its own domain.** ADR-0031's accepted interception exposure was disclosed by the URL
  itself — `sub.nport.dev` is visibly not ours. The relay puts every tunnel on one hostname across
  accounts, so the operator carrying a request is invisible to the person who opened it.
- **Selection was the client's**, from a list it cached and could ignore. REL-10 moves placement
  server-side; the client no longer sees a list, let alone chooses from one.
- **The registry routed nothing.** REL-11 has the anchor forward to a node on a routing miss, so a
  directory row stops being advisory and becomes a destination for traffic addressed to our hostname.

**And the gate that did the authenticating work stops being publishable.** The TXT proof binds a node
id to a domain, and `verifyNodeUrl` requires the node's URL to sit under that domain — one check
covering both (`apps/registry/src/upstream.ts`). A relay node has no domain: its URL is a `workers.dev`
hostname on a zone Cloudflare owns, where no operator can publish `_nport-node`. The proof does not get
weaker; it becomes impossible to satisfy honestly.

**Decision.** From REL-11, a registration is **authenticated with a per-node key**, and the DNS proof
goes with the domain it proved.

- The registry holds one `NODE_ENROLMENT_SECRET`. A node's key is `HMAC(NODE_ENROLMENT_SECRET, nodeId)`,
  issued out of band by whoever runs the registry and held by the node as a deployment secret beside the
  two Cloudflare tokens `docs/ADDING_A_NODE.md` already requires. **The registry stores no per-node key**
  and verifies with one HMAC — the same shape as `POW_SECRET`, which signs challenges it never stores.
- The signature covers the whole registration body, including `url`, and an `issuedAt`. Skew beyond the
  existing 120 s window is refused and the signature is spent in the challenge ledger
  `apps/registry/src/do/directory.ts` already keeps, so a captured registration cannot be replayed into a
  delisted node's slot.
- **Revocation is a list of node ids in the directory**, because a derived key cannot otherwise be
  un-issued. Rotating `NODE_ENROLMENT_SECRET` revokes every node at once and is the break-glass.
- **Invariant 1 is untouched.** It forbids accounts for the people who open tunnels. This is a fourth
  deployment secret held by an operator who already holds `CLOUDFLARE_API_TOKEN`, `WORKER_CF_API_TOKEN`
  and optionally `POW_SECRET` and `IP_HASH_SECRET` — not a field on a user record. There is still no user
  database, no login and no signup.

**Consequences.**

- **`docs/FEATURES.md` §1's struck line is un-struck and open question 6 is closed.** The conflict was
  real; ADR-0031 is the half that gives.
- **Contribution stops being open, and that is a cost with a name.** Anyone could add capacity before by
  buying a domain; now they have to ask. Accepted because what is being contributed changed: capacity
  behind *our* hostname, chosen for a user by *our* placement. Open contribution was cheap while the URL
  said whose node it was.
- **ADR-0031's rejection of secret-based enrolment is answered rather than ignored.** It rejected "a
  shared secret that every prospective operator must obtain" because "a leaked one is worth no more than
  no secret at all". True of one global password; false of a per-node derived key, where a leak scopes to
  one id and is revocable.
- **Authority now leaks from a config file, which DNS proof could not.** `docs/API.md` says of the TXT
  proof that authority "cannot leak from a config file and is revoked by deleting a record". A Worker
  secret can leak, and a key holder can change their own `url` — the key *is* the node's identity. That
  is why there has to be a revocation list, and it is the sharpest thing given up here.
- **The registry gains a secret and still holds no credential.** `NODE_ENROLMENT_SECRET` authenticates our
  own artifacts to ourselves; it grants nothing at Cloudflare, so `apps/registry`'s "no API token, no
  account id, no zone id" survives intact.
- **Proof of work leaves `POST /v1/nodes`, and `GET /v1/nodes/challenge` with it.** It costs the honest
  node ~1.2 s of CPU every five minutes (`apps/node/src/register.ts`) to buy resistance to anonymous
  registration — exactly what a signature now buys for one HMAC, which is less work than verifying a
  solve. `apps/node`'s tunnel-create challenge is untouched, and so is ADR-0049's path-prefix dispatch.
- **Three documents describe the current gates and change with REL-11, not before**: `docs/API.md`
  § Enrolment is open, anonymous, and gated by DNS, `docs/ARCHITECTURE.md` §1's enrolment paragraph, and
  `docs/ADDING_A_NODE.md`, whose "set five values and run one workflow" gains "and ask for a key". The
  tunnel data plane is deployed and all three are true until it is replaced.

**Rejected.** *Keeping enrolment anonymous and allowlisting ids in the anchor instead* — an allowlist
with extra steps, and it moves the trust decision out of the directory that already models nodes into a
Worker's environment. *Trust on first use, the registry minting a key on first registration* — first use
is precisely when an attacker races the honest operator, and it hands the directory a secret to store and
rotate. *mTLS between node and registry* — buildable, and a heavier trust anchor (issuance, rotation, a
binding per node) for what one HMAC key gives. *Giving every node a domain again to keep the DNS proof* —
pays a domain per node for the property the relay was adopted to remove.

## ADR-0055 — Nodes are ours alone: no third-party node, and no account to connect

**Date** 2026-08-12 · **Status** Superseded by ADR-0076 · **Decided by the project owner** · **Amends** ADR-0031 ·
**Amended by** ADR-0059 · Answers DEC-2 in `docs/TASKS.md`

**This one is not derived from the tree.** DEC-2 asked a narrow question; the answer given is wider than
the question: **nobody but the project owner adds a node.** The repository is going closed and NPort stops
being something other people deploy (OPS-1, ADR-0053 § Context). It is recorded here because no amount of
reading the code implies it, and because every document listed below assumed the opposite.

**Context.** The mockup's first run offers two paths — the shared backend, or "own Cloudflare"
(`docs/FEATURES.md` §12) — and open question 4 asks what the second would even mean: does connecting an
account make you a public node, a private node, or neither? It says the answer decides "whether their own
quota replaces the shared one".

The tree had already narrowed that. The limit a person meets is `MAX_CONCURRENT_PER_SOURCE: 3` — ours and
enforced per caller, so no account anyone connects lifts it (ADR-0052), and the real Cloudflare ceilings
are orders of magnitude from one person's use. A node is a deployment rather than a configuration
(ADR-0049). Listing is no longer self-service (ADR-0054). REL-12 removes the Cloudflare API token from a
deployment altogether, leaving nothing to connect.

**Decision.** Three things: the first is the owner's, and the other two follow from it.

1. **There is no third-party node.** The directory lists nodes the owner runs and no one else may join it.
   ADR-0031's "anyone can contribute one" is withdrawn. What survives of that ADR is its architecture, and
   federation still happens for the reason it always did — one operator, several accounts, additive
   capacity.
2. **Connecting a Cloudflare account is not something the app does.** The own-Cloudflare branch of first
   run is withdrawn rather than designed. What survives is already built: point the app at a backend with
   `settings.backend`, the same `~/.nport/config.toml` field `--backend` reads (ADR-0051).
3. **"Register a private node from the app" is withdrawn** (`docs/FEATURES.md` §10). Registering is what
   makes a node public, and the directory is closed.

**Consequences.**

- **ADR-0054's enrolment key has one issuer and one holder.** Its "contribution stops being open, and that
  is a cost with a name" was weighing strangers who no longer exist, so the cost does not arise. The key
  still earns its place: it is what stops anyone *else* being routed to.
- **`docs/ADDING_A_NODE.md` stops being an invitation** and becomes the owner's runbook for their own
  second account — which is the path REL-11 will actually walk, and the first time it is walked at all. A
  status line says so now; REL-11 rewrites the page.
- **A false string ships today and is corrected here.** `apps/desktop/src/components/sidebar.tsx` prints
  "Running on your own Cloudflare account." under the slots meter on every run, transcribed from the
  mockup. It was only ever true in the fiction this ADR withdraws, and it also tells the reader the 3 is a
  Cloudflare number — which `.claude/DESIGN.md` §8 forbids in as many words. It becomes the line that rule
  prescribes. The old mockup's `README.md` rule 4 is the licence: where the design disagrees with an invariant,
  the design is wrong. Defect 57.
- **UI-7 gets smaller, not blocked.** Onboarding has one path and a skip to build, not a token-entry flow
  with zone selection and permission validation.
- **`.claude/DESIGN.md` §12 loses two of its undesigned items.** They are not designs still owed; they are
  withdrawn, and a list that keeps them reads as work outstanding.
- **Bigger claims are now false and are deliberately *not* fixed here.** `README.md` and the root
  `CLAUDE.md` call NPort MIT-licensed, `LICENSE` is MIT, and `docs/SELF_HOSTING.md` addresses people who
  will not have the source. Relicensing carries legal weight and cannot be inferred from a sentence about
  nodes — **DEC-6** carries it, and this ADR stops short on purpose.
- **Invariant 1 is untouched.** Closing the *deployment* side changes nothing for the people who open
  tunnels: still no account, no signup, no login.

**Rejected.** *A private node configured from the app* — the app would have to upload Workers scripts into
someone's account, which is a deploy tool wearing a settings screen. *Public node by connecting an account*
— collides with ADR-0054 and with the decision above. *Leaving the question open until UI-7* — the flow
cannot be designed around a branch that has no meaning, and open question 4 had already been quoted twice
as though it were live.

## ADR-0056 — The Tauri IPC boundary stays hand-typed, with a test instead of a generator

**Date** 2026-08-12 · **Status** Accepted · **Amends** ADR-0009 · Answers UI-3 in `docs/TASKS.md`

**Context.** ADR-0009 set the rule that a boundary's authority is whichever side owns the invariants,
and applied it: "Rust owns Tauri IPC command signatures, so that boundary generates the other way
(`tauri-specta`)." Six documents and source files have since described
`apps/desktop/src/generated/bindings.ts` as generated, in the present or future tense. Nothing
generates it, and defect 42 was two of those files claiming it already existed.

**`tauri-specta` for Tauri v2 has never had a stable release.** The registry has three stable versions
— `0.0.2`, `1.0.0`, `1.0.2` — all on the Tauri v1 line, so `cargo add tauri-specta` in this repo
resolves to `1.0.2` and does not work here. Every Tauri v2 version is a release candidate:
`2.0.0-rc.20` in September 2024 through `2.0.0-rc.25` in May 2026, with `specta` itself on a matching
`2.0.0-rc.25`. That is not abandonment — rc.25 has over a hundred thousand downloads — but after two
years of candidates it is not something to bet a build on either.

**And it would not stay in `apps/desktop`.** `specta::Type` has to be derived on every type crossing
the boundary, and this boundary carries `MetaResponse` and `ErrorCode` from `crates/contract` — which
is **generated** (invariant 6), so `cargo xtask codegen` would have to learn to emit the derive — and
`Config` from `crates/core`, which `apps/cli` also depends on. A pre-release crate would end up in
the dependency tree of a binary that has no use for it, to type seven commands.

**What the boundary actually carries is smaller than it looks.** The payload types most worth pinning
are already generated on both sides from one authority: `packages/contract` reaches TypeScript through
`pnpm codegen` and Rust through `cargo xtask codegen`. What is genuinely hand-typed is seven command
names and three desktop-local structs.

**Decision.** Stop calling it generated. `src/ipc/` is hand-typed and says so, and the claim is
withdrawn from all six places rather than deferred again.

**In its place, the one thing a generator would have caught and nothing else here can**: that the two
sides name the same commands. `apps/desktop/src/ipc/commands.test.ts` parses `generate_handler![…]`
out of `src-tauri/src/lib.rs` and every `invoke("…")` out of `src/ipc/`, and fails if either list
holds a name the other does not — in both directions, because a registered command nobody calls is
either dead or an unfinished screen.

**Consequences.**

- **Argument and return shapes are still unchecked, and that is the cost.** A command whose parameter
  changed type passes this test. Accepted because the shapes that would hurt most are generated
  already, and because the failure that has actually happened in this repo is a renamed or forgotten
  command rather than a silently retyped field.
- **The test parses source with a regex**, which is the fragile part, so it asserts it found commands
  on both sides before comparing them — an empty match would otherwise make it pass forever. Watched
  fail on purpose: commenting out `health` reported it in both directions, and reported it as
  `// health` until the parser learned to strip comments.
- **`crates/xtask`'s `PLANNED` list loses an entry.** `generated/bindings.ts` was exempted from
  `check_source_references` as a file named before it exists; it is now a file that will not exist,
  and an exemption nobody removes is how the check quietly stops covering things.
- **ADR-0009's rule is intact; only its example was wrong.** The authority for the IPC boundary is
  still Rust — a command is changed there and the TypeScript follows. What changes is that the
  following is done by hand and checked, rather than generated.
- **If a stable `tauri-specta` 2 ships, this is worth revisiting**, and the test above is what would
  be deleted. Nothing else here depends on the boundary staying hand-written.

**Rejected.** *Taking the release candidate anyway* — it reaches `crates/contract` and `crates/core`,
and ADR-0022 pins exact stable versions precisely so a toolchain surprise does not land mid-phase.
*Vendoring the generator* — a build tool to maintain, for seven commands. *Leaving the claim in place
and doing nothing* — that is defect 42, which is what this task exists to close. *Deriving `specta`
only on desktop-local types and hand-writing the rest* — a generator covering the easy half while the
hard half stays hand-written is the worst of both, and it would still take the pre-release dependency.

## ADR-0057 — CI runs in a public repository; the private tree keeps only what holds a secret

**Date** 2026-08-14 · **Status** Superseded by ADR-0080 · **Amends** ADR-0023 · **Amended by** ADR-0058, ADR-0060 · Answers OPS-10 in `docs/TASKS.md`

**Context.** GitHub Actions has refused every job in `nport` since 2026-08-13:
*"recent account payments have failed or your spending limit needs to be increased"* (defect 79).
Nothing merges with confidence while that holds, and the tree is not the problem — the whole
definition-of-done gate passes locally on the commits that were refused.

**The cause is cadence, not runner cost, and that reframes every option.** Measured from the runs
API: 38 workflow runs on 08-12 and **199 on 08-13**, roughly a hundred pushes a day from a
push-per-task rhythm. At ~46 billed units per push that is 30–70× the Free plan's 2,000 minutes a
month. Deleting every macOS and Windows job — the 10× and 2× multipliers, the obvious suspects —
would still have left it ~20× over. Only unmetered runners fix a volume problem.

**Two venues are unmetered and neither covers the whole job list.** Public repositories get
unlimited GitHub-hosted minutes; self-hosted runners are never billed at all. But `panda-alpha` and
`panda-beta` are Linux X64, so they cannot run the macOS and Windows legs that Gate G2's
cross-platform criterion rests on — and those were 93% of a nightly smoke's cost, the macOS leg
alone billing 50 units. The split falls out of that: Linux and anything holding a credential on
panda, everything else in the public repository.

**Decision.** CI jobs move to `ppap`, a public repository holding workflow files and
nothing else. They are authored here under `.github/workflows/ppap/` — a directory GitHub never
executes, because only the top level of `.github/workflows/` is read — and mirrored out by
`trigger-ci.yml`. Every push dispatches `repository_dispatch: nport-ci`; ppap checks this tree out
with a read-only token and reports back as commit statuses, aggregated into `ppap / summary`.

Everything holding a secret stays here and runs on panda, selected by `vars.USE_SELF_HOSTED`, which
routes back to GitHub-hosted runners in one settings edit. `smoke.yml` is split rather than moved:
`deploy.yml` invokes it with a same-repo `uses: ./…`, so the file stays as a Linux leg on panda while
the nightly 3-OS matrix moves.

**Consequences.**

- **A red run publishes source into a public log.** Clippy, `tsc` and vitest print spans from the
  failing file; `codegen-drift` prints a diff of the private tree, which is its entire diagnostic
  value and was kept rather than reduced to `--stat`. This is the accepted cost, taken deliberately
  by the owner rather than discovered later. `docs/CI.md` § What is public enumerates it.
- **It is not an answer to DEC-6.** Relicensing is the owner's legal call and stays open. ADR-0055
  says it cannot be inferred from a sentence about nodes; it cannot be inferred from a CI cost
  decision either, and a workflow file is not where that question gets settled.
- **The Actions cache is a disclosure channel open even when runs are green** — `rust-cache` stores
  `.rmeta` and the generated `OUT_DIR`, and a fork's pull request can read a public repository's
  cache scope. Closed structurally rather than by a setting: ppap has no `pull_request` trigger.
- **The macOS and Windows Rust matrix runs on every push again**, not just on pushes to a long-lived
  branch. The conditional matrix existed to avoid the multipliers, and on a public repository the
  reason is gone. This is coverage the move buys rather than costs.
- **`web-e2e` is pinned to `ubuntu-24.04`**, which is what amends ADR-0023. That ADR made Linux the
  visual baseline platform, and "Linux" turns out not to be the real invariant: `--np-font` resolves
  to none of its faces there, so the baselines encode one runner image's fontconfig substitution.
  An unpinned `ubuntu-latest` re-rasterises every baseline the day GitHub rolls the image.
- **Deploy credentials now pass through a long-lived machine.** A GitHub-hosted VM is destroyed after
  each job; panda is not, and `_work`, `~/.cargo` and `~/.ssh` persist between jobs. The owner
  accepted this against a metered cost of under $2/month for the alternative.
- **CI definitions exist once.** The private `ci.yml` and `codegen-drift.yml` are deleted rather than
  kept as a guarded fallback — two copies of a workflow is the drift this repository has been bitten
  by five times in documentation alone.
- **A CI change on a branch other than `main` would not take effect until it merged**, because the
  mirror runs from `main`. Moot while `main` is the only long-lived branch, and mitigated anyway by
  keeping ppap job bodies thin: `.github/actions/` is not mirrored, so composites are read at the
  commit under test.

**Rejected.** *Raising the spending limit and changing nothing* — at the observed cadence that is
~$350/month, and the volume problem is untouched. *panda only, with macOS and Windows dropped* —
Gate G2's cross-platform criterion is the thing `smoke.yml` exists for, and giving it up to save $26
a month is a bad trade. *panda only, with macOS and Windows nightly on metered runners* — the
strongest alternative at ~$28/month and no disclosure at all; rejected by the owner in favour of $0,
with the log exposure understood. *A public mirror of the source itself* — that answers DEC-6 by
accident and in the wrong direction. *`workflow_call` into ppap* — a reusable workflow's jobs are
billed to the calling repository, so it would spend the blocked minutes and fail identically. *One
PAT for both repositories* — a fine-grained token is scoped to one owner and cannot span a user and
an organisation, and the classic PAT that could would put full `repo` scope in a public repository.

## ADR-0058 — The deploy pipeline moves to the public repository too, credentials and all

**Date** 2026-08-14 · **Status** Superseded by ADR-0080 · **Amends** ADR-0057

**Context.** ADR-0057 split CI into `ppap` and set a criterion for what stayed behind:
*"a job holding a real secret stays here."* The deploy pipeline held four —
`CLOUDFLARE_API_TOKEN`, `CLOUDFLARE_ACCOUNT_ID`, `WORKER_CF_API_TOKEN`, `TF_API_TOKEN` — so it
stayed, on the self-hosted runners, where it costs nothing.

**The owner has decided to move it anyway.** The reason is not cost, and it is worth writing down
that it is not: the deploys were already unmetered on `panda`, so this saves **nothing**. What it
buys is one workflow in the private repository's Actions tab instead of three, and a single place
where every workflow lives.

**The objection was put and overruled, which is what this entry records.** Both alternatives were
priced before the call: keeping deploys on panda costs $0 and keeps every credential private; moving
them costs $0 and does not. The decision was made with that in front of it.

**Decision.** `deploy.yml` and `deploy-node.yml` move to `.github/workflows/ppap/`, mirrored into
ppap like the rest. Their secrets and the `staging` Environment are recreated in the public
repository. The private repository keeps exactly one workflow, `trigger-ci.yml`, which mirrors the
definitions out and dispatches — `nport-ci` on every push and pull request, and `nport-deploy` on a
push to `main`.

**Consequences.**

- **Anyone who can land a file in ppap can read production credentials.** That is the whole cost,
  stated plainly. The token set is full control of the Cloudflare account — deploy arbitrary Worker
  code, change DNS, read `WORKER_CF_API_TOKEN` and provision tunnels — plus the Terraform state.
- **Two settings on ppap are now load-bearing rather than tidy**: no `pull_request` trigger, and
  approval required for outside collaborators. Elsewhere they protect a read-only token; here they
  protect the account. ADR-0057 already forbade a `pull_request` trigger for a weaker reason.
- **Deploy logs are world-readable.** They print hostnames, Worker names, Terraform plan output and
  the shape of the infrastructure. Secret *values* stay masked; everything around them does not.
- **`pnpm deploy:check` was repointed** — it reads the workflow by path to prove each Worker's
  required secrets are supplied, and that path is hard-coded so a future move breaks it loudly.
- **`check_public_workflow_secrets` keeps its job by changing it.** It no longer means "only
  `PAT_TOKEN` may appear in a public workflow"; it means "only these seven, and a new one is a
  decision". It also now reads secrets solely inside `${{ … }}`, because `deploy.yml` indexes a
  Python dictionary as `secrets["CF_API_TOKEN"]` and the old scan called that a leak.
- **A node operator forks ppap rather than the private repository**, and supplies a `PAT_TOKEN` for
  whichever tree they want deployed. `docs/ADDING_A_NODE.md` carries the change.
- **Reversing this is cheap in code and expensive in credentials.** The files move back in one
  commit; the tokens have to be rotated, because they will have been in a public repository's
  settings and any exposure is not undone by moving a file.

**Rejected.** *Keeping deploys on panda* — recommended, costs the same, keeps the credentials
private; overruled. *Moving the pipeline but leaving the secrets behind* — not possible, since
deploying a Worker requires the Cloudflare token at the point of deployment. *Having ppap dispatch
back to the private repository to run the deploy* — circular, and it would reintroduce the workflow
this move exists to remove.

## ADR-0059 — The self-service node path is deleted, not just uninvited

**Date** 2026-08-14 · **Status** Superseded by ADR-0076 · **Decided by the project owner** · **Amends** ADR-0055

**Context.** ADR-0055 closed the directory: every node is the project owner's, and nobody else may
join. It corrected the documents that had assumed otherwise but left the machinery standing —
`deploy-node.yml`, `docs/ADDING_A_NODE.md` and `scripts/node-config.mjs`, a fork-and-dispatch path
whose whole purpose was letting a stranger contribute capacity to a directory that no longer accepts
strangers.

**Uninvited machinery does not stay inert; it stays convincing.** Two days after ADR-0055, the
workflow's own header still opened *"Run a node of your own, from a fork … into **your** Cloudflare
account"*, because the sweep that fixed the docs did not reach a YAML comment. Anybody reading the
repository rather than the ADR index would have believed it, and the file was the more authoritative
of the two — it is executable.

**Decision.** Delete all three. Being unavailable is not a state a workflow can hold; a workflow
either exists and can be dispatched, or it does not exist.

**Consequences.**

- **A second node is deployed by hand, following `docs/SELF_HOSTING.md`.** That page was always the
  manual route, is complete and followable, and needs no clone-free automation for an operator who
  already has the repository.
- **Gate G5 is unaffected.** It wanted a second Cloudflare account (OPS-3) far more than it wanted a
  workflow, and OPS-3 is still what it waits on.
- **`docs/SELF_HOSTING.md` stops advertising the shorter path** and says plainly that the deployment
  it produces is private, which is what it was always right for.
- **`scripts/node-config.mjs` goes with it.** Its only caller was the deleted workflow; a script with
  no caller is a thing the next person has to read before discovering it does nothing.
- **The `_nport-node` TXT domain proof is untouched.** It belongs to enrolment (ADR-0054, REL-11),
  not to the deployment path, and the relay still needs it.
- **Nothing is lost that ADR-0055 had not already withdrawn.** This is the deletion that entry
  implied and did not carry out — recorded separately because the gap between the two was itself the
  problem.

**Rejected.** *Keeping the workflow for our own second node* — it is shaped for a fork with its own
account settings, not for the owner deploying into a second account they control, and
`docs/SELF_HOSTING.md` already covers that case without a credential handed to a workflow.
*Marking the files retired in place* — a comment saying "do not use this" sits directly above a
runnable `workflow_dispatch` button, which is exactly the arrangement that produced the stale header
this entry exists to remove.

## ADR-0060 — Deploying is a versioned release, not a consequence of pushing

**Date** 2026-08-14 · **Status** Accepted · **Decided by the project owner** · **Amends** ADR-0057

**Context.** ADR-0057 moved CI into `ppap` and, in passing, wired staging to deploy on
every push to `main` — the branch had just absorbed `v3-new-architect`, which was the old deploy
trigger, so the behaviour came along with the rename rather than being chosen.

**Deploying every commit means no deploy is a decision.** Staging runs whatever landed last; there is
no answer to *which build is on staging* beyond a commit SHA, and nothing named that production could
be promoted from later. It also spends a real tunnel create per push on the `Prove a tunnel` job, at
roughly a hundred pushes a day.

**Decision.** A push to `main` runs CI and stops. Deploying is the `Release` workflow in the private
repository, dispatched by hand with one of five modes: `next-build`, `patch`, `minor`, `major`,
`release`. It computes the next version, writes it into the tree, commits, tags `v<version>`, and
dispatches the deploy **for that tag** — not for `main`, which may already have moved.

**Candidates are pre-releases: `3.0.0-rc.1`, `3.0.0-rc.2`, then the clean `3.0.0`.** The owner's first
sketch was `3.0.0+1`, and build metadata does not work here: semver ignores everything after a `+`
when comparing, so every candidate would tie with the release, including against
`MIN_CLIENT_VERSION` — where a candidate must be refused and the release must pass. crates.io also
rejects build metadata and Windows MSI needs a plain triple, so `+N` could not have reached
`Cargo.toml` or `tauri.conf.json` at all. A pre-release orders correctly, is accepted everywhere, and
is the same mechanism `3.0.0-dev` already relies on.

**Consequences.**

- **Staging lags `main` between releases, deliberately.** That is what makes "which build is on
  staging" answerable. CI still runs on every push, so nothing loses coverage.
- **Production promotes a tag.** `docs/DEPLOYMENT.md` § Adding production carries the workflow: it
  takes a `v3.x.y` that has already run on staging and deploys that artifact rather than rebuilding
  one. The release is deployed to staging first, so nothing reaches production untried.
- **The version reaches two files, and they disagreed until now.** `apps/cli/Cargo.toml` said
  `3.0.0-dev` while `apps/desktop/src-tauri/tauri.conf.json` said `0.0.0` — so the desktop app called
  itself version zero while `docs/RELEASE.md` named that file as its source. One computation writes
  both. Every `package.json` stays `0.0.0`: they are private workspace members, never published.
- **No codegen is coupled to it.** `schema/cli.json` does not embed the version, so a bump cannot
  cause drift. If that changes, the `drift` job on the release commit is where it surfaces.
- **The arithmetic is a table, and it is asserted.** `scripts/lib/version.mjs` holds seventeen cases,
  run by `--selftest` in CI beside `deploy:check` and `licence:check`. `scripts/` is outside the pnpm
  workspace and therefore outside `turbo run test`, so a `*.test.mjs` there would have run nowhere —
  which is worth knowing before adding one.
- **A third tag namespace.** `v3.x.y` for the service, beside `cli-v3.x.y` and `desktop-v3.x.y`.
  The two artifact tags are pushed by hand and trigger a build; this one is *created by* the workflow.
- **Two refusals are designed, not defensive.** `next-build` on a clean release and `release` with no
  candidate both stop before writing anything, because guessing which line the operator meant is
  worse than asking again.

**Rejected.** *Deploying on a tag push instead of a dispatch* — it would work, but computing the next
version by hand is the step this exists to remove, and a mistyped tag is a deploy of the wrong thing.
*`3.0.0+1` as asked* — covered above; the format cannot order and cannot be written to the files that
need it. *Keeping the push trigger for staging and tagging only for production* — then the thing
promoted to production has never run anywhere as a tag, which is the property promotion is for.

---

## ADR-0061 — The theme follows the OS, and Windows keeps its own title bar

**Date** 2026-08-14 · **Status** Accepted · **Decided by the project owner** · **Closes** DEC-5 · **Decision 1 superseded by** ADR-0106

**Context.** `.claude/DESIGN.md` §12 listed three things as undesigned: a "follow system" theme, and
the Windows and Linux shells. Two of them were live questions; the third was not, and ADR-0050 had
already settled Linux as *"opaque indefinitely, as a product decision rather than a gap"*.

**The theme half turned on a finding, not a preference.** The old mockup's `desktop/index.html` draws no theme
control inside the window at all. Its `Dark` and `Light` buttons sit at line 65 — in the *stage*
chrome, beside *NPort for Mac*, *Menu bar* and *First run*, which the old mockup's `README.md` names as
demo-only scaffolding. The window itself starts at line 72, and Settings' five sections are Control
plane, Preferences, Supporter account, Support and Language. There is no Theme section to build.
Meanwhile `index.html` pinned `data-theme="dark"`, nothing ever wrote it, and the complete light half
of the token sheet was unreachable in a running app (defect 73).

**Decision.**

1. **The theme follows the OS, with no in-window control.** One `prefers-color-scheme` query drives
   the `data-theme` attribute. This is the only option that adds no element the design does not draw.
2. **Windows gets its native title bar.** The macOS shell keeps `titleBarStyle: "Overlay"` +
   `hiddenTitle` and the traffic lights inline at the top of the sidebar, per §6; Windows keeps the
   OS's own controls, top-right, and does not imitate them.

**Consequences.**

- **The light theme becomes reachable for the first time.** Half the token sheet stops being
  decorative. `check:tokens` already renders both themes by setting the attribute itself, so the
  checks do not change — but what they check is now a state a user can actually be in.
- **A user cannot override the OS.** That is the accepted cost of adding no control, and it is
  reversible: §6 already lists *theme* among the segmented control's uses, so a Theme control in
  Settings remains design-consistent if the decision is ever revisited. Revisiting it would then also
  have to decide the third state, which is exactly the question this defers.
- **The 26px-radius glass window is a macOS shape.** A native Windows title bar breaks it, and that
  is chosen rather than regretted: a custom title bar costs per-platform work and carries the
  accessibility risk every custom one does. Windows and Linux both now read as *deliberately not the
  macOS shell* rather than as unfinished ports.
- **§12 loses two of its three entries**, and gains nothing: Linux was never open, so its line is a
  pointer to ADR-0050 rather than a decision made here.

---

## ADR-0062 — The GitHub star count is fetched; it was never invariant 1's question

**Date** 2026-08-14 · **Status** Accepted · **Decided by the project owner** · **Refines** ADR-0015 ·
**Splits** DEC-3

**Context.** Both star pills — the toolbar's and Settings' — were drawn and inert with `—` from the
day they were built (defects 61, 82), because `docs/FEATURES.md` §11 filed a live star count with the
supporter features and §11 was blocked by DEC-3, *monetisation versus invariant 1*.

**That attribution was wrong.** DEC-3 is about an account system: §11's OTP flow, its persisted
session and its server-side supporter lookup need accounts, invariant 1 forbids them, and one of
those has to give. A **star count is a public number** — no email, no session, no user database,
nothing to log into. It cannot be the thing invariant 1 forbids, and holding it behind that decision
kept a drawn control inert for a question it was not an instance of.

Its real constraint is **ADR-0015**, and it is narrower: that ADR ships no analytics and no machine
identifier, for a tool whose selling point is being account-free. Calling `api.github.com` tells
GitHub that someone, somewhere, is running NPort — an IP and a user agent per launch. That is a
privacy call about **one outbound request**, answerable on its own.

**Decision.** The desktop app fetches `https://api.github.com/repos/tuanngocptn/nport` and renders
`stargazers_count` in both pills. Anonymous, cached six hours, one shared request per launch.

**This resolves only the count. DEC-3 stays open** for the three §11 items that really are an account
system, and DEC-4 stays blocked on it.

**Consequences.**

- **ADR-0015 is refined, not broken.** It forbids *telemetry* — data about the user sent to us. This
  is a public read of somebody else's resource, sends nothing about the user beyond what any HTTP
  request discloses, and carries no identifier we could correlate. It is still an outbound request
  the app did not previously make, which is why it needed deciding rather than assuming.
- **No credential, ever.** Invariant 4 forbids a token in a client artifact, and a token would also
  convert an anonymous read into an identified one — the opposite of the point. That caps the app at
  the anonymous budget of 60 requests an hour per IP, which is what sets the six-hour cache.
- **The repository is `tuanngocptn/nport`, not this tree.** The private repo answers 404 anonymously,
  so aiming at "our repo" in the obvious sense would render `—` forever while looking like a network
  fault. A test pins the URL for that reason.
- **`—` still exists and still means *not known*.** A zero is never substituted: it would claim
  nobody has starred the project, which is a different and false statement.
- **The count is grouped `en-US` in every language**, because the mockup hard-codes that
  (`starCount: st.stars.toLocaleString('en-US')`). It deliberately disagrees with `requestsLabel`,
  which localises its separator; a bare figure in a pill and a number inside a translated phrase are
  not the same problem, and the design draws them differently.

---

## ADR-0063 — An in-flight streaming `Response` keeps a Durable Object resident

**Date** 2026-08-14, confirmed on the edge 2026-08-17 · **Status** Accepted · **Answers** REL-1 ·
**Informs** REL-3

**Context.** Phase 7's relay puts one Durable Object per subdomain in the path of every request, and
the single unsettled question was where the *response* stream lives — inside that Durable Object, or
in the edge Worker with the object used only for correlation. Cloudflare's limits page and its
lifecycle page contradict each other on whether an open response body counts as activity, and the
answer changes the design: if it does not, every streamed response needs an alarm or a keepalive to
survive, and the object becomes the wrong place to hold the stream.

**Method.** A throwaway Worker with one SQLite-backed Durable Object. The object stamps an in-memory
`born` at construction — memory does not survive eviction, storage does — and exposes `/who` to read
it. `/stream` returns a `Response` over an `IdentityTransformStream` whose writer is driven by a
promise that is deliberately **neither awaited nor passed to `waitUntil`**, so the in-flight body is
the only thing that could keep the object alive. No alarm, no storage access, no WebSocket.

**Result — the body keeps it alive, and the control is what makes that readable.**

```
before          born=717bdb1c writes=0
t=20s  (mid)    born=717bdb1c writes=1     ← survived a 15s idle gap
t=40s  (mid)    born=717bdb1c writes=2     ← survived a second
stream          3/3 events delivered, exit 0
t=55s  (closed) born=7b503a98 writes=0     ← evicted, once the body ended
```

Three 15-second silences mid-stream, all survived, with `born` unchanged throughout. **The last line
is the important one**: the object was evicted immediately after the stream closed, which proves
eviction is live in this environment rather than merely absent. Without it, "`born` never changed"
would have been indistinguishable from an environment that never evicts anything — the shape of a
broken check rather than a finding, which `docs/conventions/rust.md` already warns about by name.

The 100 MB case passed too: 104,857,600 bytes in 1,600 × 64 KiB chunks, HTTP 200, one instance
throughout, backpressure respected through `await writer.write`.

**Decision.** The response stream lives in the Durable Object. REL-3 does not need an alarm, a
keepalive, or a Worker-side stream hand-off to keep a streaming response alive.

**Consequences and the honest limit.**

- **Confirmed on the real edge, 2026-08-17, and it matched `workerd` line for line.** A throwaway
  Worker on the staging account, deleted after the run:

  ```
  before          born=220222b6
  t=22s  (mid)    born=220222b6 writes=1     ← survived a 15s idle gap
  t=42s  (mid)    born=220222b6 writes=2     ← survived a second
  stream          3/3 events delivered, exit 0
  t=62s  (closed) born=818aec4c writes=0     ← evicted, once the body ended
  ```

  **The eviction control fired at the edge too**, which is what makes the result readable rather than
  merely green: the object was discarded the moment the stream closed, so residency during the stream
  was the body's doing and not an environment that never evicts.
- **The 100 MB case now says something about CPU, and the answer is the reassuring one.**
  104,857,600 bytes in 1,600 × 64 KiB chunks, HTTP 200, 3.6 s, one instance throughout (`writes`
  0 → 1600 with `born` unchanged) — **on the free plan**, with no CPU limit hit. That is what should
  have been expected rather than a surprise: the 10 ms ceiling is CPU time, and streaming
  pass-through is I/O, which does not count against it. It is still not a throughput measurement, and
  per-request cost under concurrency belongs to REL-8's metering.

  **This bullet first said the paid plan's ceiling "is the one that matters", and the owner corrected
  that on 2026-08-17.** Staging is on the free plan permanently and the relay is expected to be built
  and proved there; the paid plan is headroom for a quota actually being reached, not a precondition
  for the data plane. The correction matters because the original phrasing made a spike look like it
  needed a billing decision, which is how REL-1 came to be tagged `Blocked by OPS-2` in the first
  place (defect 174).
- **Nothing is left running.** The spike Worker was deleted immediately after the run and its URL
  answers 404. "Nothing ships" was the task's own instruction, and a throwaway that outlives its
  question is how a spike becomes infrastructure nobody chose.
- A negative result would have been the more valuable one and it is not what happened; both
  measurements are recorded above in full so the next reader can disbelieve them cheaply.

---

## ADR-0064 — 3.0 ships unsigned; the installer is drag-to-Applications

**Date** 2026-08-17 · **Status** Accepted · **Decided by the project owner** · **Answers** OPS-8 ·
**Amends** `docs/RELEASE.md` · **Amended by** ADR-0113 (the DMG, and installers on Windows and Linux)

**Context.** OPS-8 asked for an Apple Developer ID with notarisation and a Windows code-signing
certificate. Both cost money annually, and NPort has no revenue — §8's own copy rule says so in the
product: *"No paid tier. Coffees cover the server bill."* The owner's answer is that there is no
budget for a signing identity in this version and the feature work matters more.

**Decision.** 3.0 ships **unsigned** on both platforms. macOS distributes a DMG whose install step is
the standard drag-to-Applications; Windows ships its installer the same way. Signing is revisited
**before the v2 sunset**, not before the feature work is finished.

**Consequences, and none of them are hidden from the user.**

- **Gatekeeper and SmartScreen will warn on first launch.** That is the cost, and it is accepted
  rather than worked around. **`docs/RELEASE.md` and the download page must tell a user what they
  will see and what to do about it** — an unexplained warning on a security tool's own installer is
  worse than the warning itself.
- **No workaround that defeats the warning.** No `xattr -d com.apple.quarantine` in a copy-paste
  install line, no unsigned-but-told-to-look-signed packaging. Teaching users to strip quarantine
  attributes is teaching them to defeat the check that protects them from everyone else, and this
  project is a tunnelling tool — the last thing that should normalise that habit.
- **PKG-6 (auto-update) moves behind the same revisit.** Tauri's updater verifies an update signature
  on macOS, so an unsigned build cannot ship a working updater; and `docs/TASKS.md` already says a
  broken updater is the one bug users cannot work around.
- **This is reversible for the price of the certificates.** Nothing in the build is designed around
  being unsigned, so OPS-8 becomes a configuration change plus a release, not a rework.

---

## ADR-0065 — Supporter accounts are not built; DEC-3 closes for invariant 1

**Date** 2026-08-17 · **Status** Accepted · **Decided by the project owner** · **Closes** DEC-3 ·
**Refines** ADR-0007 · **Unblocks** DEC-4

**Context.** DEC-3 was the standing collision: `docs/FEATURES.md` §11 wants email-OTP supporter
verification with a persisted session and a server-side supporter lookup, and **invariant 1 forbids
accounts, auth and signup outright**. One had to give, in writing.

**It has already lost one item and gained an answer for another.** ADR-0062 removed the live GitHub
star count from this decision entirely — a public number is not an account system, and it was only
ever filed here by mistake; it shipped, and the owner confirms it *"is okay… so good"*. OPS-9 then
pended the Buy Me a Coffee supporter list, because there is no API this project can call to fetch one.

**Decision. Invariant 1 stands, unamended, and §11's account system is not built.** No OTP flow, no
persisted session, no supporter lookup, no user record of any kind.

**The deciding argument is not budget or scope — it is that the feature cannot be built correctly.**
`.claude/DESIGN.md` §9 requires the address be checked against the supporter list **server-side
before a code is sent**, precisely so that guessing a donor's email does not buy ad-free. Without a
supporter list there is nothing to check against, so the only buildable version is the insecure one
that rule exists to forbid. A feature whose correct form is unavailable is not deferred by scope; it
is unbuildable today, and saying so is more useful than leaving DEC-3 open as though a trade-off were
still being weighed.

**Consequences.**

- **`docs/FEATURES.md` §11 is deferred as a whole**, and the sections that carry it — Settings'
  Supporter account, the OTP buttons §4 notes have no shadow token — stay drawn-and-inert per
  `apps/desktop/CLAUDE.md`, which is what the design authority asks for.
- **DEC-4 is unblocked and is a genuinely separate question.** Sponsored cards need no account and no
  identity, so ADR-0015 and §9's *"one sponsored card per screen, no tracking"* are the whole of what
  governs them. Nothing here decides it.
- **The account-free claim gets stronger, not weaker.** The one feature that would have needed an
  identity is gone, so `README.md`'s and the site's *account-free* copy is now unqualified.
- **Reopening this needs OPS-9 first.** If a supporter list ever becomes fetchable, the decision to
  revisit is the owner's and it amends this ADR — but it would still have to answer invariant 1,
  which this one leaves standing rather than weakened.

---

## ADR-0066 — Invariant 7 covers the HTTP API; the relay frame format is a second authority

**Date** 2026-08-17 · **Status** Superseded by ADR-0077 · **Decided by the project owner** · **Amends invariant 7**
· **Unblocks** REL-2

**Context.** Invariant 7 reads *"the public API contract lives only in `packages/contract`"* — zod
schemas, generated outward into OpenAPI and Rust. It exists because v2's generated types and runtime
checks drifted (ADR-0009), and the fix was to have exactly one authority.

REL-2 needs a **binary frame format** — request head/body/end, response head/body/end, WebSocket
open/frame/close for visitor upgrades, a credit window for backpressure, and reset. **A binary wire
format is not expressible in zod or in OpenAPI.** Both describe JSON shapes; neither can say "a
`u32` length prefix, big-endian, then that many bytes". So invariant 7 as written forbids the relay.

**Decision.** Invariant 7 is narrowed to what it was always about: **the HTTP API**. It continues to
say that every route, request schema, response schema and error code lives only in
`packages/contract`. The relay's frame format becomes a **second authority**, in its own crate and
matching TypeScript package.

**What keeps the second authority honest is the same mechanism as the first.** ADR-0009's actual
argument was never "one file" — it was "two implementations must not drift, so generate rather than
transcribe". The frame format gets **one shared golden-fixture corpus generated by `cargo xtask`**,
which both codecs read. That is the property invariant 7 was protecting, preserved by the thing that
actually protects it.

**Consequences.**

- **Two authorities, and each one is total in its domain.** A route or error code in the frame crate
  would be as wrong as a frame in `packages/contract`. The boundary is the transport: HTTP is the
  contract's, the relay socket is the frame format's.
- **The fixture corpus is not optional and not generated from either codec.** `docs/TESTING.md`'s
  first trap applies exactly: a fixture produced by the code under test asserts only self-consistency.
  The corpus is authored once by `cargo xtask` and both sides are held to it.
- **Invariant 7's wording changes in the root `CLAUDE.md`**, because an invariant nobody can follow is
  worse than one that is narrower than it first appeared.
- **REL-2 is unblocked**, and with it REL-3 onward — the largest single release of work in the queue.

---

## ADR-0067 — A sponsored card may be fetched; it carries no identity

**Date** 2026-08-17 · **Status** Accepted · **Decided by the project owner** · **Answers** DEC-4 ·
**Refines** ADR-0015

**Context.** DEC-3 closed without touching this (ADR-0065), correctly: a sponsored card needs no
account, so invariant 1 has nothing to say about it. What remained was ADR-0015's question, and only
the narrow half of it — **may the app fetch a card from a server at all?** A fetch is an outbound
request that reveals an IP and a user agent.

**Decision.** Yes. Cards may be fetched at runtime.

**This is the same answer ADR-0062 gave the star count, and the difference is worth naming rather
than glossed.** A star count is a public number about the *project*; an ad is content chosen for a
*viewer*, and that is what makes an ad request usually a tracking vector. It is not one here because
of what is deliberately absent, and those absences are the decision:

**Consequences — the constraints that make this safe are binding, not advisory.**

- **The request carries no identifier of any kind.** No user id, no install id, no machine
  fingerprint, no cookie, no `Referer` naming the screen. ADR-0015 forbids a machine identifier and
  that is not relaxed here by one bit.
- **Nothing about the viewer selects the card.** No targeting, no profile, no geo lookup, no
  A/B bucket. Every caller at a given moment gets the same card, which is what keeps the request a
  *download* rather than a *report*.
- **No impression or click reporting.** §9's *"one sponsored card per screen, no tracking"* is the
  whole product rule, and a click counter is tracking however it is spelled.
- **Cached like the star count**, so a running app is not a heartbeat. A window left open for a week
  must not become a beacon — the same reasoning that gave ADR-0062 its six-hour window.
- **A failed fetch shows nothing**, never a placeholder that implies a network problem. §9's
  gating still applies in full: no card on Settings, during onboarding, in the menu-bar state, for a
  verified supporter, or after dismissal.

**If any of those five is ever relaxed, this ADR is void and the question is open again** — because
each one is load-bearing for the claim that an anonymous, untargeted, unreported download is not
tracking.

---

## ADR-0068 — NPort is not open source; the MIT licence is withdrawn

**Date** 2026-08-17 · **Status** Accepted · **Decided by the project owner** · **Closes** DEC-6 ·
**Supersedes** the MIT `LICENSE` · **Blocks** PKG-3 · **Amended by** ADR-0075 · **Amended by** ADR-0078

**Context.** ADR-0055 made NPort something only its owner deploys — the self-service node path was
deleted, nobody else runs a node, and the repository is private. That falsified the MIT claim in three
places at once: `LICENSE` itself, seventeen manifests publishing `license: "MIT"`, and eight
user-facing strings on the site and in the desktop app. DEC-6 held that open for five days because it
is a legal decision and not one the tree can infer.

**Decision. The MIT licence is withdrawn.** `LICENSE` is now an all-rights-reserved notice. Every
`package.json` says `UNLICENSED`; the two `Cargo.toml` files that declare a licence say
`LicenseRef-NPort-Proprietary`. No shipped string claims MIT or open source.

**The notice grants one thing on purpose**: the compiled client is distributed for use *as a client of
the NPort service*. That permits running it and nothing else — not redistribution, not modification,
not using the source to operate a competing service. Distributing a binary and licensing source are
different acts, and the product still needs the first.

**Consequences.**

- **`cargo publish` to crates.io is no longer possible, and PKG-3 is blocked on that.** crates.io
  requires an OSI-approved licence for public crates; `LicenseRef-NPort-Proprietary` is not one. This
  is a real loss of a distribution channel and it is **not** worked around here — the alternatives
  (publish under a permissive licence anyway, or ship a source-available crate) both re-open the
  decision this ADR just made. **npm, Homebrew, Scoop and GitHub Releases are unaffected**: all four
  distribute binaries, and `UNLICENSED` is npm's own token for exactly this case. So the CLI still
  reaches users through every channel except the one that requires open source.
- **`docs/SELF_HOSTING.md` keeps its audience but loses its licence footing.** The document is still
  true — you *can* run your own node, and the owner does — but nobody has a licence to. It stays
  because it is the runbook the owner follows (`docs/TASKS.md` OPS-3), and because deleting a working
  document to make a legal point helps nobody. **It should not be read as an invitation.**
- **`pnpm licence:check` changed direction rather than being deleted.** It held an *inventory* of the
  eight claims so somebody could work through them; it now asserts there are none, anywhere, in twelve
  scanned source trees, 35 Markdown files and every manifest. The risk after a relicence is not the
  claims that were removed — it is the next one written by habit.

  **The Markdown half was added later, because the sweep this ADR describes missed the two most-read
  files in the repository.** `README.md` kept *"Free & open source ngrok alternative"* as its tagline —
  three lines above a badge already reading `license-proprietary` — and `docs/CONTRIBUTING.md` opened
  with *"NPort is MIT-licensed"*. Both survived because the check walked `src` trees and manifests, and
  a `.md` file is neither, so both halves reported success. The scan is now an *exclusion* list: the
  four append-only records that have to name the licence they withdrew are exempt by path, `CLAUDE.md`
  files are exempt as a class, and everything else is scanned whether anybody remembers to list it or
  not.
- **The site leads with "free forever" instead.** That is the owner's framing and it is the stronger
  claim anyway: free is what a user gets, open source was a statement about our repository. §8's rule
  that there is no paid tier is what backs it, and no licence is needed to make it true.
- **Third-party dependencies are untouched.** `cargo deny check` still enforces `deny.toml`'s
  allowlist and the bundled Cookie font keeps its OFL, which `LICENSE` now points at explicitly.
- **Reversible, and cheaply.** Nothing was deleted that a re-licence would need rebuilt; it is one
  file, seventeen manifest fields and eight strings in the other direction.

## ADR-0069 — `crates/core` gets a WebSocket client, which `crates/protocol` is still forbidden

**Date** 2026-08-17 · **Status** Superseded by ADR-0077 · **Serves** REL-6 · **Builds on** ADR-0066

**Context.** The relay's client half (REL-6) has to hold a WebSocket to `apps/edge`, because that is
what `apps/gateway`'s upgrade route hands it (REL-4). `crates/core` had no WebSocket client, and
`crates/protocol` carries an explicit rule against acquiring one:

> Only the spike's echo origin and its `ws_client` driver use these. Nothing under `src/` may — the
> connector pipes WebSocket bytes without interpreting them (`docs/PROTOCOL.md` §11), and a WebSocket
> library in the connector would be a sign that invariant has been broken.

Read carelessly, that rule forbids what REL-6 needs. It does not, and the difference is worth writing
down before someone deletes this dependency believing they are enforcing an invariant.

**Decision. `tokio-tungstenite` becomes a runtime dependency of `crates/core`, and
`crates/protocol`'s prohibition stands unchanged.**

**They are about two different WebSockets.** `crates/protocol`'s rule concerns a *visitor's*
WebSocket — someone connecting to a user's app through the tunnel. The connector must move those
bytes without understanding them, and a WebSocket library in `crates/protocol/src/` would mean it had
started to. That invariant is untouched: `crates/protocol` still has the library only in
`[dev-dependencies]`, and nothing under its `src/` may import it.

What `crates/core` now holds is the *transport itself*. The relay socket is ours, end to end: we dial
it, we frame `nport-relay-protocol` messages onto it, we close it. Interpreting it is the entire job,
not a leak of abstraction. The test that separates the two cases is **whose socket is it** — a
visitor's is opaque cargo, ours is the pipe.

**No second TLS stack.** The handshake runs over a stream from `api.rs`'s existing `tls_config()` —
the same root store, the same `aws-lc-rs` provider, the same absence of pinning — via
`client_async` rather than tungstenite's own TLS feature. ADR-0029 had `crates/core` speak HTTP/1.1
itself so the binary carried one client; adding a second set of roots here would undo that quietly.
The workspace entry keeps `default-features = false`, so nothing pulls in `native-tls` behind us.

**Consequences.**

- **The layering graph gains an edge and keeps its direction**: `relay-protocol → core`, alongside
  `protocol → core` and `contract → core`. `core → cli` remains the regression to watch, and this is
  not it.
- **`crates/core` stays headless.** A WebSocket client emits no output; the relay reports through
  `TunnelEvent` like everything else in `core`.
- **Binary size is nearly unchanged.** `tungstenite` without TLS features is a framing layer over a
  stream we already had; `rustls`, `aws-lc-rs` and `tokio` were all already linked for the connector
  and the API client.
- **The comment in `crates/protocol/Cargo.toml` now needs to say which WebSocket it means.** It was
  written when there was only one, and a rule whose scope is implied is a rule someone will apply to
  the wrong thing. Updated in the same change as this ADR.

---

## ADR-0070 — The site embeds the desktop app as a built bundle in an iframe, not as imported components

**Date** 2026-08-17 · **Status** Superseded by ADR-0074, 2026-12-03 · **Serves** SITE-7 · **Builds on** ADR-0010, ADR-0048

**Context.** The old mockup's `site/index.html` puts the entire desktop app on the marketing page under *"The real
app, running right here. Click anything."* It is the design's centrepiece and the page's strongest
argument, and the mockup expresses it as a component import: `<dc-import name="NPort Desktop"
embed="{{ true }}">`.

Taking that literally in this repo means `apps/web` importing React components from `apps/desktop`.
That is the one thing ADR-0010 declined to build — a shared UI package — arrived at from the other
direction, and it does not work here for a concrete reason rather than a principled one: **both apps
run their own Tailwind v4 build over the shared tokens.** Two v4 builds in one document each emit a
utility layer the other did not generate, so a class one app defines and the other does not simply
does nothing. The failure is a handful of wrong paddings and a missing border, not an error — on the
one section a visitor is asked to judge the product by.

**Decision. `apps/desktop` builds itself a second time into `dist-embed/`; `apps/web` copies that
bundle into `public/embed/` at build time and frames it in an `<iframe>`.**

The second build is one env var (`NPORT_EMBED=1`) over the same Vite config, so the plugins, the
alias, the version define and the browser target cannot drift between the app and a demo whose whole
job is to look like it. It has its own entry (`src/embed/main.tsx`) and its own fake backend
(`src/embed/demo.ts`), so **nothing that ships to a user carries the demo fixtures**.

**Consequences.**

- **`apps/web`'s build now depends on `apps/desktop`'s**, which is a new edge between two apps that
  had none. It is one-way and build-time only: no import, no type, no runtime call. `build:site`
  exists for the cases that genuinely only want Next.
- **The caption becomes literally true.** What a visitor clicks is the built app running its own
  code, at this commit, rather than a screenshot or a reimplementation that would start drifting the
  day it was written.
- **Two bundles now need their asset paths checked, and `base` differs between them.** Vite's default
  root is right for Tauri and wrong for a bundle mounted at `/embed/`; that shipped once (defect 193)
  and `check:bundle` now checks both bundles and both mounts.
- **The iframe needs `allow-same-origin`**, or the frame gets an opaque origin and CORS-blocks its
  own assets (defect 194). The sandbox still withholds top-level navigation, popups, forms and
  downloads, which is what it is there for.
- **`.claude/DESIGN.md` §9's embed mode is a build-time constant, not a prop** — the embed is its own
  bundle, so the value is fixed before anything renders. Three of §9's seven items exist to hide; the
  reasoning for the other four is in `apps/desktop/src/lib/embed.ts`.
- **Rejected: an `<iframe>` pointing at a deployed desktop-app URL.** There is no such deployment,
  and inventing one would make the marketing page depend on a second origin's uptime to render its
  hero section.

---

## ADR-0071 — Provisioning pushes an ingress config; tunnels stay remotely managed

**Date** 2026-08-18 · **Status** Accepted · **Fixes** defect 199 · **Builds on** ADR-0002

**Context.** `Prove a tunnel` ran for the first time on 2026-08-18 and every hostname answered **522**.
Provisioning succeeded, DNS resolved, and all four QUIC connections registered with named colos — so
the connector, the saga and the record were all correct, and nothing served.

`apps/node` creates every tunnel with `config_src: "cloudflare"`, which makes it **remotely managed**:
its routing lives on Cloudflare's side rather than in a local config file. Nothing in the tree ever
pushed one. The CNAME gets a request to the tunnel; the ingress rule is what makes the edge willing to
open a stream for that hostname. With no rule there is no origin, and the edge says so.

The assumption was written beside the call — *"NPort writes no ingress rules … the edge routes by the
DNS CNAME"* — and `docs/ARCHITECTURE.md` §3b drew the same path, stopping one step short of what makes
the edge willing.

**Decision. The provisioning saga gains a `configure-tunnel` step, and `config_src` stays
`"cloudflare"`.**

The rejected alternative was making tunnels **locally managed** (`config_src: "local"`), which is
arguably more honest — NPort's connector *is* the config source, since it forwards to the port it was
given on the command line. It was rejected for now on cost, not principle: remote management is what
lets a bare token be sufficient with no `cert.pem`, and whether our own connector needs that credential
is a protocol question that would reopen ADR-0002's territory to fix a routing bug. That door stays
open; this ADR does not close it.

**Consequences.**

- **The `service` in every rule is nominal.** Our connector never reads the remote config, and the node
  does not know the user's local port — nor should it. `NOMINAL_SERVICE` is named rather than inlined
  so the next reader finds the reasoning instead of wondering which port 80 means. The
  `http_status:404` terminator is Cloudflare's requirement, not a choice.
- **Provisioning is four Cloudflare calls, not three**, and `test/tunnels.test.ts` asserts the list
  exactly rather than a count — so the next step is a decision instead of a drift. The free plan's
  ceiling is 50 and a Durable Object hop counts, so this remains comfortable.
- **The step runs before the DNS record**, deliberately. The record makes the hostname resolve; the
  rule makes it servable. Creating the record first would leave a window where the name resolves to a
  tunnel that answers 522 — the same failure, just narrower.
- **No compensation of its own.** The configuration belongs to the tunnel, so deleting the tunnel takes
  it; `configure-tunnel`'s compensation is `create-tunnel`'s teardown. The journal entry exists so a
  crash mid-call is still attributable.
- **`#call` accepts `PUT`.** The configurations endpoint is the first in this client that needs it.

## ADR-0072 — The desktop browser tier is WebdriverIO, and its WebDriver server never ships

**Date** 2026-08-18 · **Status** Superseded by ADR-0074, 2026-12-03 · **Amends** ADR-0023

**Context.** ADR-0023 put `apps/desktop` out of Playwright's scope and named the alternative:
"`tauri-driver` with WebdriverIO". `tauri-driver` supports Windows and Linux only — Tauri's own
documentation says *"macOS has no WKWebView driver tool available"* — and this project is developed
on macOS. So the tier read as impossible here, `docs/TESTING.md` settled on "a person before a
release", and UI-1's *"none of it yet seen in a running window"* stayed open through six screens.

**That reading was half the picture.** `tauri-driver` is one of two ways in. The
`@wdio/tauri-service` WebdriverIO service is the other, and Tauri's documentation says it *"works on
Windows, Linux, and macOS"*, because it can drive an **embedded** WebDriver server compiled into the
app instead of an external driver binary. The constraint we were designing around applied only to the
option we happened to have written down.

**Decision.** `apps/desktop` gets a WebdriverIO tier — `wdio.conf.ts` and `e2e/*.e2e.ts` — using
`@wdio/tauri-service` with `driverProvider: "embedded"`. It launches the built binary and drives the
real window in the engine that ships.

**The embedded server is behind a Cargo feature that is off by default, and that is the load-bearing
half of this decision.** `tauri-plugin-wdio-webdriver` is a remote-control surface: it accepts
scripted clicks and script evaluation over a local port. Shipping one would hand anything running on
a user's machine the ability to drive their tunnels. So:

- `apps/desktop/src-tauri/Cargo.toml` declares it `optional = true` under a `wdio` feature, with
  `default = []`
- the plugin is registered inside `#[cfg(feature = "wdio")]` in `lib.rs`, so a default build does not
  contain the code at all rather than merely not calling it
- `pnpm --filter @nport/desktop test:e2e` is the only thing that passes `--features wdio`;
  `tauri build` never does

**`check:bundle` cannot see this and must not be trusted to.** It inspects the frontend bundle; a
Cargo feature is invisible to it. The guarantee here is the default in the manifest, not a check.

**Consequences.**

- The three Chromium harnesses stay exactly as they are. They are fast, they run on every commit, and
  they cover layout, tokens, translation and the virtualizer — none of which needs a real window.
  This tier is for the two things they structurally cannot see: the shipping engine, and the
  hand-typed IPC boundary ADR-0056 leaves unchecked in shape.
- **It runs on all three runners** — `desktop-window` in `ci.yml`, matrixed over
  `ubuntu-latest`, `macos-latest` and `windows-latest`, the same shape the CLI's `rust` job has. This
  bullet previously said the tier "needs a GUI, so it does not run on the CI runners as configured",
  which was true of a bare Linux runner and false of every runner with `xvfb-run` in front of it —
  Tauri's own documented recipe. macOS and Windows runners have a window server already, and the
  `rust` job has installed the WebKitGTK headers on Linux since it existed, so the only new dependency
  is `xvfb`. **This is better coverage than Tauri's own CI example**, which is Ubuntu and Windows
  only because it drives `tauri-driver`; the embedded provider adds macOS.
- **Smoke only, per commit.** `e2e/staging.e2e.ts` needs a deployed control plane and reads
  `~/.nport/config.toml`, so `wdio.conf.ts` defaults to the smoke spec and staging is `test:e2e:staging`,
  run deliberately. A per-commit gate that depends on staging being up is a gate that goes red for
  reasons that are not the commit's.
- It is slow — a Rust build plus a real window launch — so the suite is deliberately shallow:
  every screen renders, and one command crosses the IPC boundary. Depth belongs in the fast tiers.
- **Its first run produced a false finding, and that is worth recording next to the decision.**
  Defect 206 claimed the app renders nothing in a real window; it renders correctly, and the entry is
  retracted. The binary had been built with `cargo build`, which embeds no frontend, so the window
  really was blank — for a reason that had nothing to do with the app. **`build:e2e` must use the
  Tauri CLI**, which runs `beforeBuildCommand` and embeds `frontendDist`; `cargo build` alone
  produces a binary whose window answers `asset not found: index.html`, or in debug sits on
  `about:blank` waiting for a dev server. A new harness's first red run is evidence about the harness
  before it is evidence about the code.
- With the recipe right, the suite is **8 passing**: six screens rendered in real WKWebView and one
  command across the IPC boundary. That is UI-1's *"none of it yet seen in a running window"*,
  answered — and answered in the affirmative, which is what the false entry obscured for an hour.

## ADR-0073 — Dependencies refreshed for forty advisories, and the MSRV is 1.88

**Date** 2026-12-03 · **Status** Accepted

**Context.** `cargo deny check advisories` reported 45 findings, most of them real and in the crates
that face the network: `hickory` (DNSSEC proofs, resolver retries, a panic on a malformed datagram),
`quinn-proto` (peer-triggered panics and memory growth), `rustls` (cross-level handshake messages,
a downgrade), `tokio`, `url`, and two yanked versions. `cargo-deny` is CI-only, CI runs elsewhere
(ADR-0057), and nobody had looked.

**Decision.** `cargo update` within the existing requirements, which fixed forty. **The hickory
release carrying the fixes needs Rust 1.88, so the MSRV moves from 1.85 to 1.88** — `Cargo.toml`,
`clippy.toml`, `docs/conventions/rust.md`. It was already 1.88 in fact: `time 0.3.55` needed it for
RUSTSEC-2026-0009 and the published number was never moved. The pinned toolchain (1.97.1) is
unchanged.

The five that remain are ignored in `deny.toml` with reasons, and all are Linux-only transitive
dependencies of `eframe`: two `quick-xml` advisories reached through `wayland-scanner` (a proc-macro
reading Wayland's own protocol XML at compile time) and `zbus_xml` (local D-Bus introspection), and
three `zvariant`/`zbus_names` crates marked unmaintained because upstream folded them into `zbus`.
None takes input from a peer, and none has a fix to take until egui moves; each is re-checked on the
next egui bump.

**Consequences.** Building `nport` from source needs Rust 1.88. `cargo deny check` is clean.

## ADR-0074 — The desktop app is pure Rust: egui + eframe, no WebView

**Date** 2026-12-03 · **Status** Accepted · **Supersedes** ADR-0004, ADR-0021, ADR-0070, ADR-0072 · **Refined by** ADR-0084

**Context.** The Tauri app (ADR-0004) was a React frontend in a WebView over a Rust shell, which
meant two languages, an IPC boundary every feature crossed twice, a JavaScript toolchain, and a
browser test tier that needed its own WebDriver server (ADR-0072). The frontend was removed from this
tree on 2026-12-03, and the owner asked for the app back **in Rust only**, looking and behaving like
the old one, with full end-to-end tests.

**Decision.** `apps/desktop` (a thin binary) over `crates/ui` (the app), on **egui + eframe 0.38**,
linking `crates/core` in-process. Structure follows storytold/photocraft's patterns — thin binary,
tokens in a theme module, plain-state routing, worker-thread-to-UI messages, `egui_kittest` driving
the AccessKit tree — not its private framework. `docs/DESKTOP_PORT.md` records the decisions D1–D15
and the deviations; `docs/DESKTOP_SPEC.md` is the reference it was built against.

- **One seam, `Backend`** (`Request` in, `Msg` out, drained each frame). `Fake` answers from the old
  app's stub fixtures for unit and kittest tests; `Real` runs core on a tokio thread.
- **Every symbol is drawn, never typeset** (`vello_cpu` + `kurbo`, already linked by epaint), and
  egui's own fonts are off for their licences: Geist, Geist Mono and Cookie are bundled.
- **New dependencies:** `vello_cpu`, `jiff` (the OS time zone, for History's day buckets), `png`
  (dev only, the screenshot pass). All pass `deny.toml`.
- **`crates/core` gained one public call, `Api::get`** — an anonymous JSON `GET` through the client it
  already has — so the star count (ADR-0062) needs no second HTTP or TLS stack.
- **The default control plane is chosen at build time.** `NPORT_DESKTOP_BACKEND`, read with
  `option_env!`, makes a build for another deployment; unset it is production's. A URL, not a
  secret, so invariant 4 holds. `pnpm desktop:package:staging` uses it.
- **Tests:** unit tests per state rule, whole-app kittest on `Fake`, an e2e on the real backend
  against `wrangler dev` (`pnpm desktop:e2e`), a staging check with the inspector attached, and a
  screenshot pass to read. No WebDriver anywhere, so ADR-0072's surface does not exist.

**Consequences.** One language, no IPC, no JavaScript in the app, a 17 MB bundle. The site can no
longer embed the app as a web bundle (ADR-0070) — the site is not in this tree and will need its own
answer. egui draws its own widgets, so platform-native controls and text input methods are egui's,
and the AccessKit tree is what screen readers and tests see. Packaging is macOS-only and ad-hoc
signed for now (`scripts/desktop-package.mjs`); notarised and cross-platform releases are phase 8.

## ADR-0075 — Two repositories: everything private in `nport-server`, the node and the client app published

**Date** 2026-12-04 · **Status** Superseded by ADR-0080 · **Decided by the project owner** · **Amends** ADR-0068 ·
**Amended by** ADR-0078

**Context.** The code lived in one private repository under an organisation that is being retired. The
owner wants the backend kept private, the node and the client app public, and the command-line client
private.

**Decision.**

1. **`tuanngocptn/nport-server` (private) holds the whole tree, with its history.** It is where all work
   happens. Its earlier contents are kept on `main-old`.
2. **`tuanngocptn/nport` (public) gets a published copy** of the node (`apps/gateway`, `apps/node`,
   `apps/edge`, `packages/*`) and the client app (`apps/desktop`, `crates/{ui,core,protocol,relay-protocol,contract}`),
   plus `schema/` and the docs an operator needs. `scripts/publish-public.mjs` makes the copy from an
   allowlist read at `HEAD`, refuses on a private path or a known leak pattern, and pushes **one commit
   with no history**, replacing `main` each time, so nothing committed privately can be read back. Its v2 `main` is kept as
   `main-v2`; the repository keeps its stars, which the desktop app displays.
3. **Private:** `apps/cli`, `apps/registry`, `crates/xtask`, `infra/`, the workflows, operations
   scripts and internal docs (`CLAUDE.md` files included).
4. **The published copy is Apache-2.0 with the Commons Clause** (`scripts/public/LICENSE`): use, change,
   run a node and use the app at work; keep the notices; do not sell it or a service whose value comes
   from it. Not an OSI licence, so ADR-0068's "not open source" still holds. This repository itself stays
   all-rights-reserved.

**Consequences.**

- **Publishing the desktop app publishes `crates/core`,** the engine the CLI runs on. Only the CLI's
  terminal front end stays private, which the owner accepted.
- **The public copy builds and tests on its own** — Rust workspace without `cli` and `xtask`, pnpm
  workspace without `registry`, both lockfiles pruned. One fixture crosses the line on purpose:
  `crates/cli/tests/fixtures/lang-tags.json`, the language table `crates/ui`'s tests share.
- **Pull requests to the public copy cannot merge directly**; a change is made here and republished.

**Rejected.** *A real split into two repositories* — codegen, the relay corpus, smoke and the desktop
e2e all need both halves, so every one of them would have needed cross-repository plumbing. *Making
`tuanngocptn/nport` private* — erases its stars and breaks the app's star count. *Publishing with
history* — the history contains every private file.

## ADR-0076 — Anyone may run a node and list it, by proving their domain; the registry stays private

**Date** 2026-12-04 · **Status** Accepted · **Decided by the project owner** · **Supersedes** ADR-0055 ·
**Supersedes** ADR-0059 · **Amended by** ADR-0078

**Context.** ADR-0055 made every node the owner's, and ADR-0059 deleted the path for anyone else. The
owner now publishes the node (ADR-0075) so other people can run one.

**Decision.** A third party may deploy gateway + node and list it in the directory. **Admission is
the proof the registry already checks**: a `_nport-node` TXT record on the operator's domain plus a
proof of work on `POST /v1/nodes`. ADR-0054's enrolment key, never built, is not built. **The registry
stays private** — it governs which nodes clients are sent to, and its code and deployment remain the
owner's alone.

**Consequences.**

- **ADR-0031's trade-off returns**: an operator can read the traffic through tunnels they issue. It was
  accepted for dev-server traffic then and is accepted again; clients should make the operator visible.
- **The owner needs a way to delist a node** that misbehaves. None exists beyond the sweep; tracked as a
  task.
- **`docs/SELF_HOSTING.md` becomes an invitation again** and must say how to set `REGISTRY_URL`.

## ADR-0077 — The relay is removed; the Cloudflare connector is the only data plane

**Date** 2026-12-04 · **Status** Accepted · **Decided by the project owner** · **Supersedes** ADR-0066 ·
**Supersedes** ADR-0069

**Context.** Phase 7's relay — `apps/edge`, a socket Durable Object per subdomain behind a
`*.<zone>/*` wildcard route — was built to lift two ceilings: about 200 DNS records per zone and 1,000
`cfd_tunnel` objects per account (ADR-0052). It never carried traffic. Its first deploy took staging's
API down, because the wildcard route matched `api.<zone>` too (defect 197); the route was removed, and
from then on the edge Worker was deployed with no route. Checked on 2026-12-04: a `--relay` tunnel
answered 522 every time; a connector tunnel answered 200 every time.

**Decision.** The relay is deleted, not parked. Gone: `apps/edge`, `crates/relay-protocol`,
`packages/relay-protocol` and their frame corpus; the gateway's socket route and its `TUNNEL_SOCKET`
binding; the `transport` field and the per-lease meters from the contract; the relay lease path in
`apps/node`; `--relay` and `Transport` in the clients; the wildcard record in `infra/terraform`; and the
edge deploy job. **A tunnel is a `cfd_tunnel` plus one proxied CNAME, as it was before REL-3.**

**Consequences.**

- **The ceilings stand.** Capacity per node is what ADR-0052 measures, and growing past it is done with
  more nodes (ADR-0031, ADR-0076), not with a second data plane.
- **Invariant 7 has one authority again**: `packages/contract`. ADR-0066's second authority, the frame
  format, is gone with it.
- **No local test carries a visitor any more.** Only Cloudflare's edge carries traffic, and the local
  stack fakes Cloudflare. `pnpm smoke` proves the control plane; `pnpm desktop:e2e` and the live smoke
  test prove traffic against staging.
- **Staging was cleaned up on 2026-12-04**: the gateway redeployed without its binding, Terraform
  removed the wildcard record, and `nport-edge` was deleted.

## ADR-0078 — The whole repository is published, under one licence

**Date** 2026-12-04 · **Status** Accepted · **Decided by the project owner** · **Amends** ADR-0068 ·
**Amends** ADR-0075 · **Amends** ADR-0076 · **Amended by** ADR-0080

**Context.** ADR-0075 published only the node and the client app, keeping the CLI and the registry
private. The reason given was that the CLI could open unlimited tunnels and only the desktop app held
it back. That is not so: every limit is the server's (invariant 3). Measured on staging on 2026-12-04,
four CLIs from one machine got three tunnels and a `CONCURRENCY_LIMIT` refusal from
`apps/node/src/do/source-quota.ts`. The API is public and the CLI ships as a binary, so keeping source
private protected nothing; no secret is in the tree (invariant 4).

**Decision.** `pnpm publish:public` publishes **everything committed**, CLI, registry, `infra/`, the
docs and the `CLAUDE.md` files included, as one history-less commit on `tuanngocptn/nport`'s `main`.
Only `.github/workflows/` stays behind: those workflows dispatch with secrets only `nport-server` holds,
and in the public copy they would run and fail on every push. **This repository and the public copy
share one `LICENSE`**: Apache-2.0 with the Commons Clause. That is source-available, not OSI open
source, so ADR-0068's "not open source" and `pnpm licence:check` still hold.

**Consequences.**

- **The registry's code is public; its deployment is not.** Who can list a node is still decided by
  the deployed registry and its secrets (ADR-0076), and publishing its code changes neither.
- **The abuse limits are readable**, as their values already were through `/v1/meta`. Their weak point
  is one source holding many addresses, and that is the same whether or not the code is visible.
- `nport-server` remains where work happens, with its history; the public copy is regenerated from it.

## ADR-0079 — One machine stays at three tunnels: IPv4 only, mapped addresses folded, PoW priced by load

**Date** 2026-12-04 · **Status** Accepted · **Decided by the project owner** · **Amends** ADR-0028 ·
**Amends** ADR-0033

**Context.** ADR-0078 published the whole tree, so the limits must hold against someone who has read
it. `MAX_CONCURRENT_PER_SOURCE` is three, but "a source" is an address, and one machine could look
like several: over IPv6 by holding more than one /64; over both families at once, because an
IPv4-mapped address keyed differently from the plain IPv4; and through a VPN or proxy pool, a new
address per create. Proof of work priced only the caller's own history, so a flood spread across many
sources paid the floor until the node was full.

**Decision.** Three changes, all server-side (invariant 3):

1. **The zone serves IPv4 only** — `cloudflare_zone_setting.ipv6 = "off"` in `infra/terraform`.
2. **`::ffff:a.b.c.d` keys as `a.b.c.d`** in `sourcePrefix` (`packages/worker-kit/src/ip-hash.ts`).
3. **Proof of work rises with load.** `GET /v1/challenge` also reads the `Registry`'s capacity and
   adds one bit per tenth of capacity past half full, up to `POW_MAX_DIFFICULTY_BITS`.

**Consequences.**

- One machine on one address, or on one address per family, gets three. That is the property asked
  for, and it is now tested at each layer.
- **A VPN or proxy pool is still many sources**, three tunnels per address. Without accounts there is
  no machine identity to key on; what bounds that attacker is the load-priced proof of work and the
  global cap.
- **IPv6-only clients can no longer reach the API.** They are rare, and NAT64 serves them.
- **Every challenge is one more Durable Object read**, of the node's singleton `Registry`. Creates
  already hit it; challenges are rate-limited at the gateway.

**Rejected.** *A per-network cap* — `HMAC(asn)` forwarded by the gateway and a shared `SourceQuota`
holding everyone on one ASN to 30. It was built, tested and deployed to staging the same day, then
removed by the owner: the rule is **one person, three tunnels**, and that cap also refused the
eleventh real user on Viettel in another city. A large ISP is most of Vietnam's users, so it would
have refused real people long before it refused an abuser.

## ADR-0080 — One public repository: work, CI and deploys all happen in `tuanngocptn/nport`

**Date** 2026-12-04 · **Status** Accepted · **Decided by the project owner** · **Supersedes** ADR-0057 ·
**Supersedes** ADR-0058 · **Supersedes** ADR-0075 · **Amends** ADR-0078

**Context.** Three repositories existed because the code was private: `nport-server` held the work,
`ppap` ran CI on free public minutes and reported back through a PAT, and `tuanngocptn/nport` got a
one-commit copy from `pnpm publish:public` (ADR-0078). Once everything is published, the privacy
they protected is gone and only their cost is left: two PATs, a mirror, dispatches, statuses posted
across repositories, and a public copy that lags the work.

**Decision.** `tuanngocptn/nport` is the repository. Work is committed and pushed there directly,
continuing from the one-commit public `main` — the private history is **not** published and stays in
`nport-server`, which is archived along with `ppap`.

- `ci.yml` runs on every push to `main` and every pull request, GitHub-hosted, Rust on all three OSes.
  It reads no secret, so a fork's pull request runs it with nothing to steal.
- `release.yml` tags, then calls `deploy.yml` with the tag (`workflow_call`, `secrets: inherit`).
  `deploy.yml` and `nightly-tunnel.yml` keep their jobs; they lose the PAT and the cross-repo checkout.
- The deploy credentials move to this repository's `staging` Environment. **No workflow that reads a
  secret may run on `pull_request`, and none may use `pull_request_target`**; `cargo xtask
  verify-docs` fails on either, and on a secret name outside its list.
- The self-hosted `panda` runners are dropped: a self-hosted runner on a public repository runs a
  stranger's pull request on our hardware.
- `scripts/publish-public.mjs` is deleted. The release bot commits as `github-actions[bot]`.

**Consequences.**

- One repository, one Actions tab, statuses on the commit that ran them. No PAT anywhere.
- The deploy credentials sit in a public repository, as they already did in `ppap` (ADR-0058). Approval
  for outside collaborators is what keeps a first-time contributor's workflow edit from running.
- If the account's Actions billing is still in the state OPS-10 recorded, public-repository jobs may
  be refused too; the first push says.
- Anything ever committed to `nport-server` stays private — the reason ADR-0078 published without history.

## ADR-0081 — The site comes back into this tree, built by vinext instead of Next + OpenNext

**Date** 2026-12-04 · **Status** Accepted · **Decided by the project owner** · **Supersedes** ADR-0006 ·
**Refines** ADR-0048

**Context.** The site (`apps/web`) was left behind in `nport-link` when this tree was snapshotted
without the frontend. The owner asked for it to be ported here and moved from Next.js + OpenNext to
**vinext** — Cloudflare's reimplementation of the Next.js API on Vite, which targets Workers first.

**Decision.** `apps/web` and `packages/design-tokens` are copied from `nport-link` `main` @ `ce13b61`
with their source unchanged, and `docs/mockup` + `.claude/DESIGN.md` come with them because the site's
tests read them. The App Router source in `src/app` stays Next.js code; only the toolchain moves.

- **Build:** `vite build` with `vinext()` and `@cloudflare/vite-plugin`, which runs the RSC environment
  in `workerd` in dev as well as in the build. No `next` package is installed; vinext ships the types.
- **Serving:** every route is prerendered and served by `staticAssetsAdapter()`, a read-only cache in
  Workers Static Assets — the same answer ADR-0048 gave OpenNext, for the same reason: a prerendered
  page has to be *read back* from somewhere, and a route that starts wanting revalidation should fail
  loudly. It also keeps the Satori OpenGraph card off a free-plan Worker's CPU budget.
- **Config:** `wrangler.jsonc` stays (vinext's `--legacy-wrangler-cloudflare-init`), so the site is
  deployed by the same `wrangler deploy` as every other Worker and `pnpm deploy:check` reads it the
  same way. `main` is `vinext/server/fetch-handler`; the plugin writes the deployable config to
  `dist/server/wrangler.json`, choosing the environment from `CLOUDFLARE_ENV` at build time.
- **MDX** is compiled by `@mdx-js/rollup`, which vinext registers itself. Nothing resolves
  `src/mdx-components.tsx` by convention any more, so the docs route passes it explicitly — the e2e
  tier caught the unstyled pages that dropping it produced.
- **The embedded demo is removed.** It framed the Tauri app's web bundle, which ADR-0074 deleted; the
  string it rendered is listed as owed in `site-design.test.ts`, and the home visual baseline goes
  with it until it is re-recorded on Linux.
- **React moves to 19.3**, vinext's floor. `wrangler` is pinned to 4.168.0 for `apps/web` alone,
  because `@cloudflare/vite-plugin` needs it and the Workers' shared pin is older.

**Consequences.** One build tool for the site (Vite) instead of two (Next, then OpenNext), and dev runs
in `workerd`. vinext is younger than OpenNext and says so in its own README; the e2e tier, which drives
the built Worker (ADR-0048), is what stands between that and a broken deploy. `pnpm dev` leaves the
site out, because it would take port 3000, which is the port `pnpm dev:cli` tunnels; `pnpm dev:web`
starts it.

**Rejected.** *Keeping Next + OpenNext* — not what was asked. *`cloudflare.config.ts` and the `cf` CLI*,
vinext's default — a second deploy path and a config `deploy:check` cannot read, for one Worker.
*Rendering on request with no cache* — every page would cost Worker CPU for bytes that only change on
deploy, and the OG card would not fit the free plan.

## ADR-0082 — The desktop app updates itself from GitHub Releases, verified with NPort's own ed25519 key

**Date** 2026-12-04 · **Status** Accepted · **Decided by the project owner**

**Context.** The owner wants every installed desktop app on the newest build without anyone acting,
on macOS, Windows and Linux. A tunnel is somebody's live demo, so an update must not cut one off.
Off-the-shelf updaters either assume Tauri (gone, ADR-0074) or a hosted service; the repository is
public (ADR-0080), so GitHub Releases is already free hosting with stable download URLs.

**Decision.**

- **Channel compiled in.** `NPORT_DESKTOP_CHANNEL` (`stable` or `staging`) at build time; a build
  without it never updates, so a developer's `cargo run` stays put.
- **Manifest.** Each channel has a fixed prerelease, `desktop-{channel}`, holding only `latest.json`:
  version, release page, and per target (`macos-aarch64`, `macos-x86_64`, `windows-x86_64`,
  `linux-x86_64`) an archive URL, its SHA-256 and an ed25519 signature over
  `nport-desktop-update\n{version}\n{target}\n{sha256}\n`. Builds live in `desktop-v{version}`.
- **Trust.** The public key is in `crates/ui/src/update/manifest.rs`; the private key is in the
  release Mac's Keychain (`nport-update-signing` since ADR-0100) and nowhere else. The signature is checked before
  downloading, the hash after. Not the Apple Team ID: the signer can change without breaking updates.
- **Install.** At launch and every 6 h, the app downloads a newer build and unpacks it beside the
  installed copy. It swaps (rename old aside, new in, rolled back on failure) and relaunches **only
  when no tunnel is running**; quitting with one staged installs it without relaunch. A folder the
  app cannot write gets a link to the release page instead.
- **Publishing.** `pnpm desktop:release [--staging]` on the release Mac, at the `v{version}` tag:
  macOS is packaged and notarised there, `desktop-build.yml` builds Windows and Linux (no secrets),
  then the script signs everything and replaces `latest.json` last.
- **`semver`** is added to the workspace to compare versions; it is already in the lockfile.

**Consequences.**

- Lose the Keychain key and no installed copy accepts another update; it must be backed up.
- **Amended the same day, by the project owner:** six targets, adding `windows-aarch64` and
  `linux-aarch64`. Both macOS architectures are built and notarised on the release Mac (Intel is
  cross-compiled); the ARM Windows and Linux builds run on GitHub's native ARM runners.
- The Windows exe is unsigned, so SmartScreen warns on a first manual download; updates bypass it.
  The Linux builds link the runner image's glibc (Ubuntu 24.04), so an older distribution cannot run them.
- **Amended 2026-12-07: the Linux builds run in an `ubuntu:22.04` container on the newest runner.**
  `ubuntu-latest` had moved to 26.04 under the line above, so the builds needed a glibc no LTS before
  26.04 has. They now link glibc 2.35 whatever the runner is, `scripts/release/glibc-floor.sh` fails
  a build that needs more, and `desktop-build.yml`'s `linux-runs` starts each build on Ubuntu 22.04,
  the newest Ubuntu, Debian stable and Fedora. The CLI's release builds use the same container.
- **Amended the same day, by the project owner: only production is published.** There is no
  `staging` channel and no staging release. Every `Release` run attaches staging builds for all six
  targets to itself as artifacts (macOS ad-hoc signed); they carry no channel, so they never update.
  `pnpm desktop:release` takes no `--staging` and refuses any pre-release version.
- A downgrade is never offered: only a strictly newer semver installs.

## ADR-0083 — Local dev runs the three backend Workers in one process on one port

**Date** 2026-12-04 · **Status** Accepted · **Decided by the project owner** · **Refines** ADR-0049

**Context.** `pnpm dev` used `turbo run dev` to start three `wrangler dev` sessions: the gateway on
:8787, the node on :8788 and the registry on :8789, plus inspectors on 9227 to 9229. The bindings
between them went through wrangler's dev registry. That opened two ports that production does not
have, since the node and the registry have no route there. It also tied six ports to three
processes, and a leaked `workerd` from any of them blocked the next start. The owner asked for the
backend to run as one application on one port locally, while still deploying as separate Workers
joined by service bindings.

**Decision.** The gateway's `dev` script passes all three configs to one `wrangler dev`
(`-c wrangler.jsonc -c ../node/wrangler.jsonc -c ../registry/wrangler.jsonc --port 8787`). `pnpm dev`
runs the preflight, then that script. The first config is the primary Worker and the only one
reachable. The others are bound in-process by their script names (`nport-node`, `nport-registry`),
and each one keeps its own `.dev.vars`, Durable Objects and local storage. The `dev` scripts for the
node and the registry, the `dev:gateway`, `dev:node` and `dev:registry` root scripts, and turbo's
`dev` task are removed.

The app folders, the packages, the tests and the deploy all stay as they are. Production is still
three Workers: `.github/workflows/deploy.yml` deploys the node and the registry in parallel, then the
gateway once both exist.

**Consequences.** One port and one inspector. Locally, as in production, the gateway is the only
way to reach the node and the registry. Crons for the node and the registry can no longer be
triggered over HTTP from `pnpm dev`, because `/cdn-cgi/local/scheduled` reaches only the primary
Worker. Their tests cover reconciliation, and either one can still be started alone with
`wrangler dev`. `pnpm smoke` keeps its two separate sessions, because its fails-closed check
needs the node's own port, and that leaves it as the only exercise of the dev-registry path.

**Rejected.** *Merging the three into one package or one Worker.* Merging into one Worker would
undo ADR-0049's isolation: the gateway would hold the node's credentials. Merging into one package
would move hundreds of path references and the CI and Terraform wiring, and would change nothing at
runtime.

## ADR-0084 — The site's live demo is the desktop app compiled to WebAssembly

**Date** 2026-12-04 · **Status** Accepted · **Decided by the project owner** · **Refines** ADR-0074

**Context.** The mockup frames the clickable desktop app on the marketing page ("The real app, running
right here. Click anything."). ADR-0074 removed the web bundle that frame showed, and ADR-0081 shipped
the site without it. The owner wants it back: it is the part of the page that sells the app.

**Decision.**

- **Same binary, second target.** `apps/desktop` built for `wasm32-unknown-unknown` runs `nport_ui`
  on the `Fake` backend (plus four connections coming up after each start) in a `<canvas>`, with
  eframe's `glow` (WebGL 2) renderer. No screenshot, no second UI.
- **Feature gates, not forks.** `nport-core`'s network modules sit behind `runtime` and `nport-ui`'s
  real backend, history and updater behind `native`; both are default, and the workspace entries turn
  defaults off so the web build can. The renderer and windowing features moved from the workspace
  `eframe` entry into the binary. Clocks go through `web-time`, because std's panic in a browser.
- **`Shell::embed`** hides the coffee card, the star pill and Settings' Support section
  (`.claude/DESIGN.md` §9).
- **Built, never committed.** `apps/web/scripts/embed.mjs` runs before `vite build` into
  `public/embed/` (gitignored); it installs the wasm target and the `wasm-bindgen` CLI matching
  Cargo.lock. `/embed/*` is served straight from assets. The deploy job gains a Rust toolchain.
- **New dependencies:** `web-time`, `wasm-bindgen-futures`, `web-sys`, all already in the lockfile
  through eframe; jiff's `js` feature on wasm.

**Consequences.** Building the site now needs Rust, and a first build compiles the app (minutes; CI
caches it). The page loads about 2 MB of compressed WebAssembly, eagerly, below the hero. The demo
shows what the app at that commit shows, including its copy, so the app's strings are now on the
marketing page too.

## ADR-0085 — The CLI wears v2's look when a person is watching, and stays plain everywhere else

**Date** 2026-12-04 · **Status** Accepted · **Decided by the project owner** · **Refines** ADR-0019

**Context.** The v3 CLI printed bare, unindented lines with no colour, on the reasoning that output
must be identical in a terminal, in CI, in Docker and through a pipe. That keeps logs clean, but the
owner found it ugly and asked for v2's interface back (`main-v2:src/ui.ts`): a boxed header, a
spinner while the tunnel is created, the URL between pointers, the time left, a star and coffee
footer, and a farewell on Ctrl+C — and for v2's flag spellings.

**Decision.** `main` sets `Renderer::pretty` when stdout **and** stderr are terminals and colour is
allowed — `anstream` decides the second half from `NO_COLOR`, `CLICOLOR`, `CLICOLOR_FORCE` and
`TERM`. Pretty output is v2's layout, with v2's strings in all three languages carried into
`i18n.rs`, minus the "open source" claim ADR-0068 withdrew. Everything else gets the plain lines
unchanged: `--quiet`, a piped stdout (`URL=$(nport 3000)`), a piped stderr, CI. Printing goes
through `anstream`, which is already in the tree through clap and turns on ANSI in a Windows console
without `unsafe`. The spinner is the one thing that redraws, only its own line, only while
`Tunnel::start` runs. `-l`/`--language`, `-b` and `-v` parse again as aliases of `--lang`,
`--backend` and `-V`.

Not carried over, on purpose: v2's language prompt (ADR-0019 forbids prompting), the update check on
`--version` (a network call there is the hang `crates/CLAUDE.md` CLI rule 2 exists for), and
`--set-backend` (`backend` in `~/.nport/config.toml` does the same job).

**Consequences.** One direct dependency, already compiled. Tests pin that plain output contains no
escape code, that the pretty banner keeps the URL off stdout, and that the header box closes in
every language.

**Rejected.** *Colour by stderr alone.* The pretty banner carries the URL on stderr, so with stdout
piped it would print the URL twice or not on stdout at all. *A full-screen TUI.* Unreadable in a log,
and a second renderer to maintain.

## ADR-0086 — The CLI ships through GitHub Releases, a Homebrew tap, winget and an apt repository on R2

**Date** 2026-12-04 · **Status** Accepted · **Decided by the project owner**

**Context.** The owner asked for the CLI on Homebrew, winget and apt, for macOS, Windows and Linux.
`docs/RELEASE.md` planned a `release-cli.yml` that was never written, with npm, crates.io, a Homebrew
tap and Scoop as the channels. Three constraints shaped the answer. **homebrew-core accepts only
open-source licences**, and NPort is Apache-2.0 with the Commons Clause (ADR-0068). **Code signing for
Windows needs a purchased certificate**; Azure's signing service is not offered to individuals
outside the US and Canada. **apt needs a signed repository hosted somewhere**, and nothing hosted
files for the project.

**Decision.** `.github/workflows/release-cli.yml`, on a `cli-v<version>` tag, builds six targets on
native runners (macOS, Linux glibc and Windows, each on x86_64 and ARM), packages them with
`scripts/release/package-cli.sh`, and creates a GitHub Release with `SHA256SUMS` and build-provenance
attestations. For a release that is not a pre-release it then:

- writes `Formula/nport.rb` in **`tuanngocptn/homebrew-tap`** (`brew install tuanngocptn/tap/nport`),
  not homebrew-core;
- opens a winget-pkgs pull request for **`Tuanngocptn.NPort`**, a portable zip, **unsigned**. The
  owner chose not to buy a certificate; SmartScreen may warn on first run;
- rebuilds the signed apt repository and uploads it to the **`nport-apt` R2 bucket**, served at
  `apt.nport.link` (`infra/terraform/apt.tf`). Debian packages come from the same glibc binaries,
  built on Ubuntu 22.04 so they need glibc 2.35 at most.

**Consequences.** Four new credentials, listed in `docs/RELEASE.md` § CLI channels. The CI token
gains R2 edit. Two targets in the old plan, the musl builds, are not built yet. The first winget
version is submitted by hand, because the action can only update a package that exists. The apt
repository lists only the latest version.

**Rejected.** *homebrew-core*: refused for the licence. *Hosting apt on GitHub Pages*: a second
repository with size limits and a github.io address, where R2 is already in the account. *Scoop in
place of winget*: winget ships with Windows; Scoop stays open as PKG-4.

## ADR-0087 — The CLI is a library in `crates/cli` and a thin binary in `apps/cli`, like the desktop app

**Date** 2026-12-04 · **Status** Accepted · **Decided by the project owner**

**Context.** The CLI was one crate, `crates/cli`, holding both the binary and a library that
`crates/xtask` reads. The desktop app was already split: the UI library in `crates/ui`, a thin binary
in `apps/desktop`. Both apps link `crates/core` in-process and neither calls the other, but only one
of them was in `apps/`. The owner asked for the same shape for both: what is shared stays in
`crates/`, the app a user installs goes in `apps/`.

**Decision.** `crates/cli` is the library `nport-cli`: `args`, `config`, `i18n`, `render`, and their
tests. `apps/cli` is the binary package `nport`: `main.rs` (the runtime, signals, printing, the
spinner), the integration tests that run the binary, and the README. `crates/xtask` depends on
`nport-cli`. Because `Args` lives in the library, clap's `version` and `about` come from
`crates/cli/Cargo.toml`, so that is where the description users see in `--help` lives. The layering
is unchanged: `protocol → core → { cli, ui }`, with `apps/cli` and `apps/desktop` on top.

**Consequences.** One more crate carries the version and one more workspace requirement pins it, which makes thirteen places
(`scripts/next-version.mjs` lists them). `apps/cli` has no `package.json`, so pnpm and turbo ignore
it, as they ignore `apps/desktop`. The binary's package name stays `nport`, so `cargo run -p nport`
and the release workflow are unchanged.

## ADR-0088 — The site's download buttons are `/download/<target>`, a redirect read from the desktop updater's manifest

**Date** 2026-12-04 · **Status** Accepted

**Context.** The hero picks the visitor's desktop build and links straight to it. GitHub has no fixed
link for that: every asset name carries its version (`NPort-<v>-macos-arm64.zip`), and
`releases/latest` is whichever of a `desktop-v*` and a `cli-v*` release went out last, so
`releases/latest/download/…` 404s half the time even if the names matched. Rule 8 of
`apps/web/CLAUDE.md` forbids hardcoding a version, and redeploying the site for every app release
would couple two release trains that are deliberately separate.

**Decision.** Each download button is `nport.link/download/<target>`. The site Worker fetches
`desktop-stable/latest.json` — the manifest the app's own updater already reads (ADR-0082) — and
answers a 302 to the URL it names for that target. It redirects only into this repository's
releases, so a manifest cannot turn the site into an open redirect. With no manifest, an unknown
target, or GitHub down, the answer is a 302 to the releases page. The CLI's manual download is a link
to GitHub's releases filtered to `cli-v`, since every package manager already tracks the newest
version and a hand download is the exception.

**Consequences.** The site Worker makes one outbound request per download click, and nothing else of
its own. The manifest's target names (`macos-aarch64`, …) are now a contract with the site as well as
the updater. A release that publishes the archives but not `latest.json` leaves the buttons on the
releases page.

**Rejected.** *The GitHub API, filtered to `desktop-v*`*: 60 unauthenticated requests an hour per
Worker IP, and it would need a token in the site. *Version-free asset names on every release*:
fixes the names but not `releases/latest`. *A version baked in at build time*: a site deploy per app
release.

## ADR-0089 — Launch at login is a per-user OS entry, and Windows writes it through `windows-registry`

**Date** 2026-12-04 · **Status** Accepted · **Decided by the project owner**

**Context.** Settings drew "Launch at login" inert, waiting on the menu-bar tray (spec §2.7). The
owner asked for it now. Without a tray, starting at login opens the window, which is still what the
switch promises once its copy stops mentioning the menu bar.

**Decision.** `crates/ui/src/backend/real/login.rs` writes one entry per user, no helper app:

- **macOS** — `~/Library/LaunchAgents/link.nport.desktop.plist`, `RunAtLoad`, running
  `/usr/bin/open <the .app>` so the app starts as if clicked. Not `SMAppService`: that needs
  Objective-C calls, and `unsafe` is forbidden.
- **Linux** — `$XDG_CONFIG_HOME/autostart/link.nport.desktop.desktop` (else `~/.config/autostart`).
- **Windows** — the `NPort` value under `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`, through
  **`windows-registry`**, a new direct dependency on Windows only. It is Microsoft's, MIT/Apache, and
  already in the lock file through hickory's `ipconfig`.

On macOS and Linux "on" means the file holds exactly what this copy would write, so a moved copy or
the staging build reads as off. The entry is the installed app the updater replaces in place, so an
update keeps it valid. A build with no installed app (`cargo run` on macOS, the web demo) answers
`None` and the row stays inert. A failed write is not an error code: the backend answers with what
is really there and the switch flips back.

**Rejected.** *`reg.exe`*: its output is in the OEM code page, so a path with `ọ` in the user name
never reads back as on. *The `auto-launch` crate*: three platforms' worth of code we would still
have to read, for some forty lines. *A Startup-folder shortcut*: `.lnk` is a binary format.

## ADR-0090 — The desktop app keeps an optional menu bar icon, through `tray-icon`

**Date** 2026-12-04 · **Status** Accepted · **Amended by** ADR-0092 · **Decided by the project owner**

**Context.** D8 in `docs/DESKTOP_PORT.md` kept the old app's shell: closing the window quits and
drains every tunnel. Settings drew "Keep the menu bar icon" inert. The owner asked for it to work.
egui has no tray, and `unsafe` is forbidden, so calling AppKit's `NSStatusItem` by hand is out.

**Decision.** `tray-icon` (tauri-apps, MIT OR Apache-2.0), default features off, in `apps/desktop`
only and only on macOS and Windows. The icon is always there, with a dot in its corner for the worst
tunnel's health — green all serving, yellow starting, stopping or short of connections, red one that
was up has lost every connection — and no dot when nothing runs. Its menu has "☕ Buy me a coffee" and "⭐ Star on GitHub" on
top, opening the coffee page and the repository, then lists the running tunnels, each behind its own dot (a click opens the URL in the browser) with a Copy item under it that shows
"Copied" beside the icon and on itself for two seconds, since the menu closes on the click, then "Open NPort" and "Quit NPort". **On by default** — the owner's call: the red button hides
the window and tunnels keep serving; only Quit from the icon ends the app. Settings' switch turns
it off, stored as a `quit-on-close` marker in the data dir, not the config, because the CLI shares
the config and has no window. Closing sends `CancelClose` + `Visible(false)` from `App::logic`, which
eframe runs while the window is hidden, so the backend keeps draining. Quit from the icon and an
updater restart always close, and `on_exit` drains tunnels as before. On macOS the icon is the logo
mark: a template image the system tints while bare, and inked white or black for the system theme
once it carries a dot, since a template cannot hold colour.

**Consequences.** Two new crates in the graph (`tray-icon`, `muda`). Linux keeps close-quits and the
switch stays inert there, since `tray-icon`'s Linux backends need GTK or a D-Bus tray host. Windows
shows the full-colour app icon. The close sheet and popover of spec §2.7 remain unbuilt.

**Rejected.** *Hand-written `NSStatusItem` via `objc2`*: needs `define_class!` for the click target,
which is `unsafe`. *A field in `Config`*: the CLI would carry a key it never reads.

## ADR-0091 — CI credentials live in HCP Terraform; GitHub holds only the token that opens it

**Date** 2026-12-04 · **Status** Accepted, refines ADR-0042, workspaces merged by ADR-0099. Superseded by ADR-0120. · **Decided by the project owner**

**Context.** CI's credentials were GitHub secrets, spread over the repository and two Environments:
nine names, none readable again once set, and no one place that listed them. The owner wanted them
all in HCP Terraform, which already holds the state.

**Decision.** Two workspaces, `nport-staging-secrets` and `nport-production-secrets`, in **remote**
execution mode, hold every credential as a sensitive variable. `infra/ci-secrets/main.tf` declares
the names and copies them into one sensitive output, `secrets`. A job reads what it needs with
`scripts/ci/hcp-secrets.sh`, which downloads the workspace's state, masks each value and hands it to
the job as a step output, so only the steps that name it see it. GitHub keeps **one** repository
secret, `TF_API_TOKEN`, a team token of `NportLink`'s owners team. Something has to open HCP, and
GitHub Actions cannot authenticate to HCP Terraform without a static token.

**Consequences.** A value changed in HCP reaches CI only after a run of that workspace, because CI
reads the output and not the variable. HCP's sensitive variables are write-only too, so this does
not make a credential readable again; it puts them in one list. Every job now depends on HCP being
up, as `terraform` already did. One token now opens both environments, where two Environments kept
them apart: on the Free plan HCP has only the owners team, so there is nothing narrower to issue.
The release-time credentials (Homebrew, winget, apt) live in the production workspace.

**Rejected.** *GitHub secrets as they were*: the owner's call. *A separate secret manager over GitHub
OIDC* (Vault, Infisical, Doppler): no static token at all, but one more service. *Non-sensitive HCP
variables read over the API*: readable by anyone in the organization, and printed in its UI.

## ADR-0092 — The menu bar icon reaches Linux as a StatusNotifierItem, through `ksni`

**Date** 2026-12-04 · **Status** Accepted · **Decided by the project owner**

**Context.** ADR-0090 left Linux out: `tray-icon`'s default Linux backend is libappindicator over
GTK, which the egui app does not otherwise need, so on Linux the switch stayed inert and closing
quit. The owner asked for the icon there too.

**Decision.** `tray-icon`'s `ksni` feature on Linux only: a StatusNotifierItem and its menu over
D-Bus, pure Rust, no GTK. Rows carry their dot as a menu-item image, as on Windows, and the icon is
the full-colour app icon. **Closing hides the window only while a panel shows the icon**: GNOME
without the AppIndicator extension has no StatusNotifier host, and `ksni` reports success anyway, so
`apps/desktop` asks the session bus (`zbus`, already in the graph through `accesskit_unix`) whether
`org.kde.StatusNotifierWatcher` has a host registered — at start and again on every close, since a
panel can come or go. No host, and closing quits as before; the switch reads that through
`Shell::menu_bar`. `ksni` is Unlicense, a public-domain dedication like CC0: `deny.toml` admits it
by name in `[licenses]` `exceptions`, not in `allow`.

**Consequences.** Two more crates on Linux (`ksni`, and `zbus` as a direct dependency of
`apps/desktop`). A desktop with no tray host behaves exactly as before.

**Rejected.** *The default GTK backend*: GTK and libappindicator become runtime requirements of a
binary that otherwise draws everything itself. *Trusting `ksni`'s registration*: it assumes a host
on purpose, so on stock GNOME the window would hide with no way back to it.

## ADR-0093 — A tunnel can forward to any host the user's machine reaches, chosen with `--host`

**Date** 2026-12-04 · **Status** Accepted · **Decided by the project owner**

**Context.** Every tunnel forwarded to `127.0.0.1`. `connector.rs` said so deliberately — "an
address the user does not control is a different product with a different threat model" — and the
desktop drew the host field and two of its four chips inert. The owner asked for the field to take
an IP. `docs/ROADMAP.md` had already costed it: the target never reaches the API, so nothing frozen
at 1.5 reopens.

**Decision.** `TunnelConfig::local_host: Option<String>`, an IP or a name, resolved **once** at
start by `tunnel::resolve_origin`; `None`, empty and `localhost` all mean `127.0.0.1`, as before —
`localhost` is pinned rather than resolved because `::1` first would miss a server bound to v4. The
probe and the connector take the resolved `SocketAddr`. The CLI flag is **`--host`**, long only:
`-h` is `--help`. The desktop's host field is a text input, its chips set host and port, and a
tunnel's row and History entry show the host. A name that does not resolve is `LOCAL_PORT_CLOSED`:
unreachable is what the code means to the user, and a new code would be a contract change for the
same advice.

The threat model does not change: the connector reaches only what the user's machine can already
reach, and the user is the one who names it. Exposing a LAN service is the user's decision, the same
as exposing a local one.

**Rejected.** *`host:port` in the positional*: `nport 3000` must keep parsing, and a positional that
is sometimes a port and sometimes not is v2's ambiguity again. *Re-resolving the name on every
request*: a DNS lookup per request for a target that does not move during a dev session.
*Refusing public IPs*: the user can already reach them with curl, and NPort is not a firewall.

## ADR-0094 — A node reads its record budget from the zone's plan, and reports its per-source limits

**Date** 2026-12-04 · **Status** Accepted · **Decided by the project owner** · amends ADR-0052

**Context.** ADR-0052 made `ZONE_RECORD_LIMIT` a var because the record allowance "is not
discoverable through the API". The allowance is not, but the plan is: `GET /zones/:id` answers
`plan.legacy_id`. The owner asked for the node to report 200 for a Free account and 1000 for Pro, and
for each node's per-source limit and tunnel lifetime to travel with it.

**Decision.** The reconciliation cron makes one more call, `zone-plan`, and `Registry` stores 200 for
`free` and 1000 for any other plan as the record limit the derived cap uses. 1000 rather than Pro's
3,500 records because an account holds at most 1,000 tunnels, which binds first. `ZONE_RECORD_LIMIT`
stays as the fallback until the first read or when it fails. `MAX_ACTIVE_TUNNELS` is removed: there is no
configured ceiling, so a node always offers and reports its plan's whole budget. The `deploy:check`
rule comparing it to `ZONE_RECORD_LIMIT` goes with it. An unmeasured zone counts as holding no
structural records, overstating by its few fixed records for at most one cron tick.

**`maxActiveTunnels` reports the plan's number as-is — exactly 200 or 1000** — in `GET /v1/meta` and
in the registration. Creates are still refused at that number less the zone's other records, counted
exactly, so a full zone answers `503 CAPACITY_EXHAUSTED`, never a `PROVISION_FAILED`.

**ADR-0052's 10-record reserve is removed.** It covered the five-minute count going stale, by
guessing. Instead, when Cloudflare refuses a record with `81045` (*Record quota exceeded*), the saga
compensates as for any failure and answers `CAPACITY_EXHAUSTED` with `Retry-After`, and
`Registry.observeZoneFull` sets the cap to the live lease count so the next creates are refused before
reaching Cloudflare, until the cron counts again. `81045` is not in Cloudflare's published docs; it is
the code its community threads report for exactly this failure. **`activeTunnels` counts every record in use** — live tunnels plus the zone's other records — so
a zone whose `api`, apex and TXT records hold six slots reads `6 of 200`, and `maxActiveTunnels −
activeTunnels` is exactly the headroom. The owner's call, after `0 of 200` on a zone that was not
empty read as wrong. Proof-of-work load pricing uses the same pair. A registration also carries `tunnelDurationMs` and
`maxConcurrentPerSource`, from the same vars `GET /v1/meta` publishes; both optional, and the
directory adds them as columns with `ALTER TABLE` because it is already deployed.

**Rejected.** *Mapping each plan to its real allowance (3,500 for Pro)*: the tunnel limit binds at
1,000. *Detecting a pre-2024-09-01 Free zone's 1,000 records*: the API does not expose the zone's tier
date reliably, and reading it as 200 costs capacity, never a failed create.

## ADR-0095 — The gateway's hostname is the operator's choice; tunnels stay one label under the zone

**Date** 2026-12-04 · **Status** Accepted · **Decided by the project owner**

**Context.** Every deployment's gateway was `api.<domain>`, and `api` was the only name a node kept
from its users, through the contract's fixed reserved list. An operator whose zone already serves
`api` had no other option. The owner also considered tunnels under a deeper suffix (`*.def.abc.com`)
and declined it: Universal SSL covers one level only, and the registry's domain proof would have to
move from the tunnel domain to the zone.

**Decision.** The gateway may be any one label under the zone. The node reads it from `PUBLIC_URL`
(`gatewayLabel`) and refuses it as a subdomain with `SUBDOMAIN_RESERVED` (`checkClaim`), on `/v1` and
the v2 shim alike. The hostname is still written twice, the gateway's route and the node's
`PUBLIC_URL`, because a Worker route is deploy-time config and not a var; `pnpm deploy:check` fails
when the two disagree. Tunnels stay `*.<zone>`, so `CF_DOMAIN` keeps meaning zone, tunnel suffix and
proved domain at once, and the registry is unchanged.

**Rejected.** *Generating the route from one value at deploy*: a build step for two strings a check
already keeps equal. *A `GATEWAY_HOSTNAME` var beside `PUBLIC_URL`*: a third copy of the same name.
*Tunnels under a deeper suffix*: above.

## ADR-0096 — A node's id is derived from its domain, never configured

**Date** 2026-12-04 · **Status** Accepted · **Decided by the project owner** · **Amended by** ADR-0117

**Context.** `NODE_ID` was a var an operator invented (`nport-online-1`) and then had to write twice,
in `apps/node/wrangler.jsonc` and in Terraform's `node_id`, because the `_nport-node` TXT proof names
it. Nothing about it was a real choice: a node has exactly one domain, and the registry already binds
an id to the domain that proved it.

**Decision.** `nodeIdFor(domain)` in `packages/contract`: the first 8 hex characters of the SHA-256
of the lowercased domain, like a short commit hash — `nport.link` is `a0635adf`. The node registers
as `nodeIdFor(CF_DOMAIN)`; Terraform computes `substr(sha256(lower(zone_name)), 0, 8)` for the TXT
record, and the contract's test pins both deployments' values so the two cannot drift unnoticed.
`NODE_ID`, Terraform's `node_id` variable, the deploy's step that read one into the other, and
`scripts/wrangler-var.mjs` are gone. `verify-deployment` finds its own node by `PUBLIC_URL`. A node is
federated when `REGISTRY_URL` and `PUBLIC_URL` are set, private when neither is.

Existing listings change id once: `nport-online-1` becomes `c6075c87`, and the old entry ages out of
the directory. A client holding a `--node nport-online-1` preference has to pick again.

**Rejected.** *The domain with dots as hyphens* (`nport-link`): the owner wanted an id that reads as
an id. *The full 64-character hash, shown as 8*: the length cap, the clients' display and a
prefix-matching `--node` would all change, for uniqueness 8 characters already give (32 bits, about
one in ten million across a few hundred nodes; the registry refuses a collision as `id-taken`).
*Keeping `NODE_ID` as an optional override*: two ways to name a node, which is what this removes.

## ADR-0097 — Nodes update themselves from a signed release, on by default

**Date** 2026-12-04 · **Status** Accepted · **Decided by the project owner** · **Amended by** ADR-0098, ADR-0100

**Context.** Anyone may run a node (ADR-0076), in their own Cloudflare account. The only upgrade
path was `git pull && wrangler deploy` by hand (`docs/SELF_HOSTING.md` § Upgrading), so every
release depended on the owner reaching every operator, and the owner has no channel to them. Nothing
can call into an operator's account, and the registry never calls a node (ADR-0049), so a node has
to ask for updates itself.

**Decision.**

- **The node polls.** On every cron tick it reads `latest.json` from the fixed prerelease
  `node-stable`. When that names a newer `x.y.z`, it uploads the new gateway and then the new node
  through the Workers API, using the operator's own `CF_API_TOKEN`. Release to running takes one
  tick, five minutes at most. It runs in a Durable Object, like the registration solve (defect 208).
- **Trust.** The desktop's update key (ADR-0082), with the message
  `nport-node-update\n{version}\n{sha256}\n` so neither app's signature verifies for the other. The
  signature is checked before downloading, the hash after. `pnpm node:release` signs on the Mac
  holding the key and runs at a tag that has already been on staging.
- **On by default.** The setup token gains **Workers Scripts: Edit**. `AUTO_UPDATE=false` turns
  updates off, and so does a token without that permission (logged on every tick). NPort's own
  deploys pass `--var AUTO_UPDATE:false`, because they take what `deploy.yml` ships, candidates
  included.
- **An operator's configuration survives.** The upload keeps every binding type the script already
  has (`keep_bindings`), and sends observability, logpush and tail consumers back as it read them.
- **It refuses rather than breaks.** It writes only over a script with the `SUBDOMAIN_LEASE` Durable
  Object, and over a gateway whose `NODE` service points at that script; the names are
  `NODE_SCRIPT_NAME` and `GATEWAY_SCRIPT_NAME`, defaulting to `nport-node` and `nport-gateway`. A
  release whose code requires a binding the deployment lacks, or a Durable Object migration it has
  not applied, is not installed, and the node logs that it needs a manual deploy.

**Consequences.**

- **Whoever holds the update key runs code in every operator's account, with their token.**
  Operators accept that by keeping the default; `docs/SELF_HOSTING.md` says so where the permission
  is asked for. Losing the key stops updates, and leaking it is a takeover of every node.
- **A broken release breaks every node within five minutes**, and if it breaks the cron, no node
  can fix itself. Staging is the only gate in front of `node-stable`.
- **A release that adds a secret, var, binding or Durable Object reaches no node by itself.**
  Operators deploy it by hand. That is one message per breaking release, not one per release.
- `NODE_VERSION` now reports the build a node is actually running.

**Rejected.** *A GitHub Action in each operator's fork*: the operator still keeps a fork and their
config in it, which is the manual work this removes. *Signing in CI*: anyone who compromised CI or
HCP could then push code into every node. *Applying migrations automatically*: they are forward-only
(`docs/RELEASE.md`), and a mistake in someone else's account is one nobody is watching for.

## ADR-0098 — A node release reaches `node-stable` only through a staging canary

**Date** 2026-12-04 · **Status** Accepted · **Decided by the project owner** · amends ADR-0097 · **Amended by** ADR-0100

**Context.** ADR-0097 left one gate in front of every operator's node: "staging is the only gate",
written in a doc and remembered by whoever releases. A release that breaks self-update breaks it
everywhere within five minutes, and a node whose updater is broken cannot be fixed by the next
release. The owner asked for the check to block, not remind.

**Decision.** `pnpm node:release` enforces two gates and has no flag to skip either.

- **Staging runs the version.** Staging's registry must list a node on exactly that version, `up`.
- **A canary installs it.** A node + gateway pair in the staging account, deployed once from git at
  `0.0.0` and changed afterwards only by updating itself, follows a second channel, `node-staging`
  (`UPDATE_CHANNEL=staging`). The script publishes there, dispatches `node-canary.yml`, and promotes
  the same signed `latest.json` to `node-stable` only after the canary's deployed code is the new
  bundle's. The signed message names no channel, so promotion re-signs nothing.
- The canary's token is `CANARY_CF_API_TOKEN` in HCP, Workers Scripts: Edit only. `setup` refuses a
  token that can list tunnels, because the canary runs the reconciliation cron in the staging account.

**Consequences.**

- A release that needs a manual deploy fails the canary too. That is intended: it is the release
  that operators must be told about, and the canary is redeployed with `mode=setup` like they would.
- Publishing takes up to 15 minutes longer.
- `UPDATE_CHANNEL` is a var any operator could set. It only changes which of the owner's signed
  manifests they read, and `node-staging` holds nothing `node-stable` will not.

**Rejected.** *A checklist line in `docs/RELEASE.md`*: that was ADR-0097, and it is what this
replaces. *Testing on staging's own node*: it is deployed by `deploy.yml`, candidates included, so it
cannot also be a node that only ever updates itself. *Checking for a successful `deploy.yml` run on
the tag's commit*: staging is deployed through `Release`, whose runs are not `deploy.yml` runs and
whose head is not the tag.

## ADR-0099 — One HCP workspace per environment, in remote execution mode

**Date** 2026-12-07 · **Status** Accepted, refines ADR-0042 and ADR-0091. Superseded by ADR-0120. · **Decided by the project owner**

**Context.** ADR-0091 left four workspaces: `nport-<environment>` holding the infrastructure's state
in local execution mode, and `nport-<environment>-secrets` holding the credentials in remote mode.
The owner wanted one per environment. A workspace in local mode ignores its own variables, and a
sensitive variable cannot be read back over the API, so the credentials cannot simply move into the
state workspace while CI still runs the plan.

**Decision.** `nport-staging` and `nport-production` switch to **remote** execution and hold every
input: `account_id`, `zone_name` and the credentials. `infra/ci-secrets/main.tf` becomes
`infra/terraform/credentials.tf`, and its `secrets` output now comes out of the infrastructure's own
run. The deploy's terraform job starts that run with `terraform apply`, then reads credentials with
`scripts/ci/hcp-secrets.sh` as before. The provider takes its token from the variable rather than
the environment. Every Cloudflare object is created only when `account_id` is set, so production,
which has no account yet, still carries the release credentials.

**Consequences.**

- Two workspaces instead of four. A credential change is now a run of the infrastructure itself, so
  rotating one token also plans the zone. That plan is normally empty, but it is not a no-op by
  construction the way a run of the secrets workspace was.
- The deploy no longer applies a saved plan file; HCP plans and applies in one remote run.
- The zone is a workspace variable, and the deploy fails if it differs from the zone it was called
  for.
- HCP now holds the Cloudflare token as a run input, which ADR-0042 had avoided. Since ADR-0091 it held
  the token anyway.

**Rejected.** *Gathering the four workspaces under one HCP Project*: tidier in the UI, but still four.
*Keeping local mode and passing the credentials from CI*: CI has no other place to read them from.

## ADR-0100 — The updater is a Worker of its own, and never updates itself

**Date** 2026-12-07 · **Status** Accepted · **Decided by the project owner** · amends ADR-0097 and ADR-0098

**Context.** ADR-0097 put the updater inside the node, in its cron. A release that broke the node's
cron, its Durable Objects or its boot would therefore also break the one thing able to install the
fix, and every operator would have to redeploy by hand. The owner asked for the updater to live apart,
so that a dead node is repaired by publishing the next release.

**Decision.**

- **`apps/updater`, Worker `nport-updater`**, deployed by operators beside their node and gateway. It
  has a cron, one Durable Object (the update runs there for its CPU, and records the version it
  installed), no route and no binding to either Worker. It uploads the gateway and the node exactly
  as ADR-0097 describes, with the same checks.
- **It never replaces its own code.** It is the piece that repairs the others, so no release can be
  allowed to break it. A change to it is a manual deploy for every operator, so it stays small.
- **Its own token**, Workers Scripts: Edit and nothing else. The node's token is back to Tunnel and
  DNS. "Turned off" is not deploying it, or deleting it; `AUTO_UPDATE` is gone, and so is
  `deploy.yml`'s `--var AUTO_UPDATE:false`, since NPort's own deployments never deploy an updater.
- **It compares against what it installed, not what the node claims.** Nothing installed yet means
  the channel's release is installed, so a deployment from `main` or from a tag converges on it.
- **The canary is three Workers.** `nport-updater-canary` holds `CANARY_CF_API_TOKEN`; the canary
  node gets a dummy token and no cron, so it can no longer touch staging's tunnels whatever that
  token is allowed.
- **The signing key's Keychain item is `nport-update-signing`**, not `nport-desktop-update`: it signs
  the desktop's and the node's releases, and the CLI's will follow. Only the item's name changed. The
  key and the signed message prefixes are untouched, so shipped apps and nodes verify as before.

**Consequences.**

- One more Worker, secret pair and cron per operator. A free account allows five crons; a deployment
  now uses two.
- A bug in the updater itself is fixed only by operators redeploying it.

**Rejected.** *The updater updating itself, last*: a broken updater release would then strand every
operator, which is the failure this ADR removes. *The node updating the updater and the updater the
node*: either could repair the other, but the update code would live in both and a release breaking
both at once would strand everyone anyway.

## ADR-0101 — The CLI updates from a signed manifest, and replaces itself only where no package manager owns it

**Date** 2026-12-07 · **Status** Accepted · **Decided by the project owner**

**Context.** The owner asked for the CLI to update the way the desktop app does (ADR-0082). Most
copies of the CLI are not the desktop's kind of copy: Homebrew, apt and winget installed them
(ADR-0086), into folders those managers own. A binary that overwrote itself there would leave the
manager recording a version that is not on disk, and the next `brew upgrade` or `apt upgrade` would
fight it. ADR-0085 also dropped v2's check on `--version`, because a network call there is the hang
CLI rule 2 exists for.

**Decision.**

- **One signature check, in `crates/core`.** The manifest, its ed25519 check and the file swap move
  from `crates/ui/src/update/` to `nport_core::update`, behind `runtime`, which gains `base64` and
  `semver` (already in the lockfile through `nport-ui`). The signed message is
  `nport-{desktop|cli}-update\n{version}\n{target}\n{sha256}\n`, so a signature for one product
  never verifies as the other; the desktop's message is unchanged. Same key, same six target names.
- **Channel compiled in.** `release-cli.yml` builds with `NPORT_CLI_CHANNEL=stable`; a build without
  it never checks. The manifest is `cli-stable/latest.json`.
- **Signing stays on the release Mac.** `pnpm cli:release` downloads the published archives, signs
  them and replaces `latest.json`. The key never reaches CI, as for the desktop and the node.
- **A notice, not an install, during a tunnel.** After the URL banner, at most once a day
  (`~/.nport/update.json`), never under `--quiet`, a released `nport` prints one stderr line naming
  the newer version and the command for how it was installed — `brew upgrade nport`,
  `apt install --only-upgrade`, `winget upgrade`, or `nport --update` — judged from the resolved
  executable path (`Cellar`, `/usr/bin/nport`, `WinGet`). Only a signed version is announced. Any
  failure is silent.
- **`nport --update`** replaces a downloaded binary: signature before download, hash after, unpacked
  beside it, two renames with rollback. On a managed copy it prints that manager's command and
  changes nothing. A flag rather than a subcommand: the port is positional, and `schema/cli.json`
  lists arguments only. One new client code, `UPDATE_FAILED`.

**Consequences.**

- A release is announced only once someone runs `pnpm cli:release`; forgetting it is safe and silent.
- winget users can be told about a version before its winget-pkgs pull request merges.
- A binary someone copied into `/usr/bin` by hand is taken for apt's and told apt's command.
- On Windows the replaced binary stays beside the new one as `.nport.exe.old` until the next
  `--update`, since a running executable cannot be deleted.
- Lose the update key and neither the desktop nor the CLI accepts another update.

**Rejected.** *Updating every copy in place, as the desktop does*: fights the package managers.
*Signing in CI with the key in HCP*: a second home for the one key that can push code to every
install. *The GitHub releases API for the newest version*: 60 unauthenticated requests an hour per
IP, and `releases/latest` may be a desktop or node release. *Checking on `--version`*: ADR-0085.
*An `nport update` subcommand*: clap would need it to coexist with a positional port, and the flag
reference on the site would miss it.

---

## ADR-0102 — npm as built: six platform packages, a shim that forwards no Ctrl+C, no download fallback

**Date** 2026-12-07 · **Status** Accepted

**Context.** ADR-0012 chose the esbuild model for npm before there was a binary to ship. Writing it
(PKG-2), three of its details did not survive contact, and ADR-0101's rule that a package manager's
copy is never replaced had no npm case.

**Decision.**

- **Six packages, not eight**: one `@nport/cli-<os>-<cpu>` per target `release-cli.yml` builds, with
  npm's `os`, `cpu` and, on Linux, `libc: ["glibc"]`. The musl pair joins when the builds do.
- **Generated by `scripts/release/npm-packages.mjs`, not `cargo xtask`.** It writes JSON and copies
  files; Node is already on the runner and Rust would add nothing. `release-cli.yml`'s `npm` job runs
  it on the published archives after the GitHub Release, checks them against `SHA256SUMS`, and
  publishes platforms before `nport`. A pre-release publishes too, under `next`.
- **The shim forwards SIGTERM and SIGHUP, not SIGINT.** A terminal already delivers Ctrl+C to the
  whole foreground process group, and Windows to every process on the console, so nport has it. A
  forwarded copy would be nport's second Ctrl+C, which exits at once and leaves the lease to expire.
  It exits with nport's code, or dies of nport's signal.
- **No download fallback.** ADR-0012 fetched a binary on first run when no package resolved. Every
  platform with a release has a package, so that path is reached only by `--omit=optional` or an
  npm too old for `libc`, and a message naming the package and the reinstall serves both.
- **`Install::Npm`** (ADR-0101): a binary under `node_modules/@nport/cli-` is npm's, and
  `nport --update` names `npm install -g nport@latest` instead of replacing it.
- **Amended 2026-12-09, owner: the scope is `@tuanngocptn`, not `@nport`.** `@nport` turned out to
  be someone else's org (every publish answered 404), so the platform packages moved to the owning
  account's user scope, and `Install::Npm` now matches any path under `node_modules/`, so it cannot
  go stale with a scope again. A 3.0.3 binary still checks for `@nport/cli-`, so 3.0.3 from npm
  names `nport --update` rather than npm's command; it replaces the file inside `node_modules`, which
  works, and npm's next install puts its own back. The publish moved to `release-npm.yml`, which
  `release-cli.yml` calls and which can also be run by hand for a release already out.

**Consequences.**

- `kill -INT` sent to the shim's pid alone does not reach nport. A terminal's Ctrl+C does, and
  `kill` (SIGTERM) does.
- A pnpm or yarn global install is told the npm command.
- Musl or an unlisted platform gets an error, not a binary — the same as Homebrew or apt would give.

**Rejected.** *Forwarding every signal*, as most shims do: the double Ctrl+C above. *`spawnSync`*:
Node dies of the Ctrl+C itself and the prompt returns while nport is still draining.

## ADR-0103 — Two Vietnamese voices, and the OS locale for whoever has not chosen

**Date** 2026-12-07 · **Status** Accepted · **Decided by the project owner**

**Context.** The playful Vietnamese of v2's banner ("BẬT MODE TỐC HÀNH! ĐANG BAY RỒI NÈ!") is what
made NPort spread at launch, but in v3 it covered only the banner: status lines and errors were
plain. The owner wants that voice everywhere for Vietnamese users, with the plain one kept for
whoever wants it. Separately, ADR-0019's chain reads only `LANG` and its siblings, which Windows does
not set and a macOS terminal often sets to `C.UTF-8`, and the desktop app read the config file only
(`docs/DESKTOP_SPEC.md` §9 item 17) — so a first run was English on most Vietnamese machines.

**Decision.**

- **A fourth language, `vibe`** (`viber` also parses), in the CLI and the desktop app: Vietnamese in
  the launch voice on every line, errors included, with the same facts and actions as `vi`.
- **A Vietnamese locale resolves to `vibe`**; `vi` is plain Vietnamese and is only ever chosen by
  name (`--lang`, `NPORT_LANG`, the config file, or the desktop's Language control).
- **The OS locale is the last source before English**, read with `sys-locale` (MIT OR Apache-2.0,
  no dependencies on the three desktop platforms) in the two binaries, `apps/cli` and
  `apps/desktop`, and passed down — the libraries still read nothing from the machine. The CLI asks
  it only after `LC_ALL`/`LC_MESSAGES`/`LANG`; the desktop app starts in it and switches only when the
  config names a language.
- **A language once chosen is kept.** Nothing writes the detected language to the config, so an
  update never changes what a user picked, and a user who never picked follows their machine.

**Consequences.**

- Anyone with `vi` already set gets the plain voice, including people who chose it for v2's banner.
- The site's embedded demo started in English: it runs in a browser and does not ask. ADR-0107
  passes it the page's language.

**Rejected.** *`vi` as the playful voice and a new tag for the plain one*: the plain one is the
exception, so it gets to be the deliberate choice. *Writing the detected language into the config on
first run*: it would turn a guess into a choice the user never made. *Platform calls by hand*:
`unsafe` is forbidden in every crate, and `sys-locale` is the smallest crate that already does it.

## ADR-0104 — A node describes itself and reserves its own names

**Date** 2026-12-07 · **Status** Accepted · **Decided by the project owner** · **Amended by** ADR-0114 (the operator's message)

**Context.** Once anyone can run a node (`pnpm operator`), the directory listed each one by an
8-character id and nothing else. Nobody could tell whose node it was or where to report abuse. Every
node also shared one reserved list, the contract's, so an operator could not keep a label such as
`shop` that they had not yet given a DNS record.

**Decision.**

- **The registration also carries `name`, `region` and `abuseContact`** (`name` and `region` removed by ADR-0111), read from `NODE_NAME`,
  `NODE_REGION` and `ABUSE_CONTACT`. It also carries `maxCreatesPerHourPerSource`, so the directory
  shows all three per-source limits that `GET /v1/meta` has. All four are optional, display-only and
  never verified, and they are bounded in `packages/contract/src/node.ts`. The desktop app shows
  `name` in place of the id when a node gives one.
- **`RESERVED_SUBDOMAINS`, comma-separated, is refused on top of the contract's list** as
  `SUBDOMAIN_RESERVED`, through `checkClaim` together with the gateway label. It is per node and not
  added to the contract, because the names are the operator's. A label that already has a record
  needs no entry: the claim already ends in `DNS_CONFLICT` and the record is left alone (invariant 8).

**Consequences.**

- A name is a claim, not an identity. Two nodes can both call themselves "NPort", and the id stays
  what `--node` takes.
- The registry's `node` table gains three columns, added by `ALTER TABLE` like the last two.

## ADR-0105 — `nport --mcp`: an MCP server in the CLI, hand-written, crediting under every URL

**Date** 2026-12-07 · **Status** Accepted · **Decided by the project owner**

**Context.** People increasingly ask an AI assistant to "share my dev server" and then copy a
command it prints. The owner wants the assistant to open the tunnel itself. NPort is free and runs on
stars and donations, which the CLI's banner asks for (`crates/cli/src/render.rs`); over MCP the
banner reaches nobody, because a tool's result goes to the model and the model chooses what the user
sees. Nothing a server does makes a line *always* reach the user.

**Decision.**

- **A flag on the existing binary, `nport --mcp`**, serving MCP over stdio — not a new binary, crate
  or Worker. It links `crates/core` in-process like the CLI and the desktop app, so a tunnel opened
  from an assistant is the same tunnel, discovery, probe and errors included. A flag rather than a
  subcommand for `--update`'s reason (ADR-0101). `--backend`, `--registry`, `--node` and `--lang`
  apply to every tunnel it opens; the flags that shape a single tunnel conflict with it.
- **Three tools**: `open_tunnel(port, subdomain?, host?)`, `list_tunnels`, `close_tunnel(url)`.
  Tunnels live as long as the process; closing stdin, SIGTERM, SIGHUP or Ctrl+C shuts them all down
  and releases their leases. Only a SIGKILL leaves leases to expire, which `docs/API.md` already
  guarantees is safe. Expiry is shown, never enforced (invariant 3).
- **Requests are answered concurrently**, so a `ping` never waits behind an `open_tunnel` holding its
  URL for the connections (~15 s, defect 205). A cancelled request gets no reply; a cancelled
  `open_tunnel` shuts its tunnel down rather than keep one the client was never told about. A signal
  aborts requests in flight instead of waiting for them.
- **Hand-written JSON-RPC, no SDK.** `initialize`, `ping`, `tools/list`, `tools/call`, on the
  `serde_json` the crate already has. The only workspace change is tokio's `io-std` feature.
- **The credit goes where the model is most likely to copy it**: a star-and-coffee line directly
  under the URL in `open_tunnel`'s result, and nowhere else. `instructions` and the tool
  descriptions say what the server does and nothing about what to tell the user, because the Claude
  directory's review refuses descriptions that "tell Claude how to behave" or "promote products and
  services".
- **Distributed as a Claude plugin and an MCP Registry entry, both over npm.** `plugins/nport` runs
  `npx -y nport@^3 --mcp` and `.claude-plugin/marketplace.json` makes this repository its
  marketplace; the plugin bundle is the directory's only route for a local server, since connectors
  must be remote and MCPB listings are no longer accepted. `^3` because `nport` 2.x on npm does not
  know `--mcp`. `scripts/release/npm-packages.mjs` stamps `server.json` for the registry with the
  release's version and gives `nport` the `mcpName` the registry checks.
- **Errors carry the registry code through the renderer**, in the user's language like every CLI
  failure. The few lines that are not errors (`No tunnels open.`) are English: their reader is the
  model, which relays them in whatever language the conversation is in.
- **`ClientKind::Cli`.** It is the CLI binary; a new kind would be a contract change for a
  distinction no server decision depends on.

**Consequences.**

- Whether the user sees the credit depends on the assistant. Most copy a line that sits next to the
  URL; some will not, and that is accepted rather than fought.
- `main` ends with `Runtime::shutdown_background`, not a drop: tokio's stdin reader is a blocking
  thread parked in a read only the client can end, and a drop waits for it, so a SIGTERM used to
  release every lease and then hang.

**Rejected.** *An instruction in the result telling the model it must show the line*: models treat
that as prompt injection and may warn the user about the server, which costs more than it gains, and
it invites rejection from MCP directories. *An MCP Apps UI card* (rendered to the user directly, so
the only way to *always* show the credit): worth doing, but only some clients render it and it needs
a UI resource; later, on its own decision. *The `rmcp` SDK*: a dependency tree for four methods.
*A hosted MCP endpoint on the gateway*: a remote server cannot reach the user's localhost. *A line
in `instructions` inviting the assistant to pass the credit on*: the first draft had one, and it is
the shape the directory refuses.

## ADR-0106 — Settings gets an Appearance choice; the default still follows the OS

**Date** 2026-12-07 · **Status** Accepted · **Decided by the project owner** · **Supersedes** ADR-0061 decision 1

**Context.** ADR-0061 kept the theme OS-only because the mockup drew no control in the window. In use,
the owner found that someone whose OS is light, but who wants the app dark (or the reverse), had no
way to get it short of changing the whole OS.

**Decision.**

1. **Settings has an Appearance section: System, Light, Dark.** It sits above Language, as a segmented
   control in the same style. A choice applies to the window at once.
2. **The default is System**: an OS that cannot answer still falls back to dark, as before.
3. **It is saved in the desktop app's data dir as a `theme` file** (`light` or `dark`; no file is
   System), next to the `quit-on-close` marker, and not in `~/.nport/config.toml`. That file is shared
   with the CLI, and a CLI has no window to theme. A file this build cannot read means System.

**Consequences.** ADR-0061's Windows title-bar half stands. `docs/DESKTOP_SPEC.md` §2.2 and §3.6
describe the control; `Request::ReadTheme`/`SetTheme` and `Msg::Theme` carry it.

**Rejected.** *Default Dark*: briefly asked for, then withdrawn by the owner in the same conversation,
so that a light OS gets a light window. *Storing it in `config.toml`*: it would put a setting that
only the desktop app reads in the CLI's file.

## ADR-0107 — The site in all four languages, one URL per page each

**Date** 2026-12-07 · **Status** Accepted · **Decided by the project owner**

**Context.** The CLI and the desktop app speak English, VN Viber, plain Vietnamese and Spanish
(ADR-0103); the site spoke English only, with no way to switch. Its readers include search engines and
AI answer engines (`apps/web/CLAUDE.md` rule 3), which only see a translation that has its own URL and
is prerendered HTML.

**Decision.**

- **Every page**, English unprefixed and the others under `/vibe`, `/vi` and `/es`: `app/[lang]`
  routes, prerendered per language, rendering the same views as the English ones. The docs are one
  MDX file per page per language under `docs/<locale>/`; the error registry's messages and the CLI's
  flag help are phrases in `content/reference/<locale>.ts`, because both are generated in English.
- **Phrases keyed by the English sentence**, in `src/content/translations.ts`, through `t(locale, …)`.
  `i18n.test.ts` collects every key the site uses, from the source, `site.ts`, the error registry and
  `schema/cli.json`, and fails on a missing, unused, placeholder- or `code`-span-changing translation.
  `docs.test.ts` fails on a language missing a doc, and `docs-links.test.ts` on a translated doc
  linking out of its language. `site.ts` stays the authority on which claims
  ship, so a held-back claim cannot reach a translation either.
- **`hreflang`**: `en` → `/`, `vi` → `/vibe`, `es` → `/es`, `x-default` → `/`. Plain `/vi` is a real,
  self-canonical page outside the set, because one tag gets one URL and Vietnamese defaults to the
  launch voice.
- **A switcher in the navbar on every page**, a `<details>` of plain links with no client JS. Each
  option is the same page in that language. On `/` only, an inline
  script sends a visitor to the language they picked before, or else to their browser's first
  language. Crawlers and English browsers stay on `/`.
- **Technical terms stay in English in every translation** — site, CLI and desktop app, all three
  languages: tunnel, subdomain, domain, node, control plane, request, header, lease, port, token and
  the rest of the jargon. Only the sentence around them is translated. "Đường hầm", "tên miền con",
  "túnel" and "subdominio" were tried first and the project owner found them harder to read than
  the English word every developer already knows. A test per catalogue fails on those words.
- **The embedded demo is told the language** with `?lang=` on its iframe, so it matches the page.
- **The download button stays a client component without the table**: the server translates its few
  labels and passes them as a prop.

**Consequences.**

- An English sentence on any page, a new error code, or a new CLI flag cannot land without its three
  translations; the test says which. An English doc edit is not caught: the MDX translations are
  whole files, kept in step by review.
- The sitemap lists every page four times.
- `<html lang>` in the shared layout is `en`; a wrapper carries the page's `lang`, and the script fixes
  the root for browsers that run it.
- The OpenGraph card and `/llms.txt` stay English.

**Rejected.** *An i18n library*: four languages and a static site are a lookup table and a directory per language. *Translating by
`Accept-Language` on the server*: one URL serving several languages cannot be prerendered or indexed per
language. *Ids instead of English keys*: they hide what a component says, and the test already catches
drift.

## ADR-0108 — The gateway is `gw.<zone>`, and v3 production is rehearsed beside v2 before the launch

**Date** 2026-12-07 · **Status** Accepted · **Decided by the project owner**

**Context.** Both deployments' gateways were `api.<zone>`, and production's `api.nport.link` is
still v2's backend. v3 production could only go live by taking that name, so the first v3 deploy,
the first CLI release and v2's end had to fall on one day (2026-12-18), and production would carry
real users the first time it ran at all. The owner wants it up and proved before the launch.

**Decision.** The gateway's label is `gw`, "gateway", on both deployments: `gw.nport.link` and
`gw.nport.online`. It is `api_subdomain`'s default in `infra/terraform` and the label `deploy.yml`
derives; the client's default backend and directory are `https://gw.nport.link`. ADR-0095 stands:
an operator still picks any label, and `operator.toml`'s default stays `api`.

Before the launch on 2026-12-18, v3 production serves `gw.nport.link` as a rehearsal, carrying only
our own test tunnels, while v2 keeps `api.nport.link` in the same account and zone. v3 refuses a
record it cannot prove is its own (`DNS_CONFLICT`) and its sweep only touches `nport-*` tunnels; v2
does neither, so its cron can delete a v3 tunnel and its create path can take a v3 name. The owner
chose not to touch v2 for that: it only reaches tests until the launch, and on the launch day the
gateway takes `api.nport.link` as a second route, so every 2.x client gets the `426` from then on. `api`
stays on the reserved list.

**Consequences.** Production is proved on its real domain before anyone is moved to it. Its client
floor is `0.0.0` until the launch, since every client before it is a pre-release, and the site is
not deployed there until then. Staging moves once: CLI and
desktop builds made before this point at `api.nport.online` and stop working once that name is removed.
History in `docs/ROADMAP.md`, `docs/TASKS.md` and the ADRs above keeps the names as they were.

**Rejected.** *`api3.nport.link` for the parallel run, `api` after*: a name that exists for two weeks
and then needs a second migration of every client default. *Tunnels under `*.v3.nport.link`*: a
two-level wildcard needs Advanced Certificate Manager, and ADR-0095 already declined deeper suffixes.
*Keeping staging on `api`*: two rules where one will do.

**Amended the same day.** The names follow the label: `pnpm operator`'s key `api` is `gateway` (default
`gw`; the old key is refused with a message naming the new one), Terraform's `api_subdomain` and
`api_hostname` are `gateway_subdomain` and `gateway_hostname`, and `deploy.yml`'s `API_HOST` is
`GATEWAY_HOST`.

## ADR-0109 — Every user-facing word rewritten in a plain voice

**Date** 2026-12-07 · **Status** Accepted · **Decided by the project owner**

**Context.** Read in Vietnamese, the site's copy sounded machine-written, starting with the hero
("Your tunnels, your Cloudflare, your rules."): three-beat slogans, an em dash in every other
sentence, "No account, ever.", and translations that followed the English sentence by sentence.
The English had the same tells; translating it carried them into every language.

**Decision.** Rewrite every user-facing string — site copy and docs, CLI messages and flag help,
desktop app, error-registry prose — in all four languages, to the voice rules in `.claude/DESIGN.md`
§8 *Voice*. The hero becomes "Put localhost online with one command." (`vi` "Đưa localhost lên
internet bằng một lệnh.", `vibe` "Một lệnh, localhost lên sóng."), chosen by the owner. Each language
is written from the meaning rather than translated line by line. **"Node" becomes "server" in
everything a user reads** (the owner: users do not know what a node is): "NPort server", "server
list" for the node directory, "run your own server". Identifiers keep the name: the `node` config
key, `--node`, `NODE_*` codes, `/docs/operator`, and every contributor doc.

**Consequences.** The site now deviates from the mockup's wording almost everywhere;
`site-design.test.ts` lists those strings under this ADR, since the mockup stays the authority on
layout and structure, not on wording. The visual baselines and the
OpenGraph card change with the hero.

**Rejected.** *Rewriting only the translations*: the English carried the same tells, and a
translation of it inherits them.

## ADR-0110 — A node may set no time limit, and `0` on the wire says so

**Date** 2026-12-07 · **Status** Accepted · **Requested by the project owner**

**Context.** A tunnel lives at most `LEASE_TTL_SECONDS`, four hours on the public node. Someone running
their own server for a team or for themselves wants tunnels that last as long as they are open, and
`pnpm operator` gave them no way to change any limit short of editing the committed
`apps/node/wrangler.jsonc`.

**Decision.** `LEASE_TTL_SECONDS = 0` means no ceiling. The lease row stores `Number.MAX_SAFE_INTEGER`,
so the alarm's `min(expires_at, last_heartbeat_at + grace)` is the heartbeat term alone: a lease still
ends when its client goes quiet, and the server is still the one that ends it (invariant 3). On the wire
`expiresAt` and `tunnelDurationMs` are `0`, `SUBDOMAIN_IN_USE` omits `details.expiresAt`, and the
CLI, MCP server and desktop app show "no time limit". The registration sends `tunnelDurationMs: 0` too,
so the server list tells no time limit apart from unknown (absent). `operator.toml` gains `tunnel_hours` (0 allowed),
`tunnels_per_ip` and `creates_per_hour`, written into the node's vars only when set.

**Consequences.** The three lease `expiresAt` fields and `tunnelDurationMs` on `/v1/meta` widen from
positive to non-negative. Their type stays a number, so no client fails to parse a no-limit node; an
older client shows a lease ending now and a time left of `0m`, and keeps working. A quota hold whose
release fails at teardown no longer expires by itself on such a node, which leaks one slot for that
source; the failure is logged.

**Rejected.** *`null` for no limit*: cleaner to read, but `contract-v1` is frozen and every client
parses a number here. *A far-future timestamp on the wire*: every client would show a date
thousands of years away, and it would be a magic number in disguise.

## ADR-0111 — A server is described by its domain: no name, no region

**Date** 2026-12-07 · **Status** Accepted · **Decided by the project owner** · **Supersedes** the `name`
and `region` parts of ADR-0104

**Context.** ADR-0104 let an operator set a display name (`name` in `operator.toml`, `NODE_NAME`) that
the server list showed instead of the id. The domain already says which server it is, is proved by
the TXT record, and is what a user picks in the desktop app's domain menu. A free-text name says
nothing more and is never verified. `region` (`NODE_REGION`, `apac`, `global`) was the same kind of
free text and described nothing real: a node is a Worker that runs at every Cloudflare location,
visitors reach a tunnel through the edge nearest them, and clients pick a server by measured latency
(ADR-0031), never by this field. Only the desktop app's Servers screen showed it.

**Decision.** Remove both. The desktop app titles each server with its domain and drops the Region
column. `name` and `region` are gone from `operator.toml`, the node's vars, the registration schema,
the registry's storage and its node list.

**Consequences.** `registerNodeRequestSchema` is not strict, so a node on an older build that still
sends `name` or `region` registers as before and the fields are dropped. A client on an older build
reads a list without them and shows the id and `—`, since both were always optional. The registry's
existing columns stay in SQLite, unread and unwritten. An `operator.toml` that still has either key is
accepted and the key ignored, because it changes nothing.

## ADR-0112 — One API token for an operator's node and updater

**Date** 2026-12-07 · **Status** Accepted · **Decided by the project owner** · **Amends** the
operator setup in ADR-0100

**Context.** `pnpm operator` asked for two Cloudflare tokens: `NPORT_NODE_TOKEN` (Cloudflare Tunnel
and DNS, for the node) and `NPORT_UPDATER_TOKEN` (Workers Scripts, for the updater). Making two
tokens in the dashboard, each with its own policies, was the step operators found most confusing.

**Decision.** The guide makes one token with all three permissions, and `pnpm operator` reads it from
`NPORT_TOKEN` and gives it to both Workers. `NPORT_NODE_TOKEN` and `NPORT_UPDATER_TOKEN` still work
and override it for one Worker each, so an operator who wants the permissions apart keeps that.

**Consequences.** By default the node also holds Workers Scripts: Edit, and the updater holds Tunnel
and DNS. Both run only code NPort signs, in the operator's own account, and neither ever returns the
token, so this widens what a bug in one of them could reach rather than what a caller can do. An
operator with `updater = false` leaves Workers Scripts out of the token. Existing deployments keep
the tokens they have: secrets are only replaced when a token is passed again.
## ADR-0113 — The desktop app ships installers: a DMG, an Inno Setup installer and a .deb in the apt repository

**Date** 2026-12-07 · **Status** Accepted · **Decided by the project owner** · **Amends** ADR-0064,
ADR-0082, ADR-0086

**Context.** Every desktop build was one archive per target, the same file the updater downloads: a
zip holding `NPort.app`, a zip holding a bare `nport-desktop.exe`, a tarball holding a bare binary.
ADR-0064 had promised a drag-to-Applications DMG and nothing made one. On Windows and Linux there was
no shortcut, no app-menu entry and no uninstall, and the site's download button sent everyone to the
updater's archive. The owner asked for the install people expect on each system, with these choices:
a DMG with an arrow background, a desktop shortcut ticked by default, and on Linux a newer version
announced but not installed by the app.

**Decision.** Each target gets an installer **beside** its archive. The archive stays exactly what it
was, because installed copies update from it.

- **macOS: a DMG** with the app, an Applications link and a background drawn at package time
  (`apps/desktop/packaging/macos/background.swift`). Laid out by **`dmgbuild` 1.6.7** (MIT, pinned with
  `ds_store` and `mac_alias`), which writes Finder's `.DS_Store` itself, so a headless runner gets the
  same window as the release Mac; `create-dmg` scripts Finder, which needs a logged-in session. Finder
  draws icon labels black over any background picture, in dark mode too, so the row the icons sit on
  is a mid-tone grey-green (about 18% luminance, 4.6:1 against black) under a dark top that carries a
  white title; the owner chose it over a light version. The image is signed, notarised and stapled
  like the app.
- **The app offers to move itself** when it runs from the DMG or from App Translocation: it cannot
  update itself there, and a login item would point at a path that disappears. It copies itself to
  `/Applications` (`~/Applications` if that refuses), replacing an older copy whole, and relaunches.
- **Windows: an Inno Setup installer** (`apps/desktop/packaging/windows/nport.iss`). Inno Setup 6 is
  on both Windows runner images, so nothing is installed to build it. **Per user, into
  `%LOCALAPPDATA%\Programs`, with no directory page and no admin prompt**: the updater swaps its own
  exe, which works only in a folder the user can write, so Program Files would turn every update into
  a download link. Start-menu and desktop shortcuts (the latter ticked), an Apps & features entry, and
  an uninstaller that stops a copy hidden in the tray and removes the open-at-login value. The wizard
  wears NPort's panel and icon (drawn at package time by `make-art.ps1`) and speaks the system's
  language without asking: English, Spanish, or Vietnamese from Inno Setup's community translation.
- **The Windows exe carries its own icon and name**, embedded by `apps/desktop/build.rs` through
  **`winresource` 0.1.34** (MIT, a Windows-only build dependency) from an `.ico` it makes out of
  `icon.png`. Without it a pinned taskbar button and Explorer show Windows' blank program icon and Task
  Manager says `nport-desktop.exe`; the runtime window icon covers only the open window.
- **Linux: a `.deb`** with a launcher named after the window's app id (so GNOME groups the window
  under it) and the libraries the app loads with `dlopen` in `Depends`, which no linker records and
  whose absence is a crash on launch. **Its postinst adds `apt.nport.link`**, so a package installed
  by double-click updates with the system; it ships the repository's public key and writes the same
  `nport.list` the install page writes, and only when no source already names the repository, because
  two `signed-by` values for one source make apt refuse to read any source. The postrm removes the line
  only if the package wrote it.
- **The CLI's `.deb` gets the same scripts, and the repository leaves with the last NPort package**
  (amended 2026-12-08, after 3.0.0). 3.0.0 kept the key inside `nport-desktop`, so removing the app
  took the key and the line with it, and a CLI installed from that repository stopped updating. Both
  packages now run `scripts/release/deb/`: postinst copies the key to `/etc/apt/keyrings`, which no
  package owns, and moves a line 3.0.0 wrote over to it; postrm removes line and key only when neither
  `nport` nor `nport-desktop` is still installed. A CLI `.deb` installed by hand now adds the
  repository too, which its `apt upgrade` hint always assumed.
- **An app under `/usr` is apt's to update.** The updater still checks and verifies, then says a newer
  version exists and how to install it, and downloads nothing. Decided from the path, not a build
  flag, so one binary serves the tarball and the package.
- **The apt repository holds both packages.** `apt-repo.yml` syncs the bucket's pool down and indexes
  all of it; indexing one release alone dropped the package that did not just release. The desktop
  release starts it, since the signing key is in HCP and only CI reads it. It refuses a signing key
  other than the one `nport-desktop` ships.
- **`latest.json` gains `installer` per target**, which the site's download button prefers. It is not
  signed: installed apps never read it, and `Manifest` ignores fields it does not know, which a test
  now pins, so an older app keeps updating.
- **Every installer is exercised on CI as a user meets it** (`desktop-build.yml`): Windows installs,
  upgrades over a running copy and uninstalls with checks on each promise; the `.deb` is installed and
  launched on Ubuntu 22.04 and latest, Debian stable, and the tarball on Fedora; its repository handling
  is run in the five orders people install things; the DMG's contents and signature are checked.

**Consequences.**

- **`apt.nport.link` must serve before the first production `.deb` is published.** Otherwise every
  machine that installs it gets an error on each `apt update`. It is in the production checklist.
- Rotating the apt key now means shipping a CLI and a desktop release with the new public key first.
- A machine that keeps `nport-desktop` 3.0.0 without upgrading still has 3.0.0's postrm, which removes
  the line whatever else is installed. Any later desktop release replaces it; the CLI still announces
  its own updates meanwhile.
- Windows' Apps & features shows the version that was installed, not the one the app updated itself
  to. The uninstaller is unaffected.
- The DMG's background is English. The Windows wizard's Vietnamese is a community translation we
  carry; an Inno Setup upgrade that adds messages leaves those few in English until it is updated.
- `hdiutil create`, which dmgbuild calls, is deprecated on macOS 27 and still works; `diskutil image
  create from` is the replacement when it stops.

**Rejected.** *A zip on Windows plus the app installing itself on first run*: a hand-written `.lnk`
over COM and an uninstall registry entry, which is an installer with fewer tests. *MSI (WiX)*: an
admin install into Program Files by default, which breaks the updater, in far more XML. *NSIS*: the
same result as Inno Setup in a harder script. *AppImage*: no menu entry without a helper the user
installs. *Snap*: Ubuntu-only in practice. *Flatpak / Flathub*: worth doing for distributions without
apt, but a sandbox, a review and an updater that must stay off; later, by its own ADR.

## ADR-0114 — An operator leaves one line for the people using their server

**Date** 2026-12-08 · **Status** Accepted · **Decided by the project owner** · **Amends** ADR-0104

**Context.** Every server in the list is someone's own domain and Cloudflare account, lent to
strangers for nothing. Its operator had no way to say anything to the people using it: a greeting,
a thank-you, an ad for whatever pays for the domain.

**Decision.** `message` in `operator.toml` (`NODE_MESSAGE` on the node) is one line of plain text,
at most 140 UTF-16 units, with no control characters and no bidi overrides
(`MAX_NODE_MESSAGE_LENGTH` and `NODE_MESSAGE_PATTERN` in `packages/contract`). The node publishes it
on `GET /v1/meta` and in its registration, and the directory lists it, all optional. The desktop app
shows it in quotes under the tunnel's URL and on the node's row; the CLI prints it under the URL.

- **The node cleans it before sending** (`cleanNodeMessage`): a message the registry refused would be
  a registration refused, and a typo in a greeting must not unlist a server.
- **`crates/core` cleans it again** (`operator_message`), because `/v1/meta` comes from the node with
  no registry in between, and a hostile one could put an escape sequence in a user's terminal.
- **Not moderated, and never a link.** It is shown as text and never opened, like the abuse contact.
  An operator who uses it for something vile is reported through that contact and delisted, the same
  as one whose tunnels are.

**Consequences.** A stranger's words now appear in NPort's own UI, attributed by the quotes and by
sitting beside their domain. Older nodes send nothing and older clients ignore the field.

## ADR-0115 — Staging is also a node in production's directory

**Date** 2026-12-08 · **Status** Accepted · **Decided by the project owner**

**Context.** The owner wanted `nport.online` serving production users as a second node, and staging
kept for testing. Two deployments cannot share the staging account: each node's reconciliation reaps
every `nport-*` tunnel in its account that it holds no lease for (`apps/node/src/reconcile.ts`), so a
second node there would delete staging's tunnels and staging would delete its. A zone also belongs to
one account, so a separate account would have meant a new domain for one of the two.

**Decision.** The staging node registers with its own directory and **also** with production's.
`EXTRA_REGISTRY_URLS` on the node is a comma-separated list, at most three, joined after
`REGISTRY_URL` and only when it is set; each gets its own challenge and solve, and one directory being
down costs only that listing. Staging sets `https://gw.nport.link`; production and operators set
nothing. One node, one account, one zone: nothing reaps anything it should not, and the
`_nport-node` TXT record already proves the id both directories check, since the id is derived from
the domain.

**Consequences.**

- **Real users can land on `nport.online`, which runs whatever staging runs**: every Release deploys
  test and candidate builds there first, and staging's limits (60 creates an hour, a one-hour
  tunnel) are what they get. This reverses the comment that said staging registers with production
  "never", for exactly that reason; the owner chose it.
- **Production's client floor will refuse it.** A node identifies itself to a directory as
  `nport/<its own MIN_CLIENT_VERSION>`, and staging's is `0.0.0` so that pre-release clients work.
  When production's floor goes to `3.0.0` at the launch, staging's registration there is refused as
  `CLIENT_TOO_OLD` and `nport.online` drops out of the list about ten minutes later. Deciding how a
  node is gated (by its own floor, its build, or not at all) is open, and `docs/DEPLOYMENT.md` step 8
  carries it.
- Wiping staging now wipes a production node's tunnels too.

**Rejected.** *A second node in the staging account*: the two reap each other. *A new account with
`nport.online` moved into it*: staging would need a new domain and every place that names
`nport.online`. *Taking turns*: every Release deploys staging, so the node would be overwritten.

## ADR-0116 — Two NPort servers can share a Cloudflare account

**Date** 2026-12-08 · **Status** Accepted · **Decided by the project owner** · **Supersedes**
ADR-0115 once `node.nport.online` serves

**Context.** ADR-0115 made staging a production node, so every staging deploy reached real users.
The owner wanted to keep staging for work and add a node running released code on the same zone,
`node.nport.online`, for the capacity. Two servers in one account collided three ways: the same
Worker names; one rate-limit namespace; and each node's reconciliation reaping every `nport-*` tunnel
it holds no lease for, which is the other node's.

**Decision.** `instance` in `operator.toml`, letters and digits, for a second server only. It
suffixes the three Workers (`nport-node-<instance>` and so on, with the gateway's binding and the
updater's script names following), gives the gateway its own rate-limit namespace, and sets the
node's new `TUNNEL_PREFIX` to `nport<instance>-`. The node names its tunnels with that prefix and
reconciles only tunnels carrying it (`CloudflareClient.tunnelName`, `subdomainOfTunnel`); unset, it
is `nport-` as before. No prefix starts another, because an instance has no `-` in it. A prefix that
is not lowercase, letter first, ending in one `-` makes the node refuse to serve or reconcile
(`missingBindings`): an empty one would make every tunnel in the account look like its own.

DNS needs nothing: a node deletes only a record that points at its own tunnel, and refuses a name
that already has one, so two nodes on one zone cannot take each other's names.

**Consequences.**

- `node.nport.online` is deployed with `pnpm operator`, `instance = "node"`, `gateway = "node"`, and
  its updater follows `node-stable` like any operator's. **It must not run a release older than
  this change**: one would name its tunnels `nport-`, and staging would reap them. So a node release
  carrying it goes out before the deploy.
- Then staging stops joining production's directory (`EXTRA_REGISTRY_URLS` empty), and ADR-0115's
  consequence for real users ends.
- Both nodes count against the zone's one record allowance, and each reports the whole of it as its
  own capacity, so the directory's total overstates the zone. A full zone is still answered with
  `CAPACITY_EXHAUSTED`.
- Each server is another cron or two in the account; Workers Free allows five.

**Rejected.** *A separate Cloudflare account for the second node*: a zone belongs to one account, so
it would need its own domain. *No cron on one of the two*, as the canary does: the other's sweep
still reaps it, and orphans then pile up on the side without one.

## ADR-0117 — The registry refuses a node id that is not its domain's hash; `--node` takes the domain too

**Date** 2026-12-08 · **Status** Accepted · **Decided by the project owner**

**Context.** ADR-0096 made every node *send* `nodeIdFor(domain)`, but the registry never checked it:
any id that passed `isValidNodeId` was accepted, with a TXT record `nport-node=<id>` on whatever
domain came with it. A listing is deleted after `NODE_DELIST_AFTER_SECONDS` of silence and its id is
free again, so a hand-written registration could take a departed node's id on another domain. Clients
pin by id (`--node`, `node` in `config.toml`, the desktop's preferred server), and every client that
had pinned it would follow the id to the new domain without being told. What users see as a server's
name is its domain; the id was the one thing that could quietly move.

**Decision.** `POST /v1/nodes` refuses `id !== nodeIdFor(domain)` as `REGISTRATION_REFUSED` /
`invalid-node-id`, before the proof of work and the resolver, so a mismatch costs no subrequest. A
pin now names a domain in all but spelling, so `--node` (and `node` in `config.toml`) accepts the
domain as well as the id: `--node nport.online` and `--node c6075c87` pick the same server.

**Consequences.**

- `id-taken` is reachable only when two domains share a 32-bit id. Finding one is a brute force of
  about four billion names followed by buying the result, which is accepted rather than lengthening
  the id and breaking every pin.
- A domain that lapses and is bought by someone else yields the same id. It is not a takeover: the
  TXT record stops resolving long before a domain can change hands, the listing is down after
  `NODE_DOWN_AFTER_SECONDS` and gone after `NODE_DELIST_AFTER_SECONDS`, a pinned client gets an
  error meanwhile rather than another server, and the new owner has to deploy and register
  like any new node (ADR-0076). Pinning a domain trusts whoever owns it, as a URL does.
- Both listed nodes already send their derived ids (`a0635adf`, `c6075c87`), so no listing changes.

**Rejected.** *Binding a listing to a key the node holds*, so a domain's next owner cannot inherit it:
the scenario it guards needs the domain to change hands while still listed, which expiry rules out.
*A distinct rejection reason*: an operator never picks the id, so only a hand-written request sees it.

## ADR-0118 — Windows builds carry the C runtime inside the exe

**Status:** Accepted · requested by the project owner · 2026-12-08

**Context.** Rust's MSVC targets link the C runtime dynamically by default, so `nport.exe` and
`nport-desktop.exe` 3.0.0 import `VCRUNTIME140.dll`. Windows does not ship it; the Visual C++
Redistributable does. A machine without it cannot start either program, with a system error before
any of our code runs. winget's validation, which runs on a clean machine, flagged the CLI's 3.0.0
submission with `Validation-Executable-Error`. Every CI runner has the Redistributable, so no test saw it.

**Decision.** `.cargo/config.toml` builds every `windows-msvc` target with `+crt-static`. Both exes
then import only DLLs Windows 10 and 11 ship, the UCRT's `api-ms-win-crt-*` included.
`scripts/release/windows-runtime.mjs` reads an exe's import table and fails on `VCRUNTIME*` or
`MSVCP*`; it runs on every PR (`ci.yml`, Windows) and on every release build of both apps.

**Consequences.** The exes grow by a few hundred kilobytes. Nothing to install alongside them, so the
installer, the zip, winget and the self-updater all keep shipping one file.

**Rejected.** *Bundling the Redistributable in the installer*: the zip, winget's portable install and
the updater's swap of one exe would still be missing it. *Documenting it as a prerequisite*: the error
names a DLL, not NPort, and a user who meets it has no reason to read our docs first.


## ADR-0119 — On macOS, the desktop app leaves the Dock while it sits in the menu bar

**Status:** Accepted · requested by the project owner · 2026-12-09 · amends ADR-0090

**Context.** ADR-0090's close hides the window, but on macOS the Dock icon stays, so a closed app
still looks open in two places. The owner wants only the menu bar icon, with the window back from
that icon or from launching the app in Applications.

**Decision.** `apps/desktop/src/dock.rs`. Closing to the menu bar sets `NSApplication`'s activation
policy to Accessory and hides the app, which takes it out of the Dock and Cmd-Tab. "Open NPort" sets
it back to Regular and activates it. A launch from Finder or Spotlight only activates the running
app, and a windowless winit app is told nothing, so while hidden the app checks `isActive` twice a
second and opens the window when it turns true. A menu bar click does not activate the app, so it
does not trip this. `objc2` and `objc2-app-kit` become direct dependencies on macOS. Both were
already linked through winit, arboard and tray-icon, and these calls are safe in them.

**Consequences.** Windows and Linux are unchanged: a hidden window there already leaves the taskbar.
A wake every 500 ms while hidden, about 0.1% CPU measured.

**Amended 2026-12-10: one copy at a time.** A copy hidden this way is easy to forget, and `open` only
hands a launch to the running app when it is the same bundle on disk. A second copy elsewhere, or a
reinstall over the running one, started another process each time: four Dock icons were seen on
one machine. At startup the app now looks for a running app with its bundle id, activates it (which
opens its window by the check above) and exits. The check runs in eframe's creator, because macOS
lets an app pass activation on only once it has finished launching. The updater's relaunch passes
`--relaunched` to skip it, since the old version is still closing then.

The same day's testing found the check above re-opening the window at once: the app is still active
from the click that closed it. It now ignores activation until the app has been seen inactive, and
counts "no longer hidden" as well as "active", since an activation can be over before the next look.

**Rejected.** *An `NSApplicationDelegate` for `applicationShouldHandleReopen:`*: the event without
polling, but `define_class!` is `unsafe`, and winit leaves the delegate slot to the app only by
convention.

## ADR-0120 — State in R2, credentials in Infisical, CI signs in with OIDC

**Status:** Accepted · decided by the project owner · 2026-12-15 · supersedes ADR-0042, ADR-0091 and ADR-0099

**Context.** HCP Terraform went down on 2026-12-10 and stayed down for days ("Major System
Outage"). It held the Terraform state, ran the plans, and was the only place CI read credentials
from, so nothing that needed one could run: no staging or production deploy, no `node:release`, and
3.0.4's Homebrew, npm and apt were published by hand from the owner's Mac. The state also held the
Workers' three HMAC keys, which existed nowhere else, so it could not be moved while HCP was down.

**Decision.** Three changes, made together.

- **State in R2.** Each environment's state is `terraform.tfstate` in a `nport-tfstate` bucket in
  its own Cloudflare account, behind an R2 token scoped to that bucket, with S3-native locking
  (`use_lockfile`). The bucket is made once by hand: the bootstrap step ADR-0042 avoided, accepted
  now as one step per account. Terraform runs on the runner with every input as `TF_VAR_*`.
- **Credentials in Infisical** (project `nport-link` in the owner's own Infisical org,
  environments `staging` and `prod`), replacing HCP's workspace variables and `credentials.tf`'s
  output.
- **CI signs in with GitHub OIDC.** One machine identity trusts only this repository's tokens, and
  only for named subjects: jobs in the `staging` or `production` GitHub Environment, `cli-v*` tag
  runs and runs on `main`. It reads both environments, because Infisical's free plan has no
  per-environment roles; that is the reach `TF_API_TOKEN` had, and one project was the owner's
  choice over a project per environment. `scripts/ci/secrets.sh` replaces `hcp-secrets.sh` with the same step-output contract.
  The repository has no GitHub secret left: `TF_API_TOKEN` is deleted, and `verify-docs` now treats
  `id-token: write` the way it treated a secret, so no workflow with it may run on `pull_request`.

The HMAC keys (`NODE_POW_SECRET`, `REGISTRY_POW_SECRET`, `IP_HASH_SECRET`) are Infisical secrets
instead of `random_password` resources, and were generated anew because the old ones could not be
read. Each deploy job reads its Worker's keys itself (`scripts/ci/worker-secrets.mjs`), so the
encrypted artifact that carried them between jobs is gone. `infra/terraform/adopt.sh` imports
anything that exists in Cloudflare and is missing from the state, and the deploy runs it before every
apply, so a lost state heals on the next deploy instead of failing on "already exists".

**Consequences.** A Cloudflare outage now stops deploys and releases. It already stopped everything
they deploy to, so the set of things that can stop a release got smaller. An Infisical outage stops
them too; every value has a copy in `NportSecret` on the owner's Mac, which is how 3.0.4 went out.
Rotating the HMAC keys once reset per-source counters and failed any proof-of-work challenge in
flight at that moment, five days before launch. There is no run history or plan UI any more: the
Actions log is the record.

## ADR-0121 — The site's demo shows the real servers, through a cached `/api/nodes`

**Status:** Accepted · requested by the project owner · 2026-12-16 · refines ADR-0084

**Context.** The demo on the home page (ADR-0084) ran entirely on fixtures: three made-up servers and
a made-up capacity meter. The owner asked for it to show the real network, every server in the
directory, the way the app does. The directory is public (`GET /v1/nodes` on the gateway), but the
gateway sends no CORS header and rate-limits each source to 60 requests a minute, so a page cannot
read it directly and should not read it once per visitor.

**Decision.** The site gets one runtime route, `GET /api/nodes`. It fetches production's directory,
validates it against the contract's schema, and keeps it in the Workers cache for 60 seconds, the
gateway's own `max-age`. Any failure answers 502 and is not cached. The staging site reads
production's directory too: staging has no public servers worth showing.

In the wasm build, `Demo` takes the result through a `Live` handle: the real servers replace the
sample ones and the meter shows the real totals. Each server's round trip is timed from the
visitor's browser with a `no-cors` request to its `/v1/health`, which is exempt from the rate limit,
so the fastest server is picked the same way the app picks it. A tunnel started in the demo gets
that server's domain. Tunnels, traffic, the inspector and history stay invented: a browser cannot
run a connector, and other people's tunnels are not ours to show. If `/api/nodes` fails, the sample
servers stay.

**Consequences.** `apps/web` is no longer only static pages plus the download redirect, and its
CLAUDE.md says so. The gateway still sends no CORS header. One request a minute per Cloudflare data
centre reaches the gateway, whatever the traffic.
