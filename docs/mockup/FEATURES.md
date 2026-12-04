# NPort Desktop — Feature Backlog

Everything the design implies, grouped by area. Checkboxes are unbuilt unless noted.
Design source: `NPort Desktop.dc.html`. Marketing site: `NPort Site.dc.html`.

**Architecture:** a **control plane** holds the registry of **relay nodes**. Each node is an
independent Cloudflare account with its own subdomain quota (Free = 3, Pro = 25). The control
plane never carries traffic — it health-checks nodes, collects their quotas, and serves the list
to the desktop app and CLI, which pick the best node with a free slot.

---

## 1. Control plane (the master)

- [ ] Node registry: register, deregister, authenticate a node
- [ ] Node self-registration — a new node announces its API domain and credentials
- [ ] Health checks on an interval; mark up / degraded / down
- [ ] Collect per-node quota (plan tier, capacity, current usage)
- [ ] Serve the node list to clients, sorted and filterable
- [ ] Latency hints — either client-measured or edge-region derived
- [ ] Node selection policy: fastest with free capacity, with a documented tie-break
- [ ] Failover when the chosen node dies mid-session
- [ ] Private nodes — visible only to their owner
- [ ] Prevent a rogue node from registering and intercepting traffic (signed registration)
- [ ] Never proxy tunnel traffic; keep the control plane stateless and cheap
- [ ] Public status page fed by the same health data

## 2. Relay node (the slave)

- [ ] Runs against one Cloudflare account; reads its own plan and quota
- [ ] Registers with the control plane on boot, heartbeats thereafter
- [ ] Reports capacity, usage, version, region
- [ ] Provisions and tears down tunnels on request
- [ ] Owns its subdomain registry and enforces its own cap
- [ ] Graceful drain — refuse new tunnels, keep existing ones alive
- [ ] Self-host packaging: one-command deploy, documented
- [ ] Node operator dashboard or CLI (usage, logs, health)

## 3. Node selection in the client

- [x] Nodes screen: registry with region, latency, plan tier, usage, health — **designed**
- [x] Node picker on New Tunnel with Automatic + manual pin — **designed**
- [x] Full and offline nodes disabled, not hidden — **designed**
- [x] Aggregate network capacity meter in the sidebar — **designed**
- [x] Tunnel cards name their node — **designed**
- [ ] Real latency measurement from the client, not a static number
- [ ] Re-check all — actually ping each node
- [ ] Remember the last-used node across launches
- [ ] Handle the list changing while New Tunnel is open
- [ ] Empty state: no nodes reachable at all
- [ ] Decide the URL scheme: per-node `sub.fra.nport.link` (current design) vs flat `sub.nport.link` with DNS routing

## 4. Core tunnel engine

- [ ] Start a tunnel: bind `host:port` → request subdomain on the chosen node → open the tunnel
- [ ] Stop a tunnel, release the subdomain, tear down the connection
- [ ] Enforce the node's quota; block Start when it is full
- [x] Duplicate-subdomain guard, with the label and the action agreeing — **designed**
- [ ] 4-hour lifetime per tunnel; auto-cleanup on expiry
- [ ] Countdown timer, persisted so restarts don't lose the clock
- [ ] Reconnect on network change / laptop wake without dropping the subdomain
- [ ] Detect the local target being down; surface a clear error
- [ ] Subdomain availability check against the node, not just local state
- [ ] Random subdomain generator when the field is blank
- [x] Forward to any reachable host — `127.0.0.1`, LAN IPs, container names — **designed**
- [ ] Validate host: reject unreachable, warn on public IPs
- [ ] WebSocket and SSE pass-through
- [ ] Basic auth option (username/password at the edge)

## 5. Request inspector

- [ ] Capture every request/response through the tunnel
- [ ] Live stream into the list; Pause/Live toggle
- [ ] Ring buffer with a cap so memory doesn't grow unbounded
- [ ] Filters: All / API / Errors / Mutations
- [ ] Detail tabs: Request headers, Response headers, Timing
- [ ] Body rendering with JSON pretty-print; skip bodies for static assets
- [ ] Body size limit before truncation
- [ ] **Replay** — re-issue a captured request against the local target
- [ ] Copy as cURL (not yet designed)
- [ ] Search by path (not yet designed — needed once traffic is real)
- [ ] Clear the log
- [ ] Redact `authorization` and `cookie` in any export
- [ ] **Decide: is the inspector per-tunnel or global?** The sidebar count implies global; the Inspect button implies scoped. Multi-node makes this more pressing.

