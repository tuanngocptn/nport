//! The `nport` binary: parse, provision, render, stop.
//!
//! A thin binary over `nport-cli` (crates/cli), which holds the words and the rendering: everything it
//! prints comes from `nport_cli::i18n` and `nport_cli::render`, and everything it *does* comes from
//! `crates/core`, which is headless and emits events.
//!
//! The order in `main` is deliberate, and it is four of v2's defects in sequence:
//!
//! 1. **Parse first.** `--help` and `--version` answer before a config file is read, a locale is
//!    resolved, or a socket is opened. v2's `nport -v` hung on a fresh install behind a prompt.
//! 2. **Check the requested name, then probe the local port, and only then provision.** Both fail
//!    before anything is claimed. The name goes first because it is pure — refusing `-s my_app`
//!    should not depend on whether a socket answers — and because the alternative is a proof-of-work
//!    solve and a round trip spent to be told what `nport_contract::subdomain` already knows.
//!    Failing with `LOCAL_PORT_CLOSED` beats creating a tunnel to nothing and printing a URL that
//!    answers 502.
//! 3. **Never prompt** (ADR-0019). The one TTY check in this crate decides colour, never behaviour
//!    (ADR-0085): [`pretty`] picks how lines look, and nothing waits for a person to answer.
//! 4. **Shutdown is structured and re-entrant.** A second Ctrl+C exits immediately rather than
//!    firing a second delete — v2's signal handler called an async cleanup it never awaited.

#![forbid(unsafe_code)]

// The modules live in `nport-cli` (crates/cli), as the desktop app's live in `nport-ui` (ADR-0087).
// This file holds `main` and the helpers only it uses.
use nport_cli::config;

use std::io::IsTerminal as _;
use std::process::ExitCode;
use std::time::Duration;

use anstream::{eprint, eprintln, println};
use clap::Parser as _;
use nport_contract::subdomain::{RejectionReason, check_subdomain};
use nport_contract::{ClientKind, ErrorCode};
use nport_core::event::{ShutdownReason, TunnelEvent};
use nport_core::manager::TunnelConfig;
use nport_core::tunnel::Tunnel;
use tokio::sync::broadcast::error::RecvError;
use tokio::task::JoinHandle;

use nport_cli::args::Args;
use nport_cli::i18n::{Lang, Message};
use nport_cli::render::{Renderer, Stream, Verbosity};
use nport_cli::update::{self, Outcome};

/// How long the connections get to drain on Ctrl+C.
///
/// **Not the library's 30 seconds**, and `docs/PROTOCOL.md` §12 says so explicitly: a developer
/// pressing Ctrl+C expects a prompt exit, not half a minute of apparent hang. Choosing the
/// user-facing number is this crate's job, which is exactly why `core` makes it a config value
/// rather than a constant.
const SHUTDOWN_GRACE: Duration = Duration::from_secs(5);

/// The exit code for a tunnel stopped by a signal, by convention 128 + SIGINT.
const EXIT_INTERRUPTED: i32 = 130;

fn main() -> ExitCode {
    // Parsed before anything else exists — no runtime, no config, no network. `--help` and
    // `--version` are handled inside this call and never reach the code below.
    let args = match Args::try_parse() {
        Ok(args) => args,
        Err(error) => {
            // clap prints help and version to stdout, errors to stderr, each with the right exit
            // code. Re-implementing that is how a CLI ends up printing `--help` to stderr.
            let _ = error.print();
            return if error.use_stderr() {
                ExitCode::FAILURE
            } else {
                ExitCode::SUCCESS
            };
        }
    };

    let runtime = match tokio::runtime::Runtime::new() {
        Ok(runtime) => runtime,
        Err(error) => {
            eprintln!("nport: could not start ({error}) [{}]", ErrorCode::Internal);
            return ExitCode::FAILURE;
        }
    };

    let code = runtime.block_on(run(args));
    // Not a plain drop: that waits for every blocking thread, and `--mcp`'s stdin reader is one,
    // parked in a read that only the client closing stdin ends. After a SIGTERM it never would.
    // `run` has already released every lease by the time it returns.
    runtime.shutdown_background();
    code
}

