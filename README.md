<p align="right">
  <b>English</b> · <a href="README.vi.md">Tiếng Việt</a>
</p>

<p align="center">
  <a href="https://nport.link">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="apps/web/public/nport-logo-dark.png">
      <img src="apps/web/public/nport-logo-light.png" alt="NPort logo" width="96" height="96">
    </picture>
  </a>
</p>

<h1 align="center">NPort</h1>

<p align="center">
  Put localhost online. Download the app, pick a port, get a link.<br>
  A public HTTPS URL for your local port, served from Cloudflare's network. No account needed.
</p>

<p align="center">
  <a href="https://www.npmjs.com/package/nport"><img src="https://img.shields.io/npm/v/nport?color=cb3837&logo=npm" alt="npm version"></a>
  <a href="https://github.com/tuanngocptn/nport/actions/workflows/ci.yml"><img src="https://github.com/tuanngocptn/nport/actions/workflows/ci.yml/badge.svg?branch=main" alt="CI"></a>
  <a href="https://github.com/tuanngocptn/nport/stargazers"><img src="https://img.shields.io/github/stars/tuanngocptn/nport?style=flat&logo=github" alt="GitHub stars"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-Apache--2.0%20%2B%20Commons%20Clause-lightgrey" alt="License"></a>
</p>

<p align="center">
  <a href="https://nport.link">Website</a> ·
  <a href="#download">Download</a> ·
  <a href="#usage">Usage</a> ·
  <a href="apps/web/src/content/docs">Docs</a> ·
  <a href="#contributing">Contributing</a>
</p>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset=".github/assets/app-dark.png">
    <img src=".github/assets/app-light.png" alt="The NPort desktop app showing two live tunnels" width="860">
  </picture>
</p>

## Download

The desktop app is the easiest way to use NPort. It updates itself.

