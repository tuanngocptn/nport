//! Turning events into lines.
//!
//! Every sentence the user reads is decided here or in [`crate::i18n`]. `crates/core` sends codes
//! and facts; this file is where they become words, and it is the only place that knows the
//! difference between a terminal and a WebView.
//!
//! **Colour and layout only when a person is watching** (ADR-0085). [`Renderer::pretty`] is set by
//! `main` when stdout and stderr are both terminals and `NO_COLOR` is unset; everywhere else — CI,
//! Docker, a pipe, `--quiet` — the output is the plain lines it always was. The pretty layout is v2's
//! (`main-v2:src/ui.ts`): a boxed header, a spinner while provisioning, the URL between pointers, a
//! footer, and a farewell. Only the spinner redraws, and only its own line.

use std::fmt::Write as _;

use nport_contract::ErrorCode;
use nport_core::event::{ServerLimits, ShutdownReason, TunnelEvent};

use crate::i18n::{Lang, Message, describe, text};

/// How much the CLI says.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verbosity {
    /// Everything: the URL, then each connection as it comes and goes.
    Normal,
    /// The URL on stdout and nothing else, for `$(nport 3000 --quiet)`.
    Quiet,
}

/// Renders the CLI's output.
#[derive(Debug, Clone, Copy)]
pub struct Renderer {
    lang: Lang,
    verbosity: Verbosity,
    pretty: bool,
    /// What `CLIENT_TOO_OLD` tells the user to run, which depends on who installed this copy.
    update_command: &'static str,
}

const RESET: &str = "\x1b[0m";
const BOLD: &str = "\x1b[1m";
const RED: &str = "\x1b[31m";
const GREEN: &str = "\x1b[32m";
const YELLOW: &str = "\x1b[33m";
const CYAN: &str = "\x1b[36m";
const GRAY: &str = "\x1b[90m";

pub(crate) const GITHUB_URL: &str = env!("CARGO_PKG_REPOSITORY");
const WEBSITE_URL: &str = env!("CARGO_PKG_HOMEPAGE");
pub(crate) const COFFEE_URL: &str = "https://buymeacoffee.com/tuanngocptn";
const AUTHOR: &str = "Nick Pham (https://github.com/tuanngocptn)";

/// Where a rendered line belongs.
///
/// The URL goes to **stdout** and everything else to **stderr**, so `nport 3000 --quiet` can be
/// captured in a shell substitution while progress and failures still reach the user's screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stream {
    Stdout,
    Stderr,
}

impl Renderer {
    #[must_use]
    pub fn new(lang: Lang, verbosity: Verbosity) -> Self {
        Self {
            lang,
            verbosity,
            pretty: false,
            // Right for every install: on a managed copy it prints the manager's command.
            update_command: "nport --update",
        }
    }

    /// The update command for this copy, from `update::Install::command`.
    #[must_use]
    pub const fn update_command(mut self, command: &'static str) -> Self {
        self.update_command = command;
        self
    }

    /// Colour and an indented layout, for a terminal. **Only when both streams are terminals**: the
    /// pretty banner carries the URL on stderr, so a stdout that is a pipe must get the plain form.
    #[must_use]
    pub fn pretty(mut self, pretty: bool) -> Self {
        self.pretty = pretty;
        self
    }

    fn paint(&self, style: &str, text: &str) -> String {
        if self.pretty {
            format!("{style}{text}{RESET}")
        } else {
            text.to_owned()
        }
    }

    #[must_use]
    pub fn is_pretty(&self) -> bool {
        self.pretty
    }

    /// One status line: a coloured icon when pretty, the bare text otherwise.
    fn status(&self, colour: &str, icon: &str, text: String) -> String {
        if self.pretty {
            format!("   {} {text}", self.paint(colour, icon))
        } else {
            text
        }
    }

    /// A failure the CLI reports itself, outside the event stream.
    #[must_use]
    pub fn failure(&self, text: &str) -> String {
        if self.pretty {
            self.status(RED, "✖", self.paint(RED, text))
        } else {
            format!("nport: {text}")
        }
    }