async fn run(args: Args) -> ExitCode {
    // Lazily, and only now: a `--help` above never touched the disk.
    let configured = match config::load(config::path(env).as_deref()) {
        Ok(configured) => configured.unwrap_or_default(),
        Err(error) => {
            // A corrupt file is a clear error, never a silent default — a typo must not quietly
            // change what the tool does.
            //
            // **Resolved without the config, because the config is what failed.** This used to print
            // `{error}` directly, which is `thiserror`'s English Display — so `--lang es` and
            // `NPORT_LANG=vi` were both ignored on the one path where the user is already confused.
            // That is defect R20's shape (prose reaching a user outside the i18n path), and it was
            // structural: the renderer did not exist yet. It does not need the file to exist — the
            // flag and the environment are exactly the two sources a user can still set while their
            // config is broken.
            let renderer = Renderer::new(
                Lang::detect(args.lang.as_deref(), None, env, system_locale().as_deref()),
                Verbosity::Normal,
            );
            // Sentence, code, then the specific reason in parentheses — the same shape the port probe
            // below uses. The reason comes from `toml` and stays English, which is the right trade:
            // "unknown field `porrt`, expected one of …" is what makes this actionable, and it is a
            // technical detail rather than a sentence.
            eprintln!(
                "{}",
                renderer.failure(&format!("{} ({error})", renderer.error(error.code())))
            );
            return ExitCode::FAILURE;
        }
    };

    let lang = Lang::detect(
        args.lang.as_deref(),
        configured.lang.as_deref(),
        env,
        system_locale().as_deref(),
    );
    if args.mcp {
        return mcp(args, configured, lang).await;
    }

    // Resolving the executable's path touches the filesystem, so it stays off the runtime.
    let install = tokio::task::spawn_blocking(|| {
        update::this_binary().map_or(update::Install::Download, |exe| update::Install::of(&exe))
    })
    .await
    .unwrap_or(update::Install::Download);
    let renderer = Renderer::new(
        lang,
        if args.quiet {
            Verbosity::Quiet
        } else {
            Verbosity::Normal
        },
    )
    .pretty(pretty())
    .update_command(install.command());
    if renderer.is_pretty() {
        eprintln!("{}", renderer.header());
    }

    if args.update {
        return self_update(&renderer).await;
    }

    let Some(port) = args.resolved_port().or(configured.port) else {
        // Not a clap requirement, because the config file may supply it. Usage rather than a code:
        // nothing has been attempted yet — **and that is not a reason to leave it in English**, which
        // it was until defect 130. Carrying no `ErrorCode` and carrying no translation are two
        // different decisions, and only the first one was ever argued.
        eprintln!("{}", renderer.failure(renderer.say(Message::PortRequired)));
        return ExitCode::FAILURE;
    };
    if port == 0 {
        eprintln!(
            "{}",
            renderer.failure(&renderer.error(ErrorCode::LocalPortInvalid))
        );
        return ExitCode::FAILURE;
    }

    let subdomain = args.subdomain.or_else(|| configured.subdomain.clone());
    // The server would refuse this too, and it is authoritative (invariant 3) — but it would refuse
    // it *after* a challenge, a solve, and a round trip, and the answer cannot differ: the rules are
    // the contract's, mirrored in `nport_contract::subdomain` and pinned to the same fixtures.
    // Ahead of the port probe because this opens no socket, so `-s my_app` reports the name rather
    // than whichever of the two problems happened to be checked first.
    if let Some(requested) = subdomain.as_deref()
        && let Some(reason) = local_verdict(requested)
    {
        // Sentence, code, then the specific reason in parentheses — the shape the config and port
        // failures already use. The reason is the contract's own spelling, so this line reads the
        // same whether the refusal came from here or from the server's `details.reason`.
        eprintln!(
            "{}",
            renderer.failure(&format!(
                "{} ({reason})",
                renderer.error(ErrorCode::InvalidSubdomain)
            ))
        );
        return ExitCode::FAILURE;
    }

    // Before provisioning, not after. A tunnel to a port nothing is listening on is a URL that
    // answers 502, and the user is left to work out why.
    //
    // **`Tunnel::start` now probes too, and this call is still worth making** (defect 135). The
    // check belongs in `core` because `apps/desktop` needs it as much as this does, and it belongs
    // here as well because here is the only place that can put the underlying I/O error in the
    // message and the only place that can fail before discovery has asked a directory anything.
    // One implementation, two call sites — the shape that stops the two from disagreeing.
    let host = args.host;
    let probed = match nport_core::tunnel::resolve_origin(host.as_deref(), port).await {
        Ok(origin) => nport_core::tunnel::probe_local_port(origin).await,
        Err(error) => Err(error),
    };
    if let Err(error) = probed {
        eprintln!(
            "{}",
            renderer.failure(&format!(
                "{} ({error})",
                renderer.error(ErrorCode::LocalPortClosed)
            ))
        );
        return ExitCode::FAILURE;
    }

    // **`--backend` wins, and winning means skipping discovery** (ADR-0031). An explicit backend — from
    // the flag or from `~/.nport/config.toml` — is a statement about which server to use, so asking a
    // directory for one instead would be ignoring it. That is also what keeps every self-hosted
    // deployment and `pnpm dev:cli` on exactly the path they were on before federation existed.
    let config = Upstream::resolve(args.backend, args.registry, args.node, &configured).config(
        port,
        host.clone(),
        subdomain,
    );

    // The CLI attaches no inspector: it has nothing to show, and one nobody reads is overhead on
    // every request (`nport_core::inspector`).
    let starting = Tunnel::start(config, ClientKind::Cli, None);
    let started = if renderer.is_pretty() {
        spin(&renderer.creating(port), starting).await
    } else {
        starting.await
    };
    let tunnel = match started {
        Ok(tunnel) => tunnel,
        Err(error) => {
            eprintln!("{}", renderer.failure(&renderer.error(error.code())));
            return ExitCode::FAILURE;
        }
    };

    // Once the tunnel is up, so it never delays the URL; never under `--quiet`, whose output is
    // for a script (ADR-0101).
    let notice = if args.quiet {
        tokio::spawn(async { None })
    } else {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |since| since.as_secs());
        tokio::spawn(update::newer(config::update_path(env), now))
    };

    // What the banner says it forwards to, as the user wrote it.
    let origin = format!("{}:{port}", host.as_deref().unwrap_or("localhost"));
    serve(tunnel, renderer, &origin, notice).await
}

