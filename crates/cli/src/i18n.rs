//! Languages, and the strings that go with them.
//!
//! **This crate is the only place in the repository that formats text for humans**, and this module
//! is the only place in this crate that decides what the words are. `crates/core` emits
//! `TunnelEvent`s carrying `ErrorCode`s and never a sentence, because a `message: String` down there
//! would be untranslatable by construction — which is exactly what v2 did, building chalk-coloured
//! English inside `Error.message` in its transport layer (defect R20).
//!
//! ## Detection order
//!
//! `--lang` → `NPORT_LANG` → config file → `LC_ALL` / `LC_MESSAGES` / `LANG` → the OS locale → `en`
//! (`crates/CLAUDE.md`, CLI rule 5). Explicit beats ambient, and the fallback is always English
//! rather than an error: an unrecognised locale is a reason to pick a default, not to refuse to run.
//!
//! The OS locale is the one source `main` reads for us (`sys-locale`, ADR-0103): Windows sets no `LANG`
//! and a macOS terminal often says `C.UTF-8`, so without it a first run on either is English whatever
//! the machine is set to. Anyone who has chosen a language never reaches it.
//!
//! **A Vietnamese locale gets [`Lang::Vibe`], not [`Lang::Vi`].** The playful voice is what NPort is
//! known for at home, so it is the default; the plain one is there for whoever asks for `vi` by name.

use std::fmt;

use nport_contract::ErrorCode;

/// The languages NPort speaks.
///
/// Adding one is a three-part change — this enum, the catalogue below, and the detection tests — and
/// `crates/CLAUDE.md` asks for an issue first, because a half-translated language is worse than an
/// English one.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Lang {
    #[default]
    En,
    Vi,
    Es,
    /// Vietnamese in the launch-day voice on every line, errors included: the default for a
    /// Vietnamese locale. Plain [`Lang::Vi`] is only ever chosen by name.
    Vibe,
}

impl Lang {
    /// Parses a language tag: `vi`, `vi-VN`, `vi_VN.UTF-8` all mean Vietnamese.
    ///
    /// Returns `None` rather than defaulting, so a caller can tell "not specified" from "specified
    /// and not understood" — the detection chain needs that difference to keep looking.
    #[must_use]
    pub fn parse(tag: &str) -> Option<Self> {
        let primary = tag
            .split(['.', '@'])
            .next()
            .unwrap_or(tag)
            .split(['-', '_'])
            .next()
            .unwrap_or(tag)
            .trim()
            .to_ascii_lowercase();

        match primary.as_str() {
            "en" => Some(Self::En),
            "vi" => Some(Self::Vi),
            "es" => Some(Self::Es),
            "vibe" | "viber" => Some(Self::Vibe),
            _ => None,
        }
    }

    /// Resolves the language from every source, in the documented order.
    ///
    /// `env` is a lookup rather than a direct read so the tests can drive the whole chain without
    /// touching the process environment — which is global, and makes tests order-dependent. `system`
    /// is the OS locale, passed in for the same reason.
    #[must_use]
    pub fn detect(
        flag: Option<&str>,
        configured: Option<&str>,
        env: impl Fn(&str) -> Option<String>,
        system: Option<&str>,
    ) -> Self {
        // An explicit `--lang xx` that is not understood still falls through rather than failing:
        // being unable to read the interface is not a reason to refuse to open a tunnel.
        flag.and_then(Self::parse)
            .or_else(|| env("NPORT_LANG").as_deref().and_then(Self::parse))
            .or_else(|| configured.and_then(Self::parse))
            .or_else(|| {
                ["LC_ALL", "LC_MESSAGES", "LANG"]
                    .iter()
                    .find_map(|key| env(key).as_deref().and_then(Self::parse))
                    .or_else(|| system.and_then(Self::parse))
                    .map(|lang| if lang == Self::Vi { Self::Vibe } else { lang })
            })
            .unwrap_or_default()
    }
}

impl fmt::Display for Lang {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::En => "en",
            Self::Vi => "vi",
            Self::Es => "es",
            Self::Vibe => "vibe",
        })
    }
}

/// Everything the CLI can say that is not an error code.
///
/// An enum rather than free-form strings so a missing translation is a non-exhaustive `match` — a
/// compile error — instead of an English sentence that quietly reaches a Vietnamese user.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Message {
    Forwarding,
    Expires,
    ConnectionUp,
    ConnectionLost,
    Retrying,
    StopHint,
    ShuttingDown,
    Stopped,
    LeaseEnded,
    PressAgainToForce,
    SeeMore,
    /// **Usage, not an error** — `nport` with no port anywhere, including the config file.
    ///
    /// It carries no `ErrorCode` on purpose: nothing has been attempted, so there is no failure to
    /// name. That reasoning is sound and it is **not** a reason to leave the sentence in English,
    /// which is what it was (defect 130) — the most common thing a new user types, printed the same
    /// way in all three languages by a CLI that translates everything else.
    PortRequired,
    // The terminal-only banner and farewell (ADR-0085), carried over from v2's language table on the
    // `main-v2` branch. Shown only when a person is watching; logs and pipes never see them.
    Tagline,
    /// Contains `{port}`.
    CreatingTunnel,
    TunnelLive,
    /// Contains `{time}`.
    TimeRemaining,
    NoTimeLimit,
    ServerLimits,
    LimitAtOnce,
    LimitPerHour,
    FooterTitle,
    FooterSubtitle,
    DropStar,
    BuyCoffee,
    TunnelShutdown,
    CleaningUp,
    CleanupDone,
    SubdomainReleased,
    GoodbyeTitle,
    GoodbyeMessage,
    Website,
    Author,
    Language,
    // Self-update (ADR-0101). `{version}` and `{command}` are filled in by the renderer.
    /// Contains `{version}` and `{command}`.
    UpdateAvailable,
    /// Contains `{command}`. `nport --update` on a copy Homebrew, apt, winget or npm owns.
    UpdateManaged,
    /// `nport --update` on a build that was not released, such as a `cargo run`.
    UpdateUnreleased,
    /// Contains `{version}`.
    UpToDate,
    /// Contains `{version}`.
    Updated,
}

