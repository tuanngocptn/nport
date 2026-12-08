# CLAUDE.md

Guidance for Claude Code working in this repository. Read this file first; it tells you where everything else is.

## Project

NPort tunnels HTTP/HTTPS from localhost to a public `*.nport.link` URL over Cloudflare's edge. It is free and **account-free** — and **not open source** (ADR-0068) — no signup, no API keys, `nport 3000 -s myapp` and you have a URL. v3 is a from-scratch rewrite that replaces the bundled `cloudflared` binary with a native Rust implementation of Cloudflare's tunnel connector protocol.

**Status: staging is deployed and every Worker is live** (2026-08-18). **That real tunnels *serve traffic* is not currently verified by anything** — `deploy.yml`'s smoke job and `nightly-tunnel.yml` are both written and neither has ever passed; the smoke ran for the first time on 2026-08-18 and the tunnel answered 522 (defect 199). This line used to assert both as verified per deploy. Gate G2 is five of six: the gap is graceful Ctrl+C on Windows, where there is no `SIGINT` to send a child process. **Phase 5 (federation) is deployed to staging** — ADR-0049 reshaped its topology mid-phase to one hostname per deployment, a gateway dispatching over service bindings, and liveness inverted from registry-pull to node-push, and a real client has discovered a node through the directory and tunnelled through it. G5 is open on a **second** node, not on code. `docs/ROADMAP.md` § Backend first is the live list.

**Scope of this tree: the backend (TypeScript on Cloudflare Workers), the CLI (Rust), the desktop app (Rust, egui + eframe, no WebView), and the site (`apps/web`, Next.js App Router source built by vinext, ADR-0081).** It was snapshotted from nport-link `main` @ `ce13b61` without the frontend; the desktop app was ported back in pure Rust (`docs/DESKTOP_PORT.md`, `docs/DESKTOP_SPEC.md`) and the site was copied back and moved off Next + OpenNext. Where history mentions the Tauri app, it describes the old frontend; where it mentions OpenNext or `next build`, read vinext and `vite build`.

## The apps

| Path | Name | Runtime | Deploys to | Purpose |
| --- | --- | --- | --- | --- |
| `apps/gateway` | `@nport/gateway` | Hono on Workers | Worker `nport-gateway` → gw.nport.link | **The only public backend Worker.** Shared middleware, dispatch by path |
| `apps/node` | `@nport/node` | Hono on Workers | Worker `nport-node`, service binding `NODE` | A **node**: provisions tunnels. No route of its own |
| `apps/registry` | `@nport/registry` | Hono on Workers | Worker `nport-registry`, service binding `REGISTRY` | The node directory. No credentials, no route, fetches no node. Master deployments only |
| `apps/updater` | `@nport/updater` | Workers cron | Worker `nport-updater`, operators' accounts only | Installs each signed node release over the node and gateway. Never updates itself (ADR-0100) |
| `apps/web` | `@nport/web` | vinext (Next.js API on Vite) | Worker `nport-web` → nport.link | The site: marketing page, user docs, one page per error code |
| `apps/cli` + `crates/cli` | `nport`, `nport-cli` | native Rust binary | GitHub Releases, Homebrew tap, winget, apt (ADR-0086) | The CLI everyone uses: a thin binary over the CLI library, which links `crates/core` in-process (ADR-0087) |
| `apps/desktop` + `crates/ui` | `nport-desktop`, `nport-ui` | native Rust, egui + eframe | GitHub Releases (`desktop-v*`), apt; nport.link/download | The desktop app: a thin binary over the UI library, which links `crates/core` in-process |

## Invariants

Do not violate these without adding an ADR to `docs/DECISIONS.md` first.

