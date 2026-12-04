---
applies_to:
  - docs/TASKS.md
---

# Pending — things only the owner can do

**Nothing on this page is waiting on code.** Each item needs a credential, a dashboard or a legal step — something the tree cannot supply. Everything that *was* waiting on a
decision has been answered and moved out; `docs/OWNER-DECISIONS.md` holds any that are still open.

Tick them here as you go. `docs/TASKS.md` carries the detail and the reasoning — this page is the
checklist, deliberately short.

---

## Ready now

### ☐ Check the Cloudflare dashboard (OPS-6)

Gate G1 criterion 1, and the only one that cannot be checked from a terminal: it asks what
**Cloudflare** thinks of our connector, not what our connector thinks of itself.

```bash
pnpm staging:cli          # tunnels localhost:3000 through staging — added for exactly this
```

Then: dashboard → **Zero Trust** → **Networks** → **Tunnels** → read the **status column**.

**The answer is one word: does it say `Healthy`?**

Two of the three things this task wants are already confirmed — a run on 2026-08-17 showed **4
connections across two colos** (`hkg09`, `hkg10`), which is what `core::supervisor`'s pool should do,
and the tunnel served 200 through staging. Only the dashboard's own verdict is missing.

> **`Degraded` with 4 connectors is worth reporting rather than retrying.** It would mean the edge
> accepts our registrations but judges the connector unhealthy by a measure our instrumentation
> cannot see — a protocol finding, which is precisely what this criterion exists to catch.

### ☐ A domain for node #2 (OPS-3)

Gate G5. You have the second account; a node also needs its own domain on it, because a tunnel's
CNAME routes only inside the account that owns the tunnel (ADR-0031). `docs/TASKS.md` OPS-3.

---

## Before the v2 sunset, by your own sequencing

### ☐ Publishing credentials (OPS-7)

npm org, crates.io token, a Homebrew tap, a Scoop bucket. Deliberately last, after the feature work —
recorded so the PKG track does not read as neglected. Releases **PKG-1, PKG-2, PKG-4**.

> **PKG-3 (`cargo publish`) is no longer one of these.** ADR-0068 withdrew the MIT licence and
> crates.io requires an OSI-approved one, so that channel is closed by a decision rather than by a
> missing token. Every other channel distributes binaries and is unaffected.

### ☐ Code-signing identities (OPS-8) — *decided, revisit only*

Answered as **not this version** (ADR-0064): no Apple Developer ID, no Windows certificate, 3.0 ships
unsigned CLI binaries. Listed here because the revisit is yours, before the v2 sunset.

---

## v2 sunset — 2026-12-18

### ☐ Release nport 2.2.0, then Z-1 when 3.0.0 is out

The date is set (OPS-4) and the gateway's answer to v2 is in (Z-2). What is left is yours: publish
2.2.0 from `main-v2`, deploy v3 to production on the day in `v2-notice.json`, and `npm deprecate` once
v3 is `latest`. `docs/RELEASE.md` § v2 sunset.

---

## Answered, needing nothing further

Kept for one release so a reader does not go looking: **DEC-6** (ADR-0068), **OPS-2**, **OPS-8**
(ADR-0064), and **OPS-10**, pended by you.
