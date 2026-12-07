import { readdirSync, readFileSync } from "node:fs"
import { join } from "node:path"
import { fileURLToPath } from "node:url"

import { describe, expect, it } from "vitest"

import { FAQS, FEATURES, HERO, STEPS } from "./site"

/**
 * The page's copy, against the design that specifies it.
 *
 * **This reads the mockup; it does not lint it.** `docs/mockup/README.md` rule 2 keeps that
 * directory out of every build and every artifact, and rule 1 keeps it un-editable — reading it from
 * a test is the same thing `packages/design-tokens/tokens.test.ts` has done since defect 74, and for
 * the same reason: a transcription nothing compares to the original is a transcription that drifts.
 *
 * **It exists because a word changed and nothing noticed** (defect 158). The design's *"Point NPort
 * at your own Cloudflare Worker"* had become *"…your own Cloudflare account"* in three places on
 * this site plus the docs — a sentence that describes a flow DEC-2 answered does not exist. Every
 * other tier passed: `site.test.ts` checks that nothing untrue about *shipping status* renders,
 * `visual.spec.ts` compares against a baseline recorded from the same wrong words, and the e2e
 * specs assert structure. None of them had the design to compare against.
 *
 * ## Deviating is allowed; deviating silently is not
 *
 * Most of what this site says is deliberately not the design's — the page ships before the desktop
 * app, so half the design's claims would be false today, and `site.ts` records each one. So the rule
 * is not "must match". It is **matches, or is named here with a reason**, which is the shape of
 * `tokens.test.ts`'s `NOT_TRANSCRIBED` and of the old desktop app's untranslated list.
 */
/**
 * The design's copy, as one string: the markup plus the *data* its script renders from.
 *
 * **The 2026-08-18 re-export split one `.dc.html` into a runnable package.** `index.html` now carries
 * the headings and the shell; every list on the page — features, the comparison table, the install
 * commands — lives in `app.js` as a top-level `const`. A reader that took only the markup would find
 * the eyebrows and none of the cards, and would report a design that draws almost nothing.
 *
 * **Only the declarations, not the whole script.** Everything above the first `function` is data;
 * below it is rendering code, and its string literals are things like `String(s).replace(/[&<>"]/g`
 * — which this file would then dutifully report as copy the site fails to render. Sliced rather than
 * parsed, because the split is a convention the file itself keeps and a parser would be a second
 * thing to get wrong.
 */
function designCopy(prefix: string): string {
  const read = (f: string) =>
    readFileSync(fileURLToPath(new URL(`${prefix}docs/mockup/${f}`, import.meta.url)), "utf8")
  const script = read("site/app.js")
  const declarations = script
    .slice(0, script.indexOf("\nfunction "))
    .split("\n")
    // The three one-line helpers at the top of the file — `$`, `bind`, `esc` — sit above the first
    // `function` and are still code. `esc` is the one that shows: its body is
    // `String(s).replace(/[&<>"]/g, …)`, which reads as a quoted string and got reported as copy the
    // site fails to render. No data array in this file uses an arrow, so the arrow is the tell.
    .filter((line) => !line.includes("=>"))
    .join("\n")
  return `${read("site/index.html")}\n${declarations}`
}

const design = designCopy("../../../../")

/**
 * Copy that is ours rather than the design's, and why.
 *
 * Keyed by the title the entry carries. A title absent from here is a claim that the design wrote
 * these words, and the assertion below holds it to that.
 */
