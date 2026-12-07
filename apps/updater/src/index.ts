/**
 * The updater: a Worker of its own whose only job is installing node releases (ADR-0100).
 *
 * It lives apart from the node so that a release which breaks the node cannot also break the thing
 * that installs the next one. As long as this Worker runs, publishing a fixed release repairs every
 * operator's node within one tick. **It never replaces its own code** for the same reason: the one
 * piece that can repair the others is the one piece no release can break. Changing it is a manual
 * deploy, so keep it small.
 */

import { DurableObject } from "cloudflare:workers"

import type { Env } from "./types"
import { type UpdateOutcome, update } from "./update"

/** Which release this account's node and gateway were last given; absent until the first install. */
const INSTALLED = "installed"

export class Updater extends DurableObject<Env> {
  async run(): Promise<UpdateOutcome> {
    const installed = await this.ctx.storage.get<string>(INSTALLED)
    const result = await update(this.env, installed)
    if (result.outcome === "updated") await this.ctx.storage.put(INSTALLED, result.version)
    return result.outcome
  }
}

export default {
  async scheduled(_event: ScheduledController, env: Env, _ctx: ExecutionContext): Promise<void> {
    // In the object for its CPU: hashing and uploading ~1.5 MB of code does not fit a cron's 10 ms.
    await env.UPDATER.get(env.UPDATER.idFromName("updater")).run()
  },
}
