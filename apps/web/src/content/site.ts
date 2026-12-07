/**
 * The marketing copy, as data — and the record of where it departs from the mockup.
 *
 * `docs/mockup/site/index.html` is the approved design and this follows its structure, order and
 * aesthetic. It is **not** the authority on claims: its own README says so ("the design is not the
 * authority on behaviour... those win and the design is wrong"), and here that rule bites hard.
 *
 * ## The problem
 *
 * The design was drawn for the finished product, desktop app included. The site ships at the 3.0
 * announcement, which is **before** Phase 4 — so a straight transcription of its copy would advertise:
 *
 * - a desktop app that is a booting scaffold (`docs/ROADMAP.md` Phase 4),
 * - a live request inspector, whose UI is Phase 4 and whose CLI equivalent is on the **Deferred** list,
 * - request **replay**, which is on the Deferred list explicitly,
 * - a menu bar, presets and history — all Phase 4.
 *
 * Four of its eight features and most of its hero. Shipping that is not a rendering decision, it is a
 * false claim on a public page, and `apps/web/CLAUDE.md` already warns that structured data "starts
 * lying" when copy and reality diverge.
 *
 * ## What this file does about it
 *
 * Every feature the design lists is **kept here with an honest `ships` tag**, and the page renders only
 * the ones true today. Nothing is silently dropped, so Phase 4 is a status flip rather than an
 * archaeology exercise — and `site.test.ts` asserts the rendered set contains nothing untrue, which
 * makes "do not lie in marketing" a check rather than a habit.
 */

/**
 * The hero, as data.
 *
 * Here rather than inside `sections/hero.tsx` because **the OpenGraph card renders the same words**
 * (`src/app/opengraph-image.tsx`). A social card that disagreed with the page it links to is the same
 * class of problem as structured data that does — invisible to anyone reading either one alone.
 *
 * `headline` is two lines because the design breaks it: the page renders a `<br />` between them, and the
 * card renders them as separate rows. Joining them with a space is what a reader of the array gets.
 */
export const HERO = {
  /** The owner's, replacing the design's slogan (ADR-0109). */
  headline: ["Put localhost online", "with one command."],
  supporting:
    "Pick a subdomain and your local server gets a public URL, with HTTPS set up for you. There's no signup. You can also run the backend on your own Cloudflare account instead of the shared one.",
  /** What the downloads cover, in one line: the OpenGraph card shows it where the page has buttons. */
  platforms: "For macOS, Windows and Linux, on x64 and ARM.",
} as const

/** A desktop build, named as `scripts/desktop-release.mjs` and the updater's manifest name it (ADR-0082). */
export type Target =
  | "macos-aarch64"
  | "macos-x86_64"
  | "windows-x86_64"
  | "windows-aarch64"
  | "linux-x86_64"
  | "linux-aarch64"

export interface Platform {
  readonly os: "macOS" | "Windows" | "Linux"
  /** The first build is the default when the browser does not say which architecture it runs on. */
  readonly builds: readonly [Build, Build]
  /** The CLI from each package manager that carries it here, the platform's own first (ADR-0086). */
  readonly clis: readonly [Cli, ...Cli[]]
}

export interface Cli {
  readonly manager: string
  readonly install: string
  readonly update: string
  readonly remove: string
  /** What must run before `install` on a fresh machine; copied with it. apt needs the repository added. */
  readonly setup?: string
}

const BREW: Cli = {
  manager: "Homebrew",
  install: "brew install tuanngocptn/tap/nport",
  update: "brew upgrade nport",
  remove: "brew uninstall nport",
}

/** Every platform, last: the native manager comes first, npm is for whoever already has Node (ADR-0102). */
const NPM: Cli = {
  manager: "npm",
  install: "npm install -g nport",
  update: "npm install -g nport@latest",
  remove: "npm uninstall -g nport",
}

interface Build {
  readonly target: Target
  readonly label: string
  readonly arm: boolean
}

/**
 * The downloads in the hero: the desktop app per platform and architecture, and the CLI per package
 * manager. **The app is what the page sends people to** (owner, 2026-12-04): the visitor's build is the
 * one button, and everything else — other builds and the CLIs — is in the dropdown beside it. npm is
 * offered on all three since the npm packages (owner, 2026-12-07).
 */
