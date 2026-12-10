import { ERROR_CODES, ERRORS, errorSlug } from "@nport/contract"
import {
  downloadUrl,
  HERO,
  LINKS,
  PLATFORMS,
  STEPS,
  shippingCompareRows,
  shippingFaqs,
  shippingFeatures,
} from "../content/site"
import { CLI, flagsOursFirst, usage } from "./cli-reference"
import { SITE_DESCRIPTION, SITE_URL } from "./seo"

export interface LlmsDoc {
  readonly href: string
  readonly title: string
  readonly description: string
}

/** The registry writes causes and actions as fragments; a list of them reads as one run-on line. */
const sentence = (text: string) => `${text.replace(/\.$/, "")}.`

/**
 * `/llms.txt` (llmstxt.org): the site as one Markdown file, for answer engines and coding assistants.
 *
 * Built from the same data the page and the JSON-LD use, so **it can claim nothing the page does not**
 * (`apps/web/CLAUDE.md` rule 2): only `shipping*()` claims, never the full arrays. A held-back feature
 * stated here would be quoted by an assistant with more confidence than any marketing page earns.
 *
 * The error registry is inlined, cause and fix, because the most likely question an assistant is asked
 * about NPort is what an error printed in someone's terminal means, and every one of those messages links
 * to a page this file now summarises in one line.
 */
export function llmsTxt(docs: readonly LlmsDoc[]): string {
  const url = (path: string) => `${SITE_URL}${path}`
  const lines = [
    "# NPort",
    "",
    `> ${SITE_DESCRIPTION}`,
    "",
    HERO.supporting,
    "",
    "## Install",
    "",
    ...PLATFORMS.map(
      (p) =>
        `- ${p.os} desktop app: ${p.builds.map((b) => `[${b.label}](${url(downloadUrl(b.target))})`).join(", ")}. CLI: ${p.clis.map((c) => `\`${c.install}\``).join(" or ")} ([Install](${url("/docs/install")}))`,
    ),
    "",
    "## How it works",
    "",
    ...STEPS.map((step) => `${step.n}. **${step.title}.** ${step.description}`),
    "",
    "## Features",
    "",
    ...shippingFeatures().map((feature) => `- **${feature.title}:** ${feature.description}`),
    "",
    "## NPort compared with ngrok",
    "",
    ...shippingCompareRows().map(
      (row) => `- ${row.feature}: NPort ${row.nport}; ngrok ${row.ngrok}`,
    ),
    "",
    "## FAQ",
    "",
    ...shippingFaqs().flatMap((faq) => [`### ${faq.question}`, "", faq.answer, ""]),
    "## Docs",
    "",
    ...docs.map((doc) => `- [${doc.title}](${url(doc.href)}): ${doc.description}`),
    "",
    "## Error codes",
    "",
    "Every error NPort prints has one of these codes and a link to its page.",
    "",
    ...ERROR_CODES.map((code) => {
      const error = ERRORS[code]
      return `- [${code}](${url(`/errors/${errorSlug(code)}`)}): ${sentence(error.cause)} Fix: ${sentence(error.action)}`
    }),
    "",
    "## Links",
    "",
    `- [Full text of every docs page](${url("/llms-full.txt")})`,
    `- [Source code](${LINKS.github})`,
    `- [Issues](${LINKS.issues})`,
    "",
  ]
  return lines.join("\n")
}

/** What `<CliTable />` renders, as Markdown: the one JSX element the docs contain. */
function cliMarkdown(): string {
  return [...CLI.positionals, ...flagsOursFirst()]
    .map((argument) => `- \`${usage(argument) || argument.id}\`: ${argument.help ?? ""}`)
    .join("\n")
}

/**
 * `/llms-full.txt`: `/llms.txt` followed by every English docs page as Markdown, so an assistant can
 * answer from the docs without fetching seven HTML pages. The sources are already Markdown; this drops
 * the `meta` export, renders the CLI table, and makes site-relative links absolute.
 */
export function llmsFullTxt(docs: readonly LlmsDoc[], sources: readonly string[]): string {
  const pages = sources.map((source) =>
    source
      .replace(/^export const meta = \{[\s\S]*?\n\}\n/, "")
      .replace("<CliTable />", cliMarkdown())
      .replaceAll("](/", `](${SITE_URL}/`)
      .trim(),
  )
  return [llmsTxt(docs), "# Docs, full text", "", ...pages.flatMap((page) => [page, ""])].join("\n")
}