    /// A progress note the CLI reports itself — shutting down, stopped.
    #[must_use]
    pub fn notice(&self, text: &str) -> String {
        if self.pretty {
            format!("      {}", self.paint(GRAY, text))
        } else {
            format!("nport: {text}")
        }
    }

    /// The boxed header, printed once before provisioning. Pretty only.
    #[must_use]
    pub fn header(&self) -> String {
        let title = format!("N P O R T  ⚡️  {}", text(self.lang, Message::Tagline));
        // Characters, not bytes. `⚡️` and `❤️` are two characters each (base + VS16) and draw two
        // columns, so the count matches the width for every tagline in the catalogue.
        let len = title.chars().count();
        let width = 56.max(len + 4);
        let line = "─".repeat(width);
        format!(
            "\n {}\n {}{}{}\n {}\n",
            self.paint(GRAY, &format!("╭{line}╮")),
            self.paint(GRAY, "│"),
            self.paint(
                &format!("{BOLD}{CYAN}"),
                &format!("  {title}{}", " ".repeat(width - 2 - len))
            ),
            self.paint(GRAY, "│"),
            self.paint(GRAY, &format!("╰{line}╯")),
        )
    }

    /// The spinner's message while provisioning.
    #[must_use]
    pub fn creating(&self, port: u16) -> String {
        text(self.lang, Message::CreatingTunnel).replace("{port}", &port.to_string())
    }

    /// What Ctrl+C prints before the drain. Ends mid-line: [`Self::shutdown_done`] finishes it.
    #[must_use]
    pub fn shutdown_start(&self) -> String {
        format!(
            "\n\n   {}\n\n      {}\n      {}",
            self.paint(
                &format!("{BOLD}{RED}"),
                text(self.lang, Message::TunnelShutdown)
            ),
            self.paint(GRAY, text(self.lang, Message::PressAgainToForce)),
            self.paint(GRAY, text(self.lang, Message::CleaningUp)),
        )
    }

    #[must_use]
    pub fn shutdown_done(&self) -> String {
        format!(
            "{}\n      {}",
            self.paint(GREEN, text(self.lang, Message::CleanupDone)),
            self.paint(GRAY, text(self.lang, Message::SubdomainReleased)),
        )
    }

    /// The farewell block, printed however the tunnel ended. Pretty only.
    #[must_use]
    pub fn goodbye(&self) -> String {
        let label = |message| self.paint(CYAN, text(self.lang, message));
        format!(
            "\n   {}\n\n   {}\n\n      {}\n\n      {}{WEBSITE_URL}\n      {}{AUTHOR}\n      {}{}\n",
            self.paint(GRAY, &"─".repeat(54)),
            self.paint(
                &format!("{BOLD}{CYAN}"),
                text(self.lang, Message::GoodbyeTitle)
            ),
            self.paint(GRAY, text(self.lang, Message::GoodbyeMessage)),
            label(Message::Website),
            label(Message::Author),
            label(Message::Language),
            self.paint(YELLOW, "nport --lang <en|vi|es|vibe>"),
        )
    }

    /// `0` is a node with no time limit (ADR-0110).
    fn time_left(&self, expires_at: i64) -> String {
        if expires_at == 0 {
            return text(self.lang, Message::NoTimeLimit).to_owned();
        }
        text(self.lang, Message::TimeRemaining).replace("{time}", &remaining(expires_at, now_ms()))
    }

    /// `{lead}expires at HH:MM`, or nothing when there is no time limit.
    fn expires_suffix(&self, expires_at: i64, lead: &str) -> String {
        if expires_at == 0 {
            return String::new();
        }
        format!(
            "{lead}{} {}",
            text(self.lang, Message::Expires),
            local_time(expires_at)
        )
    }

    /// The server's per-source caps, e.g. `Server limits: 3 tunnels at once · 20 new per hour`.
    /// Nothing when the server did not publish them. The time limit has its own line above.
    fn limits_line(&self, limits: Option<&ServerLimits>) -> Option<String> {
        let limits = limits?;
        Some(format!(
            "{} {} · {}",
            text(self.lang, Message::ServerLimits),
            text(self.lang, Message::LimitAtOnce)
                .replace("{count}", &limits.max_concurrent_per_source.to_string()),
            text(self.lang, Message::LimitPerHour).replace(
                "{count}",
                &limits.max_creates_per_hour_per_source.to_string()
            ),
        ))
    }