export const PLATFORMS: readonly Platform[] = [
  {
    os: "macOS",
    builds: [
      { target: "macos-aarch64", label: "Apple silicon", arm: true },
      { target: "macos-x86_64", label: "Intel", arm: false },
    ],
    clis: [BREW, NPM],
  },
  {
    os: "Windows",
    builds: [
      { target: "windows-x86_64", label: "x64", arm: false },
      { target: "windows-aarch64", label: "ARM64", arm: true },
    ],
    clis: [
      {
        manager: "winget",
        install: "winget install Tuanngocptn.NPort",
        update: "winget upgrade Tuanngocptn.NPort",
        remove: "winget uninstall Tuanngocptn.NPort",
      },
      NPM,
    ],
  },
  {
    os: "Linux",
    builds: [
      { target: "linux-x86_64", label: "x64", arm: false },
      { target: "linux-aarch64", label: "ARM64", arm: true },
    ],
    clis: [
      {
        manager: "apt",
        install: "sudo apt install nport",
        update: "sudo apt update && sudo apt upgrade nport",
        remove: "sudo apt remove nport",
        setup: [
          "sudo install -d /etc/apt/keyrings",
          "curl -fsSL https://apt.nport.link/nport.gpg | sudo tee /etc/apt/keyrings/nport.gpg >/dev/null",
          'echo "deb [signed-by=/etc/apt/keyrings/nport.gpg] https://apt.nport.link stable main" | sudo tee /etc/apt/sources.list.d/nport.list',
          "sudo apt update",
        ].join("\n"),
      },
      BREW,
      NPM,
    ],
  },
]

/**
 * A fixed URL per build, so the page carries no version (rule 8) and never needs a redeploy when the app
 * ships. GitHub has no fixed link of its own: asset names carry the version, and `releases/latest` is
 * whichever of `desktop-v*` and `cli-v*` went out last. `/download/[target]` reads the updater's
 * manifest and redirects to the asset it names (ADR-0088).
 */
export function downloadUrl(target: Target): string {
  return `/download/${target}`
}

/**
 * When a claim becomes true. The page renders `"3.0"` and nothing else.
 *
 * `"phase-5"` joined with the 2026-08-18 mockup re-export, which advertises the node pool. Federation
 * is *built* and on staging (ADR-0049) — what is missing is a second node, and that is OPS-3 rather
 * than code. A claim blocked on hardware someone has to buy is a different thing from one blocked on
 * work, and collapsing it into `"phase-4"` would have said the wrong thing to the next reader.
 */
export type Ships = "3.0" | "phase-4" | "phase-5" | "deferred"

/** The glyph on a feature card; `features.tsx` draws each one. */
export type FeatureIcon = "link" | "server" | "lock" | "layers" | "incognito" | "devices"

export interface Feature {
  readonly title: string
  readonly description: string
  /** Required of every shipping card — `site.test.ts` checks — and absent from the held-back ones. */
  readonly icon?: FeatureIcon
  readonly ships: Ships
  /** Why it is not `"3.0"` yet, and where that is decided. Required for anything unshipped. */
  readonly because?: string
}

/**
 * The design's eight features, with what is actually true, plus three of our own.
 *
 * Titles are kept verbatim where the claim survives, so a diff against the mockup stays readable.
 *
 * **This said "eight" over an array of ten, and one of the design's eight was missing from it**
 * (defect 139). *The CLI, still there* had simply not been transcribed, while *No account, ever* and
 * *Runs anywhere you do* were added — so the count read as a transcription of the design when it was
 * three edits away from one. Additions are marked; the design's are not, which is what makes a diff
 * against the mockup readable in both directions.
 *
 * **Then it said "two" over three** (defect 158). *Replay any request* is ours as well — the design
 * keeps replay as a clause inside its inspector card, and splitting it out is what lets the deferred
 * half be marked deferred without deferring the card that ships. Both counts were typed rather than
 * counted, which is why `site-design.test.ts` now counts them against the design itself.
 */
