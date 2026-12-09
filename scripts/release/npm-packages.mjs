#!/usr/bin/env node
/**
 * Writes the npm packages for one CLI release (ADR-0012): one `@tuanngocptn/cli-<os>-<cpu>` per built
 * binary, and `nport`, whose `bin` is the shim in `npm/nport.cjs` and whose optional dependencies
 * are those packages.
 *
 *   node scripts/release/npm-packages.mjs <version> <out-dir> <rust-target>=<binary>... [--partial]
 *
 * Prints the package directories in publish order — platforms first, `nport` last, so nobody ever
 * installs an `nport` whose binary is not on the registry yet. Refuses anything short of all six
 * targets unless `--partial`, which is for testing one machine's build (docs/RELEASE.md).
 */
import { chmodSync, copyFileSync, mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs"
import { dirname, join, resolve } from "node:path"
import { fileURLToPath } from "node:url"

const HERE = dirname(fileURLToPath(import.meta.url))
const ROOT = join(HERE, "../..")

/** The six targets `release-cli.yml` builds, as npm's `os`, `cpu` and `libc` name them. */
const PLATFORMS = {
  "aarch64-apple-darwin": { os: "darwin", cpu: "arm64" },
  "x86_64-apple-darwin": { os: "darwin", cpu: "x64" },
  "x86_64-unknown-linux-gnu": { os: "linux", cpu: "x64", libc: "glibc" },
  "aarch64-unknown-linux-gnu": { os: "linux", cpu: "arm64", libc: "glibc" },
  "x86_64-pc-windows-msvc": { os: "win32", cpu: "x64" },
  "aarch64-pc-windows-msvc": { os: "win32", cpu: "arm64" },
}

const COMMON = {
  homepage: "https://nport.link",
  repository: { type: "git", url: "git+https://github.com/tuanngocptn/nport.git" },
  bugs: "https://github.com/tuanngocptn/nport/issues",
  // Not open source (ADR-0068); `pnpm licence:check` asks for exactly this wording.
  license: "SEE LICENSE IN LICENSE",
}

/** The server's name in the MCP Registry, which checks it against `nport`'s `mcpName` (ADR-0105). */
const MCP_NAME = "io.github.tuanngocptn/nport"

const BLOB = "https://github.com/tuanngocptn/nport/blob/main/"
const RAW = "https://raw.githubusercontent.com/tuanngocptn/nport/main/"
const RELATIVE = "(?!https?:|#|mailto:)"

/**
 * The repository's README.md, as npmjs.com can show it: npm resolves no relative path, so images
 * point at raw.githubusercontent.com and links at the file on GitHub. One README, not two to keep
 * in step.
 */
function npmReadme(markdown) {
  const out = markdown
    .replace(
      new RegExp(`(src|srcset)="${RELATIVE}([^"]+)"`, "g"),
      (_, attr, path) => `${attr}="${RAW}${path}"`,
    )
    .replace(new RegExp(`href="${RELATIVE}([^"]+)"`, "g"), (_, path) => `href="${BLOB}${path}"`)
    .replace(
      new RegExp(`(!?)\\[([^\\]]*)\\]\\(${RELATIVE}([^)\\s]+)\\)`, "g"),
      (_, bang, text, path) => `${bang}[${text}](${bang ? RAW : BLOB}${path})`,
    )
  const left = out.match(new RegExp(`(?:(?:src|srcset|href)="|\\]\\()${RELATIVE}[^"\\s)]+`))
  if (left) throw new Error(`npm-packages: README.md still has a relative path: ${left[0]}`)
  return out
}

const args = process.argv.slice(2)
const partial = args.includes("--partial")
const [version, out, ...pairs] = args.filter((arg) => arg !== "--partial")
if (!version || !out || pairs.length === 0) {
  console.error("usage: npm-packages.mjs <version> <out-dir> <rust-target>=<binary>... [--partial]")
  process.exit(2)
}

const binaries = new Map(
  pairs.map((pair) => {
    const [target, binary] = pair.split("=")
    if (!(target in PLATFORMS) || !binary) {
      console.error(`npm-packages: ${pair} is not <one of the six targets>=<binary>`)
      process.exit(2)
    }
    return [target, resolve(binary)]
  }),
)
const missing = Object.keys(PLATFORMS).filter((target) => !binaries.has(target))
if (missing.length > 0 && !partial) {
  console.error(`npm-packages: no binary for ${missing.join(", ")}`)
  process.exit(2)
}

const write = (dir, manifest) => {
  rmSync(dir, { recursive: true, force: true })
  mkdirSync(dir, { recursive: true })
  writeFileSync(join(dir, "package.json"), `${JSON.stringify(manifest, null, 2)}\n`)
  copyFileSync(join(ROOT, "LICENSE"), join(dir, "LICENSE"))
}

const dirs = []
const optional = {}
for (const [target, binary] of binaries) {
  const { os, cpu, libc } = PLATFORMS[target]
  // `@nport` on npm is someone else's org, so the platform packages live under the owner's user scope.
  const name = `@tuanngocptn/cli-${os}-${cpu}`
  const dir = join(resolve(out), `cli-${os}-${cpu}`)
  write(dir, {
    name,
    version,
    description: `The nport binary for ${os}-${cpu}. Install \`nport\`, which picks this for you.`,
    ...COMMON,
    os: [os],
    cpu: [cpu],
    ...(libc && { libc: [libc] }),
  })
  const exe = join(dir, os === "win32" ? "nport.exe" : "nport")
  copyFileSync(binary, exe)
  chmodSync(exe, 0o755)
  optional[name] = version
  dirs.push(dir)
}

const shim = join(resolve(out), "nport")
write(shim, {
  name: "nport",
  version,
  description: "Expose localhost to a public *.nport.link URL. Free, no account needed.",
  keywords: ["ngrok", "ngrok-alternative", "tunnel", "cloudflare", "localhost", "webhook", "mcp"],
  ...COMMON,
  mcpName: MCP_NAME,
  bin: { nport: "bin/nport.cjs" },
  engines: { node: ">=18" },
  optionalDependencies: optional,
})
mkdirSync(join(shim, "bin"))
copyFileSync(join(HERE, "npm/nport.cjs"), join(shim, "bin/nport.cjs"))
chmodSync(join(shim, "bin/nport.cjs"), 0o755)
writeFileSync(join(shim, "README.md"), npmReadme(readFileSync(join(ROOT, "README.md"), "utf8")))
dirs.push(shim)

// The MCP Registry's entry, stamped with the same version: it points at `nport` on npm, so it is
// published only after `nport` is. Not a package, so not in the printed order.
writeFileSync(
  join(resolve(out), "server.json"),
  `${JSON.stringify(
    {
      $schema: "https://static.modelcontextprotocol.io/schemas/2025-12-11/server.schema.json",
      name: MCP_NAME,
      description: "Open a public https://*.nport.link URL to a local port. Free, no account.",
      repository: { url: "https://github.com/tuanngocptn/nport", source: "github" },
      version,
      packages: [
        {
          registryType: "npm",
          identifier: "nport",
          version,
          transport: { type: "stdio" },
          packageArguments: [{ type: "positional", value: "--mcp" }],
        },
      ],
    },
    null,
    2,
  )}\n`,
)

console.log(dirs.join("\n"))
