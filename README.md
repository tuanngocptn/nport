# NPort

> Free ngrok alternative — tunnel localhost to the internet via Cloudflare's edge

[![NPM](https://img.shields.io/npm/v/nport?color=red&logo=npm)](https://www.npmjs.com/package/nport)
[![Website](https://img.shields.io/website?url=https%3A%2F%2Fnport.link&up_message=nport.link&up_color=blue)](https://nport.link)
[![License](https://img.shields.io/badge/license-Apache--2.0%20%2B%20Commons%20Clause-lightgrey.svg)](LICENSE)

```bash
npm i -g nport
nport 3000 -s myapp     # → https://myapp.nport.link
```

No account. No config. No paywall.

---

## ⚠️ This branch is v3: backend, CLI, desktop app and site

This branch holds the **backend** (TypeScript on Cloudflare Workers), the **CLI** (Rust), the **desktop app** (Rust, egui, being ported, see `docs/DESKTOP_PORT.md`) and the **site** at nport.link (`apps/web`, Next.js App Router source built by vinext). v3 is deployed to staging (`api.nport.online`) and is not released yet.

**For the working version, use v2 on the `main-v2` branch**, which is what `npm i -g nport` installs today.

| | v2 (`main-v2`, shipping) | v3 (this branch) |
| --- | --- | --- |
| CLI | Node + TypeScript, wraps the `cloudflared` binary | native Rust, single binary |
| Data plane | downloads and supervises `cloudflared` | native Rust connector implementation |
| Backend | one Cloudflare Worker | three Workers (gateway, node, registry) on Hono + Durable Objects, joined by service bindings |
| Desktop app | — | native Rust (egui), being ported, not released |
| Website | — | `apps/web`: vinext on Workers, prerendered |

Progress and phases: [`docs/ROADMAP.md`](docs/ROADMAP.md). The v3 CLI will still install with `npm i -g nport`, and additionally via Cargo, Homebrew, Scoop, and GitHub Releases.

## What NPort does

Exposes a local port at a public HTTPS URL, routed over Cloudflare's global network. Useful for sharing work in progress, receiving webhooks from GitHub or Stripe, testing on real mobile devices, and demoing to clients without deploying.

Tunnel traffic goes from Cloudflare's edge to your machine. The control plane creates and cleans up tunnels; it is not in the path of a request.

**NPort is for development and demos, not production.** Your URL is served by the Cloudflare account that provisioned it, which from 3.x may be run by someone other than us ([ADR-0031](docs/DECISIONS.md)). Whoever operates it can see and modify traffic through that URL, the same as any hosting provider you do not control. Do not put credentials, personal data, or anything you would mind a stranger reading through a tunnel.

## How the backend runs

Three Workers, one public door ([ADR-0049](docs/DECISIONS.md)):

| Worker | Path | What it does |
| --- | --- | --- |
| `nport-gateway` | `apps/gateway` | the only one with a hostname (`api.nport.link`). Rate limit, client gate, caller identity, then dispatch: `/v1/nodes*` → registry, the rest of `/v1/*` → node |
| `nport-node` | `apps/node` | creates and cleans up tunnels. Holds the Cloudflare credentials. No route |
| `nport-registry` | `apps/registry` | the directory of nodes. No credentials, no route |

**Locally it is one app on one port.** `pnpm dev` starts all three in a single `wrangler dev` on `:8787`, and the service bindings resolve inside that process ([ADR-0083](docs/DECISIONS.md)).

**In production they are three separate Workers.** The deploy workflow pushes the node and the registry first, then the gateway, whose service bindings call them directly with no public hop in between ([CI](docs/CI.md), [DEPLOYMENT](docs/DEPLOYMENT.md)).

## Documentation

User documentation lives at [nport.link](https://nport.link). This repository's `docs/` is for contributors:

| | |
| --- | --- |
| [ARCHITECTURE](docs/ARCHITECTURE.md) | components, request paths, state, failure modes |
| [PROTOCOL](docs/PROTOCOL.md) | the connector wire specification |
| [API](docs/API.md) · [ERRORS](docs/ERRORS.md) | control-plane contract and error registry |
| [DECISIONS](docs/DECISIONS.md) | why it is built this way |
| [ROADMAP](docs/ROADMAP.md) · [FEATURES](docs/FEATURES.md) | phases and gates; the feature inventory they schedule |
| [CONTRIBUTING](docs/CONTRIBUTING.md) · [TESTING](docs/TESTING.md) | prerequisites, **running the whole stack locally**, and how to help |
| [CI](docs/CI.md) · [DEPLOYMENT](docs/DEPLOYMENT.md) | workflows, runners, and how staging and production are deployed |
| [DESKTOP_PORT](docs/DESKTOP_PORT.md) · [DESKTOP_SPEC](docs/DESKTOP_SPEC.md) | the egui desktop app: port tracker and behaviour spec |
| [SELF_HOSTING](docs/SELF_HOSTING.md) | run your own control plane on your own domain |
| [OPERATIONS](docs/OPERATIONS.md) · [RELEASE](docs/RELEASE.md) | running and shipping it |

## Development

Node 24 and [rustup](https://rustup.rs) — full prerequisites and dev loop in [CONTRIBUTING](docs/CONTRIBUTING.md).

```bash
corepack enable && pnpm install    # dependencies and the git hooks
pnpm dev                           # gateway + node + registry, one process on :8787
pnpm dev:cli                       # second terminal: tunnel localhost:3000 through the local gateway
```

**No Cloudflare account is needed to run the stack.** `pnpm dev` provisions against an in-memory
Cloudflare, so everything up to the edge works offline — what that covers and where it stops is in
[CONTRIBUTING](docs/CONTRIBUTING.md#dev-loop).

| Command | What it does |
| --- | --- |
| `pnpm dev` | **the whole backend in one `wrangler dev`**: gateway, node and registry on :8787 |
| `pnpm dev:cli` | tunnel localhost:3000 through the local gateway |
| `pnpm staging:cli` | the same, through deployed staging: a real tunnel on a real Cloudflare account |
| `pnpm dev:web` · `pnpm test:e2e` | the site on :3000 · Playwright against its built Worker |
| `cargo run -p nport-desktop` | the desktop app |
| `pnpm lint` · `pnpm lint:fix` · `pnpm format` | Biome: check, fix, format only |
| `pnpm typecheck` | `tsc` in every package (Biome and Vitest do not type-check) |
| `pnpm test` | Vitest, including the Workers' real-`workerd` tests |
| `pnpm smoke` | the local stack end to end with the real `nport` binary |
| `pnpm deploy:check` | refuses a deploy whose Wrangler environments or service bindings have drifted |
| `pnpm codegen` · `cargo xtask codegen` | regenerate everything generated; must leave the tree clean |
| `cargo run -p nport -- 3000 -s test` | the CLI |
| `cargo test` | all Rust, hermetic; add `-- --ignored` for the live-edge tests |
| `cargo clippy --all-targets -- -D warnings` · `cargo fmt` | Rust lint as CI runs it · formatting |
| `cargo deny check all` | licence allowlist and RUSTSEC advisories |
| `cargo xtask fixtures` | capture golden protocol byte fixtures |
| `cargo xtask verify-docs` | check repo-map paths, error codes, and markdown links |
| `cargo xtask npm-packages` | generate the nine npm manifests from the Cargo version |

`pnpm install` installs the git hooks, so committing runs Biome and `cargo fmt` on what you staged and checks the commit subject. Full script list: root [`package.json`](package.json).

## A note on the native connector

v3 implements Cloudflare's tunnel connector protocol directly in Rust rather than shipping the `cloudflared` binary. That is what makes NPort a single static binary with no runtime dependency, no download at install time, and a traffic inspector that comes almost for free.

Two things contributors should know up front:

- **`cloudflared` is Apache-2.0**, which permits reimplementation and reuse of its Cap'n Proto schema with attribution. The *edge service*, however, is governed by [Cloudflare's terms](https://www.cloudflare.com/terms/), and that licence does not by itself authorize connecting a non-Cloudflare client to Cloudflare's network. This is a knowingly accepted risk, recorded in [ADR-0002](docs/DECISIONS.md).
- **The protocol is undocumented and can change without notice.** If it does, every installed client breaks at once. Mitigations — a 6-hourly canary, an HTTP/2 fallback transport, and a `cloudflared` escape hatch — are in [ADR-0017](docs/DECISIONS.md).

If either is a dealbreaker for your use case, v2 (`main-v2`, the version on npm today) will keep working for the foreseeable future.

## Built with

[Cloudflare](https://www.cloudflare.com) (Tunnels, DNS, Workers, Durable Objects) · [Rust](https://www.rust-lang.org) · [Hono](https://hono.dev) · [quinn](https://github.com/quinn-rs/quinn) · [Cap'n Proto](https://capnproto.org)

Prior art and reference: [`cloudflare/cloudflared`](https://github.com/cloudflare/cloudflared), Apache-2.0.

## Security

Please do not open public issues for vulnerabilities — see [SECURITY.md](.github/SECURITY.md).

## License

© [Nick Pham](https://github.com/tuanngocptn). Apache License 2.0 with the Commons Clause — use, change and run it freely, but do not sell it or a service built on it. Source-available — see [LICENSE](LICENSE). · Made with ❤️ in Vietnam

If NPort is useful to you, a ⭐ helps, and [a coffee](https://www.buymeacoffee.com/tuanngocptn) is always welcome.