| Platform | Download |
| --- | --- |
| macOS | [Apple silicon](https://nport.link/download/macos-aarch64) · [Intel](https://nport.link/download/macos-x86_64) |
| Windows | [x64](https://nport.link/download/windows-x86_64) · [ARM](https://nport.link/download/windows-aarch64) |
| Debian, Ubuntu | [x64](https://nport.link/download/linux-x86_64) · [ARM](https://nport.link/download/linux-aarch64) |

Or press the button on [nport.link](https://nport.link), which picks your platform for you. Every
release is also on [GitHub Releases](https://github.com/tuanngocptn/nport/releases) with checksums
and build attestations. Installing, updating and removing are in the
[install guide](apps/web/src/content/docs/install.mdx).

## Why NPort

- **No signup.** No account, no API key, no dashboard. Install it and run it.
- **Your own subdomain.** Pick `myapp.nport.link`, or get a random one.
- **HTTPS by default.** TLS ends at Cloudflare's edge. WebSocket and Server-Sent Events work.
- **Three tunnels at once.** Your app, a webhook receiver and a preview, side by side.
- **See every request.** The app shows each request and response as it arrives.
- **Native and small.** Written in Rust. Nothing to download at runtime, no `cloudflared` to install.
- **macOS, Windows and Linux**, on Apple silicon, Intel and ARM. There is a CLI too.
- **Works with AI assistants.** `nport --mcp` lets Claude, Cursor or any MCP client open a tunnel for you.
- **Run your own server.** Deploy the backend to your own Cloudflare account and domain.

Good for sharing work in progress, receiving webhooks from Stripe or GitHub, testing on a real phone,
and showing a client something without deploying it.

## Usage

Open NPort, type the port your app runs on, give it a name if you want one, and start. You get
`https://<name>.nport.link` to share. Each tunnel has a lifetime set by the server, and the app
shows the time left.

Watch every request as it arrives, and reopen yesterday's tunnel from history. When the window is
closed, NPort stays in the menu bar.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset=".github/assets/inspector-dark.png">
    <img src=".github/assets/inspector-light.png" alt="The request inspector in the NPort desktop app" width="860">
  </picture>
</p>

### The CLI

For terminals, scripts and CI.

| Platform | Command |
| --- | --- |
| Any, with Node.js | `npm install -g nport` |
| macOS, Linux | `brew install tuanngocptn/tap/nport` |
| Windows | `winget install Tuanngocptn.NPort` |
| Debian, Ubuntu | apt repository, see the [install guide](apps/web/src/content/docs/install.mdx#linux) |

```bash
nport 3000                    # random subdomain
nport 3000 -s myapp           # https://myapp.nport.link
nport 8080 --host 192.168.1.20  # forward to another machine on your network
nport --update                # update a binary you installed by hand
```

Every flag is in the [CLI reference](apps/web/src/content/docs/cli.mdx).

### From an AI assistant

In Claude Code:

```
/plugin install nport --marketplace tuanngocptn/nport
```

Any other MCP client takes this entry, with the CLI installed:

```json
{ "mcpServers": { "nport": { "command": "nport", "args": ["--mcp"] } } }
```

Then ask for it in plain words: *"share my dev server on port 3000"*. More in the
[MCP guide](apps/web/src/content/docs/mcp.mdx).

## How it works

```mermaid
flowchart LR
    V(["Visitor"]) -->|https://myapp.nport.link| E["Cloudflare edge"]
    E -->|tunnel| C["nport on your machine"]
    C --> L(["localhost:3000"])
    C -.->|create and clean up| A["NPort API<br/>(Cloudflare Workers)"]
```

The `nport` binary speaks Cloudflare's tunnel protocol directly. Requests go from Cloudflare's edge
straight to your machine. The NPort API only creates the tunnel and its DNS record, and removes them
when you stop. It never sees your traffic.

## Before you use it

- **For development and demos, not production.** A tunnel is served by the Cloudflare account that
  created it, and anyone running that account could read the traffic, like any host you do not
  control. Do not send passwords or personal data through a tunnel.
- **The tunnel protocol is Cloudflare's, and it is undocumented.** NPort implements it in Rust
  instead of shipping `cloudflared`. If Cloudflare changes it, clients can break until we ship a fix.
  Background and the risks we accepted are in
  [DECISIONS](docs/DECISIONS.md) (ADR-0002 and ADR-0017).

## The website

[nport.link](https://nport.link) has the download button, the user docs and one page for every
error code the CLI can show. Its source is in [`apps/web`](apps/web).

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset=".github/assets/site-dark.png">
    <img src=".github/assets/site-light.png" alt="The nport.link home page" width="860">
  </picture>
</p>

## Repository

| Path | What it is | Built with |
| --- | --- | --- |
| [`apps/cli`](apps/cli), [`crates/cli`](crates/cli) | the `nport` command | Rust |
| [`apps/desktop`](apps/desktop), [`crates/ui`](crates/ui) | the desktop app | Rust, egui |
| [`crates/core`](crates/core), [`crates/protocol`](crates/protocol) | tunnel lifecycle and the connector protocol | Rust, quinn, Cap'n Proto |
| [`apps/gateway`](apps/gateway) | the public API: rate limits, then routing | TypeScript, Hono, Workers |
| [`apps/node`](apps/node) | creates and cleans up tunnels | Workers, Durable Objects |
| [`apps/registry`](apps/registry) | the list of servers a client can use | Workers |
| [`apps/web`](apps/web) | nport.link | vinext on Workers |
| [`packages/contract`](packages/contract) | the API contract and error codes | zod, OpenAPI |

## Contributing

You need Node 24 and [rustup](https://rustup.rs). No Cloudflare account is needed: `pnpm dev` runs
against an in-memory Cloudflare.

```bash
corepack enable && pnpm install   # dependencies and git hooks
pnpm dev                          # the whole backend on :8787
pnpm dev:cli                      # second terminal: tunnel localhost:3000 through it
cargo run -p nport-desktop        # the desktop app
```

Before a pull request:

```bash
pnpm lint && pnpm typecheck && pnpm test
cargo clippy --all-targets -- -D warnings && cargo test
```

Start with [CONTRIBUTING](docs/CONTRIBUTING.md). The rest of [`docs/`](docs) is for contributors:

| | |
| --- | --- |
| [ARCHITECTURE](docs/ARCHITECTURE.md) | components, request paths, state, failure modes |
| [PROTOCOL](docs/PROTOCOL.md) | the connector wire format |
| [API](docs/API.md) · [ERRORS](docs/ERRORS.md) | the API contract and the error registry |
| [DECISIONS](docs/DECISIONS.md) | why it is built this way |
| [ROADMAP](docs/ROADMAP.md) · [TASKS](docs/TASKS.md) | what is done and what is next |
| [TESTING](docs/TESTING.md) · [CI](docs/CI.md) | test tiers and workflows |
| [SELF_HOSTING](docs/SELF_HOSTING.md) · [DEPLOYMENT](docs/DEPLOYMENT.md) | running your own server |
| [OPERATIONS](docs/OPERATIONS.md) · [RELEASE](docs/RELEASE.md) | running and shipping it |

## Security

Please do not open a public issue for a vulnerability. See [SECURITY.md](.github/SECURITY.md).

## License

Apache License 2.0 with the Commons Clause. You can use, change and run NPort freely, but you cannot
sell it or a service built on it. See [LICENSE](LICENSE).

Built on [Cloudflare](https://www.cloudflare.com), [Rust](https://www.rust-lang.org),
[Hono](https://hono.dev), [quinn](https://github.com/quinn-rs/quinn) and
[Cap'n Proto](https://capnproto.org). The connector follows
[`cloudflare/cloudflared`](https://github.com/cloudflare/cloudflared) (Apache-2.0).

<p align="center">
  Made with ❤️ in Vietnam by <a href="https://github.com/tuanngocptn">Nick Pham</a>.<br>
  If NPort saves you time, a ⭐ helps, and
  <a href="https://www.buymeacoffee.com/tuanngocptn">a coffee</a> pays for the servers.
</p>