1. **No accounts, no auth, no signup — ever.** No user database, no dashboard, no login. Abuse control happens without identity.
2. **No `cloudflared` binary is shipped or downloaded** by the default build. The connector is native Rust.
3. **The server is authoritative for all time limits and ownership.** Clients display; they never enforce.
4. **No secret ever ships in a client artifact** — no API keys, no analytics secrets, no tokens in argv.
5. **`crates/core` is headless.** No `println!`, no `eprintln!`, no `process::exit`, no TTY detection. It emits events; `apps/cli` renders them.
6. **Generated files are never hand-edited.** They carry a `@generated` banner and CI fails on drift.
7. **The public API contract lives only in `packages/contract`.** Routes, schemas, and error codes are defined there and generated outward.
8. **Never delete a Cloudflare DNS record you cannot prove you own** (see `docs/ARCHITECTURE.md` §7).

## Repo map

```
apps/gateway/      the public front door; the only routed Worker → apps/gateway/CLAUDE.md
apps/node/          a node: one Cloudflare account + zone   → apps/node/CLAUDE.md
apps/registry/     the node directory, no credentials      → apps/registry/CLAUDE.md
apps/updater/      installs node releases, operators only   → apps/updater/CLAUDE.md
apps/web/          the site, vinext on Workers             → apps/web/CLAUDE.md
apps/cli/ + crates/cli/  the `nport` binary over its library → crates/CLAUDE.md
crates/core/       TunnelManager, headless     → crates/CLAUDE.md
crates/protocol/   connector wire protocol     → crates/protocol/CLAUDE.md
crates/contract/   Rust API mirror; generated.rs generated, subdomain.rs hand-written
crates/xtask/      codegen, fixtures, verify-docs
packages/contract/ zod + OpenAPI + errors — API AUTHORITY
packages/worker-kit/ envelope, proof of work, source identity, forwarded headers · packages/tsconfig/ bases · packages/design-tokens/ the site's Tailwind theme
scripts/           repo-wide gates: `smoke`, `deploy:check`, `licence:check` → docs/TESTING.md · and three tools that are not gates, all defect 205: `measure-tunnel` (how often a tunnel serves), `probe-tunnel` (what a broken one does, request by request), `inspect-tunnel-config` (what ingress rule it got)
schema/            GENERATED: two OpenAPI docs, error registry, subdomain rules
infra/terraform/   staging + prod infrastructure → docs/DEPLOYMENT.md
docs/              contributor docs
```

Dependency direction is one-way: `protocol → core → cli`, and `contract → core`. A `core → cli` edge is the most likely architectural regression — don't introduce one.

## Commands

`pnpm dev` brings every backend Worker up and provisions offline against an in-memory Cloudflare — `docs/CONTRIBUTING.md` § Dev loop.

```bash
corepack enable && pnpm install    # bootstrap; also installs the git hooks
pnpm dev                           # gateway + node + registry in one wrangler process on :8787 (ADR-0083)
pnpm dev:cli                       # tunnel localhost:3000 through the local gateway
pnpm staging:cli                   # …through deployed staging instead — the only way to see a real tunnel in the Cloudflare dashboard
pnpm dev:web  pnpm test:e2e         # the site (not in `pnpm dev`: it would take :3000) · Playwright on its built Worker
cargo run -p nport -- 3000 -s test # run the CLI
cargo run -p nport-desktop          # run the desktop app · pnpm desktop:e2e · pnpm desktop:package:staging → target/package/
pnpm test          cargo test      # tests · pnpm lint  cargo clippy  # lint
pnpm codegen       cargo xtask codegen   # regenerate; must leave the tree clean
```

## Where to look