    /// The lines for an event, each with the stream it belongs on. Empty when nothing is shown.
    ///
    /// Returning the text rather than printing it is what makes every case below testable without a
    /// terminal — and the reason this file has tests at all.
    ///
    /// **A list rather than one line, because `Provisioned` spans both streams.** It used to return a
    /// single stdout string holding the URL *and* three lines of banner, which quietly broke the one
    /// promise [`Stream`] documents: `URL=$(nport 3000)` came back with four lines in it. The URL is
    /// data and the banner is chatter, and they belong on different file descriptors.
    #[must_use]
    pub fn event(&self, event: &TunnelEvent, origin: &str) -> Vec<(Stream, String)> {
        match event {
            TunnelEvent::Provisioned { url, .. } if self.verbosity == Verbosity::Quiet => {
                vec![(Stream::Stdout, url.clone())]
            }
            TunnelEvent::Provisioned {
                url,
                expires_at,
                limits,
                message,
                ..
            } if self.pretty => {
                // Both streams are terminals, so nothing is capturing stdout and the URL can sit in
                // the banner where the eye goes first.
                let rule = self.paint(GRAY, &"─".repeat(54));
                let caps = self
                    .limits_line(limits.as_ref())
                    .map(|line| format!("\n   {}", self.paint(GRAY, &format!("🚦 {line}"))))
                    .unwrap_or_default();
                // The operator's line (ADR-0114), already made printable by `nport_core`.
                let note = message
                    .as_ref()
                    .map(|m| format!("\n   {}", self.paint(GRAY, &format!("💬 “{m}”"))))
                    .unwrap_or_default();
                let banner = format!(
                    "   {}\n\n   {}\n\n   {rule}\n\n   {}{caps}{note}\n   {}\n\n   {rule}\n\n   {}\n\n      {}\n\n   {}{GITHUB_URL}\n   {}{COFFEE_URL}\n\n   {}\n",
                    self.paint(GREEN, text(self.lang, Message::TunnelLive)),
                    self.paint(&format!("{BOLD}{CYAN}"), &format!("👉  {url}  👈")),
                    self.paint(GRAY, &self.time_left(*expires_at)),
                    self.paint(
                        GRAY,
                        &format!(
                            "↳  {} http://{origin}{}",
                            text(self.lang, Message::Forwarding),
                            self.expires_suffix(*expires_at, " · ")
                        )
                    ),
                    self.paint(
                        &format!("{BOLD}{YELLOW}"),
                        text(self.lang, Message::FooterTitle)
                    ),
                    self.paint(GRAY, text(self.lang, Message::FooterSubtitle)),
                    self.paint(CYAN, text(self.lang, Message::DropStar)),
                    self.paint(YELLOW, text(self.lang, Message::BuyCoffee)),
                    self.paint(GRAY, text(self.lang, Message::StopHint)),
                );
                vec![(Stream::Stderr, banner)]
            }
            TunnelEvent::Provisioned {
                url,
                expires_at,
                limits,
                message,
                ..
            } => {
                // The URL alone on stdout, so a shell substitution works **without** `--quiet` — and
                // `--quiet` goes back to meaning "spare me the banner" rather than being the only way
                // to script this.
                let mut banner = String::new();
                let _ = write!(
                    banner,
                    "  {} http://{origin}",
                    text(self.lang, Message::Forwarding)
                );
                banner.push_str(&self.expires_suffix(*expires_at, "\n  "));
                if let Some(line) = self.limits_line(limits.as_ref()) {
                    let _ = write!(banner, "\n  {line}");
                }
                if let Some(message) = message {
                    let _ = write!(banner, "\n  “{message}”");
                }
                let _ = write!(banner, "\n  {}", text(self.lang, Message::StopHint));
                vec![(Stream::Stdout, url.clone()), (Stream::Stderr, banner)]
            }

            _ if self.verbosity == Verbosity::Quiet => Vec::new(),

            TunnelEvent::ConnectionUp { index, colo } => vec![(
                Stream::Stderr,
                self.status(
                    GREEN,
                    "✔",
                    format!(
                        "{} {index} {}",
                        text(self.lang, Message::ConnectionUp),
                        self.paint(GRAY, &format!("({colo})"))
                    ),
                ),
            )],
            TunnelEvent::ConnectionLost { index } => vec![(
                Stream::Stderr,
                self.status(
                    YELLOW,
                    "⚠",
                    format!("{} {index}", text(self.lang, Message::ConnectionLost)),
                ),
            )],
            TunnelEvent::ConnectionRetrying {
                index,
                attempt,
                delay,
            } => vec![(
                Stream::Stderr,
                self.status(
                    YELLOW,
                    "↻",
                    format!(
                        "{} {index} ({attempt}) — {}s",
                        text(self.lang, Message::Retrying),
                        delay.as_secs()
                    ),
                ),
            )],
            TunnelEvent::ConnectionGaveUp { index, code } => vec![(
                Stream::Stderr,
                self.status(RED, "✖", format!("{index}: {}", self.error(*code))),
            )],
            TunnelEvent::ShuttingDown { reason } => vec![(
                Stream::Stderr,
                self.status(
                    if matches!(reason, ShutdownReason::ConnectionsExhausted) {
                        RED
                    } else {
                        YELLOW
                    },
                    match reason {
                        ShutdownReason::LeaseExpired => "⏰",
                        ShutdownReason::ConnectionsExhausted => "✖",
                        _ => "■",
                    },
                    match reason {
                        // Not a failure: the four hours are up, and saying "error" would be wrong
                        // (defect R6).
                        ShutdownReason::LeaseExpired => {
                            text(self.lang, Message::LeaseEnded).to_owned()
                        }
                        ShutdownReason::ConnectionsExhausted => self.error(ErrorCode::TunnelLost),
                        ShutdownReason::Requested => {
                            text(self.lang, Message::ShuttingDown).to_owned()
                        }
                        // `ShutdownReason` is `#[non_exhaustive]` so `apps/desktop` can lag a release.
                        // A reason this build has never heard of still gets a line rather than silence:
                        // a tunnel that stops with no explanation is the worst possible ending.
                        _ => text(self.lang, Message::ShuttingDown).to_owned(),
                    },
                ),
            )],
            TunnelEvent::Stopped { drained } => vec![(
                Stream::Stderr,
                if *drained {
                    self.status(GRAY, "■", text(self.lang, Message::Stopped).to_owned())
                } else {
                    // The grace period ran out with requests still in flight. Saying so is the whole
                    // reason `drained` is on the event.
                    self.status(
                        YELLOW,
                        "■",
                        format!(
                            "{} — {}",
                            text(self.lang, Message::Stopped),
                            self.error(ErrorCode::ShutdownTimeout)
                        ),
                    )
                },
            )],
            // `TunnelEvent` is `#[non_exhaustive]`; an event this build does not render is silence
            // here and a compile error nowhere, which is why `crates/CLAUDE.md` says to add the arm
            // in both consumers.
            _ => Vec::new(),
        }
    }

