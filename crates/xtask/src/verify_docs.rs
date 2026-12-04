//! `cargo xtask verify-docs` — checks that the documentation describes the repository as it is.
//!
//! Until now this was a no-op that exited zero, which is worse than absent: CI displayed a
//! passing check that checked nothing. It missed `crates/protocol/src/h2.rs` being documented in
//! two places and existing in none.
//!
//! Four checks, each catching a class of rot that reviewers reliably miss:
//!
//! 1. **Paths in fenced layout blocks exist.** A `CLAUDE.md` that names a file which was renamed
//!    or never written sends the next reader — human or agent — looking for something imaginary.
//! 2. **Error codes round-trip.** Every code in `docs/ERRORS.md` is in the registry and vice
//!    versa, so the generated table and the authority cannot disagree.
//! 3. **Relative markdown links resolve.** A dead link in contributor docs is a dead end.
//! 4. **Every ADR is in the decision index, and every index row is an ADR.** `docs/DECISIONS.md`
//!    asks for the row itself and seven had gone missing, which makes settled decisions look
//!    unmade — the one thing that file exists to prevent.
//!
//! 5. **`CLAUDE.md` files stay inside their line caps.** Root `CLAUDE.md` states them as hard limits
//!    — "Root ≤130 lines, per-app ≤90" — and this docblock used to list them as *deliberately not
//!    checked*. That was the wrong call: when the check was finally written, **three files were over**,
//!    two of them long before anyone noticed. A stated limit nobody measures is the shape every defect
//!    in `docs/ROADMAP.md`'s list shares, and the cost of measuring it is a line count.
//!
//! 6. **`docs/SELF_HOSTING.md`'s tuning table matches `apps/node/wrangler.jsonc`.** Both that a var
//!    exists and that its documented default is the real one. Five of that table's eight rows named vars
//!    that had never existed, and one recommended a value the code rejects at runtime (defect 39). It is
//!    the narrowest check here on purpose — see [`check_self_hosting_vars`] for the general version that
//!    was prototyped and rejected.
//!
//! 7. **`docs/OPERATIONS.md`'s inventory lists every Worker the repository deploys.** That table is
//!    what someone reads during an incident, and it named two Workers where there are four — attributing
//!    `api.nport.link` to `nport-node`, which under ADR-0049 has no route at all (defect 46). The check
//!    runs in the direction that catches it: every `name` in an `apps/*/wrangler.jsonc` must appear.
//!
//! Deliberately not checked: prose accuracy, and external URLs (a network call would make CI flaky
//! and fail on someone else's outage).

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

/// Files whose fenced blocks are treated as repository layout, beyond every `CLAUDE.md`.
///
/// Only one, and it earns its place: `docs/ARCHITECTURE.md` carries a layout block and is not a
/// `CLAUDE.md`. Anything else added here should be asked the same question — is it *discoverable*
/// instead?
const EXTRA_LAYOUT_DOCS: [&str; 1] = ["docs/ARCHITECTURE.md"];

/// Every doc whose fenced blocks are checked as repository layout.
///
/// **Discovered, not listed.** This was a seven-entry const, and defect 22 in `docs/ROADMAP.md` is
/// what it cost: the list omitted two app `CLAUDE.md` files, and eleven dead
/// paths had rotted behind the gap. Adding `apps/registry/CLAUDE.md` would have been the same story a
/// second time — the file would simply not have been checked, and nothing would have said so.
///
/// A `CLAUDE.md` with no layout block contributes nothing, so scanning them all costs only the read.
/// That is the whole argument the old comment made against discovery ("only some files have one") and
/// it was the wrong way round: a file without a block is free, and a file missing from a list is a
/// silent hole.
fn layout_docs(repo: &Path) -> Result<Vec<String>, String> {
    let mut docs: BTreeSet<String> = markdown_files(repo)?
        .iter()
        .filter(|path| path.file_name().is_some_and(|name| name == "CLAUDE.md"))
        .map(|path| repo_relative(repo, path))
        .collect();
    for extra in EXTRA_LAYOUT_DOCS {
        docs.insert(extra.to_owned());
    }
    Ok(docs.into_iter().collect())
}

/// Directory names never walked when collecting markdown to check.
///
/// `.claude/worktrees` holds live git worktrees of *other* branches — checking those would report
/// another branch's problems here, which is the "fail on someone else's outage" failure this module
/// is otherwise careful to avoid.
const SKIPPED_DIRS: [&str; 5] = [".git", "node_modules", "target", "dist", "worktrees"];

pub fn run() -> Result<(), String> {
    let repo = crate::codegen::repo_root()?;
    let mut problems: Vec<String> = Vec::new();

    // **A list rather than a run of calls, so the summary can count itself** (defect 152). Every
    // check has the same signature, so nothing is lost by naming them here — and the line printed on
    // success stops being a claim nobody can check.
    type Check = fn(&Path) -> Result<Vec<String>, String>;
    const CHECKS: [Check; 17] = [
        check_layout_paths,
        check_error_codes,
        check_relative_links,
        check_decision_index,
        check_line_caps,
        check_self_hosting_vars,
        check_adr_references,
        check_source_references,
        check_adr_supersessions,
        check_operations_inventory,
        check_fixture_ledger,
        check_workspace_lints,
        check_public_workflow_secrets,
        check_applies_to,
        check_defect_citations,
        check_task_blockers,
        check_blocker_scope,
    ];

    for check in CHECKS {
        problems.extend(check(&repo)?);
    }

    if problems.is_empty() {
        // **"documentation matches the repository" was a claim this cannot make** (defect 152).
        // It runs a fixed list; the docs contain far more than that list looks at. This session
        // alone found eight documentation defects while that sentence printed on every one of them
        // — a false `next/font` claim (141), a test tier that existed nowhere (142), a conformance
        // sentence wrong in three clauses (143), an `unsafe` mechanism no crate used (144), a
        // screen count two days stale (151). The honest line is the size of the list.
        println!(
            "verify-docs: {} checks pass — the ones written, not every claim in the docs",
            CHECKS.len()
        );
        return Ok(());
    }

    for problem in &problems {
        println!("  {problem}");
    }
    Err(format!("{} documentation problem(s)", problems.len()))
}

/// Extracts path-shaped tokens from fenced code blocks and checks each one exists.
///
/// Conservative by design: a token counts as a path only if it contains a `/` or a known source
/// extension, and trailing punctuation and inline comments are stripped. The failure mode to avoid
/// is a checker nobody trusts because it cries wolf.
fn check_layout_paths(repo: &Path) -> Result<Vec<String>, String> {
    let mut problems = Vec::new();

    for doc in layout_docs(repo)? {
        let path = repo.join(&doc);
        let Ok(text) = std::fs::read_to_string(&path) else {
            problems.push(format!("{doc}: listed in verify-docs but does not exist"));
            continue;
        };
        // Layout blocks are relative to the doc's own directory, which is what makes
        // `src/h2.rs` in `crates/protocol/CLAUDE.md` mean `crates/protocol/src/h2.rs`.
        let base = path.parent().unwrap_or(repo).to_path_buf();

        // Three states, not two. A boolean gets this wrong: the *closing* fence of a ```bash block
        // also has an empty info string, so toggling on "is this a layout fence" turns scanning ON
        // at the end of a command block and treats the prose that follows as a file tree. That is
        // exactly what the first attempt did.
        let mut fence: Option<bool> = None;
        for line in text.lines() {
            if let Some(info) = line.trim_start().strip_prefix("```") {
                fence = match fence {
                    // Any fence marker closes an open fence, whatever its info string.
                    Some(_) => None,
                    // Only unlabelled and `text` fences hold layout; a ```bash fence holds
                    // commands whose arguments are not repository paths.
                    None => Some(matches!(info.trim(), "" | "text")),
                };
                continue;
            }
            if fence != Some(true) || is_command_line(line) || is_annotation(line) {
                continue;
            }
            for candidate in path_candidates(line) {
                if !exists(repo, &base, &candidate) {
                    problems.push(format!("{doc}: `{candidate}` does not exist"));
                }
            }
        }
    }

    Ok(problems)
}

/// Pulls plausible repository paths out of one line of a layout block.
/// Whether a layout line is an annotation about a file that does not exist yet.
///
/// The convention is mechanical rather than phrase-based: **wrap the path in parentheses.** A
/// planned file is worth naming in a layout block — it tells the next reader where it will go — but
/// it must be visibly distinct from a file that is there, or the block lies. Phrase-matching on
/// "not yet written" would be a checker that fails the moment someone words it differently.
fn is_annotation(line: &str) -> bool {
    line.trim_start().starts_with('(')
}

/// Whether a line is a shell command rather than a tree entry.
///
/// Layout fences and command fences both appear unlabelled in this repo, so the discriminator has
/// to be the line itself.
fn is_command_line(line: &str) -> bool {
    let trimmed = line.trim_start();
    const COMMANDS: [&str; 12] = [
        "git", "pnpm", "npm", "npx", "cargo", "curl", "node", "corepack", "rustup", "wrangler",
        "export", "cp",
    ];
    trimmed.starts_with('$')
        || trimmed.starts_with('#')
        || COMMANDS
            .iter()
            .any(|command| trimmed.starts_with(&format!("{command} ")))
}

fn path_candidates(line: &str) -> Vec<String> {
    // Tree-drawing characters and comments are noise; a layout line is typically
    // `src/quic.rs      QUIC transport (primary)`.
    let cleaned = line.replace(['│', '├', '└', '─'], " ");
    let mut out = Vec::new();

    for raw in cleaned.split_whitespace() {
        let token = raw.trim_matches(|c: char| matches!(c, '`' | ',' | ';' | ')' | '(' | '"'));
        if token.is_empty() || token.starts_with('#') || token.starts_with("//") {
            continue;
        }
        // Must look like a path, not like prose.
        // Every extension this repository actually keeps in a layout block. The list had five and
        // missed `.tsx`, `.mjs`, `.jsonc`, `.html` and `.capnp`, so a bare filename with one of those
        // was skipped rather than checked — `index.html` in the old desktop app's CLAUDE.md was the only
        // live instance and it existed, so this closed a latent gap rather than a current lie. It
        // is the same hand-maintained-list-behind-a-guarantee shape as `LAYOUT_DOCS` and `LINKED_DOCS`.
        const CHECKED_EXTENSIONS: [&str; 10] = [
            ".rs", ".ts", ".tsx", ".mjs", ".md", ".toml", ".json", ".jsonc", ".html", ".capnp",
        ];
        let looks_like_path = token.contains('/')
            || CHECKED_EXTENSIONS
                .iter()
                .any(|extension| token.ends_with(extension));
        if !looks_like_path {
            continue;
        }
        // Globs and placeholders are not checkable.
        if token.contains('*') || token.contains('<') || token.contains('{') {
            continue;
        }
        // Not repository paths, and each of these produced a false positive on the first run:
        //   `:`  — URLs (`http://localhost:8787`) and git revisions (`main:src/tunnel.ts`)
        //   `@`  — package names (`@nport/node`)
        //   `/…` — absolute routes in a diagram (`/v1/tunnels`)
        //   `.go`— cloudflared source, which lives in another repository
        //   `.`  — a leading dot is a relative marker in prose, not a tree entry
        if token.contains(':')
            || token.starts_with('@')
            || token.starts_with('/')
            || token.starts_with('.')
            || token.ends_with(".go")
        {
            continue;
        }
        // Prose with a slash: "HTTP/2", "and/or", "TCP/UDP".
        if token
            .split('/')
            .all(|part| part.chars().next().is_some_and(char::is_uppercase))
        {
            continue;
        }
        out.push(token.to_owned());
    }

    // Only the first token on a line is the path; the rest is its description.
    out.truncate(1);
    out
}

