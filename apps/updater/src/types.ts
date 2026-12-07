import type { Updater } from "./index"

export interface Env {
  /** Workers Scripts: Edit on this account, and nothing else. */
  CF_API_TOKEN?: string
  CF_ACCOUNT_ID?: string
  /** The node's script name, when it is not `nport-node`. */
  NODE_SCRIPT_NAME?: string
  /** The gateway's script name, when it is not `nport-gateway`. */
  GATEWAY_SCRIPT_NAME?: string
  /** `"staging"` follows `node-staging`: NPort's canary only (ADR-0098). Anything else is stable. */
  UPDATE_CHANNEL?: string
  UPDATER: DurableObjectNamespace<Updater>
}