    /// A plain message, in the user's language.
    #[must_use]
    pub fn say(&self, message: Message) -> &'static str {
        text(self.lang, message)
    }

    /// A user-facing line for an error code.
    ///
    /// An untranslated code renders as the code itself plus its documentation URL. That is a worse
    /// line than a sentence and a much better one than a guess: the page behind the URL is generated
    /// from the same registry, so it is current in a way a stale hand-written translation is not.
    #[must_use]
    pub fn error(&self, code: ErrorCode) -> String {
        match describe(self.lang, code) {
            Some(sentence) => format!(
                "{} [{code}]",
                sentence.replace("{command}", self.update_command)
            ),
            None => format!(
                "[{code}] — {}: https://nport.link/errors/{}",
                text(self.lang, Message::SeeMore),
                code.slug()
            ),
        }
    }
}

/// Formats an epoch-millisecond expiry as something a person can read.
///
/// Deliberately crude — `HH:MM` in UTC, with no date library. A timezone database is a large
/// dependency and a large surprise in a static binary, and the number this renders is
/// **server-authoritative and advisory** (invariant 3): nothing depends on it being precise, because
/// nothing here enforces it.
fn local_time(expires_at: i64) -> String {
    if expires_at <= 0 {
        return "—".to_owned();
    }
    let seconds = expires_at / 1000;
    let minutes = seconds / 60;
    format!("{:02}:{:02} UTC", (minutes / 60) % 24, minutes % 60)
}