/// The word for `message` in `lang`.
#[must_use]
pub fn text(lang: Lang, message: Message) -> &'static str {
    use Message as M;
    match (lang, message) {
        (Lang::En, M::Forwarding) => "forwarding to",
        (Lang::En, M::Expires) => "expires at",
        (Lang::En, M::ConnectionUp) => "connection up",
        (Lang::En, M::ConnectionLost) => "connection lost",
        (Lang::En, M::Retrying) => "retrying",
        (Lang::En, M::StopHint) => "press Ctrl+C to stop",
        (Lang::En, M::ShuttingDown) => "shutting down",
        (Lang::En, M::Stopped) => "stopped",
        (Lang::En, M::LeaseEnded) => "your tunnel's time is up",
        (Lang::En, M::PressAgainToForce) => "press Ctrl+C again to quit now",
        (Lang::En, M::SeeMore) => "more",
        (Lang::En, M::PortRequired) => {
            "no port given. Try `nport 3000`, or `nport --help` for the options"
        }
        (Lang::En, M::Tagline) => "Free, no account needed · made in Vietnam ❤️",
        (Lang::En, M::CreatingTunnel) => "Setting up a tunnel for port {port}...",
        (Lang::En, M::TunnelLive) => "🚀 Your tunnel is up",
        (Lang::En, M::TimeRemaining) => "⏱️  Time left: {time}",
        (Lang::En, M::NoTimeLimit) => "⏱️  No time limit",
        (Lang::En, M::ServerLimits) => "Server limits:",
        (Lang::En, M::LimitAtOnce) => "{count} tunnels at once",
        (Lang::En, M::LimitPerHour) => "{count} new per hour",
        (Lang::En, M::FooterTitle) => "🔥 Help keep NPort running",
        (Lang::En, M::FooterSubtitle) => "(No paid tier. Coffees cover the server bill.)",
        (Lang::En, M::DropStar) => "⭐️  Star on GitHub: ",
        (Lang::En, M::BuyCoffee) => "☕️  Buy a coffee:   ",
        (Lang::En, M::TunnelShutdown) => "🛑 Closing the tunnel",
        (Lang::En, M::CleaningUp) => "Cleaning up... ",
        (Lang::En, M::CleanupDone) => "Done.",
        (Lang::En, M::SubdomainReleased) => "Subdomain released. 🗑️",
        (Lang::En, M::GoodbyeTitle) => "👋 Bye for now",
        (Lang::En, M::GoodbyeMessage) => "Thanks for using NPort.",
        (Lang::En, M::Website) => "🌐 Website:     ",
        (Lang::En, M::Author) => "👤 Author:      ",
        (Lang::En, M::Language) => "🌍 Language:    ",
        (Lang::En, M::UpdateAvailable) => "nport {version} is out. Update with: {command}",
        (Lang::En, M::UpdateManaged) => {
            "a package manager installed this nport. Update it with: {command}"
        }
        (Lang::En, M::UpdateUnreleased) => {
            "this build didn't come from a release, so it can't update itself"
        }
        (Lang::En, M::UpToDate) => "nport {version} is already the latest version",
        (Lang::En, M::Updated) => "updated to nport {version}",

        (Lang::Vi, M::Forwarding) => "chuyển tiếp tới",
        (Lang::Vi, M::Expires) => "hết hạn lúc",
        (Lang::Vi, M::ConnectionUp) => "đã kết nối",
        (Lang::Vi, M::ConnectionLost) => "mất kết nối",
        (Lang::Vi, M::Retrying) => "đang thử lại",
        (Lang::Vi, M::StopHint) => "nhấn Ctrl+C để dừng",
        (Lang::Vi, M::ShuttingDown) => "đang tắt",
        (Lang::Vi, M::Stopped) => "đã dừng",
        (Lang::Vi, M::LeaseEnded) => "tunnel đã hết giờ",
        (Lang::Vi, M::PressAgainToForce) => "nhấn Ctrl+C lần nữa để thoát ngay",
        (Lang::Vi, M::SeeMore) => "chi tiết",
        (Lang::Vi, M::PortRequired) => {
            "chưa có port. Thử `nport 3000`, hoặc xem `nport --help` để biết các tuỳ chọn"
        }
        (Lang::Vi, M::Tagline) => "Miễn phí, không cần tài khoản · làm tại Việt Nam ❤️",
        (Lang::Vi, M::CreatingTunnel) => "Đang tạo tunnel cho port {port}...",
        (Lang::Vi, M::TunnelLive) => "🚀 Tunnel đã chạy",
        (Lang::Vi, M::TimeRemaining) => "⏱️  Thời gian còn lại: {time}",
        (Lang::Vi, M::NoTimeLimit) => "⏱️  Không giới hạn thời gian",
        (Lang::Vi, M::ServerLimits) => "Giới hạn server:",
        (Lang::Vi, M::LimitAtOnce) => "{count} tunnel cùng lúc",
        (Lang::Vi, M::LimitPerHour) => "{count} tunnel mới mỗi giờ",
        (Lang::Vi, M::FooterTitle) => "🔥 Ủng hộ NPort",
        (Lang::Vi, M::FooterSubtitle) => {
            "(Không có gói trả phí. Tiền cà phê dùng để trả tiền server.)"
        }
        (Lang::Vi, M::DropStar) => "⭐️  Star trên GitHub:  ",
        (Lang::Vi, M::BuyCoffee) => "☕️  Mời một ly cà phê: ",
        (Lang::Vi, M::TunnelShutdown) => "🛑 Đang đóng tunnel",
        (Lang::Vi, M::CleaningUp) => "Đang dọn dẹp... ",
        (Lang::Vi, M::CleanupDone) => "Xong.",
        (Lang::Vi, M::SubdomainReleased) => "Đã trả lại subdomain. 🗑️",
        (Lang::Vi, M::GoodbyeTitle) => "👋 Tạm biệt",
        (Lang::Vi, M::GoodbyeMessage) => "Cảm ơn bạn đã dùng NPort.",
        (Lang::Vi, M::Website) => "🌐 Trang web:   ",
        (Lang::Vi, M::Author) => "👤 Tác giả:     ",
        (Lang::Vi, M::Language) => "🌍 Ngôn ngữ:    ",
        (Lang::Vi, M::UpdateAvailable) => "đã có nport {version}. Cập nhật bằng: {command}",
        (Lang::Vi, M::UpdateManaged) => {
            "bản nport này được cài qua package manager. Cập nhật bằng: {command}"
        }
        (Lang::Vi, M::UpdateUnreleased) => {
            "bản build này không cài từ release nên không tự cập nhật được"
        }
        (Lang::Vi, M::UpToDate) => "nport {version} là bản mới nhất",
        (Lang::Vi, M::Updated) => "đã cập nhật lên nport {version}",

        (Lang::Vibe, M::Forwarding) => "trỏ về",
        (Lang::Vibe, M::Expires) => "hết giờ lúc",
        (Lang::Vibe, M::ConnectionUp) => "đã nối line",
        (Lang::Vibe, M::ConnectionLost) => "rớt line",
        (Lang::Vibe, M::Retrying) => "đang nối lại line",
        (Lang::Vibe, M::StopHint) => "xong thì Ctrl+C để tắt nha",
        (Lang::Vibe, M::ShuttingDown) => "đang tắt đây",
        (Lang::Vibe, M::Stopped) => "tắt rồi nha",
        (Lang::Vibe, M::LeaseEnded) => "hết giờ rồi, tunnel tự đóng nha",
        (Lang::Vibe, M::PressAgainToForce) => "gấp thì Ctrl+C thêm phát nữa là thoát luôn",
        (Lang::Vibe, M::SeeMore) => "đọc thêm",
        (Lang::Vibe, M::PortRequired) => {
            "quên port rồi kìa. Thử `nport 3000`, hoặc coi `nport --help`"
        }
        (Lang::Vibe, M::Tagline) => "Free, khỏi đăng ký · made in VN ❤️",
        (Lang::Vibe, M::CreatingTunnel) => "Đang mở tunnel cho port {port}, đợi xíu...",
        (Lang::Vibe, M::TunnelLive) => "🚀 Lên sóng rồi nè",
        (Lang::Vibe, M::TimeRemaining) => "⏱️  Còn {time} nữa là hết giờ",
        (Lang::Vibe, M::NoTimeLimit) => "⏱️  Không giới hạn giờ, xài thoải mái",
        (Lang::Vibe, M::ServerLimits) => "Server giới hạn:",
        (Lang::Vibe, M::LimitAtOnce) => "mở cùng lúc {count} tunnel",
        (Lang::Vibe, M::LimitPerHour) => "tạo {count} tunnel mỗi giờ",
        (Lang::Vibe, M::FooterTitle) => "🔥 Thấy được thì ủng hộ NPort nha",
        (Lang::Vibe, M::FooterSubtitle) => "(Không có gói trả phí, tiền cà phê là tiền server đó)",
        (Lang::Vibe, M::DropStar) => "⭐️  Thả star:       ",
        (Lang::Vibe, M::BuyCoffee) => "☕️  Bao ly cà phê:  ",
        (Lang::Vibe, M::TunnelShutdown) => "🛑 Đóng tunnel nha",
        (Lang::Vibe, M::CleaningUp) => "Dọn dẹp chút... ",
        (Lang::Vibe, M::CleanupDone) => "Xong rồi.",
        (Lang::Vibe, M::SubdomainReleased) => "Trả subdomain rồi nha 🗑️",
        (Lang::Vibe, M::GoodbyeTitle) => "👋 Bye nha",
        (Lang::Vibe, M::GoodbyeMessage) => "Cảm ơn đã xài NPort, hẹn gặp lại.",
        (Lang::Vibe, M::Website) => "🌐 Web:          ",
        (Lang::Vibe, M::Author) => "👤 Chính chủ:    ",
        (Lang::Vibe, M::Language) => "🌍 Đổi giọng:    ",
        (Lang::Vibe, M::UpdateAvailable) => "nport {version} ra rồi, lên đời: {command}",
        (Lang::Vibe, M::UpdateManaged) => {
            "bản nport này cài qua package manager, muốn lên đời thì: {command}"
        }
        (Lang::Vibe, M::UpdateUnreleased) => {
            "bản này tự build, không cài từ release nên không tự lên đời được"
        }
        (Lang::Vibe, M::UpToDate) => "nport {version} là bản mới nhất rồi",
        (Lang::Vibe, M::Updated) => "lên đời nport {version} xong rồi",

        (Lang::Es, M::Forwarding) => "reenviando a",
        (Lang::Es, M::Expires) => "caduca a las",
        (Lang::Es, M::ConnectionUp) => "conexión establecida",
        (Lang::Es, M::ConnectionLost) => "conexión perdida",
        (Lang::Es, M::Retrying) => "reintentando",
        (Lang::Es, M::StopHint) => "pulsa Ctrl+C para detener",
        (Lang::Es, M::ShuttingDown) => "cerrando",
        (Lang::Es, M::Stopped) => "detenido",
        (Lang::Es, M::LeaseEnded) => "se acabó el tiempo de tu tunnel",
        (Lang::Es, M::PressAgainToForce) => "pulsa Ctrl+C otra vez para salir ya",
        (Lang::Es, M::SeeMore) => "más",
        (Lang::Es, M::PortRequired) => {
            "falta el port. Prueba `nport 3000`, o mira `nport --help` para ver las opciones"
        }
        (Lang::Es, M::Tagline) => "Gratis, sin cuenta · hecho en Vietnam ❤️",
        (Lang::Es, M::CreatingTunnel) => "Preparando el tunnel para el port {port}...",
        (Lang::Es, M::TunnelLive) => "🚀 Tu tunnel está listo",
        (Lang::Es, M::TimeRemaining) => "⏱️  Tiempo restante: {time}",
        (Lang::Es, M::NoTimeLimit) => "⏱️  Sin límite de tiempo",
        (Lang::Es, M::ServerLimits) => "Límites del server:",
        (Lang::Es, M::LimitAtOnce) => "{count} tunnels a la vez",
        (Lang::Es, M::LimitPerHour) => "{count} nuevos por hora",
        (Lang::Es, M::FooterTitle) => "🔥 Ayuda a mantener NPort",
        (Lang::Es, M::FooterSubtitle) => "(No hay plan de pago. Los cafés pagan el server.)",
        (Lang::Es, M::DropStar) => "⭐️  Dale una estrella: ",
        (Lang::Es, M::BuyCoffee) => "☕️  Invítanos un café: ",
        (Lang::Es, M::TunnelShutdown) => "🛑 Cerrando el tunnel",
        (Lang::Es, M::CleaningUp) => "Limpiando... ",
        (Lang::Es, M::CleanupDone) => "Listo.",
        (Lang::Es, M::SubdomainReleased) => "Subdomain liberado. 🗑️",
        (Lang::Es, M::GoodbyeTitle) => "👋 Hasta pronto",
        (Lang::Es, M::GoodbyeMessage) => "Gracias por usar NPort.",
        (Lang::Es, M::Website) => "🌐 Sitio web:     ",
        (Lang::Es, M::Author) => "👤 Autor:         ",
        (Lang::Es, M::Language) => "🌍 Idioma:        ",
        (Lang::Es, M::UpdateAvailable) => "ya salió nport {version}. Actualiza con: {command}",
        (Lang::Es, M::UpdateManaged) => {
            "este nport lo instaló un package manager. Actualízalo con: {command}"
        }
        (Lang::Es, M::UpdateUnreleased) => {
            "este build no viene de un release, así que no se actualiza solo"
        }
        (Lang::Es, M::UpToDate) => "ya tienes la última versión, nport {version}",
        (Lang::Es, M::Updated) => "actualizado a nport {version}",
    }
}

