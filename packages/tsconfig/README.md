# @nport/tsconfig

Shared TypeScript configuration bases, extended by each app and package.

| File | For |
| --- | --- |
| `base.json` | strict defaults every target inherits |
| `worker.json` | Cloudflare Workers (every app in `apps/`) |

`base.json` sets `strict: true` and `noUncheckedIndexedAccess`. Both are deliberate and neither should be relaxed in a downstream config — see [`docs/conventions/typescript.md`](../../docs/conventions/typescript.md).

Two things about `base.json` that are easier to state here than to infer:

- It sets `noEmit: true`, because most consumers are type-checked and bundled by something else. A package that genuinely needs to emit overrides it and says why.
- `worker.json` differs from `base.json` only in `lib` and `types`. If you find yourself adding a strictness flag to it, it belongs in `base.json` instead.

No comments in these files: they are plain `.json` to Biome, and it will not parse comments in a file that is not named `tsconfig.json`.