## 6. Tunnels screen

- [x] Live list with status, URL, target, node, request count, time remaining — **designed**
- [x] Copy URL with confirmation, per-tunnel Stop, expiry bar — **designed**
- [ ] Inspect scopes the inspector to that tunnel
- [ ] Stats: requests today, median latency, edge region — need real data sources
- [ ] QR code for the URL (from the original screen list, not yet designed)

## 7. New tunnel

- [x] Forward-to field with presets, subdomain field, options, node picker — **designed**
- [x] CLI mirror including `--node` and `-h` — **designed**
- [ ] Detect ports already listening and offer them
- [ ] Four-step connection sequence driven by real progress, not a timer
- [ ] Failure states per step (auth failed, subdomain taken, node unreachable, DNS error)
- [ ] **Confirm the real CLI flags.** The design assumes `-h <host>` and `--node <id>`.

## 8. History & presets

- [x] Pinned presets and recent list — **designed**
- [ ] Persist sessions locally, including which node they used
- [ ] Reopen with the same settings; fall back if that node is gone
- [ ] Pin, rename, delete presets
- [ ] Clear history

## 9. Menu bar & window lifecycle

- [x] Menu bar popover with tunnel list and quick actions — **designed**
- [x] Close → "Keep your tunnels running?" sheet with "Don't ask me again" — **designed**
- [ ] Menu bar icon with live tunnel count
- [ ] Quit stops all tunnels cleanly
- [x] Launch at login — **built** (ADR-0089): opens the window, no tray yet
- [ ] Notification 10 min before auto-cleanup
- [ ] Notification on tunnel failure, node failover, or reconnect

## 10. Settings

- [x] Control-plane URL, preferences, language, supporter account, support block — **designed**
- [ ] Validate the control plane before saving
- [ ] Read/write `~/.nport/config.json`, staying compatible with the CLI
- [ ] i18n framework + string extraction (English / Tiếng Việt)
- [ ] **Light / dark / follow system.** Only light and dark exist; macOS users expect the third and it is usually the default.
- [ ] Register a private relay node from the app (Settings copy promises this; no screen exists)

## 11. Supporter account & monetisation

- [x] Email → OTP → verified state, three screens — **designed**
- [x] Sponsored card slot with dismiss and "Already a supporter?" — **designed**
- [x] Star count in the toolbar and Settings — **designed**
- [x] All monetisation hidden in the site preview via the `embed` prop — **designed**
- [ ] Send and verify OTP; persist the supporter session; sign out
- [ ] **Server-side: check the email against the Buy Me a Coffee supporter list before sending an OTP.** As designed this is possession-of-email only.
- [ ] Sponsor fetch, rotation, frequency cap, click-through
- [ ] Live GitHub star count with caching to avoid rate limits

## 12. Onboarding

- [x] First run: shared backend vs own Cloudflare — **designed**
- [ ] **Own-Cloudflare path is entirely undesigned.** Needs API token entry, zone selection, permission checks, validation. With the new architecture this doubles as "become a relay node" — worth designing as one flow.
- [ ] Skip and configure later

## 13. Packaging & distribution

- [ ] macOS build, signed and notarised, `.dmg`
- [ ] Windows build, code-signed, `.msi`/`.exe`
- [ ] Linux: `.deb`, `.rpm`, AppImage
- [ ] Homebrew cask, winget manifest, apt repo — the site advertises all three
- [ ] Auto-update with a release channel
- [ ] Crash reporting

## 14. Cross-platform design work not yet done

The design is macOS Tahoe only. Before shipping Windows and Linux:

- [ ] Windows shell: title bar, controls on the right, Fluent-appropriate materials
- [ ] Linux shell: no vibrancy, solid surfaces
- [ ] Tray equivalents on both
- [ ] Keyboard shortcuts and visible focus rings

---

## Open questions

1. **URL scheme** — per-node subdomains (`sub.fra.nport.link`, current design) or flat `sub.nport.link` with DNS-level routing? Affects the registry and every preview string.
2. **CLI flags** — what are the real ones for host and node?
3. **Inspector scope** — per-tunnel or global?
4. **Own Cloudflare = own node?** If a user connects their account, do they become a relay node in the pool, a private node, or neither? This decides whether the 3-tunnel cap lifts for them.
5. **Sponsored cards** — self-served or an ad network? Affects the fetch layer and the no-tracking claim.
6. **Node trust** — can anyone run a node in the public pool? If so, users' traffic passes through a stranger's Cloudflare account, which needs disclosing in the UI.