/// Codes deliberately left untranslated, with the reason each one is not a user's problem.
///
/// **This list is the rule, and a test enforces it in both directions**: everything here must have no
/// translation, and everything *not* here must have all three. Adding a code to the registry
/// therefore forces a decision rather than silently falling through — which is how six client-facing
/// codes ended up rendering as bare `[CODE]` lines, including the one every `pnpm dev` run produces.
/// Test-only, because production needs no list: the fallback triggers on `describe` returning
/// `None`, and this exists to say *which* `None`s are intentional.
#[cfg(test)]
pub const UNTRANSLATED: [ErrorCode; 7] = [
    // Server-side, and nothing a user can act on. `docs/ERRORS.md` is the right place for these.
    ErrorCode::Internal,
    ErrorCode::UpstreamCloudflareError,
    // A client bug if it ever reaches a user: the CLI solves proof of work itself, so a missing or
    // invalid solution means *nport* got it wrong, and a translated sentence would imply otherwise.
    ErrorCode::PowRequired,
    ErrorCode::PowInvalid,
    // Likewise. The CLI holds the `ownerToken` it was issued and sends the body the contract defines,
    // so these mean a bug here or a proxy rewriting requests — not something to phrase for a user.
    ErrorCode::InvalidOwnerToken,
    ErrorCode::InvalidRequest,
    // Raised by the **registry**, and only ever at a node operator registering a node with
    // `POST /v1/nodes`. `nport` never calls that endpoint — it only ever *reads* `GET /v1/nodes` — so
    // a translated sentence here would be prose no user of this binary can reach. The two sibling
    // federation codes, `NO_NODE_AVAILABLE` and `NODE_UNREACHABLE`, are the opposite: a user hits both
    // by running `nport` on a bad day, and both are translated.
    ErrorCode::RegistrationRefused,
];