fn exists(repo: &Path, base: &Path, candidate: &str) -> bool {
    let trimmed = candidate.trim_end_matches('/');
    base.join(trimmed).exists() || repo.join(trimmed).exists()
}

/// Every code in `docs/ERRORS.md` is in `schema/errors.json`, and every code in the registry is
/// documented. Both directions, because either gap is a lie to a client author.
fn check_error_codes(repo: &Path) -> Result<Vec<String>, String> {
    let mut problems = Vec::new();

    let doc_path = repo.join("docs/ERRORS.md");
    let registry_path = repo.join("schema/errors.json");

    let doc =
        std::fs::read_to_string(&doc_path).map_err(|e| format!("reading docs/ERRORS.md: {e}"))?;
    let registry_text = std::fs::read_to_string(&registry_path)
        .map_err(|e| format!("reading schema/errors.json: {e} — run `pnpm codegen`"))?;
    let registry: serde_json::Value = serde_json::from_str(&registry_text)
        .map_err(|e| format!("parsing schema/errors.json: {e}"))?;

    let registered: BTreeSet<String> = registry
        .get("errors")
        .and_then(serde_json::Value::as_object)
        .ok_or("schema/errors.json has no `errors` object")?
        .keys()
        .cloned()
        .collect();

    // Table rows look like `| `CODE` | 409 | ...`.
    let documented: BTreeSet<String> = doc
        .lines()
        .filter_map(|line| {
            let rest = line.strip_prefix("| `")?;
            let code = rest.split('`').next()?;
            code.chars()
                .all(|c| c.is_ascii_uppercase() || c == '_' || c.is_ascii_digit())
                .then(|| code.to_owned())
        })
        .filter(|code| !code.is_empty())
        .collect();

    for code in registered.difference(&documented) {
        problems.push(format!(
            "docs/ERRORS.md: `{code}` is registered but undocumented"
        ));
    }
    for code in documented.difference(&registered) {
        problems.push(format!(
            "docs/ERRORS.md: `{code}` is documented but not in the registry"
        ));
    }

    Ok(problems)
}

/// A repository-relative path with forward slashes, whatever the platform uses natively.
///
/// Both the problem messages and the tests speak in the form the docs themselves use, so neither has
/// to translate. The first version let `to_string_lossy` through raw and the Windows job failed on
/// `docs\\ROADMAP.md` while macOS and Linux passed — a test-only break, since the checker itself was
/// correct, but a real one and only the matrix could see it.
/// Root `CLAUDE.md` is at most [`ROOT_LINE_CAP`] lines and every other one at most [`NESTED_LINE_CAP`].
///
/// The caps come from root `CLAUDE.md`'s own documentation rules, and they exist because these files
/// are read *first* by every agent and every new contributor: past a screen or two they stop being
/// navigation and start being something to skim. Enforced here rather than trusted, because they were
/// stated as hard limits and quietly exceeded by three files.
///
/// `.claude/CLAUDE.md` needs no exemption — it is ten lines. If something ever legitimately needs
/// more, raise the cap here *and* in the rule, so the two cannot disagree.
fn check_line_caps(repo: &Path) -> Result<Vec<String>, String> {
    let mut problems = Vec::new();

    for doc in markdown_files(repo)? {
        if doc.file_name().is_none_or(|name| name != "CLAUDE.md") {
            continue;
        }
        let relative = repo_relative(repo, &doc);
        let text = std::fs::read_to_string(&doc)
            .map_err(|error| format!("reading {relative}: {error}"))?;
        let lines = text.lines().count();
        let cap = if relative == "CLAUDE.md" {
            ROOT_LINE_CAP
        } else {
            NESTED_LINE_CAP
        };
        if lines > cap {
            problems.push(format!(
                "{relative}: {lines} lines, over the {cap}-line cap in root CLAUDE.md's documentation rules"
            ));
        }
    }

    Ok(problems)
}

/// From root `CLAUDE.md` § Documentation rules. Change both together or they disagree.
const ROOT_LINE_CAP: usize = 130;
const NESTED_LINE_CAP: usize = 90;

/// Every ADR in `docs/DECISIONS.md` has a row in that file's own index, and every row has an ADR.
///
/// The file states the rule itself — "New entries: next number, status `Accepted`, and a one-line
/// entry in the index" — and **seven entries had accumulated without one**, 0038 through 0044, before
/// this check existed. The index is what a reader scans to find whether a decision has been made, so
/// a decision missing from it is a decision that gets re-litigated.
///
/// Same family as the `LAYOUT_DOCS` and `LINKED_DOCS` gaps (`docs/ROADMAP.md`, defects 22 and 25),
/// and the same cure: a rule stated in prose is worth what its checker is worth. Both directions are
/// checked, because either alone rots — an index row with no ADR behind it is a promise of a decision
/// nobody wrote.
fn check_decision_index(repo: &Path) -> Result<Vec<String>, String> {
    let path = repo.join("docs/DECISIONS.md");
    let text = std::fs::read_to_string(&path)
        .map_err(|error| format!("reading {}: {error}", repo_relative(repo, &path)))?;

    let mut headings: Vec<String> = Vec::new();
    let mut rows: Vec<String> = Vec::new();
    for line in text.lines() {
        if let Some(rest) = line.strip_prefix("## ADR-") {
            headings.push(number(rest));
        } else if let Some(rest) = line.strip_prefix("| 0") {
            // The index's own rows. `| 0` rather than `|` so the header separator and any other
            // table in the file are not mistaken for one.
            rows.push(number(&format!("0{rest}")));
        }
    }

    let mut problems = Vec::new();
    for adr in &headings {
        if !rows.contains(adr) {
            problems.push(format!(
                "docs/DECISIONS.md: ADR-{adr} has no row in the index — the file's own rule asks for one"
            ));
        }
    }
    for row in &rows {
        if !headings.contains(row) {
            problems.push(format!(
                "docs/DECISIONS.md: the index lists {row} but no `## ADR-{row}` entry exists"
            ));
        }
    }
    if headings.is_empty() {
        problems
            .push("docs/DECISIONS.md: no ADR headings found — has the format changed?".to_owned());
    }
    Ok(problems)
}

/// The leading digits of `0045 — Title` or `0045 | Title |`, which is all either form shares.
fn number(rest: &str) -> String {
    rest.chars().take_while(char::is_ascii_digit).collect()
}

fn repo_relative(repo: &Path, path: &Path) -> String {
    path.strip_prefix(repo)
        .unwrap_or(path)
        .components()
        .map(|component| component.as_os_str().to_string_lossy())
        .collect::<Vec<_>>()
        .join("/")
}