export const FEATURES: readonly Feature[] = [
  {
    title: "Custom subdomains",
    icon: "link",
    // **The 2026-08-18 re-export drops "Always free"** and this follows it. `.claude/DESIGN.md` §8
    // forbids "free" as a pricing claim; `apps/web/CLAUDE.md` rule 4 had let the old sentence stand
    // because it already satisfied §8's *reason* (defect 52). The design has now moved to §8's
    // wording on its own, so the exemption has nothing left to protect.
    description:
      "Choose any subdomain that isn't taken. There's no paid tier for picking your own name.",
    ships: "3.0",
  },
  {
    title: "Bring your own backend",
    icon: "server",
    // The design's sentence, verbatim — **including the word this had changed to "account"**
    // (defect 158). What `--backend` takes is a URL, and the only thing that answers one is a Worker
    // somebody deployed. An account is not a thing NPort can be pointed at (DEC-2).
    description:
      "Deploy the backend as a Worker on your own Cloudflare account and point NPort at it. Your tunnels then don't touch the shared backend.",
    ships: "3.0",
  },
  {
    title: "Automatic HTTPS",
    icon: "lock",
    description:
      "Cloudflare's edge handles TLS, so every URL is HTTPS. WebSockets and Server-Sent Events work too.",
    ships: "3.0",
  },
  {
    title: "Three tunnels at once",
    icon: "layers",
    description:
      "Keep up to three tunnels open at the same time, for example your app and a webhook receiver.",
    ships: "3.0",
  },
  {
    title: "No signup",
    icon: "incognito",
    description:
      "You don't create an account or copy an API key, and there's no dashboard. Abuse limits work without knowing who you are.",
    // Not in the mockup's feature grid, and it is the product's defining property (invariant 1) —
    // worth a card of its own once the four desktop features below are not there to fill the row.
    ships: "3.0",
  },
  {
    title: "Desktop app and CLI",
    icon: "devices",
    description: "Both run on macOS, Windows and Linux, on x64 and ARM.",
    // Ours, not the design's. The three-platform binary is the whole of gate G2 and nothing on the
    // page said so. Six desktop builds and three package managers (owner, 2026-12-04): `PLATFORMS`.
    ships: "3.0",
  },
  {
    title: "Pooled relay capacity",
    description:
      "Tunnels run on a pool of independent NPort servers. NPort picks the fastest one that has room.",
    ships: "phase-5",
    because:
      "The directory, discovery and failover are built and deployed to staging (ADR-0049), and a real client has tunnelled through a node it discovered. But there is exactly one node: OPS-3 is blocked on a second Cloudflare account, and docs/TASKS.md records that a second node is retired. `a pool` and `picks the fastest one` both describe a choice that cannot currently be made.",
  },
  {
    title: "Forward anywhere",
    description:
      "Forward to localhost, another loopback address, a container or another machine on your LAN.",
    ships: "deferred",
    because:
      "**There is no host flag.** `schema/cli.json` — generated from `Args::command()`, so it cannot drift — lists backend, lang, node, port, quiet, registry, relay, subdomain. Only `--port`, and a port alone reaches nothing but localhost. The design's own README lists this among its known gaps: `CLI flags are assumed — -h <host> and --node <id>. Confirm the real ones.` `--node` exists; `-h` does not.",
  },
  {
    title: "The CLI, still there",
    description:
      "Every control in the app maps to a CLI flag, and the app shows the matching command for you to copy.",
    ships: "phase-4",
    because:
      "The first half is true and always was. The second is a desktop affordance — there is no app to copy a command out of until Phase 4 ships, and half a claim on a card reads as the whole one.",
  },
  {
    title: "Live request inspector",
    description:
      "See the method, status, timing, headers and body of each request through the tunnel.",
    ships: "phase-4",
    because:
      "`core::inspector` is built and tested, but the UI over it is Phase 4 and CLI traffic inspection is on docs/ROADMAP.md's Deferred list — so there is nothing a user can look at yet.",
  },
  {
    title: "Replay any request",
    description:
      "Send a captured request to your local server again, without making the original sender retry.",
    ships: "deferred",
    because:
      "Explicitly on docs/ROADMAP.md's Deferred list. Being drawn in the mockup does not schedule it.",
  },
  {
    title: "Menu bar control",
    description: "Copy a URL or stop a tunnel from the menu bar.",
    ships: "phase-4",
    because: "Part of the desktop app, which is Phase 4 — after this site ships.",
  },
  {
    title: "Presets and history",
    description: "Start yesterday's tunnel again with the same port, subdomain and options.",
    ships: "phase-4",
    because: "Part of the desktop app, which is Phase 4 — after this site ships.",
  },
  {
    title: "The CLI, still there",
    description:
      "Every control in the app maps to a CLI flag, and the app shows the matching command for you to copy.",
    // **The design's eighth card, and it was the one that went missing** (defect 139) — the only one
    // whose subject is what actually ships today, dropped while two cards of our own were added.
    ships: "phase-4",
    because:
      "Part of the desktop app, which is Phase 4 — after this site ships. Both halves are already built: `schema/cli.json` is generated from the parser and /docs/cli renders it, and New Tunnel's *Equivalent command* panel mirrors every control as a runnable line. **This `because` previously said that panel did not exist** (defect 146); it does, and describing where it lives was guessed rather than checked.",
  },
]