/// How long until `expires_at`, as `3h 59m`. Advisory, like [`local_time`] — the server ends the lease.
fn remaining(expires_at: i64, now: i64) -> String {
    let minutes = (expires_at - now).max(0) / 60_000;
    match (minutes / 60, minutes % 60) {
        (0, m) => format!("{m}m"),
        (h, 0) => format!("{h}h"),
        (h, m) => format!("{h}h {m}m"),
    }
}

fn now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| i64::try_from(d.as_millis()).unwrap_or(i64::MAX))
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;

    fn renderer(verbosity: Verbosity) -> Renderer {
        Renderer::new(Lang::En, verbosity)
    }

    fn provisioned() -> TunnelEvent {
        TunnelEvent::Provisioned {
            url: "https://myapp.nport.link".to_owned(),
            subdomain: "myapp".to_owned(),
            expires_at: 1_785_000_000_000,
            limits: Some(ServerLimits {
                tunnel_duration_ms: 14_400_000,
                max_concurrent_per_source: 3,
                max_creates_per_hour_per_source: 20,
            }),
            message: Some("Chúc anh em code vui".to_owned()),
        }
    }

    /// Everything the renderer would put on one stream, joined as the terminal would show it.
    fn on(renderer: &Renderer, event: &TunnelEvent, stream: Stream) -> String {
        renderer
            .event(event, "localhost:3000")
            .into_iter()
            .filter(|(where_it_goes, _)| *where_it_goes == stream)
            .map(|(_, line)| line)
            .collect::<Vec<_>>()
            .join("\n")
    }

    /// Every variant must produce output in `Normal`, because the fallthrough is silent.
    ///
    /// `event`'s last arm is `_ => Vec::new()`, which `#[non_exhaustive]` on `TunnelEvent` forces —
    /// so a variant added in `crates/core` compiles here and renders as nothing at all. The compile-time
    /// half of this guard lives in `crates/core/src/event.rs`
    /// (`every_variant_is_accounted_for_by_the_consumers`), which stops compiling when the enum grows;
    /// this half checks the arms actually say something. Keep the list in step with that match.
    /// `CLIENT_TOO_OLD` names the command for how this copy was installed, never a stray `{command}`.
    #[test]
    fn client_too_old_names_the_update_command() {
        for lang in [Lang::En, Lang::Vi, Lang::Vibe, Lang::Es] {
            let plain = Renderer::new(lang, Verbosity::Normal).error(ErrorCode::ClientTooOld);
            assert!(plain.contains("`nport --update`"), "{plain}");
            let brew = Renderer::new(lang, Verbosity::Normal)
                .update_command("brew upgrade nport")
                .error(ErrorCode::ClientTooOld);
            assert!(
                brew.contains("`brew upgrade nport`") && !brew.contains('{'),
                "{brew}"
            );
        }
    }

    #[test]
    fn renders_something_for_every_variant() {
        let renderer = renderer(Verbosity::Normal);
        let events = [
            provisioned(),
            TunnelEvent::ConnectionUp {
                index: 0,
                colo: "hkg09".to_owned(),
            },
            TunnelEvent::ConnectionLost { index: 1 },
            TunnelEvent::ConnectionRetrying {
                index: 2,
                attempt: 3,
                delay: Duration::from_secs(4),
            },
            TunnelEvent::ConnectionGaveUp {
                index: 3,
                code: ErrorCode::EdgeRegistrationRefused,
            },
            TunnelEvent::ShuttingDown {
                reason: ShutdownReason::Requested,
            },
            TunnelEvent::Stopped { drained: true },
        ];

        for event in &events {
            let rendered = renderer.event(event, "localhost:3000");
            assert!(
                !rendered.is_empty(),
                "{event:?} rendered nothing — it fell through `_ => Vec::new()`"
            );
            assert!(
                rendered.iter().all(|(_, line)| !line.trim().is_empty()),
                "{event:?} rendered a blank line"
            );
        }
    }

    /// The server's caps go under the URL in both layouts, and nowhere when it published none.
    #[test]
    fn the_banner_states_the_servers_limits_when_it_published_them() {
        let plain = on(&renderer(Verbosity::Normal), &provisioned(), Stream::Stderr);
        let pretty = on(
            &renderer(Verbosity::Normal).pretty(true),
            &provisioned(),
            Stream::Stderr,
        );
        for banner in [&plain, &pretty] {
            assert!(
                banner.contains("Server limits: 3 tunnels at once · 20 new per hour"),
                "{banner}"
            );
        }
        let unpublished = TunnelEvent::Provisioned {
            url: "https://myapp.nport.link".to_owned(),
            subdomain: "myapp".to_owned(),
            expires_at: 1_785_000_000_000,
            limits: None,
            message: None,
        };
        let plain = on(&renderer(Verbosity::Normal), &unpublished, Stream::Stderr);
        assert!(!plain.contains("Server limits"), "{plain}");
        // Stdout stays the URL alone, so `URL=$(nport 3000)` still works.
        assert_eq!(
            on(&renderer(Verbosity::Normal), &provisioned(), Stream::Stdout),
            "https://myapp.nport.link"
        );
    }

    /// The operator's line goes under the URL in both layouts, and nowhere when they left none.
    #[test]
    fn the_banner_carries_the_operators_message_when_there_is_one() {
        let plain = on(&renderer(Verbosity::Normal), &provisioned(), Stream::Stderr);
        let pretty = on(
            &renderer(Verbosity::Normal).pretty(true),
            &provisioned(),
            Stream::Stderr,
        );
        for banner in [&plain, &pretty] {
            assert!(banner.contains("“Chúc anh em code vui”"), "{banner}");
        }
        let quiet = on(&renderer(Verbosity::Quiet), &provisioned(), Stream::Stdout);
        assert_eq!(quiet, "https://myapp.nport.link");
        let silent = TunnelEvent::Provisioned {
            url: "https://myapp.nport.link".to_owned(),
            subdomain: "myapp".to_owned(),
            expires_at: 1_785_000_000_000,
            limits: None,
            message: None,
        };
        let plain = on(&renderer(Verbosity::Normal), &silent, Stream::Stderr);
        assert!(!plain.contains('“'), "{plain}");
    }

    /// `expires_at == 0` is a node with no time limit (ADR-0110): say so, and never print an expiry.
    #[test]
    fn a_tunnel_with_no_time_limit_says_so_and_shows_no_expiry() {
        let forever = TunnelEvent::Provisioned {
            url: "https://myapp.example.com".to_owned(),
            subdomain: "myapp".to_owned(),
            expires_at: 0,
            limits: None,
            message: None,
        };
        let plain = on(&renderer(Verbosity::Normal), &forever, Stream::Stderr);
        let pretty = on(
            &renderer(Verbosity::Normal).pretty(true),
            &forever,
            Stream::Stderr,
        );
        assert!(!plain.contains("expires at"), "{plain}");
        assert!(!pretty.contains("expires at"), "{pretty}");
        assert!(pretty.contains("No time limit"), "{pretty}");
        assert!(!pretty.contains("Time left"), "{pretty}");
    }

    /// Every `ShutdownReason` must produce its own sentence, not the generic one.
    #[test]
    fn renders_a_distinct_reason_for_every_shutdown() {
        let renderer = renderer(Verbosity::Normal);
        let reasons = [
            ShutdownReason::Requested,
            ShutdownReason::LeaseExpired,
            ShutdownReason::ConnectionsExhausted,
        ];

        let rendered: Vec<String> = reasons
            .iter()
            .map(|reason| {
                on(
                    &renderer,
                    &TunnelEvent::ShuttingDown { reason: *reason },
                    Stream::Stderr,
                )
            })
            .collect();

        for (reason, line) in reasons.iter().zip(&rendered) {
            assert!(!line.trim().is_empty(), "{reason:?} rendered nothing");
        }
        let unique: std::collections::BTreeSet<&String> = rendered.iter().collect();
        assert_eq!(
            unique.len(),
            reasons.len(),
            "two reasons rendered identically, so one fell through the `_` arm: {rendered:?}"
        );
    }

    #[test]
    fn quiet_prints_the_url_on_stdout_and_nothing_else() {
        // `URL=$(nport 3000 --quiet)` has to work, which means exactly one line on stdout and no
        // decoration anywhere near it.
        let renderer = renderer(Verbosity::Quiet);

        assert_eq!(
            renderer.event(&provisioned(), "localhost:3000"),
            vec![(Stream::Stdout, "https://myapp.nport.link".to_owned())]
        );
        assert!(
            renderer
                .event(
                    &TunnelEvent::ConnectionUp {
                        index: 0,
                        colo: "hkg09".to_owned()
                    },
                    "localhost:3000"
                )
                .is_empty()
        );
    }

    #[test]
    fn the_url_is_the_only_thing_on_stdout() {
        // **The regression this replaces:** the banner used to be one stdout string carrying the URL
        // *and* three lines of decoration, so `URL=$(nport 3000)` came back with four lines in it —
        // while the doc comment on `Stream` promised the opposite. `--quiet` hid the problem by
        // suppressing the extras, which made the only working way to script this the flag rather than
        // the default.
        let renderer = renderer(Verbosity::Normal);

        assert_eq!(
            on(&renderer, &provisioned(), Stream::Stdout),
            "https://myapp.nport.link",
            "stdout carries the URL and nothing else"
        );

        let banner = on(&renderer, &provisioned(), Stream::Stderr);
        assert!(banner.contains("localhost:3000"), "{banner}");
        assert!(banner.contains("Ctrl+C"), "{banner}");
        assert!(
            !banner.contains("https://"),
            "the URL must not be repeated: {banner}"
        );
    }

    #[test]
    fn progress_never_reaches_stdout() {
        // Every non-`Provisioned` event is chatter, and chatter on stdout is what corrupts a pipe.
        let renderer = renderer(Verbosity::Normal);
        for event in [
            TunnelEvent::ConnectionUp {
                index: 1,
                colo: "hkg09".to_owned(),
            },
            TunnelEvent::ConnectionLost { index: 1 },
            TunnelEvent::ShuttingDown {
                reason: ShutdownReason::Requested,
            },
            TunnelEvent::Stopped { drained: true },
        ] {
            assert_eq!(
                on(&renderer, &event, Stream::Stdout),
                "",
                "{event:?} put something on stdout"
            );
        }
    }

    #[test]
    fn a_lease_ending_is_not_worded_as_a_failure() {
        // Reaching the end of a four-hour lease is the system working as designed. v2 could not tell
        // the difference because it enforced the limit itself (defect R6).
        let line = renderer(Verbosity::Normal)
            .event(
                &TunnelEvent::ShuttingDown {
                    reason: ShutdownReason::LeaseExpired,
                },
                "localhost:3000",
            )
            .remove(0)
            .1;
        assert!(!line.to_lowercase().contains("error"), "{line}");
        assert!(!line.contains('['), "a code has no place here: {line}");
    }

    #[test]
    fn an_incomplete_drain_says_so() {
        // `drained: false` means requests were cut off mid-flight. A shutdown that reported success
        // there would look identical to a clean one, which is what `drained` exists to prevent.
        let line = renderer(Verbosity::Normal)
            .event(&TunnelEvent::Stopped { drained: false }, "localhost:3000")
            .remove(0)
            .1;
        assert!(line.contains("SHUTDOWN_TIMEOUT"), "{line}");
    }

    #[test]
    fn every_failure_line_carries_its_code() {
        // `docs/ERRORS.md`: the code is what a user quotes in a bug report and what a script matches
        // on. A sentence without one is unactionable.
        let renderer = renderer(Verbosity::Normal);
        assert!(
            renderer
                .error(ErrorCode::SubdomainInUse)
                .contains("SUBDOMAIN_IN_USE")
        );
        assert!(
            renderer
                .error(ErrorCode::DnsConflict)
                .contains("DNS_CONFLICT")
        );
    }

    #[test]
    fn an_untranslated_code_points_at_its_documentation() {
        // The fallback, and why it is acceptable: the page is generated from the same registry, so
        // it cannot go stale the way a hand-written translation can.
        // A code from `i18n::UNTRANSLATED`, so this stays a test of the fallback rather than of one
        // code's translation status.
        let line = Renderer::new(Lang::Vi, Verbosity::Normal).error(ErrorCode::Internal);
        assert!(line.contains("nport.link/errors/internal"), "{line}");
    }

    /// Every line the renderer can produce for the standard events, on either stream.
    fn every_line(renderer: &Renderer) -> Vec<String> {
        [
            provisioned(),
            TunnelEvent::ConnectionUp {
                index: 0,
                colo: "hkg09".to_owned(),
            },
            TunnelEvent::ConnectionLost { index: 1 },
            TunnelEvent::Stopped { drained: false },
        ]
        .iter()
        .flat_map(|event| renderer.event(event, "localhost:3000"))
        .map(|(_, line)| line)
        .chain([renderer.failure("x"), renderer.notice("y")])
        .collect()
    }

    #[test]
    fn plain_output_carries_no_escape_codes() {
        // ADR-0085: a pipe, CI or a log file gets exactly the text, never `\x1b[`.
        for line in every_line(&renderer(Verbosity::Normal)) {
            assert!(!line.contains('\x1b'), "{line:?}");
        }
    }

    #[test]
    fn pretty_output_is_coloured_and_keeps_the_url_off_stdout() {
        // Pretty is only chosen when stdout is a terminal too, so the URL moves into the banner
        // rather than appearing twice.
        let pretty = renderer(Verbosity::Normal).pretty(true);
        assert!(every_line(&pretty).iter().all(|line| line.contains('\x1b')));
        assert_eq!(on(&pretty, &provisioned(), Stream::Stdout), "");
        let banner = on(&pretty, &provisioned(), Stream::Stderr);
        assert!(banner.contains("https://myapp.nport.link"), "{banner}");
        assert!(banner.contains("localhost:3000"), "{banner}");
    }

    #[test]
    fn remaining_time_reads_like_a_person_wrote_it() {
        let hour = 3_600_000;
        assert_eq!(remaining(4 * hour, 0), "4h");
        assert_eq!(remaining(4 * hour - 60_000, 0), "3h 59m");
        assert_eq!(remaining(30 * 60_000, 0), "30m");
        assert_eq!(
            remaining(0, hour),
            "0m",
            "an expired lease never goes negative"
        );
    }

    #[test]
    fn the_header_box_closes_in_every_language() {
        // Both edges at the same column, so the right `│` lines up under `╮`.
        for lang in [Lang::En, Lang::Vi, Lang::Es, Lang::Vibe] {
            let header = Renderer::new(lang, Verbosity::Normal).header();
            let widths: Vec<usize> = header
                .lines()
                .filter(|line| !line.is_empty())
                .map(|line| line.chars().count())
                .collect();
            assert!(widths.windows(2).all(|w| w[0] == w[1]), "{lang}: {header}");
        }
    }

    #[test]
    fn quiet_ignores_pretty() {
        // `--quiet` is for scripts; a terminal on both ends does not change what it prints.
        assert_eq!(
            renderer(Verbosity::Quiet)
                .pretty(true)
                .event(&provisioned(), "localhost:3000"),
            vec![(Stream::Stdout, "https://myapp.nport.link".to_owned())]
        );
    }

    #[test]
    fn a_retry_says_how_long_it_will_wait() {
        // A countdown a user can act on — "is it stuck, or is it waiting?" is the question this
        // answers, and the reason the event carries the delay at all.
        let line = renderer(Verbosity::Normal)
            .event(
                &TunnelEvent::ConnectionRetrying {
                    index: 2,
                    attempt: 3,
                    delay: Duration::from_secs(20),
                },
                "localhost:3000",
            )
            .remove(0)
            .1;
        assert!(line.contains("20s"), "{line}");
        assert!(line.contains('3'), "{line}");
    }
}