/// Every markdown file in the repository, minus [`SKIPPED_DIRS`].
///
/// Discovered rather than listed. The predecessor was a three-entry `LINKED_DOCS` const standing
/// behind root `CLAUDE.md`'s claim that "every markdown link resolves" — it covered three of
/// thirty-five files, because a list is only as current as the last person who added a doc. There is
/// no per-file judgement to make here: a relative link either resolves or it does not, so the set is
/// derivable and a const was the wrong shape for it.
fn markdown_files(repo: &Path) -> Result<Vec<PathBuf>, String> {
    let mut found = Vec::new();
    let mut stack = vec![repo.to_path_buf()];

    while let Some(dir) = stack.pop() {
        let entries = std::fs::read_dir(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
        for entry in entries {
            let entry = entry.map_err(|e| format!("{}: {e}", dir.display()))?;
            let path = entry.path();
            let name = entry.file_name().to_string_lossy().into_owned();

            if path.is_dir() {
                if !SKIPPED_DIRS.contains(&name.as_str()) {
                    stack.push(path);
                }
            } else if name.ends_with(".md") {
                found.push(path);
            }
        }
    }

    found.sort();
    Ok(found)
}

/// Checks `[text](relative/path.md)` links resolve. External URLs and anchors are skipped.
fn check_relative_links(repo: &Path) -> Result<Vec<String>, String> {
    let mut problems = Vec::new();

    for path in markdown_files(repo)? {
        let doc = repo_relative(repo, &path);
        let Ok(text) = std::fs::read_to_string(&path) else {
            continue;
        };
        let base: PathBuf = path.parent().unwrap_or(repo).to_path_buf();

        for target in link_targets(&without_code(&text)) {
            // Strip an anchor; the file is what is checkable.
            let file = target.split('#').next().unwrap_or(&target);
            if file.is_empty() {
                continue;
            }
            if !base.join(file).exists() && !repo.join(file).exists() {
                problems.push(format!("{doc}: link `{target}` does not resolve"));
            }
        }
    }

    Ok(problems)
}

/// Blanks fenced blocks and inline code spans, preserving every byte position.
///
/// A `](` inside code is not a link, and the checker now reads thirty-five files rather than three, so
/// the odds of meeting one went up with it. The first was a regex in `docs/ARCHITECTURE.md`:
/// `` `^[a-z0-9]([a-z0-9-]{1,61}[a-z0-9])?$` `` — the `]` closing the first character class sits
/// against the `(` opening the group, which is `](` exactly. Reporting that as a broken link is the
/// crying-wolf failure this module is built to avoid, and the fix belongs in the scanner rather than
/// in the prose that happened to trip it.
///
/// Blanking rather than deleting, so a target's own text is untouched — `` [`foo`](bar.md) `` still
/// yields `bar.md`, because only the span between the backticks is replaced.
fn without_code(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut in_fence = false;

    for line in text.split_inclusive('\n') {
        let fence = line.trim_start().starts_with("```");
        if fence {
            in_fence = !in_fence;
        }
        if fence || in_fence {
            out.extend(line.chars().map(|c| if c == '\n' { '\n' } else { ' ' }));
            continue;
        }

        // Backtick *runs*, not single backticks. CommonMark opens a span with a run of N and closes it
        // with a run of exactly N, which is how you write a span containing a backtick — and this
        // repository's docs use that form constantly (``` `` `code` `` ```). Toggling per character made
        // a two-backtick opener cancel itself, so the span stayed visible and a placeholder inside one
        // was reported as a broken link. Caught by this checker on the very commit that added it.
        let chars: Vec<char> = line.chars().collect();
        let mut at = 0;
        while at < chars.len() {
            if chars[at] != '`' {
                out.push(chars[at]);
                at += 1;
                continue;
            }

            let run = run_length(&chars, at);
            let close = closing_run(&chars, at + run, run);
            let blank_to = close.map_or(at + run, |found| found + run);
            for c in &chars[at..blank_to] {
                out.push(if *c == '\n' { '\n' } else { ' ' });
            }
            at = blank_to;
        }
    }

    out
}

/// How many backticks start at `at`.
fn run_length(chars: &[char], at: usize) -> usize {
    chars[at..].iter().take_while(|c| **c == '`').count()
}

/// Index of the next run of *exactly* `wanted` backticks at or after `from`.
fn closing_run(chars: &[char], from: usize, wanted: usize) -> Option<usize> {
    let mut at = from;
    while at < chars.len() {
        if chars[at] == '`' {
            let run = run_length(chars, at);
            if run == wanted {
                return Some(at);
            }
            at += run;
        } else {
            at += 1;
        }
    }
    None
}

fn link_targets(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let bytes: Vec<char> = text.chars().collect();
    let mut index = 0;

    while index < bytes.len() {
        if bytes[index] == ']' && index + 1 < bytes.len() && bytes[index + 1] == '(' {
            let mut end = index + 2;
            while end < bytes.len() && bytes[end] != ')' {
                end += 1;
            }
            let target: String = bytes[index + 2..end.min(bytes.len())].iter().collect();
            let target = target.trim().to_owned();
            let external = target.starts_with("http://")
                || target.starts_with("https://")
                || target.starts_with("mailto:")
                || target.starts_with('#');
            if !external && !target.is_empty() {
                out.push(target);
            }
            index = end + 1;
            continue;
        }
        index += 1;
    }

    out
}

/// Every `ADR-NNNN` mentioned anywhere in the repository is an ADR that exists.
///
/// **Written because I broke it.** ADR-0049 was cited thirteen times across eight source files —
/// module docs, test rationales, schema comments — before a line of it was written. That is defect
/// 38's shape exactly (three files claiming a generated flag reference nothing generated), committed
/// while fixing that very class of bug, and nothing caught it: [`check_decision_index`] compares
/// `docs/DECISIONS.md` against itself, so a reference from *outside* that file is invisible to it.
///
/// Unlike the prose sweeps rejected in [`check_self_hosting_vars`], this one has no false positives to
/// weigh: `ADR-NNNN` is an identifier with exactly one spelling and one authority. Measured before
/// landing it — 49 distinct ADRs referenced across the tree, 48 written, and the single dangling one
/// was mine.
fn check_adr_references(repo: &Path) -> Result<Vec<String>, String> {
    let decisions = std::fs::read_to_string(repo.join("docs/DECISIONS.md"))
        .map_err(|error| format!("reading docs/DECISIONS.md: {error}"))?;

    let written: std::collections::BTreeSet<String> = decisions
        .lines()
        .filter_map(|line| line.strip_prefix("## ADR-"))
        .filter_map(|rest| rest.get(..4))
        .map(str::to_owned)
        .collect();

    let mut problems = Vec::new();
    let mut seen = std::collections::BTreeSet::new();

    for file in tracked_files(repo)? {
        let Ok(text) = std::fs::read_to_string(repo.join(&file)) else {
            continue;
        };
        for number in adr_numbers(&text) {
            if !written.contains(&number) && seen.insert((file.clone(), number.clone())) {
                problems.push(format!(
                    "{file} cites ADR-{number}, which is not in docs/DECISIONS.md"
                ));
            }
        }
    }
    Ok(problems)
}

/// Every file a **source comment** names still exists.
///
/// [`check_layout_paths`] does this for the layout blocks in `CLAUDE.md` files. Nothing did it for the
/// hundreds of references inside `.ts`, `.mjs`, `.rs` and `.tf` comments, which is where this repository
/// keeps most of its cross-file reasoning — "see `apps/node/src/register.ts`", "the same trap as
/// `apps/node/test/fake-cloudflare.ts`". Those rot exactly like a layout block does, and silently.
///
/// It would have earned its keep during the `apps/api` → `apps/node` rename: ninety-odd files changed by
/// substitution, and a missed comment reference would have pointed at nothing with every test green.
///
/// **Deliberately weaker than the layout check, and that is what makes it usable.** A layout block lists
/// paths relative to its own directory, so they can be resolved exactly. A comment mentions files three
/// ways — fully qualified (`apps/node/src/env.ts`), relative to itself (`forwarded.ts`), and
/// *generically* ("an app's `wrangler.jsonc`", "its `src/env.ts`") — and the third cannot be resolved at
/// all, because it does not refer to one file. So the assertion is only that **something by that name
/// exists somewhere in the repository**. That still catches the failure worth catching, a file renamed or
/// deleted while comments go on naming it, and it has no false positives to argue about — which is the
/// bar the three rejected prose sweeps in [`check_self_hosting_vars`] could not clear.
///
/// `.go` is excluded on purpose: `crates/protocol` cites the pinned cloudflared source throughout, and
/// those paths live in another repository.
fn check_source_references(repo: &Path) -> Result<Vec<String>, String> {
    const EXTENSIONS: [&str; 9] = [
        ".ts", ".tsx", ".mjs", ".rs", ".tf", ".jsonc", ".json", ".yml", ".md",
    ];
    const SCANNED: [&str; 4] = [".ts", ".mjs", ".rs", ".tf"];

    let files = tracked_files(repo)?;

    // Every basename git tracks. A reference resolves if any tracked file ends with it, which covers a
    // fully-qualified path, a bare filename, and a partial suffix like `src/env.ts` in one comparison.
    let tracked: Vec<String> = files.iter().map(|file| format!("/{file}")).collect();

    let mut problems = Vec::new();
    let mut seen = std::collections::BTreeSet::new();

    for file in &files {
        if !SCANNED.iter().any(|ext| file.ends_with(ext)) {
            continue;
        }
        let Ok(text) = std::fs::read_to_string(repo.join(file)) else {
            continue;
        };
        for raw in backticked_tokens(&text) {
            // `./dev-fake.ts` means the sibling; the leading marker is not part of the path.
            let token = raw.trim_start_matches("./").to_owned();

            // A glob stands for a set, not a file: `apps/<app>/src/env.ts` is a legitimate way to say
            // "each app's". Placeholders likewise.
            //
            // **Write that with `<app>` and not with a star.** A `*` followed by a slash closes a
            // JavaScript block comment, so qualifying a reference as `apps/` + star + `/src/env.ts`
            // inside a `/** … */` docblock terminates the comment and the rest of the paragraph becomes
            // syntax. Found by doing it to three files at once while fixing defect 42.
            if token.contains('*') || token.contains('<') || token.contains('{') {
                continue;
            }
            // Each of these produced a false positive on the first run, and each is a different way of
            // not being a repository path:
            //   `:`   — a git revision (`main:src/tunnel.ts`) or a URL
            //   `~`   — a path in the user's home (`~/.nport/nodes.json`), which is runtime, not source
            //   `\\`  — a Windows-path example, in this file's own documentation
            //   `.ts` — a bare extension, discussed as a suffix rather than named as a file
            if token.contains(':')
                || token.starts_with('~')
                || token.contains('\\')
                || token.starts_with('.')
            {
                continue;
            }
            if !EXTENSIONS.iter().any(|ext| token.ends_with(ext)) {
                continue;
            }
            // Planned files, named on purpose before they exist. The layout blocks have a mechanical
            // convention for this — wrap the path in parentheses — but prose has nowhere to put a marker
            // without reading badly, so the exception is a list. Short, and each entry has a reason:
            //   `crates/protocol/src/h2.rs`  — the HTTP/2 fallback transport (ADR-0017), Phase 1 deferred.
            //                                  Defect 40 was three documents asserting it already compiled.
            //   `protocol-canary.yml`        — the edge-change canary, Phase 3.
            //   `bar.md`                     — an example in this file's own documentation.
            //
            // A fourth entry, the desktop's tauri-specta output, was here until ADR-0056 decided that
            // file will never exist. An exemption outlives the plan it was written for silently, so it
            // goes with it — this list is for files somebody still intends to write. Its path is not
            // spelled here on purpose: naming it in backticks would make this comment the one
            // unresolved reference left in the tree.
            const PLANNED: [&str; 3] = ["h2.rs", "protocol-canary.yml", "bar.md"];
            if PLANNED.iter().any(|planned| token.ends_with(planned)) {
                continue;
            }
            let needle = format!("/{}", token.trim_start_matches('/'));
            if tracked.iter().any(|path| path.ends_with(&needle)) {
                continue;
            }
            if seen.insert((file.clone(), token.clone())) {
                problems.push(format!(
                    "{file}: a comment names `{token}`, and no tracked file has that path"
                ));
            }
        }
    }

    Ok(problems)
}

/// Every backtick-delimited token in a body of text, single backticks only.
fn backticked_tokens(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = text;
    while let Some(open) = rest.find('`') {
        let after = &rest[open + 1..];
        let Some(close) = after.find('`') else { break };
        let token = &after[..close];
        // A token with whitespace is prose in backticks, not a path.
        if !token.is_empty() && !token.contains(char::is_whitespace) {
            out.push(token.to_owned());
        }
        rest = &after[close + 1..];
    }
    out
}

/// A supersede is recorded on **both** ADRs, not just the newer one.
///
/// **Written because I broke it, again, in the same session.** ADR-0049's header said "Supersedes part
/// of ADR-0046 · Refines ADR-0031" and neither of those two said anything back: both still read
/// **Status** Accepted, and ADR-0046 went on asserting that capacity is probed — which had just stopped
/// being true. A reader landing on an ADR reads its own status; nobody greps forward for who overruled
/// it.
///
/// The direction that matters is exactly this one. A newer ADR naming an older one is the easy half,
/// because you are writing it while thinking about it. The pointer back is the half you forget, and it
/// is the half a reader needs.
///
/// Only the header lines are compared, and only for the `Supersedes`/`Refines` verbs — the prose body
/// of an ADR is allowed to mention any other ADR freely, which is what [`check_adr_references`] covers.
/// Deliberately narrow, for the reason [`check_self_hosting_vars`] gives at length: a claim with one
/// spelling and one authority can be checked, and prose cannot.
/// Nothing under `.github/workflows/ppap/` reads a secret outside the allowed set.
///
/// **That directory is mirrored into a public repository** (ADR-0057). `trigger-ci.yml` copies it
/// verbatim into `ppap`, where the files become that repository's `.github/workflows/`
/// and run on free minutes. So a `secrets.FOO` written there is not a secret in *this* repository at
/// all — it is an instruction to store `FOO` in a **public** one, and the only credential that
/// belongs there is the read-only PAT that checks this tree out.
///
/// The mistake this catches is a specific and easy one: the natural way to move a job into `ppap/`
/// is to copy it, and every deploy job in this repository carries `CLOUDFLARE_API_TOKEN`,
/// `WORKER_CF_API_TOKEN` or `TF_API_TOKEN`. Copying one of those across is a single line that reads
/// exactly like the code around it, produces no error anywhere — the workflow runs, the secret
/// resolves to the empty string, the step fails for an unrelated-looking reason — and, if somebody
/// then "fixes" it by adding the secret to ppap, hands a Cloudflare credential to a public
/// repository. Nothing else in the tree would notice: `deploy:check` reads `deploy.yml` by path, and
/// `actionlint` has no idea which repository a file is destined for.
///
/// Both spellings are checked. `secrets.NAME` is the common one; `secrets["NAME"]` is what
/// `deploy.yml` uses for names built from a Worker's own key, and `scripts/deploy-check.mjs` greps
/// for that form specifically — so it is a form somebody working in this repository has seen and
/// might reach for.
fn check_public_workflow_secrets(repo: &Path) -> Result<Vec<String>, String> {
    /// What a public repository is allowed to hold.
    ///
    /// **This list was one entry long, and it grew because the owner decided it should** (ADR-0058).
    /// `PAT_TOKEN` is read-only on this tree and write-only on commit statuses; everything else here
    /// is a real Cloudflare or Terraform credential, and their being in a public repository is a
    /// consequence taken deliberately rather than one to fix by editing this list.
    ///
    /// The check survives that decision because the failure it catches is a different one: not
    /// *these* secrets, but the **next** one, added without anyone weighing it. Every name here was
    /// argued for once. Adding a name is that argument happening again, in a diff, rather than in a
    /// workflow file nobody re-reads.
    const ALLOWED: [&str; 7] = [
        "PAT_TOKEN",
        "CLOUDFLARE_API_TOKEN",
        "CLOUDFLARE_ACCOUNT_ID",
        "WORKER_CF_API_TOKEN",
        "TF_API_TOKEN",
        "POW_SECRET",
        "IP_HASH_SECRET",
    ];
    const MIRRORED: &str = ".github/workflows/ppap/";

    let mut problems = Vec::new();

    for relative in tracked_files(repo)? {
        if !relative.starts_with(MIRRORED) {
            continue;
        }
        let Ok(body) = std::fs::read_to_string(repo.join(&relative)) else {
            continue;
        };

        for (line_number, line) in body.lines().enumerate() {
            for name in secret_names(line) {
                if !ALLOWED.contains(&name.as_str()) {
                    problems.push(format!(
                        "{relative}:{}: reads `secrets.{name}`, and this directory is mirrored into \
                         the public repository ppap. Adding a credential there is a \
                         decision, not a config change — weigh it, then add the name to ALLOWED in \
                         crates/xtask/src/verify_docs.rs",
                        line_number + 1
                    ));
                }
            }
        }
    }

    Ok(problems)
}

/// Every secret name a line references, in either `secrets.NAME` or `secrets["NAME"]` spelling.
///
/// **Only inside a `${{ … }}` expression**, which is the difference between a secret and a word.
/// `deploy.yml` builds a Worker's secret bundle in a Python snippet and indexes the dictionary it is
/// assembling as `secrets["CF_API_TOKEN"]` — the same characters, in a language GitHub never
/// evaluates, naming a *Worker* secret that Terraform generated rather than a repository secret this
/// workflow can read. A scan that missed that distinction reported it as a credential in a public
/// repository, which is alarming, wrong, and exactly the kind of false positive that gets a check
/// switched off.
fn secret_names(line: &str) -> Vec<String> {
    let mut names = Vec::new();

    for expression in expressions(line) {
        names.extend(secret_names_in_expression(expression));
    }

    names
}

/// The bodies of every `${{ … }}` on one line.
fn expressions(line: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut rest = line;
    while let Some(open) = rest.find("${{") {
        let after = &rest[open + 3..];
        let Some(close) = after.find("}}") else { break };
        out.push(&after[..close]);
        rest = &after[close + 2..];
    }
    out
}

fn secret_names_in_expression(expression: &str) -> Vec<String> {
    let mut names = Vec::new();
    let mut rest = expression;

    while let Some(at) = rest.find("secrets") {
        let after = &rest[at + "secrets".len()..];
        rest = after;

        let mut chars = after.chars();
        let name: String = match chars.next() {
            // `secrets.NAME`
            Some('.') => after[1..]
                .chars()
                .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
                .collect(),
            // `secrets["NAME"]` and `secrets['NAME']`. The quote style is not fixed by anything, so
            // both are read rather than one being assumed.
            Some('[') => {
                let inner = after[1..].trim_start();
                let Some(quote) = inner.chars().next().filter(|c| *c == '"' || *c == '\'') else {
                    continue;
                };
                inner[1..].chars().take_while(|c| *c != quote).collect()
            }
            _ => continue,
        };

        // `secrets` followed by nothing usable — `toJSON(secrets)`, or the bare word in a comment.
        // Not a reference to a named secret, so not this check's business.
        if !name.is_empty() {
            names.push(name);
        }
    }

    names
}

/// Every *"blocked by"* in `docs/TASKS.md` names a real task, and no open task waits on a finished one.
///
/// **The queue's blockers are the only thing that says what to work on**, and nothing checked them
/// (defect 172). `docs/TASKS.md` rule 1 is *"pick the first unchecked task whose blockers are all
/// checked"* — so a blocker naming a task that does not exist makes an item unpickable forever, and a
/// blocker that has since been **ticked** leaves an item that is actually ready looking blocked. The
/// second is the expensive one: work that could have started sits still, and the only way to notice is
/// for somebody to re-derive the whole dependency graph by hand.
///
/// That re-derivation is exactly what this replaces. All 52 open items were audited by hand to write
/// this, and every blocker held — which is a fact with a shelf life of one commit unless something
/// keeps checking it. OPS-2 was ticked two days later and this fired on REL-1 exactly as intended.
///
/// **It proves less than that audit implied, and defect 174 is the gap.** It reads the blockers a task
/// *names*; it cannot see a task that names none. `REL-2` never had a `Blocked by` clause at all, so
/// it passed this check silently while the audit above was being summarised as "every open task is
/// blocked" — which was false, and false in the direction that stops work from starting. A task with
/// no blocker is the *normal* case for actionable work, so this is not something to report as a
/// problem; it is a reason not to read a clean run here as "nothing is pickable".
///
/// **It reads only what the file already writes.** No new syntax: the tasks are `- [ ] **ID — …**` and
/// the dependencies are the prose phrase `Blocked by X, Y`, which is how they were already recorded.
fn check_task_blockers(repo: &Path) -> Result<Vec<String>, String> {
    let tasks = std::fs::read_to_string(repo.join("docs/TASKS.md"))
        .map_err(|error| format!("docs/TASKS.md: {error}"))?;

    let blocks = task_blocks(&tasks);

    let mut problems = Vec::new();
    for (id, done, text) in &blocks {
        if *done {
            continue;
        }
        for blocker in blockers(text) {
            match blocks.iter().find(|(other, ..)| *other == blocker) {
                None => problems.push(format!(
                    "docs/TASKS.md: {id} says it is blocked by {blocker}, which is not a task in \
                     this file"
                )),
                Some((_, true, _)) => problems.push(format!(
                    "docs/TASKS.md: {id} says it is blocked by {blocker}, which is **done** — either \
                     {id} is ready to pick up or the blocker is stale"
                )),
                Some(_) => {}
            }
        }
    }

    problems.sort();
    problems.dedup();
    Ok(problems)
}

/// Every task in `docs/TASKS.md` as `(id, done, its line plus every indented line under it)`.
///
/// Folding the continuation lines in is what lets a blocker named three lines into the prose still
/// belong to the right task — `REL-1`'s is on the sixth line of its entry.
fn task_blocks(tasks: &str) -> Vec<(String, bool, String)> {
    let mut blocks: Vec<(String, bool, String)> = Vec::new();
    for line in tasks.lines() {
        if let Some(rest) = line.strip_prefix("- [") {
            let done = rest.starts_with('x');
            if let Some(after) = rest.find("] **") {
                let id: String = rest[after + 4..]
                    .chars()
                    .take_while(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || *c == '-')
                    .collect();
                if id.contains('-') {
                    blocks.push((id, done, line.to_owned()));
                    continue;
                }
            }
        }
        if line.starts_with(char::is_whitespace)
            && let Some(last) = blocks.last_mut()
        {
            last.2.push(' ');
            last.2.push_str(line.trim());
        }
    }
    blocks
}

/// A task id split into its track and its number — `REL-12` → `("REL", 12)`.
fn track_and_number(id: &str) -> Option<(&str, u32)> {
    let (track, number) = id.rsplit_once('-')?;
    Some((track, number.parse().ok()?))
}

/// A blocker that states the *scope* of what it blocks is believed, and the queue must agree with it.
///
/// **`check_task_blockers` proved every named blocker exists and is open, and this contradiction sat
/// underneath it the whole time** (defect 174). `OPS-2` says, in its own entry:
///
/// ```text
/// Blocks REL-3 onward: the relay puts every tunnel request through a Worker, and the
/// free plan's 100k requests/day and 10 ms CPU cannot carry a data plane.
/// ```
///
/// while `REL-1` — two tasks earlier, a one-day timeboxed spike that makes a handful of requests and
/// ships nothing — ended `Blocked by OPS-2.` Both cannot be true. The reason OPS-2 gives is
/// throughput, which only a data plane reaches, so it is `REL-1`'s tag that was wrong, and the cost of
/// it being wrong was the whole queue reading as owner-blocked when its first REL task was not.
///
/// The check is deliberately narrow: it fires only when a blocker *states* a scope, and only within
/// the named track, because `Blocks REL-3 onward` says nothing about `SITE-3`. A blocker with no such
/// sentence is left entirely to `check_task_blockers`.
fn check_blocker_scope(repo: &Path) -> Result<Vec<String>, String> {
    let tasks = std::fs::read_to_string(repo.join("docs/TASKS.md"))
        .map_err(|error| format!("docs/TASKS.md: {error}"))?;
    let blocks = task_blocks(&tasks);

    // `OPS-2` → `("REL", 3)`: from REL-3 on, and nothing before it.
    let mut scopes: Vec<(&str, String, u32)> = Vec::new();
    for (id, _, text) in &blocks {
        let Some(at) = text.find("Blocks ") else {
            continue;
        };
        let rest = &text[at + "Blocks ".len()..];
        let claimed: String = rest
            .chars()
            .take_while(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || *c == '-')
            .collect();
        if !rest[claimed.len()..].trim_start().starts_with("onward") {
            continue;
        }
        if let Some((track, number)) = track_and_number(&claimed) {
            scopes.push((id, track.to_owned(), number));
        }
    }

    let mut problems = Vec::new();
    for (id, done, text) in &blocks {
        if *done {
            continue;
        }
        let Some((track, number)) = track_and_number(id) else {
            continue;
        };
        for blocker in blockers(text) {
            for (scope_owner, scope_track, scope_from) in &scopes {
                if blocker == **scope_owner && track == *scope_track && number < *scope_from {
                    problems.push(format!(
                        "docs/TASKS.md: {id} says it is blocked by {blocker}, but {blocker} says it \
                         blocks {scope_track}-{scope_from} onward — {id} comes before that, so one \
                         of the two is wrong"
                    ));
                }
            }
        }
    }

    problems.sort();
    problems.dedup();
    Ok(problems)
}

/// Task ids in a `Blocked by …` phrase, up to the sentence that ends it.
///
/// **`Gated by` counts too, because the file used both and only one was read** (defect 177). `UI-5`
/// said *"Gated by UI-1"* and `UI-18` said *"so it still waits on the relay"*; neither was a
/// `Blocked by`, so both looked dependency-free to every consumer of this function while reading as
/// plainly blocked to a person. The wording has since been normalised, and this reads the synonym as
/// well so that normalising it again is not something anyone has to remember.
///
/// Prose like *"waits on the relay"* is deliberately **not** matched: it names no task, so there is
/// nothing to resolve. The fix for that shape is to write the id, which is what UI-18 now does.
fn blockers(text: &str) -> Vec<String> {
    let mut found = Vec::new();
    let lowered = text.to_lowercase();
    for phrase in ["blocked by ", "gated by "] {
        found.extend(blockers_after(text, &lowered, phrase));
    }
    found.sort();
    found.dedup();
    found
}

fn blockers_after(text: &str, lowered: &str, phrase: &str) -> Vec<String> {
    let mut found = Vec::new();
    let mut from = 0;
    while let Some(at) = lowered[from..].find(phrase) {
        let start = from + at + phrase.len();
        // A full stop ends the clause; without that, "Blocked by OPS-4. REL-12 does X" would read
        // REL-12 as a second blocker.
        let end = text[start..]
            .find('.')
            .map_or(text.len(), |dot| start + dot);
        let mut chars = text[start..end].char_indices().peekable();
        while let Some((offset, character)) = chars.next() {
            if !character.is_ascii_uppercase() {
                continue;
            }
            let candidate: String = text[start + offset..end]
                .chars()
                .take_while(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || *c == '-')
                .collect();
            if candidate.contains('-')
                && candidate.chars().last().is_some_and(|c| c.is_ascii_digit())
            {
                found.push(candidate.clone());
                for _ in 1..candidate.len() {
                    chars.next();
                }
            }
        }
        from = start;
    }
    found
}

/// Every `defect N` cited anywhere resolves to an entry in `docs/ROADMAP.md`'s log.
///
/// **668 citations across 116 files, and nothing checked one of them** (defect 165). The log is this
/// repository's institutional memory — a comment saying *"defect 59 fixed the Rust; this moved with
/// it"* is how the next reader learns why a mirror exists — and a number pointing at nothing is worse
/// than no citation, because it reads as a reference and costs a search before it reads as a typo.
///
/// **The log is written three ways**, which is the reason this is a check and not a one-liner:
///
/// ```text
/// **164. Title**       124 entries, the current style
/// 22. **Title**         35 entries, the numbered-list style
/// **Defect 37: …**       4 entries, prose headers inside a phase section
/// ```
///
/// Auditing it by hand found sixteen dangling numbers, then four more, then none — each round was a
/// pattern that matched two of the three formats. All three are accepted here rather than normalised:
/// rewriting thirty-nine historical entries to satisfy a parser is churn against a file whose value
/// is that it was written when the thing happened.
///
/// **A fourth format needs no special handling and is caught anyway.** An entry nothing can parse is
/// an entry that defines no number, so the first citation of it dangles and this fires — which is the
/// right direction for a check to be wrong in.
fn check_defect_citations(repo: &Path) -> Result<Vec<String>, String> {
    let log = std::fs::read_to_string(repo.join("docs/ROADMAP.md"))
        .map_err(|error| format!("docs/ROADMAP.md: {error}"))?;

    let mut defined: Vec<u32> = Vec::new();
    for line in log.lines() {
        let trimmed = line.trim_start();
        // `**164. Title**` and `**Defect 37: …**`
        if let Some(rest) = trimmed.strip_prefix("**") {
            let rest = rest.strip_prefix("Defect ").unwrap_or(rest);
            let digits: String = rest.chars().take_while(char::is_ascii_digit).collect();
            let after = rest[digits.len()..].chars().next();
            if !digits.is_empty()
                && matches!(after, Some('.') | Some(':'))
                && let Ok(number) = digits.parse()
            {
                defined.push(number);
            }
        }
        // `22. **Title**`
        let digits: String = trimmed.chars().take_while(char::is_ascii_digit).collect();
        if !digits.is_empty()
            && trimmed[digits.len()..].starts_with(". **")
            && let Ok(number) = digits.parse()
        {
            defined.push(number);
        }
    }

    let mut problems = Vec::new();
    for relative in tracked_files(repo)? {
        if !relative.ends_with(".md")
            && !relative.ends_with(".rs")
            && !relative.ends_with(".ts")
            && !relative.ends_with(".tsx")
            && !relative.ends_with(".mjs")
        {
            continue;
        }
        let Ok(body) = std::fs::read_to_string(repo.join(&relative)) else {
            continue;
        };
        for number in cited_defects(&body) {
            if !defined.contains(&number) {
                problems.push(format!(
                    "{relative}: cites defect {number}, which `docs/ROADMAP.md` does not define"
                ));
            }
        }
    }

    problems.sort();
    problems.dedup();
    Ok(problems)
}

/// Numbers following `defect`/`defects`, including the `34, 35 and 37` form.
///
/// Bounded by magnitude so a date is never read as a citation — see the comment at the bound.
fn cited_defects(body: &str) -> Vec<u32> {
    let mut found = Vec::new();
    let lowered = body.to_lowercase();
    let mut from = 0;
    while let Some(at) = lowered[from..].find("defect") {
        let mut rest = &lowered[from + at + "defect".len()..];
        rest = rest.strip_prefix('s').unwrap_or(rest);
        // Only a run of `<number>`, `, ` and `and ` counts, so prose after the list stops it.
        loop {
            let trimmed = rest.trim_start_matches([' ', ',']);
            let trimmed = trimmed.strip_prefix("and ").unwrap_or(trimmed);
            let digits: String = trimmed.chars().take_while(char::is_ascii_digit).collect();
            // Three digits: the log is at 165, and a four-digit number after a comma is a date. The
            // first run read `defect 162, 2026-08-14` as a citation of defect 2026. Revisit at 1000.
            if digits.is_empty() || digits.len() > 3 {
                break;
            }
            if let Ok(number) = digits.parse() {
                found.push(number);
            }
            rest = &trimmed[digits.len()..];
            if !rest.starts_with([',', ' ']) {
                break;
            }
        }
        from += at + "defect".len();
    }
    found
}

/// Every `applies_to:` glob in `docs/*.md` matches at least one tracked file.
///
/// **The frontmatter is a path claim, and nothing checked it** — `docs/DECISIONS.md` said exactly
/// that after the first one was found wrong, and then two more went stale unnoticed (defect 164).
/// Both had the same shape: `crates/cli/src/i18n/**` and `crates/core/src/connector/**`, where the
/// thing named is `i18n.rs` and `connector.rs`, a **file** rather than a directory. A `/**` glob over
/// a file matches nothing, silently.
///
/// What that costs is the definition of done: `CLAUDE.md` and `docs/CONTRIBUTING.md` both say to
/// update a doc when you touch what its globs cover, so a glob matching nothing is a doc that never
/// asks to be updated — and the two that broke cover the CLI's translations and the connector, which
/// are among the most sensitive files here.
///
/// Deliberately not a full glob engine. Only the two forms these documents use are understood, which
/// is enough to catch a path that no longer exists and cheap enough to stay obviously correct.
fn check_applies_to(repo: &Path) -> Result<Vec<String>, String> {
    let tracked = tracked_files(repo)?;
    let mut problems = Vec::new();

    let docs: Vec<String> = tracked
        .iter()
        .filter(|file| file.starts_with("docs/") && file.ends_with(".md"))
        .cloned()
        .collect();

    for doc in docs {
        let Ok(body) = std::fs::read_to_string(repo.join(&doc)) else {
            continue;
        };
        let Some(front) = body
            .strip_prefix("---\n")
            .and_then(|rest| rest.split("\n---").next())
        else {
            continue;
        };
        if !front.contains("applies_to:") {
            continue;
        }

        for line in front.lines() {
            let Some(entry) = line.trim().strip_prefix("- ") else {
                continue;
            };
            let glob = entry.trim().trim_matches('"');
            if glob.is_empty() {
                continue;
            }
            if !tracked.iter().any(|file| glob_matches(glob, file)) {
                problems.push(format!(
                    "{doc}: `applies_to` glob `{glob}` matches no tracked file. A glob that matches \
                     nothing is a document nothing asks you to update"
                ));
            }
        }
    }

    Ok(problems)
}

/// The glob shapes `applies_to` actually uses, and no others.
///
/// `a/b/**` matches anything under `a/b/`, and — deliberately — **not** `a/b` itself: that is the
/// rule that makes a `/**` written over a plain file the failure it is.
///
/// A leading `**/` means "at any depth", which is how `docs/TESTING.md` reaches every `*.test.ts` in
/// the tree. Writing this by hand rather than taking a glob crate keeps the behaviour readable at the
/// one place it matters — and the first draft got the leading `**` wrong and reported two live globs
/// as dead, which is why the cases below exist.
fn glob_matches(glob: &str, file: &str) -> bool {
    if let Some(inner) = glob.strip_prefix("**/") {
        if let Some(segment) = inner.strip_suffix("/**") {
            return file.starts_with(&format!("{segment}/"))
                || file.contains(&format!("/{segment}/"));
        }
        return std::iter::once(file)
            .chain(file.match_indices('/').map(|(at, _)| &file[at + 1..]))
            .any(|tail| segment_matches(inner, tail));
    }
    if let Some(prefix) = glob.strip_suffix("/**") {
        return file.starts_with(&format!("{prefix}/"));
    }
    segment_matches(glob, file)
}

/// One `*` inside a path fragment, or no wildcard at all.
fn segment_matches(pattern: &str, candidate: &str) -> bool {
    match pattern.split_once('*') {
        Some((head, tail)) => {
            candidate.len() >= head.len() + tail.len()
                && candidate.starts_with(head)
                && candidate.ends_with(tail)
        }
        None => pattern == candidate,
    }
}

/// Every Cargo workspace member opts into `[workspace.lints]`.
///
/// **`unsafe_code = "forbid"` is declared once and inherited, and the inheriting is per crate**
/// (defect 144). `crates/CLAUDE.md` and `docs/conventions/rust.md` both described the rule as an
/// `#![forbid(unsafe_code)]` attribute, which **no crate in this repository has** — so a reader
/// auditing the claim finds nothing, and a new crate written from those docs gets the attribute and
/// omits the two lines that matter.
///
/// Omitting them is silent: the crate compiles, `unsafe` becomes allowed in it, and every other
/// workspace lint stops applying. That is the failure this catches, and it is the only one of the
/// two halves that a human can get wrong — the declaration is in one file and cannot go missing
/// quietly.
fn check_workspace_lints(repo: &Path) -> Result<Vec<String>, String> {
    let root = std::fs::read_to_string(repo.join("Cargo.toml"))
        .map_err(|error| format!("reading Cargo.toml: {error}"))?;

    let mut problems = Vec::new();
    if !root.contains("unsafe_code = \"forbid\"") {
        problems.push(
            "Cargo.toml: [workspace.lints.rust] no longer forbids unsafe_code, which \
             crates/CLAUDE.md and docs/conventions/rust.md both state as a rule"
                .to_owned(),
        );
    }

    // The members are listed in the root manifest; reading them rather than globbing means a member
    // added without being listed is Cargo's error to report, not this one's.
    let members: Vec<String> = root
        .lines()
        .skip_while(|line| !line.starts_with("members"))
        .take_while(|line| !line.starts_with(']'))
        .filter_map(|line| line.split('"').nth(1).map(str::to_owned))
        .collect();

    for member in members {
        // A glob entry (`crates/*`) names a directory of members rather than one manifest.
        let paths: Vec<std::path::PathBuf> = if let Some(parent) = member.strip_suffix("/*") {
            let Ok(entries) = std::fs::read_dir(repo.join(parent)) else {
                continue;
            };
            entries
                .filter_map(Result::ok)
                .map(|entry| entry.path().join("Cargo.toml"))
                .filter(|path| path.exists())
                .collect()
        } else {
            vec![repo.join(&member).join("Cargo.toml")]
        };

        for path in paths {
            let Ok(manifest) = std::fs::read_to_string(&path) else {
                continue;
            };
            // `[lints]` followed by `workspace = true`, in either order of surrounding keys.
            let opted_in = manifest
                .split("[lints]")
                .nth(1)
                .is_some_and(|rest| rest.trim_start().starts_with("workspace = true"));
            if !opted_in {
                problems.push(format!(
                    "{}: no `[lints]` section with `workspace = true`, so this crate does not inherit \
                     `unsafe_code = \"forbid\"` or any other workspace lint",
                    repo_relative(repo, &path),
                ));
            }

            // **The other half of the same rule** (defect 145). `docs/conventions/rust.md` asks for
            // the attribute in every crate root as well, and defect 144 asserted no crate had it
            // while five of six did — from a shell loop that answered the same for every crate,
            // which is what a broken check looks like. Both halves are checked now, so neither is
            // ever again established by hand.
            let Some(dir) = path.parent() else {
                continue;
            };
            let roots: Vec<std::path::PathBuf> = ["src/lib.rs", "src/main.rs"]
                .iter()
                .map(|name| dir.join(name))
                .filter(|root| root.exists())
                .collect();
            for root in roots {
                let Ok(body) = std::fs::read_to_string(&root) else {
                    continue;
                };
                if !body.contains("#![forbid(unsafe_code)]") {
                    problems.push(format!(
                        "{}: no `#![forbid(unsafe_code)]`, which docs/conventions/rust.md \u{a7} Safety \
                         and crates/CLAUDE.md rule 1 both ask for in every crate root",
                        repo_relative(repo, &root),
                    ));
                }
            }
        }
    }

    Ok(problems)
}

/// Every ✅ golden fixture exists, and every ⬜ one does not.
///
/// **`docs/PROTOCOL.md` claimed "every frame type has a golden fixture asserted byte-identical" while
/// two of six existed and nothing compared bytes** (defect 143). Two other documents were already
/// exact — `docs/TESTING.md` § Golden byte fixtures ticks each file, and the fixtures' own README
/// explains why the four missing ones must come from cloudflared. The false claim was the summary
/// that restated a count instead of pointing at them.
///
/// So the summary now points, and this pins the thing it points at. Capturing a fixture without
/// ticking its box fails here, and so does a tick with no file behind it — which is the direction
/// that produced the defect, three times in one sentence.
fn check_fixture_ledger(repo: &Path) -> Result<Vec<String>, String> {
    let testing = std::fs::read_to_string(repo.join("docs/TESTING.md"))
        .map_err(|error| format!("reading docs/TESTING.md: {error}"))?;

    let mut problems = Vec::new();
    for line in testing.lines() {
        let ticked = line.contains('\u{2705}');
        let owed = line.contains('\u{2b1c}');
        if !ticked && !owed {
            continue;
        }
        // The file name is the first `*.bin` token on the row; the rest is provenance or a reason.
        let Some(name) = line
            .split_whitespace()
            .find(|token| token.ends_with(".bin"))
            .map(|token| token.trim_matches(|c: char| !c.is_ascii_graphic() || c == '`'))
        else {
            continue;
        };
        let path = repo.join("crates/protocol/tests/fixtures").join(name);

        if ticked && !path.exists() {
            problems.push(format!(
                "docs/TESTING.md ticks `{name}` as captured, and \
                 crates/protocol/tests/fixtures/{name} does not exist"
            ));
        }
        if owed && path.exists() {
            problems.push(format!(
                "crates/protocol/tests/fixtures/{name} exists, and docs/TESTING.md still lists it \
                 as owed — tick it, and check whether docs/PROTOCOL.md \u{a7} Conformance now says \
                 something else that is false"
            ));
        }
    }

    Ok(problems)
}

fn check_adr_supersessions(repo: &Path) -> Result<Vec<String>, String> {
    let decisions = std::fs::read_to_string(repo.join("docs/DECISIONS.md"))
        .map_err(|error| format!("reading docs/DECISIONS.md: {error}"))?;

    // Each ADR's number paired with its header block: the `## ADR-NNNN` line and the `**Date** …` line
    // beneath it, which is where a status and its cross-references live.
    let mut headers: Vec<(String, String)> = Vec::new();
    let lines: Vec<&str> = decisions.lines().collect();
    for (index, line) in lines.iter().enumerate() {
        let Some(rest) = line.strip_prefix("## ADR-") else {
            continue;
        };
        let Some(number) = rest.get(..4) else {
            continue;
        };
        // The status may be on the `**Date**` line or in a `**Status.**` paragraph a few lines down,
        // and both spellings are in use. Take the next handful of lines and look at all of them.
        let block = lines[index..lines.len().min(index + 8)].join("\n");
        headers.push((number.to_owned(), block));
    }

    let mut problems = Vec::new();

    for (number, block) in &headers {
        // **A verb this check does not know is silently skipped, which is how five references went
        // one-way** (defect 136). The forward list was `["Supersedes", "Refines"]` and every
        // cross-reference written since ADR-0052 says `Amends` — seven of them, the file's most-used
        // verb, invisible to the check whose whole job is this. Reading the vocabulary off the file
        // rather than hardcoding it is what stops the next new word from doing it again: an unknown
        // one fails here instead of passing quietly.
        for verb in bolded_before_adr(block) {
            if !FORWARD_VERBS.contains(&verb.as_str()) && !BACKWARD_VERBS.contains(&verb.as_str()) {
                problems.push(format!(
                    "docs/DECISIONS.md: ADR-{number}'s header says \"**{verb}** ADR-…\", and \
                     `check_adr_supersessions` knows neither direction for that word — add it to \
                     FORWARD_VERBS or BACKWARD_VERBS in crates/xtask/src/verify_docs.rs, or the \
                     reference is checked by nothing",
                ));
            }
        }

        for verb in FORWARD_VERBS {
            for target in cross_referenced(block, verb) {
                if &target == number {
                    continue;
                }
                let Some((_, other)) = headers.iter().find(|(candidate, _)| candidate == &target)
                else {
                    // A dangling target is `check_adr_references`' business, not this one's.
                    continue;
                };
                // The older ADR has to name the newer one somewhere in its own header block. How it
                // words that is its own affair — "Superseded in part by ADR-0049", "Refined by
                // ADR-0049", "Superseded by ADR-0049, 2026-08-06" are all in the file already, and a
                // check that insisted on one phrasing would be a style rule pretending to be a
                // correctness one.
                if !other.contains(&format!("ADR-{number}")) {
                    problems.push(format!(
                        "docs/DECISIONS.md: ADR-{number} {} ADR-{target}, and ADR-{target}'s header \
                         does not mention ADR-{number} — a reader who lands on the older one is told \
                         nothing",
                        verb.to_lowercase(),
                    ));
                }
            }
        }
    }

    Ok(problems)
}

/// The verbs that point at an **older** ADR. Each one obliges that ADR to point back.
const FORWARD_VERBS: [&str; 3] = ["Supersedes", "Refines", "Amends"];

/// The verbs that are already the pointing-back half. Nothing further is owed: the forward side is
/// what this check walks, and requiring the reverse of a reverse would be the same edge twice.
///
/// **"Builds on" is here rather than in `FORWARD_VERBS` on purpose.** It names an earlier ADR whose
/// decision still stands — ADR-0069 builds on ADR-0066 without changing a word of it — so the older
/// one owes no reply. Putting it in the forward list would demand ADR-0066 name every later ADR that
/// merely agreed with it, which is a citation, not a supersession.
const BACKWARD_VERBS: [&str; 5] = [
    "Refined by",
    "Superseded by",
    "Amended by",
    "Replaced by",
    "Builds on",
];

/// Every `**Bolded phrase**` sitting immediately in front of an ADR number in one header block.
///
/// `**Status** Superseded in part by ADR-0049` does not match and is not meant to: the words there
/// are prose inside a status value, and the block containing the number is all the back-pointer half
/// needs. What this finds is the deliberate `**Verb** ADR-NNNN` form, which is the one carrying a
/// claim about the relationship.
fn bolded_before_adr(block: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut index = 0;
    while let Some(offset) = block[index..].find("**") {
        let start = index + offset + 2;
        index = start;
        let Some(close) = block[start..].find("**") else {
            break;
        };
        let verb = &block[start..start + close];
        // A verb is one or two plain words. Anything with punctuation in it is a sentence that
        // happens to be bold, and bold sentences are most of this file.
        if verb.is_empty()
            || verb.len() > 24
            || !verb.chars().all(|c| c.is_ascii_alphabetic() || c == ' ')
        {
            continue;
        }
        let rest = block[start + close + 2..].trim_start();
        let rest = rest.strip_prefix("part of ").unwrap_or(rest);
        if rest.starts_with("ADR-") {
            out.push(verb.to_owned());
        }
    }
    out
}

/// The ADR numbers following `**<verb>**` on one header block, e.g. `**Supersedes** part of ADR-0046`.
///
/// Stops at the next `·` separator or end of line, so `**Supersedes** part of ADR-0046 · **Refines**
/// ADR-0031` attributes each number to the right verb rather than to both.
fn cross_referenced(block: &str, verb: &str) -> Vec<String> {
    let marker = format!("**{verb}**");
    let mut out = Vec::new();
    let mut index = 0;
    while let Some(offset) = block[index..].find(&marker) {
        let start = index + offset + marker.len();
        let rest = &block[start..];
        let end = rest
            .find('·')
            .or_else(|| rest.find('\n'))
            .unwrap_or(rest.len());
        out.extend(adr_numbers(&rest[..end]));
        index = start;
    }
    out
}

/// The four digits after each `ADR-` in a body of text.
fn adr_numbers(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let bytes = text.as_bytes();
    let mut index = 0;
    while let Some(offset) = text[index..].find("ADR-") {
        let start = index + offset + 4;
        let digits: String = bytes
            .get(start..start + 4)
            .and_then(|slice| std::str::from_utf8(slice).ok())
            .filter(|slice| slice.chars().all(|c| c.is_ascii_digit()))
            .unwrap_or_default()
            .to_owned();
        if !digits.is_empty() {
            out.push(digits);
        }
        index = start;
    }
    out
}

/// Every file git tracks, so the check cannot be dodged by adding one.
fn tracked_files(repo: &Path) -> Result<Vec<String>, String> {
    let output = std::process::Command::new("git")
        .arg("-C")
        .arg(repo)
        .args(["ls-files"])
        .output()
        .map_err(|error| format!("running git ls-files: {error}"))?;
    if !output.status.success() {
        return Err("git ls-files failed".to_owned());
    }
    Ok(String::from_utf8_lossy(&output.stdout)
        .lines()
        .map(str::to_owned)
        .collect())
}

/// Every var in `docs/SELF_HOSTING.md`'s tuning table exists in `apps/node/wrangler.jsonc`, with the
/// default the table claims.
///
/// **This table was wrong in five of its eight rows.** It named `TUNNEL_MAX_AGE_HOURS`,
/// `HEARTBEAT_TIMEOUT_SECONDS`, `MAX_LEASES_PER_SOURCE`, `MAX_CREATES_PER_HOUR` and `RESERVED_EXTRA` —
/// none of which has ever existed — and recommended `POW_DIFFICULTY_BITS = 0`, which `worker-kit`'s
/// `MIN_BITS = 1` rejects with a `RangeError`, so following the advice broke every provision. Defect 39.
///
/// The check is narrow on purpose. The obvious general version — *every* `SCREAMING_SNAKE` token in the
/// docs must appear somewhere in the source — was prototyped and rejected: it found 12 tokens, and 10 were
/// legitimate (Phase 3 CI secrets that do not exist yet, an HTTP/2 frame name, and this page's own new
/// prose saying two vars do *not* exist). Ten exceptions is an allowlist, and an allowlist behind a
/// guarantee is the thing this file already distrusts twice over. One table with a real authority behind
/// it is checkable without one.
fn check_self_hosting_vars(repo: &Path) -> Result<Vec<String>, String> {
    let mut problems = Vec::new();

    let doc = std::fs::read_to_string(repo.join("docs/SELF_HOSTING.md"))
        .map_err(|error| format!("reading docs/SELF_HOSTING.md: {error}"))?;
    let wrangler = std::fs::read_to_string(repo.join("apps/node/wrangler.jsonc"))
        .map_err(|error| format!("reading apps/node/wrangler.jsonc: {error}"))?;

    let Some(table) = tuning_table(&doc) else {
        // Not "no rows, nothing to check": the section vanishing is how a check quietly stops checking.
        problems.push(
            "docs/SELF_HOSTING.md: no `## Tuning` section with a table — `check_self_hosting_vars` \
             is keyed on that heading and has just stopped verifying anything"
                .to_owned(),
        );
        return Ok(problems);
    };

    if table.is_empty() {
        problems.push("docs/SELF_HOSTING.md: the `## Tuning` table has no var rows".to_owned());
    }

    for (var, default) in table {
        // The top-level `vars` block is what a fresh deployment gets; `env.staging` overrides some of
        // them, which is why the documented default is compared against the top level only.
        match top_level_var(&wrangler, &var) {
            None => problems.push(format!(
                "docs/SELF_HOSTING.md § Tuning names `{var}`, which is not in apps/node/wrangler.jsonc"
            )),
            Some(actual) if actual != default => problems.push(format!(
                "docs/SELF_HOSTING.md § Tuning says `{var}` defaults to `{default}`, \
                 but apps/node/wrangler.jsonc says `{actual}`"
            )),
            Some(_) => {}
        }
    }

    Ok(problems)
}

/// The `(var, documented default)` pairs from the `## Tuning` table, or `None` if there is no such table.
///
/// Rows look like `| `LEASE_TTL_SECONDS` | `14400` | notes |`. Only the first two cells matter, and a row
/// whose first cell is not a backticked identifier is a header or a separator.
fn tuning_table(doc: &str) -> Option<Vec<(String, String)>> {
    let start = doc.find("\n## Tuning")?;
    let rest = &doc[start + 1..];
    // Stop at the next heading of the same level, so a var named in a later section is not swept in.
    let end = rest[1..]
        .find("\n## ")
        .map_or(rest.len(), |offset| offset + 1);
    let section = &rest[..end];

    let mut rows = Vec::new();
    for line in section.lines().filter(|line| line.starts_with('|')) {
        let cells: Vec<&str> = line.split('|').map(str::trim).collect();
        // `["", first, second, ...]` — a leading empty cell from the opening pipe.
        let (Some(first), Some(second)) = (cells.get(1), cells.get(2)) else {
            continue;
        };
        if let (Some(var), Some(default)) = (backticked(first), backticked(second)) {
            rows.push((var, default));
        }
    }
    Some(rows)
}

/// The contents of a cell that is exactly one backticked span, or `None`.
fn backticked(cell: &str) -> Option<String> {
    let inner = cell.strip_prefix('`')?.strip_suffix('`')?;
    if inner.is_empty() || inner.contains('`') {
        return None;
    }
    Some(inner.to_owned())
}

/// A var's value in `wrangler.jsonc`'s **first** `"vars"` block, rendered the way the table writes it.
///
/// Hand-parsed rather than deserialized because the file is JSONC — comments and trailing commas — and
/// pulling in a JSONC parser for one lookup is a dependency this crate does not otherwise need.
fn top_level_var(wrangler: &str, var: &str) -> Option<String> {
    let vars_at = wrangler.find("\"vars\"")?;
    let open = wrangler[vars_at..].find('{')? + vars_at;

    let mut depth = 0usize;
    let mut close = None;
    for (offset, character) in wrangler[open..].char_indices() {
        match character {
            '{' => depth += 1,
            '}' => {
                depth -= 1;
                if depth == 0 {
                    close = Some(open + offset);
                    break;
                }
            }
            _ => {}
        }
    }
    let block = &wrangler[open..close?];

    let needle = format!("\"{var}\"");
    for line in block.lines() {
        // Strip a trailing `// comment` so a value is not confused with prose about it.
        let code = line.split("//").next().unwrap_or(line);
        let Some(rest) = code.split_once(&needle).map(|(_, rest)| rest) else {
            continue;
        };
        // Quotes are kept, so the table shows the JSON literal: `14400` is a number and `"3.0.0"` is a
        // string, and a reader copying a value into `wrangler.jsonc` needs to know which.
        let value = rest
            .trim_start()
            .strip_prefix(':')?
            .trim()
            .trim_end_matches(',')
            .trim();
        return Some(value.to_owned());
    }
    None
}

/// Every Worker the repository deploys is named in `docs/OPERATIONS.md`'s inventory.
///
/// **The runbook listed two Workers where there are four**, and attributed `api.nport.link` to
/// `nport-node` — which under ADR-0049 declares no `routes` and cannot be curled at all. Somebody
/// working an incident would have gone looking for a Worker with no hostname while the front door,
/// `nport-gateway`, was absent from the table entirely (defect 46).
///
/// **Checked in one direction only: config → doc.** A Worker that exists and is undocumented is the
/// failure that hurts, because the reader cannot know to look for it. The reverse — a documented name
/// no config declares — is left alone deliberately, since the table legitimately carries rows for
/// things `wrangler` does not own: an R2 bucket, a Homebrew tap, a retired Pages project.
///
/// **The unit is the whole Inventory section, not a single table.** A Worker named only in the staging
/// table satisfies it — established by removing one row and watching the check stay green, which is the
/// sort of thing worth knowing about a check before trusting it. Tightening it to per-table would mean
/// deciding which table a row belongs to from its heading, and production rows describe Workers that do
/// not exist yet, so the stricter version would fail honestly-written docs.
///
/// It cannot check that the *route* beside a name is right, which was the more dangerous half of
/// defect 46. Parsing "→ `api.nport.link`" out of a prose cell and resolving it against `routes` and
/// `env.*.routes` is a small parser for one table, and the same argument [`check_self_hosting_vars`]
/// makes against the general prose sweep applies: it would earn its keep only if the table's shape
/// never changed, and a check that silently stops matching is worse than none. Naming every Worker is
/// the part that is mechanically true, so it is the part that is mechanised.
fn check_operations_inventory(repo: &Path) -> Result<Vec<String>, String> {
    let mut problems = Vec::new();

    let doc = std::fs::read_to_string(repo.join("docs/OPERATIONS.md"))
        .map_err(|error| format!("reading docs/OPERATIONS.md: {error}"))?;

    let Some(inventory) = inventory_section(&doc) else {
        // The section vanishing is how a check quietly stops checking — say so rather than pass.
        problems.push(
            "docs/OPERATIONS.md: no `## Inventory` section — `check_operations_inventory` is keyed \
             on that heading and has just stopped verifying anything"
                .to_owned(),
        );
        return Ok(problems);
    };

    let apps = repo.join("apps");
    let entries = std::fs::read_dir(&apps).map_err(|error| format!("reading apps/: {error}"))?;

    let mut names = BTreeSet::new();
    for entry in entries {
        let path = entry
            .map_err(|error| format!("reading apps/: {error}"))?
            .path()
            .join("wrangler.jsonc");
        let Ok(config) = std::fs::read_to_string(&path) else {
            // Not every app is necessarily a Worker; one with no wrangler config is skipped.
            continue;
        };
        if let Some(name) = worker_name(&config) {
            names.insert(name);
        }
    }

    if names.is_empty() {
        problems.push(
            "no apps/*/wrangler.jsonc declared a `name` — check_operations_inventory found nothing \
             to verify, which means its parser is wrong, not that there are no Workers"
                .to_owned(),
        );
    }

    for name in names {
        if !inventory.contains(&format!("`{name}`")) {
            problems.push(format!(
                "docs/OPERATIONS.md § Inventory does not mention `{name}`, which apps/*/wrangler.jsonc \
                 deploys — the runbook would send an incident responder looking for the wrong Worker"
            ));
        }
    }

    Ok(problems)
}

/// The `## Inventory` section of `docs/OPERATIONS.md`, production and staging tables together.
///
/// Runs to the next `##` rather than the next heading of any level, because the staging table is a
/// `###` subsection of Inventory and belongs to it.
fn inventory_section(doc: &str) -> Option<&str> {
    let start = doc.find("\n## Inventory")?;
    let rest = &doc[start + 1..];
    let end = rest[1..]
        .find("\n## ")
        .map_or(rest.len(), |offset| offset + 1);
    Some(&rest[..end])
}

/// The top-level `"name"` from a `wrangler.jsonc`.
///
/// Deliberately the *first* `"name"` in the file, which is the top-level one: `env.staging.name` is set
/// to the same value on purpose (the old site's wrangler config explained why), and a `services` binding also
/// carries a `name`-shaped key. Taking the first avoids both without a JSONC parser, and the top level
/// is what the inventory documents.
fn worker_name(config: &str) -> Option<String> {
    let at = config.find("\"name\"")?;
    let rest = &config[at + 6..];
    let open = rest.find('"')? + 1;
    let close = rest[open..].find('"')? + open;
    Some(rest[open..close].to_owned())
}

#[cfg(test)]
mod tests {
    /// The tuning-table parsers, on input this crate does not have to read off disk.
    ///
    /// Worth unit-testing rather than trusting the one real file: the parsers decide whether the check
    /// *runs*, and a parser that silently returns nothing is a check that silently passes — which is the
    /// failure mode `check_self_hosting_vars` exists to prevent in the first place.
    mod tuning {
        use super::super::{backticked, top_level_var, tuning_table};

        // A raw multi-line string, not a `\\`-continued one: `cargo fmt` collapses continuations onto a
        // single line and keeps their indentation, which left every table row starting with spaces
        // instead of a pipe. The parser was right and the fixture was wrong.
        const DOC: &str = r#"# Self-hosting

## Tuning

| Var | Public default | Notes |
| --- | --- | --- |
| `LEASE_TTL_SECONDS` | `14400` | four hours |
| `MIN_CLIENT_VERSION` | `"3.0.0"` | a string |

## Operating it

| `NOT_A_VAR` | `1` | in a later section |
"#;

        #[test]
        fn reads_the_var_and_its_documented_default() {
            let rows = tuning_table(DOC).expect("section found");
            assert_eq!(
                rows,
                vec![
                    ("LEASE_TTL_SECONDS".to_owned(), "14400".to_owned()),
                    ("MIN_CLIENT_VERSION".to_owned(), "\"3.0.0\"".to_owned()),
                ]
            );
        }

        #[test]
        fn stops_at_the_next_heading() {
            // A table in a later section is a different claim about a different thing. Sweeping it in
            // would make the check fail on rows it was never meant to police.
            let rows = tuning_table(DOC).expect("section found");
            assert!(!rows.iter().any(|(var, _)| var == "NOT_A_VAR"));
        }

        #[test]
        fn reports_a_missing_section_rather_than_an_empty_table() {
            assert!(tuning_table("# Self-hosting\n\n## Configuration\n").is_none());
        }

        #[test]
        fn ignores_a_header_row() {
            // `| Var | Public default |` has no backticks, so it is not a var row.
            assert_eq!(backticked("Var"), None);
            assert_eq!(
                backticked("`LEASE_TTL_SECONDS`"),
                Some("LEASE_TTL_SECONDS".to_owned())
            );
            assert_eq!(backticked("`a` and `b`"), None);
        }

        #[test]
        fn keeps_the_json_literal_so_a_string_is_distinguishable_from_a_number() {
            let wrangler = "{\n  \"vars\": {\n    \"A\": 14400,\n    \"B\": \"3.0.0\"\n  }\n}";
            assert_eq!(top_level_var(wrangler, "A"), Some("14400".to_owned()));
            assert_eq!(top_level_var(wrangler, "B"), Some("\"3.0.0\"".to_owned()));
            assert_eq!(top_level_var(wrangler, "MISSING"), None);
        }

        #[test]
        fn reads_only_the_first_vars_block() {
            // `wrangler.jsonc` has an `env.staging` block with its own `vars`, overriding some of them.
            // The documented default is what a fresh deployment gets, which is the top level.
            let wrangler = "{\n  \"vars\": { \"A\": 1 },\n  \"env\": { \"staging\": { \"vars\": { \"A\": 2 } } }\n}";
            assert_eq!(top_level_var(wrangler, "A"), Some("1".to_owned()));
        }

        #[test]
        fn ignores_a_trailing_comment() {
            let wrangler = "{\n  \"vars\": {\n    \"A\": 20, // starting difficulty\n  }\n}";
            assert_eq!(top_level_var(wrangler, "A"), Some("20".to_owned()));
        }
    }

    use super::*;

    /// The false positive that expanding the file set turned up.
    ///
    /// `[a-z0-9](` is `](` as far as a naive scan is concerned. This is the regex from
    /// `docs/ARCHITECTURE.md` §subdomain validation, verbatim.
    #[test]
    fn a_regex_in_a_code_span_is_not_a_link() {
        let text = "Validate: `^[a-z0-9]([a-z0-9-]{1,61}[a-z0-9])?$`, 3–63 characters.";

        assert!(
            link_targets(&without_code(text)).is_empty(),
            "{:?}",
            link_targets(&without_code(text))
        );
    }

    /// A double-backtick span is the idiomatic way to write code containing a backtick, and this
    /// repository's docs use it constantly. Toggling per character made the opener cancel itself.
    #[test]
    fn a_double_backtick_span_is_blanked_like_any_other() {
        let text = "the form `` [`Name`](placeholder) `` shows the syntax";

        assert!(
            link_targets(&without_code(text)).is_empty(),
            "{:?}",
            link_targets(&without_code(text))
        );
    }

    #[test]
    fn an_unterminated_backtick_does_not_swallow_the_rest_of_the_line() {
        // A stray backtick is a typo, not a licence to stop checking. Only the tick is blanked.
        let text = "oops ` and then [real](README.md)";

        assert_eq!(
            link_targets(&without_code(text)),
            vec!["README.md".to_owned()]
        );
    }

    #[test]
    fn a_link_whose_text_is_code_still_resolves() {
        // Blanking rather than deleting is what keeps this working: only the span between the
        // backticks is replaced, so the `](` that follows is still where it was.
        let text = "see [`TunnelManager`](crates/core/src/tunnel.rs) for the loop";

        assert_eq!(
            link_targets(&without_code(text)),
            vec!["crates/core/src/tunnel.rs".to_owned()]
        );
    }

    #[test]
    fn a_link_inside_a_fenced_block_is_not_checked() {
        // A fence often holds sample markdown or shell output; neither is a claim about this repo.
        let text = "before\n```\n[sample](does/not/exist.md)\n```\nafter [real](README.md)\n";

        assert_eq!(
            link_targets(&without_code(text)),
            vec!["README.md".to_owned()]
        );
    }

    #[test]
    fn external_links_and_anchors_are_skipped() {
        let text = "[a](https://x.test) [b](mailto:x@y.test) [c](#section) [d](docs/API.md)";

        assert_eq!(
            link_targets(&without_code(text)),
            vec!["docs/API.md".to_owned()]
        );
    }

    /// Proves `check_relative_links` reads the *discovered* set, not a hardcoded few.
    ///
    /// The helper test below only shows `markdown_files` walks correctly; reverting the call site to a
    /// three-entry list left it green, which is the same trap as testing a buffer's wire path and not
    /// its record. This drives the real function against a tree whose files are named nothing like the
    /// old list, so a return to one would report zero problems and fail here.
    #[test]
    fn link_checking_covers_every_discovered_file() {
        let root = std::env::temp_dir().join("nport-verify-docs-link-coverage");
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("nested")).expect("mkdir");
        std::fs::create_dir_all(root.join("node_modules")).expect("mkdir");
        std::fs::write(root.join("top.md"), "[x](gone-a.md)").expect("write");
        std::fs::write(root.join("nested/deep.md"), "[y](gone-b.md)").expect("write");
        std::fs::write(root.join("node_modules/dep.md"), "[z](gone-c.md)").expect("write");

        let problems = check_relative_links(&root).expect("check");
        let _ = std::fs::remove_dir_all(&root);

        assert_eq!(problems.len(), 2, "{problems:?}");
        assert!(
            problems.iter().any(|p| p.contains("gone-a.md")),
            "{problems:?}"
        );
        assert!(
            problems.iter().any(|p| p.contains("gone-b.md")),
            "a file below the root was not checked: {problems:?}"
        );
        assert!(
            !problems.iter().any(|p| p.contains("gone-c.md")),
            "node_modules was walked: {problems:?}"
        );
    }

    /// The inventory check fails when a deployed Worker is missing, and passes when it is not.
    ///
    /// Written against the shape of defect 46 rather than a synthetic one: the row that vanished named
    /// the front door, and its absence is what would have misdirected an incident responder.
    #[test]
    fn the_inventory_check_notices_a_worker_that_is_not_listed() {
        let full = "\n## Inventory\n\n\
             | Worker (front door) | `nport-gateway` | apps/gateway |\n\
             | Worker (node) | `nport-node` | apps/node |\n\
             \n## Secrets\n`nport-gateway` holds no credential.\n";

        assert!(inventory_section(full).is_some_and(|section| section.contains("`nport-gateway`")));

        // The section stops at the next `##`, so a name appearing only under Secrets does not count —
        // otherwise any mention anywhere in the file would satisfy the runbook's table.
        let missing = full.replace(
            "| Worker (front door) | `nport-gateway` | apps/gateway |\n",
            "",
        );
        assert!(!inventory_section(&missing).is_some_and(|s| s.contains("`nport-gateway`")));
    }

    #[test]
    fn a_worker_name_is_read_from_the_top_level_not_a_binding() {
        // `services` bindings and `env.staging` both carry a name-shaped key; the first one wins, and
        // the first one is the top-level Worker. Getting this wrong would check the wrong string.
        let config = "{\n  \"name\": \"nport-gateway\",\n  \"services\": [{ \"binding\": \"NODE\", \"service\": \"nport-node\" }],\n  \"env\": { \"staging\": { \"name\": \"nport-gateway\" } }\n}";
        assert_eq!(worker_name(config).as_deref(), Some("nport-gateway"));
    }

    /// Built with `join` so the input uses whatever separator the platform does, asserted with
    /// forward slashes because that is the form the docs are written in.
    ///
    /// This is the assertion the previous commit got wrong. It compared a `to_string_lossy` path
    /// against a forward-slash literal, which holds on macOS and Linux and fails on Windows — and the
    /// three-OS matrix is the only thing that could see it, since `cargo test` locally exercises one
    /// separator. The checker was fine; the test was not.
    #[test]
    fn a_repo_relative_path_always_uses_forward_slashes() {
        let repo = Path::new("/tmp/repo");
        let nested = repo.join("docs").join("conventions").join("rust.md");

        assert_eq!(repo_relative(repo, &nested), "docs/conventions/rust.md");
        assert_eq!(repo_relative(repo, &repo.join("README.md")), "README.md");
    }

    #[test]
    fn markdown_discovery_finds_the_docs_and_skips_the_noise() {
        // The whole point of replacing `LINKED_DOCS`: a doc added tomorrow is covered without anyone
        // remembering to list it. Asserted against the real tree, since that is what ships.
        let repo = crate::codegen::repo_root().expect("repo root");
        let found = markdown_files(&repo).expect("walk");
        let relative: Vec<String> = found.iter().map(|p| repo_relative(&repo, p)).collect();

        for expected in ["README.md", "docs/ROADMAP.md", "crates/CLAUDE.md"] {
            assert!(relative.iter().any(|p| p == expected), "missing {expected}");
        }
        assert!(
            relative.len() > 20,
            "found only {} — the walk is not reaching the tree",
            relative.len()
        );
        // Compared component by component, not as a substring: `.github/pull_request_template.md`
        // contains `.git` and is a file the walk *should* find. A substring test here would have
        // demanded the walk skip it — the same boundary mistake this checker's own path rules avoid.
        for path in &found {
            for component in path.components() {
                let name = component.as_os_str().to_string_lossy();
                assert!(
                    !SKIPPED_DIRS.contains(&name.as_ref()),
                    "walked into {name}: {}",
                    path.display()
                );
            }
        }
        assert!(
            relative
                .iter()
                .any(|p| p == ".github/pull_request_template.md"),
            "the walk should still reach .github, which merely starts with `.git`"
        );
    }

    /// The line caps are enforced, in both directions.
    ///
    /// Written after finding three files over the limit — two of them long-standing — because a cap
    /// stated as hard and measured by nobody is the shape every entry in `docs/ROADMAP.md`'s defect
    /// list shares.
    #[test]
    fn the_line_caps_are_measured_not_assumed() {
        let root = std::env::temp_dir().join("nport-verify-docs-line-caps");
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("apps/wordy")).expect("mkdir");
        std::fs::create_dir_all(root.join("apps/terse")).expect("mkdir");

        // Root is allowed more than a nested one, so a file that is fine at the root is not fine
        // below it — the assertion that the two caps are actually different.
        let hundred = "x
"
        .repeat(100);
        std::fs::write(root.join("CLAUDE.md"), &hundred).expect("write");
        std::fs::write(root.join("apps/wordy/CLAUDE.md"), &hundred).expect("write");
        std::fs::write(
            root.join("apps/terse/CLAUDE.md"),
            "x
",
        )
        .expect("write");

        let problems = check_line_caps(&root).expect("check");
        let _ = std::fs::remove_dir_all(&root);

        assert_eq!(problems.len(), 1, "{problems:?}");
        assert!(problems[0].contains("apps/wordy/CLAUDE.md"), "{problems:?}");
        assert!(problems[0].contains("100 lines"), "{problems:?}");
    }

    /// And the repository itself is inside them.
    #[test]
    fn the_repositorys_claude_files_are_inside_their_caps() {
        let repo = crate::codegen::repo_root().expect("repo root");
        assert_eq!(check_line_caps(&repo).expect("check"), Vec::<String>::new());
    }

    /// Layout checking reaches every `CLAUDE.md`, not a list of them.
    ///
    /// Defect 22 was this list omitting two files, with eleven dead paths rotted in behind the gap.
    /// Asserting discovery rather than the const is what stops a third app being added and silently
    /// going unchecked — so this drives `layout_docs` against a tree whose files are named nothing
    /// like the old seven entries.
    #[test]
    fn layout_checking_covers_every_claude_md() {
        let root = std::env::temp_dir().join("nport-verify-docs-layout-discovery");
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("apps/brand-new")).expect("mkdir");
        std::fs::create_dir_all(root.join("node_modules/dep")).expect("mkdir");
        std::fs::write(root.join("CLAUDE.md"), "root").expect("write");
        std::fs::write(root.join("apps/brand-new/CLAUDE.md"), "app").expect("write");
        std::fs::write(root.join("node_modules/dep/CLAUDE.md"), "dep").expect("write");

        let docs = layout_docs(&root).expect("discover");
        let _ = std::fs::remove_dir_all(&root);

        assert!(docs.contains(&"CLAUDE.md".to_owned()), "{docs:?}");
        assert!(
            docs.contains(&"apps/brand-new/CLAUDE.md".to_owned()),
            "a new app's guide must be checked without anyone editing this file: {docs:?}"
        );
        assert!(
            !docs.iter().any(|doc| doc.contains("node_modules")),
            "{docs:?}"
        );
    }

    /// The repository's own set, so the discovery cannot quietly find nothing.
    #[test]
    fn the_repositorys_layout_docs_include_every_app() {
        let repo = crate::codegen::repo_root().expect("repo root");
        let docs = layout_docs(&repo).expect("discover");

        for expected in [
            "CLAUDE.md",
            "crates/CLAUDE.md",
            "apps/node/CLAUDE.md",
            "apps/registry/CLAUDE.md",
            "docs/ARCHITECTURE.md",
        ] {
            assert!(
                docs.contains(&expected.to_owned()),
                "{expected} missing: {docs:?}"
            );
        }
    }

    /// Both directions of the decision-index check, against a tree built for it.
    ///
    /// Driving the real function rather than `number`, for the reason the link-coverage test above
    /// gives: a helper that parses correctly proves nothing about whether anything calls it.
    #[test]
    fn the_decision_index_check_catches_a_gap_in_either_direction() {
        let root = std::env::temp_dir().join("nport-verify-docs-decision-index");
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("docs")).expect("mkdir");
        std::fs::write(
            root.join("docs/DECISIONS.md"),
            "| # | Decision | Status |\n\
             | --- | --- | --- |\n\
             | 0001 | Listed and written | Accepted |\n\
             | 0003 | Listed but never written | Accepted |\n\
             \n\
             ## ADR-0001 — Listed and written\n\
             \n\
             ## ADR-0002 — Written but never listed\n",
        )
        .expect("write");

        let problems = check_decision_index(&root).expect("check");
        let _ = std::fs::remove_dir_all(&root);

        assert_eq!(problems.len(), 2, "{problems:?}");
        assert!(
            problems.iter().any(|p| p.contains("ADR-0002")),
            "an unlisted ADR should be reported: {problems:?}"
        );
        assert!(
            problems.iter().any(|p| p.contains("0003")),
            "an index row with no ADR should be reported: {problems:?}"
        );
        assert!(
            !problems.iter().any(|p| p.contains("0001")),
            "the one correct entry should be silent: {problems:?}"
        );
    }

    /// The real `docs/DECISIONS.md` agrees with its own index.
    ///
    /// The check above proves the function works; this proves the repository passes it, which is the
    /// assertion that would have failed for ADRs 0038–0044.
    #[test]
    fn the_repositorys_own_decision_index_is_complete() {
        let repo = crate::codegen::repo_root().expect("repo root");
        assert_eq!(
            check_decision_index(&repo).expect("check"),
            Vec::<String>::new()
        );
    }
}
