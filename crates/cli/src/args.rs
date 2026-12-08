//! Command-line parsing.
//!
//! Four of v2's defects were in this file's job, and every one of them is now a test:
//!
//! 1. **The port is positional *and* a flag.** v2 accepted only a position, so `nport -s app 3000`
//!    silently tunnelled port 8080 — the default — while printing a URL that looked right.
//! 2. **`--help` and `--version` answer immediately**, before any config read, locale resolution, or
//!    network call. v2's `nport -v` hung on a fresh install behind an interactive prompt.
//! 3. **An unknown flag is an error.** Silently ignoring one means a typo'd `--subdomian` produces a
//!    random name and no explanation.
//! 4. **Nothing prompts, ever** (ADR-0019). There is no flag here whose absence starts a
//!    conversation; anything missing has a default or is an error.

use clap::Parser;

// **No doc comment here, and that is deliberate** (defect 161). Bare `about` below takes
// `CARGO_PKG_DESCRIPTION`, so what `--help` prints — and what `cargo xtask codegen` copies into
// `schema/cli.json` — is `apps/cli/Cargo.toml`'s `description`, never this. A doc comment was here
// saying something *different* from the shipped line, read by nobody and edited by whoever thought
// they were changing the help text. One description, in the file that publishes it to npm and
// crates.io as well.
#[derive(Debug, Parser)]
#[command(
    name = "nport",
    version,
    about,
    // `-v` as well as `-V`, as v2 had: the field below replaces clap's own flag.
    disable_version_flag = true,
    // Unknown flags and missing values are errors, not guesses.
    disable_help_subcommand = true
)]
pub struct Args {
    // Positional *and* a flag on purpose: `nport 3000` is what people type, and `nport -p 3000` is
    // what they type when a flag came first. v2 accepted only the former, so `nport -s app 3000`
    // silently tunnelled the default port.
    //
    // Written as a `//` comment rather than a doc comment because clap prints doc comments in
    // `--help`, and a rationale aimed at whoever maintains this file is not what a user asked for.
    /// The local port to put online
    #[arg(value_name = "PORT")]
    pub port_positional: Option<u16>,

    /// The local port to put online.
    #[arg(short, long, value_name = "PORT")]
    pub port: Option<u16>,

    /// Send traffic to another machine on your network, by IP or name. Defaults to this machine.
    // `--host` and not `-h`: `-h` is `--help`, which must always answer (`docs/ROADMAP.md`).
    #[arg(long, value_name = "HOST")]
    pub host: Option<String>,

    /// The subdomain you want. Leave it out and nport picks one.
    #[arg(short, long, value_name = "NAME")]
    pub subdomain: Option<String>,

    /// Use a self-hosted control plane instead of the public one.
    // **A doc comment on a clap field is user-facing text twice over** (defect 131). It is what
    // `--help` prints, and `cargo xtask codegen` copies it into `schema/cli.json`, which
    // `apps/web`'s `/docs/cli` renders on the public site. This one said "and for `pnpm dev:node`",
    // so a monorepo task was published to people who installed a binary from npm and have no
    // `pnpm`. The contributor half of this flag's purpose belongs in a `//` comment — here — where
    // `Args::command()` cannot reach it.
    //
    // Setting this **skips node discovery entirely** (ADR-0031), which is what keeps every
    // self-hosted deployment and `pnpm dev:cli` working exactly as they did before federation.
    #[arg(short, long, value_name = "URL")]
    pub backend: Option<String>,

    /// The server list nport picks a server from. Ignored when `--backend` is set.
    #[arg(long, value_name = "URL")]
    pub registry: Option<String>,

    /// Use the NPort server with this id or domain instead of letting nport pick one.
    // `--node` and not `-n`: short flags are scarce and this is a rare option. `docs/FEATURES.md` §6
    // notes `-h <host>` is unavailable for the same class of reason — `-h` is `--help`.
    #[arg(long, value_name = "ID|DOMAIN")]
    pub node: Option<String>,

    /// The language nport speaks: `en`, `es`, `vibe` (casual Vietnamese, used by default on a Vietnamese system) or `vi` (plain Vietnamese). Without it, nport goes by your environment.
    // `-l` and `--language` are v2's spellings, kept so muscle memory still works.
    #[arg(short, long, visible_alias = "language", value_name = "LANG")]
    pub lang: Option<String>,

