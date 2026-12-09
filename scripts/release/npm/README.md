<p align="center">
  <a href="https://nport.link">
    <img src="https://raw.githubusercontent.com/tuanngocptn/nport/main/apps/web/public/nport-logo-light.png" alt="NPort logo" width="96" height="96">
  </a>
</p>

<h1 align="center">NPort</h1>

<p align="center">
  Put localhost online with one command.<br>
  A public HTTPS URL for your local port, served from Cloudflare's network. No account needed.
</p>

<p align="center">
  <a href="https://www.npmjs.com/package/nport"><img src="https://img.shields.io/npm/v/nport?color=cb3837&logo=npm" alt="npm version"></a>
  <a href="https://github.com/tuanngocptn/nport/actions/workflows/ci.yml"><img src="https://github.com/tuanngocptn/nport/actions/workflows/ci.yml/badge.svg?branch=main" alt="CI"></a>
  <a href="https://github.com/tuanngocptn/nport/stargazers"><img src="https://img.shields.io/github/stars/tuanngocptn/nport?style=flat&logo=github" alt="GitHub stars"></a>
  <a href="https://github.com/tuanngocptn/nport/blob/main/LICENSE"><img src="https://img.shields.io/badge/license-Apache--2.0%20%2B%20Commons%20Clause-lightgrey" alt="License"></a>
</p>

<p align="center">
  <a href="https://nport.link">Website</a> ·
  <a href="https://nport.link/docs">Docs</a> ·
  <a href="https://github.com/tuanngocptn/nport">GitHub</a>
</p>

<p align="center">
  <img src="https://raw.githubusercontent.com/tuanngocptn/nport/main/.github/assets/app-light.png" alt="The NPort desktop app showing two live tunnels" width="860">
</p>

```bash
npm install -g nport
nport 3000 -s myapp
# https://myapp.nport.link  →  localhost:3000
```

## Why NPort

- **No signup.** No account, no API key, no dashboard. Install it and run it.
- **Your own subdomain.** Pick `myapp.nport.link` with `-s`, or get a random one.
- **HTTPS by default.** TLS ends at Cloudflare's edge. WebSocket and Server-Sent Events work.
- **Three tunnels at once.** Your app, a webhook receiver and a preview, side by side.
- **One native binary.** Written in Rust. Nothing to download at runtime, no `cloudflared` to install.
- **Desktop app and CLI.** macOS, Windows and Linux, on Apple silicon, Intel and ARM.
- **Works with AI assistants.** `nport --mcp` lets Claude, Cursor or any MCP client open a tunnel for you.
- **Run your own server.** Deploy the backend to your own Cloudflare account and domain.

Good for sharing work in progress, receiving webhooks from Stripe or GitHub, testing on a real phone,
and showing a client something without deploying it.

## Install

```bash
npm install -g nport          # install
npm install -g nport@latest   # update
```

No install script runs: npm picks the native binary for your platform (macOS, Windows, Linux with
glibc; x64 or ARM64), so `--ignore-scripts` works too.

Not using Node.js? The same binary comes from other places:

| Platform | Command |
| --- | --- |
| macOS, Linux | `brew install tuanngocptn/tap/nport` |
| Windows | `winget install Tuanngocptn.NPort` |
| Debian, Ubuntu | apt repository, see the [install guide](https://nport.link/docs/install#linux) |
| Desktop app | one button on [nport.link](https://nport.link) |

Every release is also on [GitHub Releases](https://github.com/tuanngocptn/nport/releases) with
checksums and build attestations.

## Usage

```bash
nport 3000                      # random subdomain
nport 3000 -s myapp             # https://myapp.nport.link
nport 8080 --host 192.168.1.20  # forward to another machine on your network
```

Each tunnel has a lifetime set by the server, and `nport` shows the time left. Every flag is in the
[CLI reference](https://nport.link/docs/cli), or run `nport --help`.

### The desktop app

Start and stop tunnels, watch every request as it arrives, and reopen yesterday's tunnel from
history. It lives in the menu bar when the window is closed. Download it from
[nport.link](https://nport.link).

<p align="center">
  <img src="https://raw.githubusercontent.com/tuanngocptn/nport/main/.github/assets/inspector-light.png" alt="The request inspector in the NPort desktop app" width="860">
</p>

### From an AI assistant

In Claude Code:

```
/plugin install nport --marketplace tuanngocptn/nport
```

Any other MCP client takes this entry:

```json
{ "mcpServers": { "nport": { "command": "nport", "args": ["--mcp"] } } }
```

Then ask for it in plain words: *"share my dev server on port 3000"*. More in the
[MCP guide](https://nport.link/docs/mcp).

## How it works

```
Visitor ──https://myapp.nport.link──▶ Cloudflare edge ──tunnel──▶ nport on your machine ──▶ localhost:3000
```

The `nport` binary speaks Cloudflare's tunnel protocol directly. Requests go from Cloudflare's edge
straight to your machine. The NPort API only creates the tunnel and its DNS record, and removes them
when you stop. It never sees your traffic. To run the backend on your own Cloudflare account, see
[running your own server](https://nport.link/docs/operator).

## Before you use it

- **For development and demos, not production.** A tunnel is served by the Cloudflare account that
  created it, and anyone running that account could read the traffic, like any host you do not
  control. Do not send passwords or personal data through a tunnel.
- **The tunnel protocol is Cloudflare's, and it is undocumented.** NPort implements it in Rust
  instead of shipping `cloudflared`. If Cloudflare changes it, clients can break until we ship a fix.

## Security

Please do not open a public issue for a vulnerability. See
[SECURITY.md](https://github.com/tuanngocptn/nport/blob/main/.github/SECURITY.md).

## License

Apache License 2.0 with the Commons Clause. You can use, change and run NPort freely, but you cannot
sell it or a service built on it. See [LICENSE](https://github.com/tuanngocptn/nport/blob/main/LICENSE).

<p align="center">
  Made with ❤️ in Vietnam by <a href="https://github.com/tuanngocptn">Nick Pham</a>.<br>
  If NPort saves you time, a ⭐ on <a href="https://github.com/tuanngocptn/nport">GitHub</a> helps, and
  <a href="https://www.buymeacoffee.com/tuanngocptn">a coffee</a> pays for the servers.
</p>
