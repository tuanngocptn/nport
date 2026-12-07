# apps/updater

## Scope

Installs each signed node release over an operator's node and gateway (ADR-0097), from a Worker of its own (ADR-0100). A cron, one Durable Object, nothing else: no route, no `fetch` handler, and no binding to the Workers it updates.

**Operators' accounts only.** NPort's staging and production never deploy it (`deploy.yml` ships what they run); the staging canary runs it as `nport-updater-canary` (`scripts/node-canary.mjs`).

**Not responsible for:** publishing releases (`scripts/node-release.mjs`), deciding whether one is safe (the canary, ADR-0098), or updating itself.

## Layout

```
src/index.ts    the cron, and the Updater object that runs the update and records what it installed
src/update.ts   manifest → signature → hash → are these NPort's scripts → does the release fit → upload
src/types.ts    Env: a Workers Scripts token, the account, optional script names and channel
test/           every refusal, against a fake GitHub and Workers API
```

## Commands

```bash
pnpm --filter @nport/updater test
pnpm --filter @nport/updater typecheck
```

## Rules

1. **It never replaces its own code.** It is what repairs a broken node, so no release may be able to break it. A change here is a manual deploy for every operator: keep it small, and say so in the release notes.
2. **Refuse rather than break.** Every guard in `src/update.ts` stops the upload and logs why; each has a test. A new guard gets one too.
3. **The signature is checked before downloading, the hash after.** The signed message (`signedMessage`) must match `scripts/node-release.mjs` byte for byte; its selftest and these tests pin both sides.
4. **Its token is Workers Scripts: Edit and nothing else.** It never touches tunnels or DNS, and must not gain a reason to.
5. **Never throws out of the cron.** A failed tick costs a stale node; the next tick tries again.