/// Where tunnels are provisioned: the flags, then `~/.nport/config.toml`, then the defaults.
#[derive(Clone)]
struct Upstream {
    backend: Option<String>,
    registry: Option<String>,
    node: Option<String>,
}

impl Upstream {
    fn resolve(
        backend: Option<String>,
        registry: Option<String>,
        node: Option<String>,
        configured: &config::Config,
    ) -> Self {
        // **`--backend` wins, and winning means skipping discovery** (ADR-0031). An explicit
        // backend — from the flag or from `~/.nport/config.toml` — is a statement about which server
        // to use, so asking a directory for one instead would be ignoring it. That is also what keeps
        // every self-hosted deployment and `pnpm dev:cli` on exactly the path they were on before
        // federation existed.
        let backend = backend.or_else(|| configured.backend.clone());
        let registry = if backend.is_some() {
            None
        } else {
            Some(
                registry
                    .or_else(|| configured.registry.clone())
                    .unwrap_or_else(|| nport_core::discovery::DEFAULT_REGISTRY.to_owned()),
            )
        };
        Self {
            backend,
            registry,
            node: node.or_else(|| configured.node.clone()),
        }
    }

    fn config(&self, port: u16, host: Option<String>, subdomain: Option<String>) -> TunnelConfig {
        TunnelConfig {
            local_port: port,
            local_host: host,
            // The **raw** request, not the normalized one. The server normalizes again and owns the
            // value that becomes a lease key; sending our version would put a second authority on
            // the path.
            subdomain,
            backend: self
                .backend
                .clone()
                .unwrap_or_else(|| nport_core::api::DEFAULT_BACKEND.to_owned()),
            registry: self.registry.clone(),
            // `None` when there is no home directory to write to, which keeps the list in memory for
            // that run rather than refusing to work. `core` resolves nothing itself.
            nodes_cache: config::nodes_path(env),
            node: self.node.clone(),
            shutdown_grace: SHUTDOWN_GRACE,
        }
    }
}

