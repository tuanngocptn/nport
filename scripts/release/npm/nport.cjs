#!/usr/bin/env node
// The `nport` command npm installs (ADR-0012). The binary comes in `@tuanngocptn/cli-<os>-<cpu>`, an
// optional dependency npm installs only on a matching machine; this finds it and runs it. There is
// no postinstall, so `npm i -g nport --ignore-scripts` installs exactly the same thing.
//
// CommonJS and nothing newer than Node 18, so it runs on whatever Node a v2 user still has.
"use strict"

const { spawn } = require("node:child_process")
const { dirname, join } = require("node:path")

const RELEASES = "https://github.com/tuanngocptn/nport/releases"
const platform = `${process.platform}-${process.arch}`
const pkg = `@tuanngocptn/cli-${platform}`

let exe
try {
  const dir = dirname(require.resolve(`${pkg}/package.json`))
  exe = join(dir, process.platform === "win32" ? "nport.exe" : "nport")
} catch {
  // shortcut: no download fallback (ADR-0012 planned one); every platform that has a release also
  // has a package, so this is only reached with --omit=optional. Add it if musl builds ship.
  console.error(
    `nport: the build for ${platform} (${pkg}) is not installed.\n` +
      "  If npm was told to skip optional dependencies, reinstall without that: npm install -g nport\n" +
      `  Otherwise this platform has no build on npm; see ${RELEASES}`,
  )
  process.exit(1)
}

const child = spawn(exe, process.argv.slice(2), { stdio: "inherit" })

// Ctrl+C already reaches nport: a terminal signals its whole foreground process group, and Windows
// every process on the console. Forwarding it too would be nport's second Ctrl+C, which quits
// without releasing the tunnel. So this process only has to outlive it.
process.on("SIGINT", () => {})
// These go to one process id (`kill`, a supervisor), so nport would never see them otherwise.
for (const signal of ["SIGTERM", "SIGHUP"]) {
  process.on(signal, () => child.kill(signal))
}

child.on("error", (error) => {
  // ENOENT or EACCES here usually means a glibc build on a musl system, from an npm too old to read
  // the package's `libc` field.
  console.error(`nport: cannot run ${exe}: ${error.message}`)
  process.exit(1)
})

child.on("exit", (code, signal) => {
  if (signal) {
    // Die of the same signal, so a shell or supervisor sees what nport itself would have shown.
    process.removeAllListeners(signal)
    process.kill(process.pid, signal)
  } else {
    process.exit(code ?? 1)
  }
})
