# NPort

Expose localhost to a public `*.nport.link` URL over Cloudflare's edge. Free, no account, no key.

```bash
npm install -g nport
nport 3000                # → https://<generated>.nport.link
nport 3000 -s myapp       # → https://myapp.nport.link
```

`npm install -g nport@latest` updates it. No install script runs: npm picks the native binary for
your platform (macOS, Windows, Linux with glibc; x64 or ARM64), so `--ignore-scripts` works too.

Every flag: `nport --help`, or [nport.link/docs/cli](https://nport.link/docs/cli). Other ways to
install — Homebrew, winget, apt: [nport.link/docs/install](https://nport.link/docs/install).

NPort is for development and demos, not production. Licence: Apache-2.0 with the Commons Clause,
in `LICENSE`.