/// `nport --mcp`: serves MCP on stdio until the client closes stdin or stops it (ADR-0105). **Prints
/// nothing to stdout** — stdout is the protocol.
async fn mcp(args: Args, configured: config::Config, lang: Lang) -> ExitCode {
    let upstream = Upstream::resolve(args.backend, args.registry, args.node, &configured);
    let server = nport_cli::mcp::Server::new(
        Renderer::new(lang, Verbosity::Quiet),
        Box::new(move |port, host, subdomain| upstream.config(port, host, subdomain)),
    );
    let stdin = tokio::io::BufReader::new(tokio::io::stdin());
    match server.serve(stdin, tokio::io::stdout(), stopped()).await {
        Ok(()) => ExitCode::SUCCESS,
        // The client went away mid-reply; the tunnels are already shut down.
        Err(_) => ExitCode::FAILURE,
    }
}

/// Resolves when the client asks this process to stop rather than closing stdin: SIGTERM, SIGHUP or
/// Ctrl+C, and on Windows the console closing. The npm shim forwards SIGTERM and SIGHUP (ADR-0102).
async fn stopped() {
    /// A signal that cannot be listened for never arrives — it must not count as having arrived.
    async fn or_never<T>(signal: impl std::future::Future<Output = std::io::Result<T>>) {
        if signal.await.is_err() {
            std::future::pending::<()>().await;
        }
    }

    #[cfg(unix)]
    {
        use tokio::signal::unix::{SignalKind, signal};
        let listen = |kind| async move {
            match signal(kind) {
                Ok(mut stream) => {
                    stream.recv().await;
                }
                Err(_) => std::future::pending::<()>().await,
            }
        };
        tokio::select! {
            () = listen(SignalKind::terminate()) => {}
            () = listen(SignalKind::hangup()) => {}
            () = or_never(tokio::signal::ctrl_c()) => {}
        }
    }
    #[cfg(windows)]
    {
        let close = async {
            match tokio::signal::windows::ctrl_close() {
                Ok(mut stream) => {
                    stream.recv().await;
                }
                Err(_) => std::future::pending::<()>().await,
            }
        };
        tokio::select! {
            () = close => {}
            () = or_never(tokio::signal::ctrl_c()) => {}
        }
    }
}

/// `nport --update`: replaces a downloaded binary, or names the package manager's command.
async fn self_update(renderer: &Renderer) -> ExitCode {
    let outcome = update::self_update(std::env::temp_dir()).await;
    let (message, version, ok) = match outcome {
        Ok(Outcome::Unreleased) => (Message::UpdateUnreleased, String::new(), false),
        Ok(Outcome::Managed(install)) => {
            eprintln!(
                "{}",
                renderer.notice(
                    &renderer
                        .say(Message::UpdateManaged)
                        .replace("{command}", install.command())
                )
            );
            return ExitCode::FAILURE;
        }
        Ok(Outcome::UpToDate(version)) => (Message::UpToDate, version, true),
        Ok(Outcome::Updated(version)) => (Message::Updated, version, true),
        Err(failed) => {
            eprintln!(
                "{}",
                renderer.failure(&format!("{} ({failed})", renderer.error(failed.code())))
            );
            return ExitCode::FAILURE;
        }
    };
    let line = renderer.say(message).replace("{version}", &version);
    if ok {
        eprintln!("{}", renderer.notice(&line));
        ExitCode::SUCCESS
    } else {
        eprintln!("{}", renderer.failure(&line));
        ExitCode::FAILURE
    }
}

