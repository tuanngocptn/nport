/**
 * The update signing key, shared by the desktop (ADR-0082) and node (ADR-0097) release scripts.
 *
 * One key, two message prefixes (`nport-desktop-update`, `nport-node-update`), so a signature made
 * for one can never verify as the other. The key is read from the login Keychain into this process
 * and nowhere else.
 */

import { execFileSync } from "node:child_process"
import { createPrivateKey } from "node:crypto"

export const SERVICE = "nport-desktop-update"
export const ACCOUNT = "nport"

/** The private key, or `undefined` when `required` is false and the Keychain has none. */
export function readUpdateKey(required = true) {
  try {
    const der = execFileSync(
      "security",
      ["find-generic-password", "-s", SERVICE, "-a", ACCOUNT, "-w"],
      {
        encoding: "utf8",
        stdio: ["ignore", "pipe", "ignore"],
      },
    ).trim()
    return createPrivateKey({ key: Buffer.from(der, "base64"), format: "der", type: "pkcs8" })
  } catch {
    if (!required) return undefined
    console.error(
      `No ${SERVICE} in the Keychain. Run scripts/desktop-release.mjs --keygen once, on this Mac.`,
    )
    process.exit(1)
  }
}