    /// Print only the tunnel's URL, for use in scripts.
    #[arg(short, long)]
    pub quiet: bool,

    /// Update nport to the latest release. If Homebrew, apt, winget or npm installed it, nport prints that tool's update command instead.
    // A flag rather than an `update` subcommand: the port is positional, and `schema/cli.json` lists
    // arguments only. It opens no tunnel, so every flag that shapes one conflicts with it (ADR-0101).
    #[arg(
        long,
        conflicts_with_all = ["port_positional", "port", "host", "subdomain", "backend", "registry", "node"]
    )]
    pub update: bool,

    /// Run as an MCP server on stdin and stdout, so an AI assistant can open and close tunnels itself.
    // A flag for the same reason as `--update`. It opens tunnels per tool call, so every flag that
    // shapes a single one conflicts; `--backend`, `--registry` and `--node` still apply to all of
    // them (ADR-0105).
    #[arg(
        long,
        conflicts_with_all = ["port_positional", "port", "host", "subdomain", "quiet", "update"]
    )]
    pub mcp: bool,

    /// Print version
    #[arg(short = 'v', short_alias = 'V', long, action = clap::ArgAction::Version)]
    pub version: Option<bool>,
}

impl Args {
    /// The port the user meant, whichever way they said it.
    ///
    /// The flag wins over the position when both are given — an explicit `-p` is the more specific
    /// statement, and disagreeing with yourself is not an error worth stopping for.
    #[must_use]
    pub fn resolved_port(&self) -> Option<u16> {
        self.port.or(self.port_positional)
    }
}

#[cfg(test)]
mod tests {
    use clap::CommandFactory as _;

    use super::*;

    fn parse(argv: &[&str]) -> Result<Args, clap::Error> {
        Args::try_parse_from(std::iter::once("nport").chain(argv.iter().copied()))
    }

    #[test]
    fn the_port_is_accepted_positionally_and_as_a_flag() {
        assert_eq!(
            parse(&["3000"]).expect("parses").resolved_port(),
            Some(3000)
        );
        assert_eq!(
            parse(&["-p", "3000"]).expect("parses").resolved_port(),
            Some(3000)
        );
        assert_eq!(
            parse(&["--port", "3000"]).expect("parses").resolved_port(),
            Some(3000)
        );
    }

    #[test]
    fn a_flag_before_the_port_does_not_swallow_it() {
        // v2's exact bug: `nport -s app 3000` tunnelled port 8080 and printed a URL that looked
        // perfectly correct.
        let args = parse(&["-s", "app", "3000"]).expect("parses");
        assert_eq!(args.resolved_port(), Some(3000));
        assert_eq!(args.subdomain.as_deref(), Some("app"));
    }

    #[test]
    fn update_opens_no_tunnel_so_it_refuses_a_port() {
        assert!(parse(&["--update"]).expect("parses").update);
        assert!(parse(&["--update", "--lang", "vi"]).expect("parses").update);
        assert!(parse(&["--update", "3000"]).is_err());
        assert!(parse(&["--update", "-s", "app"]).is_err());
    }

    #[test]
    fn mcp_refuses_the_flags_that_shape_one_tunnel() {
        assert!(parse(&["--mcp"]).expect("parses").mcp);
        assert!(parse(&["--mcp", "--lang", "vi", "-b", "http://localhost:8787"]).is_ok());
        assert!(parse(&["--mcp", "3000"]).is_err());
        assert!(parse(&["--mcp", "-s", "app"]).is_err());
        assert!(parse(&["--mcp", "--update"]).is_err());
    }

    #[test]
    fn adjacent_flags_do_not_consume_each_others_values() {
        // `-s` followed immediately by another flag: the parser must refuse rather than claim the
        // subdomain is "-l".
        assert!(parse(&["-s", "-l", "vi", "3000"]).is_err());

        let args = parse(&["-s", "app", "--lang", "vi", "3000"]).expect("parses");
        assert_eq!(args.subdomain.as_deref(), Some("app"));
        assert_eq!(args.lang.as_deref(), Some("vi"));
    }

    #[test]
    fn v2_spellings_still_parse() {
        // `-l`, `--language` and `-b` were v2's; people who used it still type them.
        for argv in [
            &["3000", "-l", "vi"][..],
            &["3000", "--language", "vi"],
            &["3000", "--lang", "vi"],
        ] {
            assert_eq!(parse(argv).expect("parses").lang.as_deref(), Some("vi"));
        }
        let args = parse(&["3000", "-b", "http://localhost:8787"]).expect("parses");
        assert_eq!(args.backend.as_deref(), Some("http://localhost:8787"));
    }