/// Renders events until the tunnel ends or the user stops it.
async fn serve(
    tunnel: Tunnel,
    renderer: Renderer,
    origin: &str,
    mut notice: JoinHandle<Option<(String, update::Install)>>,
) -> ExitCode {
    // The first receiver holds the whole stream: `Provisioned`, then the connections `start` waited
    // for, so the URL banner prints once every connection can serve it (defect 205).
    let mut events = tunnel.events();

    let mut ended = None;
    // The update notice waits for the banner, so it never lands above the URL.
    let mut live = false;
    let mut noticed = false;

    loop {
        tokio::select! {
            signal = tokio::signal::ctrl_c() => {
                if signal.is_err() {
                    // No signal handler available — a container without one, usually. Nothing to do
                    // but keep serving; the lease still expires on its own.
                    continue;
                }
                if renderer.is_pretty() {
                    eprint!("{}", renderer.shutdown_start());
                } else {
                    eprintln!("{}", renderer.notice(renderer.say(Message::ShuttingDown)));
                    eprintln!("{}", renderer.notice(renderer.say(Message::PressAgainToForce)));
                }
                break;
            }
            event = events.recv() => match event {
                Ok(event) => {
                    if let TunnelEvent::ShuttingDown { reason } = event {
                        ended = Some(reason);
                    }
                    let last = matches!(event, TunnelEvent::Stopped { .. });
                    show(&renderer, &event, origin);
                    live = true;
                    if last {
                        notice.abort();
                        // The tunnel ended on its own; there is nothing left to stop.
                        if renderer.is_pretty() {
                            eprintln!("{}", renderer.goodbye());
                        }
                        return match ended {
                            // Every connection gave up. Exiting non-zero is what lets a supervisor
                            // notice — a CLI that vanishes quietly is defect R1 all over again.
                            Some(ShutdownReason::ConnectionsExhausted) => ExitCode::FAILURE,
                            _ => ExitCode::SUCCESS,
                        };
                    }
                }
                // The sender is gone, or this receiver fell behind. Neither is worth ending on.
                Err(RecvError::Closed) => break,
                Err(RecvError::Lagged(_)) => {}
            },
            found = &mut notice, if live && !noticed => {
                noticed = true;
                if let Ok(Some((version, install))) = found {
                    let line = renderer
                        .say(Message::UpdateAvailable)
                        .replace("{version}", &version)
                        .replace("{command}", install.command());
                    eprintln!("{}", renderer.notice(&line));
                }
            }
        }
    }
    notice.abort();

    // A second Ctrl+C during the drain exits immediately. The lease is left to expire on its own,
    // which `docs/API.md` guarantees is safe — and waiting is precisely what someone pressing it
    // twice has just said they do not want to do. Re-entrancy is structural rather than guarded:
    // `shutdown` consumes the tunnel, so there is no second one to start.
    let forced = tokio::spawn(async {
        if tokio::signal::ctrl_c().await.is_ok() {
            std::process::exit(EXIT_INTERRUPTED);
        }
    });

    tunnel.shutdown().await;
    forced.abort();
    if renderer.is_pretty() {
        eprintln!("{}", renderer.shutdown_done());
        eprintln!("{}", renderer.goodbye());
    } else {
        eprintln!("{}", renderer.notice(renderer.say(Message::Stopped)));
    }
    ExitCode::SUCCESS
}