const OURS: Readonly<Record<string, string>> = {
  "No signup":
    "not in the design's grid at all — ours, and marked so in site.ts (defect 139). Titled 'No account, ever' until ADR-0105 retired the slogan",
  "Desktop app and CLI":
    "ours: the three-platform binary is gate G2 and nothing on the page said so. Titled 'Runs anywhere you do' until ADR-0105",
  "Automatic HTTPS":
    "the design says SSL; the product terminates TLS, and naming the protocol its own docs name is worth the word",
  "Three tunnels at once":
    "**the 2026-08-18 re-export dropped this card**, and it stays. The old design's version ended '…each with its own timer', a Phase 4 promise the copy already trimmed; what the card says now is the per-caller cap from .claude/DESIGN.md §1, which is the one number a visitor most needs before installing. Removing it because a re-export stopped drawing it would delete a true statement about the product to match a design that simply reorganised its grid",
  "Presets and history":
    "also dropped by the 2026-08-18 re-export, and also kept. It describes History and presets, which `apps/desktop` has built — the design moved the claim into the app's own screens rather than retiring it",
  "Live request inspector":
    "the design promises replay in the same sentence; replay is on the Deferred list, so the clause goes",
  "Replay any request":
    "ours: the clause split out of the design's inspector card, so the deferred half can be marked deferred without deferring the card that ships",
  "Pick a port":
    "the design's is 'Pick a target', a host as well as a port; forwarding to another host is deferred, and New Tunnel takes a port",
  "Share it":
    "the design's third step is 'Watch the traffic' in the inspector — Phase 4 — so this is the step true at 3.0",
}

/**
 * The design writes its own copy two ways now, so a title is matched literally.
 *
 * **The 2026-08-18 re-export ended the single `title:'…'` shape.** Features became `['Title', 'desc']`
 * pairs in `site/app.js` — positional, no key — and the three steps became plain `<h3>` markup in
 * `site/index.html`. There is no longer one pattern that finds both, so these assertions look for the
 * title itself. That is weaker: a title could in principle match a substring of unrelated prose. It
 * is the honest trade for a design that no longer labels its own fields, and the alternative — two
 * parsers keyed on two file formats — is more to get wrong than the check is worth.
 */

describe("the marketing copy against docs/mockup/site/index.html", () => {
  /**
   * **This asserted every description was the design's sentence, verbatim**, until ADR-0105 rewrote
   * them all in a plain voice: the design stays the authority on layout and on which cards exist, not
   * on wording. What it checks now is the voice rule a machine can check (`.claude/DESIGN.md` §8).
   */
  it("writes the copy without an em dash (ADR-0105)", () => {
    const prose = [
      ...HERO.headline,
      HERO.supporting,
      HERO.platforms,
      ...FEATURES.flatMap((f) => [f.title, f.description]),
      ...STEPS.flatMap((s) => [s.title, s.description]),
      ...FAQS.flatMap((f) => [f.question, f.answer]),
    ]
    expect(prose.filter((text) => text.includes("—"))).toEqual([])
  })

  it("keeps the design's feature titles verbatim, deviations included", () => {
    // Titles are the diff handle: `site.ts` says they are kept even where the claim is reworded, so
    // a reader can line the two lists up. Ours are the only ones the design does not have.
    // Three, and `site.ts` said two until this test counted them (defect 158). The third is the
    // clause the design keeps inside its inspector card.
    //
    // **Five since the 2026-08-18 re-export**, and the two additions were not invented — they were
    // *abandoned*. `Three tunnels at once` and `Presets and history` are cards the old design drew
    // and the new one does not, and both are still true of the product, so they stay and move to this
    // list instead. `OURS` carries the reason for each. A title can arrive here two ways and the
    // distinction does not change what the check does: assert the design has it, or assert it does
    // not.
    const invented = [
      "No signup",
      "Desktop app and CLI",
      "Replay any request",
      "Three tunnels at once",
      "Presets and history",
    ]
    for (const { title } of FEATURES) {
      if (invented.includes(title)) {
        expect(design, `${title} is marked as ours but the design has it`).not.toContain(title)
      } else {
        expect(design, `${title} is not a title the design writes`).toContain(title)
      }
    }
  })

  it("keeps the design's step titles", () => {
    for (const { title } of STEPS) {
      if (title in OURS) continue
      expect(design, `${title} is not a step the design writes`).toContain(title)
    }
  })

  /**
   * The sentence defect 158 was actually about.
   *
   * It is in the CTA rather than in `site.ts`, so the loop above cannot see it — and that is exactly
   * why it survived: copy living in a component is copy no data-driven check reads.
   */
  it("says Worker, not account, in the sentence the design writes twice", () => {
    const cta = readFileSync(
      fileURLToPath(new URL("../components/sections/closing-cta.tsx", import.meta.url)),
      "utf8",
    )
    expect(design).toContain("Point NPort at your own Cloudflare Worker")
    expect(cta).toContain("point NPort at your own Cloudflare Worker")
    // An account is not a thing `--backend` can be pointed at, and DEC-2 answered that connecting
    // one does not make a node. Defect 57 found the same substitution in the desktop sidebar.
    //
    // **This greps the file, so a comment in it quoting the wrong sentence fails the test** — which
    // is the right way round, and is why `closing-cta.tsx` describes the old wording instead of
    // quoting it. Defect 82 hit the same edge from the other side, in the old desktop app's i18n.
    expect(cta).not.toContain("at your own Cloudflare account")
  })
})