/** The three steps, verbatim from the design except where they named the app. */
export const STEPS: ReadonlyArray<{ n: string; title: string; description: string }> = [
  {
    n: "1",
    title: "Pick a port",
    // **The app's steps, not the CLI's** (owner, 2026-12-04: the page sends people to the app). This
    // read "Run `nport 3000`…". The design's step is "Pick a target", a host as well as a port, and
    // forwarding to another host is deferred ("Forward anywhere", above); New Tunnel takes a port.
    description: "Open the app, click New Tunnel and enter the port your dev server is running on.",
  },
  {
    n: "2",
    title: "Name your URL",
    description:
      "Choose a subdomain nobody else is using, like `myapp.nport.link`. It stays yours for the session.",
  },
  {
    n: "3",
    title: "Share it",
    // The design's third step is "Watch the traffic" in the inspector. That is Phase 4, so the step
    // that is actually true at 3.0 is the one the tunnel exists for: the card's Copy button.
    description:
      "Copy the link and send it to whoever needs it. It works over HTTPS as soon as the tunnel is up.",
  },
]

export interface CompareRow {
  readonly feature: string
  readonly nport: string
  readonly ngrok: string
  readonly ships: Ships
  readonly because?: string
}

/**
 * The ngrok comparison.
 *
 * Every row is checkable against something in this repository, which is the standard a comparison table
 * has to meet: it names a competitor, so a row that is merely optimistic is a row that is wrong about
 * someone else.
 */
export const COMPARE: readonly CompareRow[] = [
  { feature: "Price", nport: "Free", ngrok: "Limited free tier", ships: "3.0" },
  { feature: "Custom subdomains", nport: "Always", ngrok: "Paid only", ships: "3.0" },
  { feature: "Account required", nport: "No", ngrok: "Yes", ships: "3.0" },
  // `MAX_CONCURRENT_PER_SOURCE` in apps/node/wrangler.jsonc.
  // ngrok's free plan allows up to 3 online endpoints (ngrok.com/docs/pricing-limits, checked
  // 2026-12-04). This row said "1 on free", which was wrong in the one place a reader compares us.
  { feature: "Concurrent tunnels", nport: "3", ngrok: "3 on free", ships: "3.0" },
  // `--backend`, and docs/SELF_HOSTING.md.
  { feature: "Self-hostable backend", nport: "Yes", ngrok: "No", ships: "3.0" },
  { feature: "Paid tiers", nport: "None", ngrok: "Yes", ships: "3.0" },
  {
    feature: "Request inspector",
    nport: "Built in",
    ngrok: "Built in",
    ships: "phase-4",
    because:
      "The design's table claims this for NPort. At 3.0 there is no inspector a user can open, so the row would be false in the one place a reader is comparing us to somebody else.",
  },
]

export interface FaqEntry {
  readonly question: string
  readonly answer: string
  readonly ships: Ships
  readonly because?: string
}

/**
 * The FAQ — rendered as a section **and** as `FAQPage` structured data, from this one list.
 *
 * That coupling is the point. v2 shipped a `FAQPage` block containing five questions and rendered none
 * of them anywhere on the page, which is invalid by Google's own rule (the Q&A has to be visible on the
 * source page) and is the exact failure `apps/web/CLAUDE.md` names when it says structured data "starts
 * lying". Deriving both from one array means the markup cannot describe content the page does not show.
 *
 * Answers are plain prose, not markdown: `src/lib/seo.ts` puts them in JSON-LD verbatim, and a stray
 * backtick would be rendered as a literal character by a crawler.
 */
