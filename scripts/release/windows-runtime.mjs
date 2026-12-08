#!/usr/bin/env node
// Fails when a Windows exe needs a DLL that Windows does not ship: the Visual C++ runtime, which
// `.cargo/config.toml` links in statically instead. Reads the PE import table directly, so it runs on
// any runner and on a Mac against a downloaded release.
//
//   node scripts/release/windows-runtime.mjs <exe>...
import { readFileSync } from "node:fs"

// The Redistributable's VCRUNTIME140.dll and MSVCP140.dll. The UCRT's api-ms-win-crt-* ship with
// Windows 10 and 11, the only ones NPort supports.
const NOT_IN_WINDOWS = /^(vcruntime\d|msvcp\d)/i

export function imports(buf) {
  const pe = buf.readUInt32LE(0x3c)
  if (buf.toString("latin1", pe, pe + 4) !== "PE\0\0") throw new Error("not a PE file")
  const sections = buf.readUInt16LE(pe + 6)
  const optional = pe + 24
  const optionalSize = buf.readUInt16LE(pe + 20)
  const dirs = optional + (buf.readUInt16LE(optional) === 0x20b ? 112 : 96)
  const table = []
  for (let i = 0; i < sections; i++) {
    const s = optional + optionalSize + 40 * i
    table.push({
      va: buf.readUInt32LE(s + 12),
      size: Math.max(buf.readUInt32LE(s + 8), buf.readUInt32LE(s + 16)),
      raw: buf.readUInt32LE(s + 20),
    })
  }
  const at = (rva) => {
    const s = table.find((t) => rva >= t.va && rva < t.va + t.size)
    if (!s) throw new Error(`rva ${rva} is in no section`)
    return rva - s.va + s.raw
  }
  const names = []
  for (let d = at(buf.readUInt32LE(dirs + 8)); buf.readUInt32LE(d + 12) !== 0; d += 20) {
    const name = at(buf.readUInt32LE(d + 12))
    names.push(buf.toString("latin1", name, buf.indexOf(0, name)))
  }
  return names
}

let failed = false
for (const exe of process.argv.slice(2)) {
  const bad = imports(readFileSync(exe)).filter((name) => NOT_IN_WINDOWS.test(name))
  if (bad.length) {
    failed = true
    console.error(`${exe} needs ${bad.join(", ")}, which Windows does not ship`)
  } else {
    console.log(`${exe}: every DLL it imports ships with Windows`)
  }
}
if (failed) process.exit(1)