/**
 * The other direction: every string the design draws is on the page, or owed to a named task.
 *
 * The block above checks **our** copy against the design and catches a word that changed. This
 * catches an element that was never built — the failure mode that looks exactly like a finished page.
 * The Tauri desktop app had the same check on its window, written first; this is the half the site
 * was missing (defect 160).
 *
 * Comments are stripped and whitespace flattened before the search, and both matter. A docblock
 * explaining an absence contains the string it explains, and this site's copy lives in JSX, where the
 * formatter wraps a long sentence across lines — without flattening, two sentences that *are* on the
 * page read as missing.
 */
const SRC = fileURLToPath(new URL("..", import.meta.url))

function designStrings(): string[] {
  const html = design
    .replace(/<script[\s\S]*?<\/script>/g, "")
    .replace(/<style[\s\S]*?<\/style>/g, "")
  const seen = new Set<string>()
  for (const match of html.matchAll(/>([^<>{}]+)</g)) {
    const text = (match[1] ?? "").replace(/\s+/g, " ").trim()
    if (text.length >= 3 && /[A-Za-z]/.test(text)) seen.add(text)
  }
  return [...seen]
}

function renderedSource(): string {
  const files: string[] = []
  const walk = (dir: string) => {
    for (const entry of readdirSync(dir, { withFileTypes: true })) {
      const full = join(dir, entry.name)
      if (entry.isDirectory()) walk(full)
      // The translation tables are keyed by English sentences, and a key is not English the page
      // renders: until a language is rewritten after its English (ADR-0105), it still holds the old
      // sentence, which would read here as still on the page.
      else if (full.endsWith("translations.ts") || full.includes("/reference/")) continue
      else if (/\.(tsx?|mdx)$/.test(entry.name) && !entry.name.includes(".test.")) files.push(full)
    }
  }
  walk(SRC)
  return files
    .map((file) =>
      readFileSync(file, "utf8")
        .replace(/\{\/\*[\s\S]*?\*\/\}/g, "")
        .replace(/\/\*[\s\S]*?\*\//g, "")
        .replace(/(^|[^:])\/\/.*$/gm, "$1"),
    )
    .join("\n")
    .replace(/\s+/g, " ")
}

/** Design strings the page does not render, grouped by the one thing that owes each group. */
const NOT_ON_PAGE: ReadonlyArray<{ owner: string; why: string; strings: readonly string[] }> = [
  {
    owner: "ADR-0077",
    why: "the design's request path goes through a relay node, and the relay was removed: the edge reaches the user's machine over the Cloudflare Tunnel connection nport opens. `sections/how-it-works.tsx` draws that instead",
    strings: ["Relay node"],
  },
  {
    owner: "owner, 2026-12-04",
    why: "the page sends people to the desktop app: one button for the visitor's build, and every other build and each platform's CLI in the dropdown beside it. The design's always-visible package-manager line would put the CLI level with the app; npm is in the dropdown with the other managers (owner, 2026-12-07)",
    // Not "npm" any more: the install docs say it since the npm packages (ADR-0102), and a three-letter
    // substring cannot tell the docs from the home page.
    strings: ["or install from your package manager"],
  },
  {
    owner: "SITE-8",
    why: "what the 2026-08-18 re-export adds and the page has not caught up with. **The topology chain came out of this list** — `sections/how-it-works.tsx` draws it now, which was the largest single piece. The download copy came out too, with the hero's per-platform downloads. What is left is the three reworded step cards; the page title went with the hero (ADR-0105). `Type the host and port…` and `another computer on your LAN` were blocked on a CLI that could not forward to another host; `--host` exists now (ADR-0093), so they wait only on SITE-8",
    strings: [
      "Pick a target",
      "Type the host and port your dev server runs on — this machine, a container, or another computer on your LAN.",
      "Claim any free subdomain on the fastest relay node with capacity, and it stays yours for the session.",
      "Watch the traffic",
      "Every request that hits the tunnel appears in the inspector, headers and body included.",
    ],
  },
  {
    owner: "ADR-0068",
    why: "three licence claims the design draws and the product can no longer make. DEC-6 withdrew the MIT licence, so NPort is not open source — and `docs/mockup/README.md` rule 4 is exactly this case: the design is the authority on what is on screen, never on whether a claim is true. The download CTA keeps three beats and ends with `One command.`, the footer column is retitled `Project`, and the attribution row keeps the attribution §8 requires and drops the licence",
    // **Reworded by the 2026-08-18 re-export, not withdrawn.** The old design's closing beat was
    // "Free forever. Open source. No account."; the new one is "Open source. No account. No paid
    // tier." Same claim, different sentence — so the entry follows the wording rather than being
    // deleted, which is what "nothing listed as owed is already on the page" caught when it did not.
    strings: [
      "Open source. No account. No paid tier.",
      "Open source",
      "MIT licensed · Created by Nick — Ngoc Pham",
    ],
  },
  {
    owner: "Phase 4",
    why: "two headlines that promise the desktop app and its inspector. The page ships before both, so `hero.tsx` and `features.tsx` each say what is true at 3.0 and record the design's sentence beside it",
    strings: [
      "Expose localhost over Cloudflare's edge with a real desktop app — custom subdomains, live request inspection, and the option to run every tunnel on infrastructure you own.",
      "Everything the CLI does, plus what a terminal can't show you.",
    ],
  },
  {
    owner: "ADR-0105",
    why: "the plain-voice rewrite: the mockup is the authority on layout, not wording, and these are the design's sentences the rewrite replaced",
    strings: [
      "NPort — Your tunnels, your Cloudflare, your rules",
      "Your tunnels, your Cloudflare,",
      "your rules.",
      "The real app, running right here. Click anything.",
      "Three steps, then Cloudflare does the rest.",
      "anyone, anywhere",
      "encrypted tunnel",
      "Point NPort at your own Cloudflare Worker and every tunnel runs on infrastructure you control.",
      "NPort has no paid tier. It runs on coffee.",
      "One developer maintains it and pays the server bills out of pocket. If NPort replaced a subscription for you, sending a few back keeps it free for everyone else.",
      "Localhost on the public internet, running on Cloudflare's edge.",
    ],
  },
]

describe("the page against docs/mockup/site/index.html", () => {
  const absent = (() => {
    const source = renderedSource()
    return designStrings().filter((text) => !source.includes(text))
  })()

  it("renders every string the design draws, or names the task that owes it", () => {
    const owed = new Set(NOT_ON_PAGE.flatMap((group) => group.strings))
    expect(absent.filter((text) => !owed.has(text))).toEqual([])
  })

  it("keeps the table honest: nothing listed as owed is already on the page", () => {
    const stale = NOT_ON_PAGE.flatMap((group) =>
      group.strings
        .filter((text) => !absent.includes(text))
        .map((text) => `${group.owner}: ${text}`),
    )
    expect(stale).toEqual([])
  })

  it("searches a flattened haystack, so a wrapped sentence is still one string", () => {
    // The property defect 160 was about. Two of this page's sentences are wrapped by the formatter
    // and would read as absent without it — the download CTA's, and the coffee card's.
    expect(renderedSource()).not.toMatch(/\n/)
    expect(renderedSource()).toContain(
      "If you'd rather not use the shared backend, point NPort at your own Cloudflare Worker.",
    )
  })
})