export const FAQS: readonly FaqEntry[] = [
  {
    question: "What is NPort?",
    answer:
      "NPort gives a server running on your machine a public HTTPS URL. It's a free alternative to ngrok, and it runs on Cloudflare's network instead of servers of its own.",
    ships: "3.0",
  },
  {
    question: "Do I need an account?",
    answer:
      "No. You install it and run it. There's no signup, API key or dashboard, and that won't change. Abuse limits work without knowing who you are.",
    ships: "3.0",
  },
  {
    question: "How do I install it?",
    // Built from `PLATFORMS`, so the answer cannot name a build or a command the hero does not offer.
    answer: `Download the desktop app from the top of this page. There are builds for ${PLATFORMS.map(
      (p) => `${p.os} (${p.builds.map((b) => b.label).join(" or ")})`,
    ).join(", ")}. For the CLI, run ${PLATFORMS.map(
      (p) =>
        `${p.clis[0].install} on ${p.os}${p.clis[0].setup ? " after adding NPort's apt repository" : ""}`,
    ).join(", ")}. The install page in the docs also covers updating and removing it.`,
    ships: "3.0",
  },
  {
    question: "Is HTTPS automatic?",
    answer:
      "Yes. Cloudflare's edge handles TLS, so every tunnel is HTTPS from the start. You don't manage any certificates.",
    ships: "3.0",
  },
  {
    question: "Does it support WebSockets?",
    answer:
      "Yes. WebSocket connections and Server-Sent Events go through the tunnel like normal HTTP requests.",
    ships: "3.0",
  },
  {
    question: "How long does a tunnel last?",
    answer:
      // Deliberately not a number. `LEASE_TTL_SECONDS` is a server binding that differs between staging
      // and production, the API publishes the live value at GET /v1/meta, and the server is the only
      // authority on it (invariant 3). A duration typed into a static page is a client enforcing a
      // limit it does not own, and it goes stale the first time the binding changes.
      // **This said "as long as your client keeps renewing it", which was never true**: a heartbeat is
      // liveness, not renewal, and does not move `expires_at` (`apps/node/src/do/subdomain-lease.ts`).
      "Until the time the server gave it runs out. The server sets that limit and publishes it through its API. The app and nport only show how much time is left. Keeping NPort running holds the tunnel up until then, not longer. After that, start a new one.",
    ships: "3.0",
  },
  {
    question: "Can I run it on my own Cloudflare account?",
    // **The question is a reader's words; the answer has to be the product's** (defect 158). The
    // outcome is true — the node you deploy lives in your account, on your zone — but the step is
    // deploying a Worker and pointing `--backend` at its URL, not pointing NPort at an account.
    // Answering in the question's vocabulary described a flow that does not exist (DEC-2).
    answer:
      "Yes. Deploy the backend Worker to your own account and point nport at it with --backend. Your tunnels then run on your own zone and the logs stay in your account. The shared backend isn't involved.",
    ships: "3.0",
  },
  {
    question: "Can I inspect the requests going through the tunnel?",
    answer:
      "Yes. Each request through the tunnel shows its method, status, timing, headers and body.",
    ships: "phase-4",
    because:
      "Same deferral as the 'Live request inspector' feature above: the capture side exists in core::inspector, but the UI over it is Phase 4 and CLI traffic inspection is on docs/ROADMAP.md's Deferred list.",
  },
]

/** Everything the page renders: the claims that are true now. */
export function shippingFeatures(): readonly Feature[] {
  return FEATURES.filter((feature) => feature.ships === "3.0")
}

export function shippingCompareRows(): readonly CompareRow[] {
  return COMPARE.filter((row) => row.ships === "3.0")
}

export function shippingFaqs(): readonly FaqEntry[] {
  return FAQS.filter((entry) => entry.ships === "3.0")
}

/** External destinations, in one place so `rel`/`target` cannot be forgotten per-link. */
export const LINKS = {
  github: "https://github.com/tuanngocptn/nport",
  issues: "https://github.com/tuanngocptn/nport/issues",
  coffee: "https://www.buymeacoffee.com/tuanngocptn",
  license: "https://github.com/tuanngocptn/nport/blob/main/LICENSE",
  author: "https://github.com/tuanngocptn",
} as const