/// Runs `work` with a spinner on stderr, then erases the spinner's line. Pretty mode only.
///
/// Overwrites with spaces rather than an erase-line escape: `anstream`'s fallback for an old Windows
/// console translates colours and nothing else.
async fn spin<T>(message: &str, work: impl std::future::Future<Output = T>) -> T {
    const FRAMES: [char; 10] = ['⠋', '⠙', '⠹', '⠸', '⠼', '⠴', '⠦', '⠧', '⠇', '⠏'];
    let blank = " ".repeat(message.chars().count() + 6);
    let mut tick = tokio::time::interval(Duration::from_millis(80));
    let mut frames = FRAMES.iter().cycle();
    tokio::pin!(work);
    loop {
        tokio::select! {
            out = &mut work => {
                eprint!("\r{blank}\r");
                return out;
            }
            _ = tick.tick() => {
                let frame = frames.next().unwrap_or(&FRAMES[0]);
                eprint!("\r   \x1b[36m{frame}\x1b[0m {message}");
            }
        }
    }
}

/// Whether a person is watching both streams, with colour allowed.
///
/// `anstream` reads `NO_COLOR`, `CLICOLOR`, `CLICOLOR_FORCE` and `TERM=dumb` for stderr. Stdout must be
/// a terminal too: the pretty banner moves the URL to stderr, which `URL=$(nport 3000)` would lose.
fn pretty() -> bool {
    std::io::stdout().is_terminal()
        && anstream::AutoStream::choice(&std::io::stderr()) != anstream::ColorChoice::Never
}

fn show(renderer: &Renderer, event: &TunnelEvent, origin: &str) {
    // One event can produce lines on both streams — `Provisioned` puts the URL on stdout and its
    // banner on stderr, so `URL=$(nport 3000)` captures the URL and nothing else.
    for (stream, line) in renderer.event(event, origin) {
        match stream {
            Stream::Stdout => println!("{line}"),
            Stream::Stderr => eprintln!("{line}"),
        }
    }
}

/// What the client can say about a requested name **on its own**, or `None` to let the server decide.
///
/// The pre-check exists to save a round trip on an obvious mistake (`crates/CLAUDE.md` CLI rule 6's
/// sibling), and it can only do that for things that are wrong regardless of which node serves them:
/// too short, an underscore, a reserved name.
///
/// **A hostname is not one of those.** Every node has its own domain (ADR-0031), and the client does
/// not know which node it will use until discovery has run — so `myapp.nport.dev` is a perfectly good
/// claim at one node and meaningless at another. Refusing it here would be the client overruling a
/// server it has not asked yet, which is what it did before `docs/ROADMAP.md`'s defect 36: a user whose
/// tunnel was on any domain but `nport.link` could not paste their own URL back into `-s`.
///
/// So a name that looks like a hostname and does not normalize against *our* default zone is deferred.
/// One validator with one deferral rule, rather than a second lenient copy of the rules — this
/// repository has been bitten by two parsers for one format before (`docs/ROADMAP.md`, defect 17).
fn local_verdict(requested: &str) -> Option<RejectionReason> {
    match check_subdomain(requested) {
        Ok(_) => None,
        // The only reason a dotted name produces: the dots survive normalization and fail the charset
        // rule. Any other reason is zone-independent and worth reporting now.
        Err(RejectionReason::InvalidCharacters) if looks_like_a_hostname(requested) => None,
        Err(reason) => Some(reason),
    }
}

/// Whether a name looks like a hostname rather than a typo — dotted, with plausible labels.
///
/// Deliberately loose: it decides only whether to *defer*, and the server is authoritative either way.
/// Being too generous costs a round trip on a bad name; being too strict costs a user their own URL.
fn looks_like_a_hostname(requested: &str) -> bool {
    let trimmed = requested.trim().trim_end_matches('.');
    trimmed.contains('.')
        && trimmed.split('.').all(|label| {
            !label.is_empty() && label.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
        })
}

