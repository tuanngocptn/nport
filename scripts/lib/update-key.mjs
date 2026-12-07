/**
 * NPort's update signing key, for every release script: desktop (ADR-0082), node (ADR-0097), and
 * the CLI's when it has one.
 *
 * One key, one message prefix per product (`nport-desktop-update`, `nport-node-update`), so a
 * signature made for one can never verify as another. The Keychain item was `nport-desktop-update`
 * until ADR-0100 renamed it; the key itself never changed. The key is read from the login Keychain into this process
 * and nowhere else.
 */

import { execFileSync } from "node:child_process"
import { createPrivateKey } from "node:crypto"

export const SERVICE = "nport-update-signing"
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