/// What to tell the user about an error code.
///
/// **Not every code is translated, and that is deliberate rather than unfinished** — see
/// [`UNTRANSLATED`] for the seven and why each is excluded. Everything else a person running `nport` can
/// cause is here in all three languages. An untranslated code falls back to the code itself plus its
/// documentation URL, which is a worse experience than a sentence and a much better one than a guess —
/// and `docs/ERRORS.md` is generated, so the page behind that URL is always current in a way a
/// hand-written translation is not.
#[must_use]
pub fn describe(lang: Lang, code: ErrorCode) -> Option<&'static str> {
    use ErrorCode as E;
    Some(match (lang, code) {
        (Lang::En, E::SubdomainInUse) => {
            "that name is taken. Pick another, or leave out -s and nport picks one"
        }
        (Lang::En, E::SubdomainReserved) => "that name is reserved. Pick another",
        (Lang::En, E::InvalidSubdomain) => "that name isn't a valid subdomain",
        (Lang::En, E::LocalPortClosed) => "nothing is listening on that port. Start your app first",
        (Lang::En, E::LocalPortInvalid) => "that port can't be used. Ports run from 1 to 65535",
        (Lang::En, E::BackendInvalid) => "that address isn't a valid http:// or https:// URL",
        (Lang::En, E::LocalRequestFailed) => {
            "your local server refused or dropped a request. The tunnel itself is fine"
        }
        (Lang::En, E::RateLimited) => "too many requests. Wait a moment, then try again",
        (Lang::En, E::ConcurrencyLimit) => {
            "you already have as many tunnels open as allowed. Close one to open another"
        }
        (Lang::En, E::CreateQuotaExceeded) => {
            "you've created too many tunnels this hour. Wait a while, then try again"
        }
        (Lang::En, E::CapacityExhausted) => "NPort is full right now. Try again in a bit",
        (Lang::En, E::ClientTooOld) => {
            "this nport is too old. Update with `{command}`, then try again"
        }
        (Lang::En, E::EdgeConnectFailed) => "couldn't reach Cloudflare's edge",
        (Lang::En, E::EdgeDiscoveryFailed) => "couldn't find Cloudflare's edge",
        (Lang::En, E::EdgeProtocolError) => {
            "Cloudflare's edge sent something nport can't read. Update nport, and report it if that doesn't help"
        }
        (Lang::En, E::EdgeRegistrationRefused) => {
            "Cloudflare's edge refused this tunnel's token. It may have expired or been revoked"
        }
        (Lang::En, E::TunnelLost) => "the tunnel dropped and couldn't reconnect",
        (Lang::En, E::LeaseExpired) => "the tunnel's time is up. Start a new one",
        (Lang::En, E::ProvisionFailed) => "couldn't create the tunnel. Try again",
        (Lang::En, E::DnsConflict) => "that name already points somewhere else. Pick another",
        (Lang::En, E::TunnelNotFound) => "that tunnel doesn't exist any more. It may have expired",
        (Lang::En, E::ChallengeExpired) => "that took too long. nport will try again",
        (Lang::En, E::ShutdownTimeout) => "some requests were still running when time ran out",
        (Lang::En, E::ConfigUnreadable) => {
            "couldn't read ~/.nport/config.toml. Fix the file or delete it"
        }
        (Lang::En, E::ConfigUnwritable) => {
            "couldn't write ~/.nport/config.toml. Check the permissions on ~/.nport"
        }
        (Lang::En, E::UpdateFailed) => {
            "nport couldn't update itself. The installed copy is unchanged"
        }
        (Lang::En, E::NoNodeAvailable) => {
            "no NPort server is available right now. Try again shortly, or use --backend"
        }
        (Lang::En, E::NodeUnreachable) => "that NPort server didn't answer",

        (Lang::Vi, E::SubdomainInUse) => {
            "tên này đã có người dùng. Chọn tên khác, hoặc bỏ -s để nport tự đặt tên"
        }
        (Lang::Vi, E::SubdomainReserved) => "tên này đã được giữ lại. Chọn tên khác",
        (Lang::Vi, E::InvalidSubdomain) => "tên này không dùng làm subdomain được",
        (Lang::Vi, E::LocalPortClosed) => {
            "chưa có gì chạy ở port này. Bật app lên trước rồi thử lại"
        }
        (Lang::Vi, E::LocalPortInvalid) => "port này không dùng được. Port phải từ 1 đến 65535",
        (Lang::Vi, E::BackendInvalid) => "địa chỉ này không phải URL http:// hoặc https:// hợp lệ",
        (Lang::Vi, E::LocalRequestFailed) => {
            "server local của bạn đã từ chối hoặc ngắt một request. Tunnel vẫn bình thường"
        }
        (Lang::Vi, E::RateLimited) => "gửi quá nhiều request. Đợi một chút rồi thử lại",
        (Lang::Vi, E::ConcurrencyLimit) => {
            "bạn đang mở số tunnel tối đa. Đóng một tunnel để mở tunnel mới"
        }
        (Lang::Vi, E::CreateQuotaExceeded) => {
            "trong giờ này bạn đã tạo quá nhiều tunnel. Đợi một lúc rồi thử lại"
        }
        (Lang::Vi, E::CapacityExhausted) => "NPort đang đầy. Lát nữa thử lại",
        (Lang::Vi, E::ClientTooOld) => {
            "bản nport này cũ quá. Cập nhật bằng `{command}` rồi thử lại"
        }
        (Lang::Vi, E::EdgeConnectFailed) => "không kết nối được tới edge của Cloudflare",
        (Lang::Vi, E::EdgeDiscoveryFailed) => "không tìm thấy edge của Cloudflare",
        (Lang::Vi, E::EdgeProtocolError) => {
            "edge của Cloudflare gửi về dữ liệu nport không đọc được. Cập nhật nport, nếu vẫn lỗi thì báo lại"
        }
        (Lang::Vi, E::EdgeRegistrationRefused) => {
            "edge của Cloudflare không nhận token của tunnel này. Có thể token đã hết hạn hoặc bị thu hồi"
        }
        (Lang::Vi, E::TunnelLost) => "tunnel bị rớt và không kết nối lại được",
        (Lang::Vi, E::LeaseExpired) => "tunnel đã hết giờ. Mở tunnel mới để chạy tiếp",
        (Lang::Vi, E::ProvisionFailed) => "không tạo được tunnel. Thử lại lần nữa",
        (Lang::Vi, E::DnsConflict) => "tên này đang trỏ tới chỗ khác. Chọn tên khác",
        (Lang::Vi, E::TunnelNotFound) => "tunnel này không còn nữa. Có thể nó đã hết hạn",
        (Lang::Vi, E::ChallengeExpired) => "mất nhiều thời gian quá, nport sẽ tự thử lại",
        (Lang::Vi, E::ShutdownTimeout) => "hết thời gian mà vẫn còn request đang chạy",
        (Lang::Vi, E::ConfigUnreadable) => {
            "không đọc được ~/.nport/config.toml. Sửa lại hoặc xoá file đó"
        }
        (Lang::Vi, E::ConfigUnwritable) => {
            "không ghi được ~/.nport/config.toml. Kiểm tra quyền ghi của ~/.nport"
        }
        (Lang::Vi, E::UpdateFailed) => "nport không tự cập nhật được. Bản đang cài vẫn giữ nguyên",
        (Lang::Vi, E::NoNodeAvailable) => {
            "hiện không có server NPort nào sẵn sàng. Thử lại sau ít phút, hoặc dùng --backend"
        }
        (Lang::Vi, E::NodeUnreachable) => "server NPort đó không trả lời",

        (Lang::Vibe, E::SubdomainInUse) => {
            "tên này có người xài rồi. Chọn tên khác, hoặc bỏ -s cho nport đặt giùm"
        }
        (Lang::Vibe, E::SubdomainReserved) => "tên này bị giữ chỗ rồi, chọn tên khác nha",
        (Lang::Vibe, E::InvalidSubdomain) => "tên này sai luật subdomain, sửa xíu nha",
        (Lang::Vibe, E::LocalPortClosed) => {
            "port này trống trơn, chưa có gì chạy. Bật app lên trước đã"
        }
        (Lang::Vibe, E::LocalPortInvalid) => "port này không xài được. Port phải từ 1 tới 65535",
        (Lang::Vibe, E::BackendInvalid) => "địa chỉ này không phải URL http:// hay https:// nha",
        (Lang::Vibe, E::LocalRequestFailed) => {
            "server local của bạn vừa từ chối hoặc ngắt một request. Tunnel vẫn ổn nha"
        }
        (Lang::Vibe, E::RateLimited) => "gửi request dồn dập quá. Đợi chút rồi thử lại",
        (Lang::Vibe, E::ConcurrencyLimit) => {
            "bạn mở đủ số tunnel tối đa rồi. Đóng bớt một cái mới mở thêm được"
        }
        (Lang::Vibe, E::CreateQuotaExceeded) => {
            "giờ này bạn tạo tunnel hơi nhiều rồi. Nghỉ chút rồi quay lại"
        }
        (Lang::Vibe, E::CapacityExhausted) => "NPort đang full chỗ. Lát thử lại nha",
        (Lang::Vibe, E::ClientTooOld) => {
            "nport này cũ quá rồi, lên đời bằng `{command}` rồi chạy lại"
        }
        (Lang::Vibe, E::EdgeConnectFailed) => "không với tới edge của Cloudflare",
        (Lang::Vibe, E::EdgeDiscoveryFailed) => "tìm không ra edge của Cloudflare",
        (Lang::Vibe, E::EdgeProtocolError) => {
            "edge của Cloudflare gửi gì đó nport đọc không hiểu. Lên đời nport đi, vẫn lỗi thì báo giùm nha"
        }
        (Lang::Vibe, E::EdgeRegistrationRefused) => {
            "edge của Cloudflare không nhận token của tunnel này. Chắc token hết hạn hoặc bị thu hồi rồi"
        }
        (Lang::Vibe, E::TunnelLost) => "tunnel rớt mạng, nối lại không được",
        (Lang::Vibe, E::LeaseExpired) => "tunnel hết giờ rồi, mở cái mới đi",
        (Lang::Vibe, E::ProvisionFailed) => "tạo tunnel không được. Thử lại phát nữa xem",
        (Lang::Vibe, E::DnsConflict) => "tên này đang trỏ đi chỗ khác rồi. Chọn tên khác nha",
        (Lang::Vibe, E::TunnelNotFound) => "tunnel đó không còn nữa, chắc hết hạn rồi",
        (Lang::Vibe, E::ChallengeExpired) => "lâu quá, để nport tự thử lại",
        (Lang::Vibe, E::ShutdownTimeout) => "hết giờ mà vẫn còn vài request chạy dở",
        (Lang::Vibe, E::ConfigUnreadable) => {
            "đọc ~/.nport/config.toml không được. Sửa hoặc xoá file đó đi"
        }
        (Lang::Vibe, E::ConfigUnwritable) => {
            "ghi ~/.nport/config.toml không được. Coi lại quyền ghi của ~/.nport"
        }
        (Lang::Vibe, E::UpdateFailed) => "lên đời không được. Bản đang cài vẫn y nguyên, đừng lo",
        (Lang::Vibe, E::NoNodeAvailable) => {
            "giờ không có server NPort nào rảnh. Lát thử lại, hoặc xài --backend"
        }
        (Lang::Vibe, E::NodeUnreachable) => "server NPort đó gọi hoài không bắt máy",

        (Lang::Es, E::SubdomainInUse) => {
            "ese nombre ya está en uso. Elige otro, o quita -s y nport elige uno"
        }
        (Lang::Es, E::SubdomainReserved) => "ese nombre está reservado. Elige otro",
        (Lang::Es, E::InvalidSubdomain) => "ese nombre no sirve como subdomain",
        (Lang::Es, E::LocalPortClosed) => {
            "no hay nada escuchando en ese port. Arranca tu app primero"
        }
        (Lang::Es, E::LocalPortInvalid) => "ese port no sirve. Usa uno entre 1 y 65535",
        (Lang::Es, E::BackendInvalid) => "esa dirección no es una URL http:// o https:// válida",
        (Lang::Es, E::LocalRequestFailed) => {
            "tu server local rechazó o cortó un request. El tunnel está bien"
        }
        (Lang::Es, E::RateLimited) => {
            "demasiados requests. Espera un momento y vuelve a intentarlo"
        }
        (Lang::Es, E::ConcurrencyLimit) => {
            "ya tienes abiertos todos los tunnels permitidos. Cierra uno para abrir otro"
        }
        (Lang::Es, E::CreateQuotaExceeded) => {
            "creaste demasiados tunnels en esta hora. Espera un rato y vuelve a intentarlo"
        }
        (Lang::Es, E::CapacityExhausted) => "NPort está lleno ahora mismo. Inténtalo en un rato",
        (Lang::Es, E::ClientTooOld) => {
            "esta versión de nport es demasiado antigua. Actualízala con `{command}` y vuelve a intentarlo"
        }
        (Lang::Es, E::EdgeConnectFailed) => "no se pudo llegar al edge de Cloudflare",
        (Lang::Es, E::EdgeDiscoveryFailed) => "no se encontró el edge de Cloudflare",
        (Lang::Es, E::EdgeProtocolError) => {
            "el edge de Cloudflare envió algo que nport no sabe leer. Actualiza nport y, si sigue pasando, repórtalo"
        }
        (Lang::Es, E::EdgeRegistrationRefused) => {
            "el edge de Cloudflare rechazó el token de este tunnel. Puede que haya caducado o que lo hayan revocado"
        }
        (Lang::Es, E::TunnelLost) => "el tunnel se cayó y no pudo reconectar",
        (Lang::Es, E::LeaseExpired) => "se acabó el tiempo del tunnel. Abre uno nuevo",
        (Lang::Es, E::ProvisionFailed) => "no se pudo crear el tunnel. Inténtalo de nuevo",
        (Lang::Es, E::DnsConflict) => "ese nombre ya apunta a otro sitio. Elige otro",
        (Lang::Es, E::TunnelNotFound) => "ese tunnel ya no existe. Puede que haya caducado",
        (Lang::Es, E::ChallengeExpired) => "tardó demasiado. nport lo intentará otra vez",
        (Lang::Es, E::ShutdownTimeout) => {
            "se acabó el tiempo con algunos requests todavía en curso"
        }
        (Lang::Es, E::ConfigUnreadable) => {
            "no se pudo leer ~/.nport/config.toml. Corrígelo o bórralo"
        }
        (Lang::Es, E::ConfigUnwritable) => {
            "no se pudo escribir ~/.nport/config.toml. Revisa los permisos de ~/.nport"
        }
        (Lang::Es, E::UpdateFailed) => "nport no pudo actualizarse. La copia instalada sigue igual",
        (Lang::Es, E::NoNodeAvailable) => {
            "no hay ningún server de NPort disponible ahora. Inténtalo en un rato, o usa --backend"
        }
        (Lang::Es, E::NodeUnreachable) => "ese server de NPort no respondió",

        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every code a user can reach has a sentence, in every language.
    ///
    /// The gap this closes was real and unglamorous: `EDGE_REGISTRATION_REFUSED` — what the edge says
    /// when it refuses a credential, and the ending of every `pnpm dev` run — rendered as
    /// `0: [EDGE_REGISTRATION_REFUSED] — more: …` while its three sibling edge codes all had prose.
    #[test]
    /// **Every `Message` is actually translated, not copied** (defect 130).
    ///
    /// The enum's exhaustive `match` already makes a *missing* arm a compile error — that is the
    /// property `Message` exists for. What it cannot catch is an arm that exists and says the English
    /// thing, which is one careless copy-paste away and is what a reader of the Vietnamese or Spanish
    /// binary would actually see.
    ///
    /// **This is not what found defect 130**, and the distinction matters: that string never reached
    /// `Message` at all — it was an English literal in an `eprintln!`, so no check over this table
    /// could have seen it. It was found by running the binary in three languages and reading the
    /// output, which is what UI-50 asks for. This guards the neighbouring mistake.
    fn every_message_is_translated_in_every_language() {
        for message in all_messages() {
            let langs = [Lang::En, Lang::Vi, Lang::Es, Lang::Vibe];
            let rendered: Vec<&str> = langs.iter().map(|lang| text(*lang, message)).collect();
            let distinct: std::collections::BTreeSet<&&str> = rendered.iter().collect();
            assert_eq!(
                distinct.len(),
                langs.len(),
                "{message:?} reads the same in two languages: {rendered:?}"
            );
        }
    }

    /// Listed rather than derived: `Message` has no `ALL`, and writing one only for tests would be a
    /// second place to forget a variant; `text`'s exhaustive match catches a variant that is missing.
    fn all_messages() -> [Message; 38] {
        use Message as M;
        [
            M::Forwarding,
            M::Expires,
            M::ConnectionUp,
            M::ConnectionLost,
            M::Retrying,
            M::StopHint,
            M::ShuttingDown,
            M::Stopped,
            M::LeaseEnded,
            M::PressAgainToForce,
            M::SeeMore,
            M::PortRequired,
            M::Tagline,
            M::CreatingTunnel,
            M::TunnelLive,
            M::TimeRemaining,
            M::NoTimeLimit,
            M::ServerLimits,
            M::LimitAtOnce,
            M::LimitPerHour,
            M::FooterTitle,
            M::FooterSubtitle,
            M::DropStar,
            M::BuyCoffee,
            M::TunnelShutdown,
            M::CleaningUp,
            M::CleanupDone,
            M::SubdomainReleased,
            M::GoodbyeTitle,
            M::GoodbyeMessage,
            M::Website,
            M::UpdateAvailable,
            M::UpdateManaged,
            M::UpdateUnreleased,
            M::UpToDate,
            M::Updated,
            M::Author,
            M::Language,
        ]
    }

    /// Technical terms stay English in every language (ADR-0107): these are the translations of them
    /// that were tried first and read worse than the word every developer already knows.
    const TRANSLATED_JARGON: &[&str] = &[
        "đường hầm",
        "hầm",
        "tên miền con",
        "tên miền phụ",
        "máy chủ",
        "cổng ",
        "yêu cầu",
        "túnel",
        "subdominio",
        "nodo",
        "puerto",
        "servidor",
        "petición",
        "solicitud",
        "plano de control",
    ];

    #[test]
    fn technical_terms_stay_in_english() {
        let sentences = all_messages()
            .into_iter()
            .flat_map(|message| [Lang::Vi, Lang::Es, Lang::Vibe].map(|lang| text(lang, message)))
            .chain(ErrorCode::ALL.into_iter().flat_map(|code| {
                [Lang::Vi, Lang::Es, Lang::Vibe]
                    .into_iter()
                    .filter_map(move |lang| describe(lang, code))
            }));
        for sentence in sentences {
            let lower = sentence.to_lowercase();
            for word in TRANSLATED_JARGON {
                assert!(
                    !lower.contains(word),
                    "{word:?} should stay English in: {sentence}"
                );
            }
        }
    }

    /// Users read "server", never "node" (ADR-0109). The `--node` flag and code spans are
    /// identifiers a user types, so they are the only place the word may appear.
    #[test]
    fn no_sentence_says_node() {
        let langs = [Lang::En, Lang::Vi, Lang::Es, Lang::Vibe];
        let sentences = all_messages()
            .into_iter()
            .flat_map(|message| langs.map(|lang| text(lang, message)))
            .chain(ErrorCode::ALL.into_iter().flat_map(|code| {
                langs
                    .into_iter()
                    .filter_map(move |lang| describe(lang, code))
            }));
        for sentence in sentences {
            let prose: String = sentence
                .replace("--node", "")
                .split('`')
                .step_by(2)
                .collect::<Vec<_>>()
                .join(" ");
            let word = prose
                .split(|c: char| !c.is_alphanumeric())
                .find(|w| ["node", "nodes", "nodo", "nodos"].contains(&w.to_lowercase().as_str()));
            assert!(
                word.is_none(),
                "{word:?} should read \"server\" in: {sentence}"
            );
        }
    }

    #[test]
    fn every_user_facing_code_is_translated_everywhere() {
        for code in ErrorCode::ALL {
            if UNTRANSLATED.contains(&code) {
                continue;
            }
            for lang in [Lang::En, Lang::Vi, Lang::Es, Lang::Vibe] {
                assert!(
                    describe(lang, code).is_some(),
                    "{code:?} has no {lang:?} sentence — translate it, or add it to UNTRANSLATED \
                     with the reason it is not a user's problem"
                );
            }
        }
    }

    /// And the exclusion list does not rot into a list of things that *are* translated.
    #[test]
    fn the_untranslated_list_says_what_is_true() {
        for code in UNTRANSLATED {
            for lang in [Lang::En, Lang::Vi, Lang::Es, Lang::Vibe] {
                assert!(
                    describe(lang, code).is_none(),
                    "{code:?} is translated but still listed as UNTRANSLATED — remove it from the list"
                );
            }
        }
    }

    /// A sentence is a sentence, not a code wearing one.
    #[test]
    fn no_translation_smuggles_in_a_code() {
        // `docs/ERRORS.md` owns the code and the renderer appends it; a sentence repeating it would
        // print it twice, and one that *is* it would defeat translating at all.
        for code in ErrorCode::ALL {
            for lang in [Lang::En, Lang::Vi, Lang::Es, Lang::Vibe] {
                if let Some(sentence) = describe(lang, code) {
                    assert!(
                        !sentence.contains(code.as_str()),
                        "{code:?} in {lang:?} repeats its own code: {sentence}"
                    );
                    assert!(!sentence.is_empty(), "{code:?} in {lang:?} is empty");
                }
            }
        }
    }

    /// A stand-in environment, so no test touches the real one.
    fn env(pairs: &'static [(&'static str, &'static str)]) -> impl Fn(&str) -> Option<String> {
        move |key| {
            pairs
                .iter()
                .find(|(name, _)| *name == key)
                .map(|(_, value)| (*value).to_owned())
        }
    }

    /// The shared corpus (UI-23). The old desktop app read it too; a new frontend that parses the
    /// same config should read it rather than copy the cases.
    ///
    /// The two parsers take the same tag out of the same `~/.nport/config.toml`, so they have to
    /// agree — and until this file they agreed only because somebody copied the cases across. Both
    /// suites would have stayed green through a divergence.
    ///
    /// **The corpus is hand-written and must stay so.** Generating it from `Lang::parse` would make
    /// it agree with whatever this function currently does, which is the self-consistency trap
    /// `.claude/skills/testing-policy/SKILL.md` opens with: it would certify a broken parser and pull
    /// the TypeScript into agreement with the break.
    #[test]
    fn the_shared_corpus_parses_as_it_says_it_should() {
        let path =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/lang-tags.json");
        let raw = std::fs::read_to_string(&path).expect("the corpus is checked in");
        let corpus: serde_json::Value =
            serde_json::from_str(&raw).expect("the corpus is valid JSON");

        let cases = corpus["cases"].as_array().expect("cases is an array");
        assert!(cases.len() >= 20, "a corpus this small proves little");

        for case in cases {
            let tag = case["tag"].as_str().expect("every case has a tag");
            let want = case["lang"].as_str();
            let why = case["why"].as_str().unwrap_or("");

            let got = Lang::parse(tag);
            let got_str = got.map(|lang| match lang {
                Lang::En => "en",
                Lang::Vi => "vi",
                Lang::Es => "es",
                Lang::Vibe => "vibe",
            });

            assert_eq!(got_str, want, "tag {tag:?}: {why}");
        }
    }

    #[test]
    fn a_locale_is_read_down_to_its_language() {
        // What is actually in `LANG` on a real machine.
        assert_eq!(Lang::parse("vi_VN.UTF-8"), Some(Lang::Vi));
        assert_eq!(Lang::parse("es-ES"), Some(Lang::Es));
        assert_eq!(Lang::parse("en_GB.UTF-8@euro"), Some(Lang::En));
        // Not a locale anyone has, so only an explicit setting reaches it — and `vi-vibe` stays Vietnamese.
        assert_eq!(Lang::parse("vibe"), Some(Lang::Vibe));
        assert_eq!(Lang::parse("viber"), Some(Lang::Vibe));
        assert_eq!(Lang::parse("vi-vibe"), Some(Lang::Vi));
        assert_eq!(
            Lang::parse("de"),
            None,
            "unknown is not English, it is unknown"
        );
    }

    #[test]
    fn the_flag_beats_everything_else() {
        let detected = Lang::detect(
            Some("es"),
            Some("vi"),
            env(&[("NPORT_LANG", "vi"), ("LANG", "vi_VN.UTF-8")]),
            None,
        );
        assert_eq!(detected, Lang::Es);
    }

    #[test]
    fn the_documented_order_holds_all_the_way_down() {
        // NPORT_LANG over the config file, the config file over the ambient locale, and English when
        // nothing says otherwise.
        assert_eq!(
            Lang::detect(None, Some("es"), env(&[("NPORT_LANG", "vi")]), None),
            Lang::Vi
        );
        assert_eq!(
            Lang::detect(None, Some("es"), env(&[("LANG", "vi_VN.UTF-8")]), None),
            Lang::Es
        );
        assert_eq!(
            Lang::detect(
                None,
                None,
                env(&[("LC_ALL", "es_ES.UTF-8"), ("LANG", "vi_VN")]),
                None
            ),
            Lang::Es,
            "LC_ALL outranks LANG"
        );
        assert_eq!(Lang::detect(None, None, env(&[]), None), Lang::En);
    }

    #[test]
    fn an_unreadable_language_setting_does_not_stop_the_tunnel() {
        // Being unable to read the interface is a reason to fall back, never a reason to refuse to
        // open a tunnel — and `--lang klingon` is a typo, not an emergency.
        assert_eq!(
            Lang::detect(Some("klingon"), None, env(&[]), None),
            Lang::En
        );
        assert_eq!(
            Lang::detect(Some("klingon"), None, env(&[("LANG", "es_ES")]), None),
            Lang::Es,
            "an unusable flag keeps looking rather than short-circuiting to English"
        );
    }

    #[test]
    fn a_vietnamese_machine_gets_the_vibe_and_plain_vietnamese_is_asked_for() {
        assert_eq!(
            Lang::detect(None, None, env(&[("LANG", "vi_VN.UTF-8")]), None),
            Lang::Vibe
        );
        for explicit in [
            Lang::detect(Some("vi"), None, env(&[("LANG", "vi_VN.UTF-8")]), None),
            Lang::detect(
                None,
                None,
                env(&[("NPORT_LANG", "vi"), ("LANG", "vi_VN")]),
                None,
            ),
            Lang::detect(None, Some("vi"), env(&[("LANG", "vi_VN")]), None),
        ] {
            assert_eq!(explicit, Lang::Vi, "`vi` by name is the plain voice");
        }
    }

    #[test]
    fn the_os_locale_is_the_last_word_before_english() {
        // `LANG=C.UTF-8` is what a macOS terminal often has: no language, so the OS gets asked.
        let c = env(&[("LANG", "C.UTF-8")]);
        assert_eq!(Lang::detect(None, None, &c, Some("vi-VN")), Lang::Vibe);
        assert_eq!(Lang::detect(None, None, &c, Some("es-ES")), Lang::Es);
        assert_eq!(Lang::detect(None, None, &c, None), Lang::En);
        // A language once chosen is kept, whatever the machine says.
        assert_eq!(Lang::detect(None, Some("en"), &c, Some("vi-VN")), Lang::En);
        assert_eq!(Lang::detect(None, Some("vi"), &c, Some("vi-VN")), Lang::Vi);
        // And the shell's own locale still outranks the OS's.
        assert_eq!(
            Lang::detect(None, None, env(&[("LANG", "es_ES")]), Some("vi-VN")),
            Lang::Es
        );
    }

    #[test]
    fn every_message_exists_in_every_language() {
        // The property the enum buys: a missing translation is a compile error, and this asserts the
        // catalogue is not quietly returning English for another language.
        let all = [
            Message::Forwarding,
            Message::Expires,
            Message::ConnectionUp,
            Message::ConnectionLost,
            Message::Retrying,
            Message::StopHint,
            Message::ShuttingDown,
            Message::Stopped,
            Message::LeaseEnded,
            Message::PressAgainToForce,
            Message::SeeMore,
        ];

        for message in all {
            for lang in [Lang::En, Lang::Vi, Lang::Es, Lang::Vibe] {
                assert!(!text(lang, message).is_empty(), "{lang} {message:?}");
            }
            assert_ne!(
                text(Lang::En, message),
                text(Lang::Vi, message),
                "{message:?} is not translated into Vietnamese"
            );
        }
    }

    #[test]
    fn the_codes_a_user_can_cause_are_translated() {
        // The subset that matters: what someone running `nport` can actually produce and act on.
        // Everything else falls back to the code and its docs URL, which is honest rather than
        // guessed.
        for code in [
            ErrorCode::SubdomainInUse,
            ErrorCode::LocalPortClosed,
            ErrorCode::RateLimited,
            ErrorCode::EdgeProtocolError,
        ] {
            for lang in [Lang::En, Lang::Vi, Lang::Es, Lang::Vibe] {
                assert!(describe(lang, code).is_some(), "{lang} {code}");
            }
        }
    }

    #[test]
    fn an_untranslated_code_is_absent_rather_than_english() {
        // `None` is what makes the caller fall back to the code plus its documentation URL. Silently
        // returning English here would hide the gap and ship it to a Vietnamese user.
        //
        // Uses a code from `UNTRANSLATED` on purpose. This test used to name `DnsConflict`, which was
        // an example of the gap rather than of the policy — and it quietly became wrong the moment
        // that code got the sentence it should always have had.
        assert_eq!(describe(Lang::Vi, ErrorCode::Internal), None);
    }
}