    #[test]
    fn host_is_long_only_and_leaves_help_its_short_flag() {
        let args = parse(&["80", "--host", "192.168.1.42"]).expect("parses");
        assert_eq!(args.host.as_deref(), Some("192.168.1.42"));
        assert_eq!(parse(&["3000"]).expect("parses").host, None);
        assert_eq!(
            parse(&["-h"]).expect_err("help").kind(),
            clap::error::ErrorKind::DisplayHelp
        );
    }

    #[test]
    fn an_unknown_flag_is_an_error() {
        // A typo'd `--subdomian` must not quietly produce a generated name.
        let error = parse(&["3000", "--subdomian", "app"]).expect_err("unknown flag");
        assert_eq!(error.kind(), clap::error::ErrorKind::UnknownArgument);
    }

    /// `--node` and `--registry` parse, and neither steals a short flag.
    #[test]
    fn the_federation_flags_are_long_only() {
        let args = Args::try_parse_from([
            "nport",
            "3000",
            "--node",
            "hk1",
            "--registry",
            "https://r.test",
        ])
        .expect("parses");
        assert_eq!(args.node.as_deref(), Some("hk1"));
        assert_eq!(args.registry.as_deref(), Some("https://r.test"));

        // `-n` is deliberately not taken: short flags are scarce, this is a rare option, and the same
        // reasoning is why `docs/FEATURES.md` §6 records that `-h <host>` is unavailable.
        assert!(Args::try_parse_from(["nport", "3000", "-n", "hk1"]).is_err());
    }

    /// **No flag's help mentions a command only a contributor can run** (defect 131).
    ///
    /// A doc comment on a clap field is user-facing text twice over: `--help` prints it, and
    /// `cargo xtask codegen` copies it into `schema/cli.json`, which `apps/web` renders at
    /// `/docs/cli` on the public site. `--backend` said "and for `pnpm dev:node`", so a monorepo
    /// task was published to people who installed a binary from npm and have no `pnpm`.
    ///
    /// Checked against `Args::command()` rather than the source, because that is the object both
    /// consumers read — a `//` comment beside the field is invisible to it, which is exactly where
    /// the contributor half of that sentence now lives.
    #[test]
    fn no_flag_help_names_a_contributor_command() {
        // Tools a user of the published binary does not have. `cargo` and `pnpm` are the two this
        // repo would reach for; `npm i -g nport` is fine and deliberately absent, because that is
        // how a user installs it.
        const CONTRIBUTOR_ONLY: [&str; 3] = ["pnpm ", "cargo ", "xtask"];

        let command = Args::command();
        for arg in command.get_arguments() {
            let help = arg.get_help().map(ToString::to_string).unwrap_or_default();
            for tool in CONTRIBUTOR_ONLY {
                assert!(
                    !help.contains(tool),
                    "--{} says {help:?}, which names `{tool}` — that reaches `--help` *and* the \
                     site's /docs/cli. Put the contributor half in a `//` comment instead",
                    arg.get_id()
                );
            }
        }
    }

    #[test]
    fn help_and_version_answer_without_anything_else_happening() {
        // Asserted at the parser level because that is where the guarantee lives: clap returns these
        // as errors that `main` prints and exits on, before a config file or a socket is touched.
        for flag in ["--help", "-h", "--version", "-V", "-v"] {
            let error = parse(&[flag]).expect_err("clap reports these as errors");
            assert!(
                matches!(
                    error.kind(),
                    clap::error::ErrorKind::DisplayHelp | clap::error::ErrorKind::DisplayVersion
                ),
                "{flag} produced {:?}",
                error.kind()
            );
        }
    }

    #[test]
    fn a_port_outside_the_range_is_refused_rather_than_wrapped() {
        assert!(parse(&["70000"]).is_err());
        assert!(
            parse(&["0"]).is_ok(),
            "0 is a real port to reject later, with a code"
        );
    }

    #[test]
    fn the_command_itself_is_well_formed() {
        // clap's own debug assertions: duplicate short flags, missing value names, and similar
        // mistakes that only show up at runtime otherwise.
        Args::command().debug_assert();
    }
}
