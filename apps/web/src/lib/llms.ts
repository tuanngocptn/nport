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
        `- ${p.os} desktop app: ${p.builds.map((b) => `[${b.label}](${downloadUrl(b.target)})`).join(", ")}. CLI: \`${p.cli}\`${p.setup ? ` after adding NPort's apt repository ([Getting started](${url("/docs")}))` : ""}`,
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
    "Every error NPort prints carries one of these codes and links to its page.",
    "",
    ...ERROR_CODES.map((code) => {
      const error = ERRORS[code]
      return `- [${code}](${url(`/errors/${errorSlug(code)}`)}): ${sentence(error.cause)} Fix: ${sentence(error.action)}`
    }),
    "",
    "## Links",
    "",
    `- [Source code](${LINKS.github})`,
    `- [Issues](${LINKS.issues})`,
    "",
  ]
  return lines.join("\n")
}