| If the task is… | Read, in this order |
| --- | --- |
| Running the whole thing locally | `docs/CONTRIBUTING.md` § Dev loop |
| Anything touching the connector wire format | `docs/PROTOCOL.md` → `crates/protocol/CLAUDE.md` |
| Add or change an API endpoint | `docs/API.md` → `packages/contract/` → `apps/node/CLAUDE.md` |
| The node directory, federation, or anything crossing between two Workers | ADR-0031 → ADR-0049 → ADR-0054 → `apps/gateway/CLAUDE.md` → `apps/registry/CLAUDE.md` |
| Add or change an error | `docs/ERRORS.md` → `packages/contract/src/errors.ts`, then regenerate |
| CLI flags, output, i18n | `crates/CLAUDE.md` → `crates/cli/src/`, binary in `apps/cli/src/main.rs` |
| Tunnel lifecycle logic | `docs/ARCHITECTURE.md` §3 → `crates/core/src/tunnel.rs` |
| Storage, leases, expiry, abuse | `docs/ARCHITECTURE.md` §4–§7 → `apps/node/src/do/` |
| Scaling past one account | ADR-0031 → ADR-0076 → `docs/ARCHITECTURE.md` §1. More nodes, not a second data plane (ADR-0077) |
| Why it is built this way, or what v2 got wrong | `docs/DECISIONS.md` (ADR-0001), `docs/ARCHITECTURE.md` §8 |
| Tests | `docs/TESTING.md` |
| **CI, runners, deploys from Actions** | `docs/CI.md` → ADR-0080. Runs in this repository, on GitHub-hosted runners |
| Releasing or publishing | `docs/RELEASE.md` · this repository is the public one, worked on directly: ADR-0080 |
| Production incident, secrets, DNS | `docs/OPERATIONS.md` |
| What to build next | `docs/TASKS.md` (the ordered queue) → `docs/ROADMAP.md` (why, and the defect log) |

## Documentation rules

1. **`CLAUDE.md` files are imperative and navigational** — commands, invariants, where to look. Root ≤130 lines, per-app ≤90.
2. **`docs/*.md` are descriptive and specificational** — how and why. Never restate a command that lives in a `package.json` or a `CLAUDE.md`.
3. **A fact appears exactly once.** If two files need it, one links to the other. If it must live in two places, generate it.
4. **`docs/` is contributor-only.** User-facing docs are MDX in `apps/web/src/content/docs`.
5. **Anything a human and a program must both agree on is generated** — error codes, API fields, the subdomain rules, and the CLI flag reference (`schema/cli.json`, from `Args::command()`), which three files *claimed* was generated for weeks before it was (defect 38).

## Conventions

@docs/conventions/typescript.md
@docs/conventions/rust.md

Commits are conventional: `type(scope): description` with types `feat|fix|docs|refactor|test|chore` and scopes `gateway|node|registry|updater|web|cli|core|protocol|contract|worker-kit|desktop|ci|docs`. The first three arrived with ADR-0049; `desktop` (both `apps/desktop` and `crates/ui`) with the Rust port. **`api`, `edge` and `relay` are not scopes** — retired names (the node before its rename; the relay, removed by ADR-0077) that appear in history and in no new commit. Branches are prefixed `feature/`, `fix/`, `docs/`, `refactor/`, `protocol/`.

Every user-visible failure carries a code from the registry in `packages/contract`. Never match on an error message string — that was v2's central design mistake (see ADR-0018).

## Definition of done

- `pnpm lint && pnpm typecheck && pnpm test && cargo clippy && cargo test` pass. **`typecheck` is not optional and was missing from this line** — Biome does not type-check and vitest does not either, so `tsc` errors reached `main` twice (defect 140)
- `pnpm codegen && cargo xtask codegen` leave the tree clean
- docs updated if you touched anything a doc's `applies_to:` globs cover
- an ADR added for any architecture or dependency decision
- commit message follows the convention above

## Prior implementation

**v2's source is not in this repository any more.** `main` is v3 and the only branch, so the old
`git show main:…` commands fail (verified 2026-08-14). Do not go looking for `server/src/index.ts`.

What survives is the part worth having: `docs/DECISIONS.md` records what v2 got wrong and what was
rejected because of it, and `docs/ARCHITECTURE.md` §8 has the R1–R11 defect list in prose. Treat
v2's choices as history rather than constraints, and read those rather than re-deriving them.