/// The process environment, as a lookup.
///
/// Everything that reads it takes one of these, so no test has to touch the real one — a global that
/// makes tests order-dependent the moment two of them disagree.
fn env(key: &str) -> Option<String> {
    std::env::var(key).ok()
}

/// The OS's language, for a first run with nothing chosen (ADR-0103).
fn system_locale() -> Option<String> {
    sys_locale::get_locale()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A config failure is reported in the user's language, not in English.
    ///
    /// The fix this pins is an ordering one: the config error used to be printed before `lang` was
    /// resolved, because resolution consulted the config — so `--lang` and `NPORT_LANG` were both
    /// ignored on the one path where the user is already puzzled. Resolution does not need the file:
    /// the flag and the environment are exactly the two sources still available when it is broken.
    #[test]
    fn a_config_failure_still_honours_the_language() {
        let no_env = |_: &str| None;

        for (flag, expected) in [("vi", "không đọc được"), ("es", "no se pudo leer")] {
            // `None` for the config's contribution, which is what `main` passes on this path.
            let renderer = Renderer::new(
                Lang::detect(Some(flag), None, no_env, None),
                Verbosity::Normal,
            );
            let line = renderer.error(nport_contract::ErrorCode::ConfigUnreadable);
            assert!(
                line.contains(expected),
                "--lang {flag} should have been honoured: {line}"
            );
        }
    }

    /// The client refuses what it can judge and defers what it cannot.
    ///
    /// Defect 36: every node has its own domain, so a hostname is only meaningful once a node is
    /// known. Refusing one here meant a user whose tunnel was on `nport.dev` could not paste their own
    /// URL into `-s` — the client overruling a server it had not asked.
    #[test]
    fn a_hostname_is_deferred_to_the_server_and_a_typo_is_not() {
        use nport_contract::subdomain::RejectionReason;

        // Zone-independent mistakes: still refused instantly, which is the whole point of the check.
        assert_eq!(
            local_verdict("my_app"),
            Some(RejectionReason::InvalidCharacters)
        );
        assert_eq!(local_verdict("ab"), Some(RejectionReason::TooShort));
        assert_eq!(local_verdict("api"), Some(RejectionReason::Reserved));
        assert_eq!(
            local_verdict("nport-abc12345"),
            Some(RejectionReason::ReservedPrefix)
        );

        // Our own zone: normalizes locally, so it is accepted without deferring.
        assert_eq!(local_verdict("myapp.nport.link"), None);
        // **Another node's zone**: the client cannot know, so it says nothing and lets the server rule.
        assert_eq!(local_verdict("myapp.nport.dev"), None);
        assert_eq!(local_verdict("myapp.tunnels.example.com"), None);

        // A dotted name that is *not* hostname-shaped is still a typo worth reporting.
        assert_eq!(
            local_verdict("my app.nport.dev"),
            Some(RejectionReason::InvalidCharacters)
        );
        assert_eq!(
            local_verdict("my_app.nport.dev"),
            Some(RejectionReason::InvalidCharacters)
        );
    }

    #[test]
    fn hostname_shaped_means_dotted_with_plausible_labels() {
        assert!(looks_like_a_hostname("myapp.nport.dev"));
        assert!(looks_like_a_hostname("a.b.c"));
        // A trailing dot is a legal FQDN.
        assert!(looks_like_a_hostname("myapp.nport.dev."));
        assert!(!looks_like_a_hostname("myapp"));
        assert!(!looks_like_a_hostname("my app.dev"));
        assert!(!looks_like_a_hostname("my_app.dev"));
        // Empty labels are not a hostname, and deferring on them would defer on `..`.
        assert!(!looks_like_a_hostname("myapp..dev"));
    }

    // **The probe's own test went with the probe** (defect 135). It is `nport_core`'s function now,
    // and `crates/core/src/tunnel.rs` asserts both directions *and* that `Tunnel::start` refuses
    // before it provisions — which is the property the published error text promises and which a
    // test on this side could never have reached.
}
