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
        (Lang::En, M::Expires) => "expires",
        (Lang::En, M::ConnectionUp) => "connection up",
        (Lang::En, M::ConnectionLost) => "connection lost",
        (Lang::En, M::Retrying) => "retrying",
        (Lang::En, M::StopHint) => "press Ctrl+C to stop",
        (Lang::En, M::ShuttingDown) => "shutting down",
        (Lang::En, M::Stopped) => "stopped",
        (Lang::En, M::LeaseEnded) => "your tunnel's time is up",
        (Lang::En, M::PressAgainToForce) => "press Ctrl+C again to exit immediately",
        (Lang::En, M::SeeMore) => "more",
        (Lang::En, M::PortRequired) => "a port is required — try `nport 3000`, or `nport --help`",
        (Lang::En, M::Tagline) => "Free, no signup · from Vietnam ❤️",
        (Lang::En, M::CreatingTunnel) => "Creating tunnel for port {port}...",
        (Lang::En, M::TunnelLive) => "🚀 WE LIVE BABY!",
        (Lang::En, M::TimeRemaining) => "⏱️  Time:     {time} remaining",
        (Lang::En, M::FooterTitle) => "🔥 KEEP THE VIBE ALIVE?",
        (Lang::En, M::FooterSubtitle) => "(Made with ❤️  in Vietnam)",
        (Lang::En, M::DropStar) => "⭐️  Drop a Star:   ",
        (Lang::En, M::BuyCoffee) => "☕️  Buy Coffee:    ",
        (Lang::En, M::TunnelShutdown) => "🛑 TUNNEL SHUTDOWN.",
        (Lang::En, M::CleaningUp) => "Cleaning up... ",
        (Lang::En, M::CleanupDone) => "Done.",
        (Lang::En, M::SubdomainReleased) => "Subdomain...   Released. 🗑️",
        (Lang::En, M::GoodbyeTitle) => "👋 BEFORE YOU GO...",
        (Lang::En, M::GoodbyeMessage) => "Thanks for using NPort!",
        (Lang::En, M::Website) => "🌐 Website:     ",
        (Lang::En, M::Author) => "👤 Author:      ",
        (Lang::En, M::Language) => "🌍 Language:    ",
        (Lang::En, M::UpdateAvailable) => "nport {version} is out — update with: {command}",
        (Lang::En, M::UpdateManaged) => {
            "this nport is managed by a package manager — update with: {command}"
        }
        (Lang::En, M::UpdateUnreleased) => {
            "this build was not installed from a release, so it does not update itself"
        }
        (Lang::En, M::UpToDate) => "nport {version} is the newest version",
        (Lang::En, M::Updated) => "updated to nport {version}",

        (Lang::Vi, M::Forwarding) => "chuyển tiếp tới",
        (Lang::Vi, M::Expires) => "hết hạn",
        (Lang::Vi, M::ConnectionUp) => "kết nối đã sẵn sàng",
        (Lang::Vi, M::ConnectionLost) => "mất kết nối",
        (Lang::Vi, M::Retrying) => "đang thử lại",
        (Lang::Vi, M::StopHint) => "nhấn Ctrl+C để dừng",
        (Lang::Vi, M::ShuttingDown) => "đang tắt",
        (Lang::Vi, M::Stopped) => "đã dừng",
        (Lang::Vi, M::LeaseEnded) => "tunnel của bạn đã hết thời gian",
        (Lang::Vi, M::PressAgainToForce) => "nhấn Ctrl+C lần nữa để thoát ngay",
        (Lang::Vi, M::SeeMore) => "chi tiết",
        (Lang::Vi, M::PortRequired) => "cần một port — thử `nport 3000`, hoặc `nport --help`",
        (Lang::Vi, M::Tagline) => "Việt Nam Mãi Đỉnh ❤️",
        (Lang::Vi, M::CreatingTunnel) => "🛠️ Đang tạo tunnel cho port {port}... Chuẩn bị bay nào!",
        (Lang::Vi, M::TunnelLive) => "🚀 BẬT MODE TỐC HÀNH! ĐANG BAY RỒI NÈ!",
        (Lang::Vi, M::TimeRemaining) => "⏱️  Tăng tốc thần sầu: Còn {time} để quẩy!",
        (Lang::Vi, M::FooterTitle) => "🔥 LƯU DANH SỬ SÁCH! ĐỪNG QUÊN STAR ⭐️",
        (Lang::Vi, M::FooterSubtitle) => "(Made in Việt Nam, chuẩn không cần chỉnh! ❤️)",
        (Lang::Vi, M::DropStar) => "⭐️  Thả Star:      ",
        (Lang::Vi, M::BuyCoffee) => "☕️  Tặng Coffee:   ",
        (Lang::Vi, M::TunnelShutdown) => "🛑 Đã tới giờ 'chốt' deal rồi cả nhà ơi...",
        (Lang::Vi, M::CleaningUp) => "Đang dọn dẹp chiến trường... 🧹 ",
        (Lang::Vi, M::CleanupDone) => "Xịn xò! Đã dọn xong rồi nè.",
        (Lang::Vi, M::SubdomainReleased) => "Subdomain...   Xí xoá! Tạm biệt nhé 🗑️✨",
        (Lang::Vi, M::GoodbyeTitle) => "👋 GẶP LẠI BẠN Ở ĐƯỜNG BĂNG KHÁC...",
        (Lang::Vi, M::GoodbyeMessage) => "Cảm ơn đã quẩy NPort! Lần sau chơi tiếp nha 😘",
        (Lang::Vi, M::Website) => "🌐 Sân chơi chính: ",
        (Lang::Vi, M::Author) => "👤 Nhà tài trợ:    ",
        (Lang::Vi, M::Language) => "🌍 Đổi ngôn ngữ:   ",
        (Lang::Vi, M::UpdateAvailable) => "đã có nport {version} — cập nhật bằng: {command}",
        (Lang::Vi, M::UpdateManaged) => {
            "bản nport này do package manager cài — cập nhật bằng: {command}"
        }
        (Lang::Vi, M::UpdateUnreleased) => {
            "bản build này không cài từ một release nên không tự cập nhật"
        }
        (Lang::Vi, M::UpToDate) => "nport {version} là bản mới nhất",
        (Lang::Vi, M::Updated) => "đã cập nhật lên nport {version}",

        (Lang::Vibe, M::Forwarding) => "đang ship request tới",
        (Lang::Vibe, M::Expires) => "hết giờ lúc",
        (Lang::Vibe, M::ConnectionUp) => "lên sóng ngon lành, line",
        (Lang::Vibe, M::ConnectionLost) => "toang line",
        (Lang::Vibe, M::Retrying) => "đang cứu line",
        (Lang::Vibe, M::StopHint) => "quẩy mệt thì Ctrl+C để nghỉ nha",
        (Lang::Vibe, M::ShuttingDown) => "đang tắt đèn đóng cửa",
        (Lang::Vibe, M::Stopped) => "nghỉ khỏe rồi nha",
        (Lang::Vibe, M::LeaseEnded) => "hết giờ quẩy rồi bạn ơi, tunnel về nghỉ",
        (Lang::Vibe, M::PressAgainToForce) => "gấp quá thì Ctrl+C phát nữa là đi luôn",
        (Lang::Vibe, M::SeeMore) => "đọc thêm",
        (Lang::Vibe, M::PortRequired) => {
            "ủa port đâu? thử `nport 3000` coi, hoặc `nport --help` nè"
        }
        (Lang::Vibe, M::Tagline) => "Free, khum cần đăng ký · Made in VN ❤️",
        (Lang::Vibe, M::CreatingTunnel) => "🛠️ Đang mở tunnel cho port {port}... ngồi im xíu nha!",
        (Lang::Vibe, M::TunnelLive) => "🚀 LÊN SÓNG RỒI CẢ NHÀ ƠI! ĐỈNH NÓC KỊCH TRẦN!",
        (Lang::Vibe, M::TimeRemaining) => "⏱️  Còn {time} để flex, quẩy lẹ đi!",
        (Lang::Vibe, M::FooterTitle) => "🔥 THẤY XỊN THÌ CHO XIN TÍ TINH THẦN NHA!",
        (Lang::Vibe, M::FooterSubtitle) => "(Made in Việt Nam, uy tín hơn người yêu cũ ❤️)",
        (Lang::Vibe, M::DropStar) => "⭐️  Thả sao lấy vía: ",
        (Lang::Vibe, M::BuyCoffee) => "☕️  Bao ly cà phê:   ",
        (Lang::Vibe, M::TunnelShutdown) => "🛑 THÔI CHỐT ĐƠN, ĐÓNG TUNNEL NHA CẢ NHÀ!",
        (Lang::Vibe, M::CleaningUp) => "Dọn rác trước khi về, văn minh lắm nè... 🧹 ",
        (Lang::Vibe, M::CleanupDone) => "Sạch bong kin kít!",
        (Lang::Vibe, M::SubdomainReleased) => "Subdomain...   Trả lại giang hồ rồi nha 🗑️✨",
        (Lang::Vibe, M::GoodbyeTitle) => "👋 BYE BYE, HẸN GẶP LẠI Ở KÈO SAU...",
        (Lang::Vibe, M::GoodbyeMessage) => "Cảm ơn đã quẩy cùng NPort! Iu bạn 3000 😘",
        (Lang::Vibe, M::Website) => "🌐 Đất diễn:      ",
        (Lang::Vibe, M::Author) => "👤 Chính chủ:     ",
        (Lang::Vibe, M::Language) => "🌍 Đổi giọng:     ",
        (Lang::Vibe, M::UpdateAvailable) => "nport {version} mới cứng nè, lên đời liền: {command}",
        (Lang::Vibe, M::UpdateManaged) => {
            "bản nport này do package manager nuôi, muốn lên đời thì: {command}"
        }
        (Lang::Vibe, M::UpdateUnreleased) => "bản build tự nấu nên khum tự lên đời được nha",
        (Lang::Vibe, M::UpToDate) => "nport {version} là bản xịn nhất rồi, khỏi lo",
        (Lang::Vibe, M::Updated) => "lên đời nport {version} thành công, quá đã!",

        (Lang::Es, M::Forwarding) => "reenviando a",
        (Lang::Es, M::Expires) => "caduca",
        (Lang::Es, M::ConnectionUp) => "conexión establecida",
        (Lang::Es, M::ConnectionLost) => "conexión perdida",
        (Lang::Es, M::Retrying) => "reintentando",
        (Lang::Es, M::StopHint) => "pulsa Ctrl+C para detener",
        (Lang::Es, M::ShuttingDown) => "cerrando",
        (Lang::Es, M::Stopped) => "detenido",
        (Lang::Es, M::LeaseEnded) => "se acabó el tiempo de tu tunnel",
        (Lang::Es, M::PressAgainToForce) => "pulsa Ctrl+C otra vez para salir de inmediato",
        (Lang::Es, M::SeeMore) => "más",
        (Lang::Es, M::PortRequired) => "hace falta un port — prueba `nport 3000`, o `nport --help`",
        (Lang::Es, M::Tagline) => "Gratis y sin registro · desde Vietnam ❤️",
        (Lang::Es, M::CreatingTunnel) => "Creando tunnel para el port {port}...",
        (Lang::Es, M::TunnelLive) => "🚀 ¡ESTAMOS EN VIVO!",
        (Lang::Es, M::TimeRemaining) => "⏱️  Tiempo:     {time} restantes",
        (Lang::Es, M::FooterTitle) => "🔥 ¿MANTENER LA VIBRA VIVA?",
        (Lang::Es, M::FooterSubtitle) => "(Hecho con ❤️  en Vietnam)",
        (Lang::Es, M::DropStar) => "⭐️  Déjanos una Estrella:   ",
        (Lang::Es, M::BuyCoffee) => "☕️  Invítanos un Café:      ",
        (Lang::Es, M::TunnelShutdown) => "🛑 TUNNEL APAGADO.",
        (Lang::Es, M::CleaningUp) => "Limpiando... ",
        (Lang::Es, M::CleanupDone) => "Listo.",
        (Lang::Es, M::SubdomainReleased) => "Subdomain...   Liberado. 🗑️",
        (Lang::Es, M::GoodbyeTitle) => "👋 ANTES DE IRTE...",
        (Lang::Es, M::GoodbyeMessage) => "¡Gracias por usar NPort!",
        (Lang::Es, M::Website) => "🌐 Sitio web:     ",
        (Lang::Es, M::Author) => "👤 Autor:         ",
        (Lang::Es, M::Language) => "🌍 Idioma:        ",
        (Lang::Es, M::UpdateAvailable) => "ya salió nport {version} — actualiza con: {command}",
        (Lang::Es, M::UpdateManaged) => {
            "este nport lo gestiona un package manager — actualiza con: {command}"
        }
        (Lang::Es, M::UpdateUnreleased) => {
            "este build no se instaló desde un release, así que no se actualiza solo"
        }
        (Lang::Es, M::UpToDate) => "nport {version} es la versión más reciente",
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
        (Lang::En, E::SubdomainInUse) => "that name is taken — try another, or omit -s",
        (Lang::En, E::SubdomainReserved) => "that name is reserved",
        (Lang::En, E::InvalidSubdomain) => "that name is not a valid subdomain",
        (Lang::En, E::LocalPortClosed) => "nothing is listening on that port",
        (Lang::En, E::LocalPortInvalid) => "that is not a usable port",
        (Lang::En, E::BackendInvalid) => "that backend address is not a valid http(s) URL",
        (Lang::En, E::LocalRequestFailed) => "your local server refused a request",
        (Lang::En, E::RateLimited) => "too many requests — wait a moment",
        (Lang::En, E::ConcurrencyLimit) => "you already have as many tunnels as are allowed",
        (Lang::En, E::CreateQuotaExceeded) => "you have created too many tunnels this hour",
        (Lang::En, E::CapacityExhausted) => "NPort is at capacity right now",
        (Lang::En, E::ClientTooOld) => "this version of nport is too old — please upgrade",
        (Lang::En, E::EdgeConnectFailed) => "could not reach Cloudflare's edge",
        (Lang::En, E::EdgeDiscoveryFailed) => "could not find Cloudflare's edge",
        (Lang::En, E::EdgeProtocolError) => {
            "Cloudflare's edge answered in a way nport did not understand — please upgrade, then report it"
        }
        (Lang::En, E::EdgeRegistrationRefused) => {
            "Cloudflare's edge refused this tunnel's credential — it may have expired or been revoked"
        }
        (Lang::En, E::TunnelLost) => "the tunnel connection was lost",
        (Lang::En, E::LeaseExpired) => "the tunnel's time is up",
        (Lang::En, E::ProvisionFailed) => "the tunnel could not be created",
        (Lang::En, E::DnsConflict) => "that name already points somewhere else — try another",
        (Lang::En, E::TunnelNotFound) => "that tunnel no longer exists",
        (Lang::En, E::ChallengeExpired) => "that took too long — nport will try again",
        (Lang::En, E::ShutdownTimeout) => "some requests were still in flight when time ran out",
        (Lang::En, E::ConfigUnreadable) => "~/.nport/config.toml could not be read",
        (Lang::En, E::ConfigUnwritable) => "~/.nport/config.toml could not be written",
        (Lang::En, E::UpdateFailed) => {
            "nport could not update itself — the installed copy is unchanged"
        }
        (Lang::En, E::NoNodeAvailable) => {
            "no NPort node is available right now — try again shortly, or use --backend"
        }
        (Lang::En, E::NodeUnreachable) => "that NPort node did not answer",

        (Lang::Vi, E::SubdomainInUse) => "tên đó đã có người dùng — hãy thử tên khác, hoặc bỏ -s",
        (Lang::Vi, E::SubdomainReserved) => "tên đó được giữ riêng",
        (Lang::Vi, E::InvalidSubdomain) => "tên đó không phải là subdomain hợp lệ",
        (Lang::Vi, E::LocalPortClosed) => "không có gì đang lắng nghe ở port đó",
        (Lang::Vi, E::LocalPortInvalid) => "đó không phải là port dùng được",
        (Lang::Vi, E::BackendInvalid) => "địa chỉ backend đó không phải là URL http(s) hợp lệ",
        (Lang::Vi, E::LocalRequestFailed) => "server local của bạn đã từ chối một request",
        (Lang::Vi, E::RateLimited) => "quá nhiều request — hãy đợi một lát",
        (Lang::Vi, E::ConcurrencyLimit) => "bạn đã dùng hết số tunnel được phép",
        (Lang::Vi, E::CreateQuotaExceeded) => "bạn đã tạo quá nhiều tunnel trong giờ này",
        (Lang::Vi, E::CapacityExhausted) => "NPort đang quá tải",
        (Lang::Vi, E::ClientTooOld) => "phiên bản nport này quá cũ — vui lòng nâng cấp",
        (Lang::Vi, E::EdgeConnectFailed) => "không kết nối được tới edge của Cloudflare",
        (Lang::Vi, E::EdgeDiscoveryFailed) => "không tìm được edge của Cloudflare",
        (Lang::Vi, E::EdgeProtocolError) => {
            "edge của Cloudflare trả lời theo cách nport không hiểu — hãy nâng cấp, rồi báo lỗi"
        }
        (Lang::Vi, E::EdgeRegistrationRefused) => {
            "edge của Cloudflare đã từ chối thông tin xác thực của tunnel này — có thể nó đã hết hạn hoặc bị thu hồi"
        }
        (Lang::Vi, E::TunnelLost) => "kết nối tunnel đã bị mất",
        (Lang::Vi, E::LeaseExpired) => "tunnel đã hết thời gian",
        (Lang::Vi, E::ProvisionFailed) => "không tạo được tunnel",
        (Lang::Vi, E::DnsConflict) => "tên đó đã trỏ tới nơi khác — hãy thử tên khác",
        (Lang::Vi, E::TunnelNotFound) => "tunnel đó không còn tồn tại",
        (Lang::Vi, E::ChallengeExpired) => "việc đó mất quá nhiều thời gian — nport sẽ thử lại",
        (Lang::Vi, E::ShutdownTimeout) => "vẫn còn một số request đang dở khi hết thời gian",
        (Lang::Vi, E::ConfigUnreadable) => "không đọc được ~/.nport/config.toml",
        (Lang::Vi, E::ConfigUnwritable) => "không ghi được ~/.nport/config.toml",
        (Lang::Vi, E::UpdateFailed) => "nport không tự cập nhật được — bản đang cài vẫn giữ nguyên",
        (Lang::Vi, E::NoNodeAvailable) => {
            "hiện không có node NPort nào khả dụng — hãy thử lại sau, hoặc dùng --backend"
        }
        (Lang::Vi, E::NodeUnreachable) => "node NPort đó không trả lời",

        (Lang::Vibe, E::SubdomainInUse) => {
            "tên này có chủ rồi bạn ơi — chọn tên khác, hoặc bỏ -s cho nport đặt giùm"
        }
        (Lang::Vibe, E::SubdomainReserved) => "tên này đặt gạch giữ chỗ rồi, khum xài được",
        (Lang::Vibe, E::InvalidSubdomain) => "tên này sai luật subdomain rồi, sửa xíu nha",
        (Lang::Vibe, E::LocalPortClosed) => {
            "port đó vắng tanh, chưa ai chạy server hết — bật server lên đã nha"
        }
        (Lang::Vibe, E::LocalPortInvalid) => "port này khum xài được đâu",
        (Lang::Vibe, E::BackendInvalid) => "địa chỉ backend này hông phải URL http(s) xịn",
        (Lang::Vibe, E::LocalRequestFailed) => "server local của bạn vừa phũ một request",
        (Lang::Vibe, E::RateLimited) => "spam dữ quá rồi — hít thở sâu, đợi chút nha",
        (Lang::Vibe, E::ConcurrencyLimit) => "bạn mở đủ số tunnel được phép rồi, tham quá à",
        (Lang::Vibe, E::CreateQuotaExceeded) => {
            "giờ này mở tunnel hơi bị nhiều rồi, nghỉ xíu rồi quay lại"
        }
        (Lang::Vibe, E::CapacityExhausted) => "NPort đang đông như hội, full slot rồi",
        (Lang::Vibe, E::ClientTooOld) => "nport này cổ lỗ sĩ quá rồi — lên đời bản mới đi",
        (Lang::Vibe, E::EdgeConnectFailed) => "với hoài khum tới edge của Cloudflare",
        (Lang::Vibe, E::EdgeDiscoveryFailed) => "lạc trôi, tìm hông ra edge của Cloudflare",
        (Lang::Vibe, E::EdgeProtocolError) => {
            "edge của Cloudflare nói gì nport nghe khum hiểu — lên đời bản mới rồi báo lỗi giùm nha"
        }
        (Lang::Vibe, E::EdgeRegistrationRefused) => {
            "edge của Cloudflare từ chối giấy thông hành của tunnel này — chắc hết hạn hoặc bị thu hồi rồi"
        }
        (Lang::Vibe, E::TunnelLost) => "toang, đứt kết nối tunnel rồi",
        (Lang::Vibe, E::LeaseExpired) => "tunnel hết giờ chơi rồi",
        (Lang::Vibe, E::ProvisionFailed) => "tạo tunnel khum nổi, toang",
        (Lang::Vibe, E::DnsConflict) => "tên này đang trỏ chỗ khác rồi — chọn tên khác nha",
        (Lang::Vibe, E::TunnelNotFound) => "tunnel đó bay màu rồi, hết còn",
        (Lang::Vibe, E::ChallengeExpired) => "lâu quá trời — để nport tự thử lại liền",
        (Lang::Vibe, E::ShutdownTimeout) => "hết giờ mà vẫn còn vài request chạy dở",
        (Lang::Vibe, E::ConfigUnreadable) => "đọc ~/.nport/config.toml hông được",
        (Lang::Vibe, E::ConfigUnwritable) => "ghi ~/.nport/config.toml hông được",
        (Lang::Vibe, E::UpdateFailed) => "lên đời thất bại — bản đang cài vẫn y nguyên, đừng lo",
        (Lang::Vibe, E::NoNodeAvailable) => {
            "giờ hông có node NPort nào rảnh — lát thử lại, hoặc xài --backend"
        }
        (Lang::Vibe, E::NodeUnreachable) => "node NPort đó gọi hoài khum bắt máy",

        (Lang::Es, E::SubdomainInUse) => "ese nombre ya está en uso — prueba otro, u omite -s",
        (Lang::Es, E::SubdomainReserved) => "ese nombre está reservado",
        (Lang::Es, E::InvalidSubdomain) => "ese nombre no es un subdomain válido",
        (Lang::Es, E::LocalPortClosed) => "no hay nada escuchando en ese port",
        (Lang::Es, E::LocalPortInvalid) => "ese port no se puede usar",
        (Lang::Es, E::BackendInvalid) => "esa dirección de backend no es una URL http(s) válida",
        (Lang::Es, E::LocalRequestFailed) => "tu server local rechazó un request",
        (Lang::Es, E::RateLimited) => "demasiados requests — espera un momento",
        (Lang::Es, E::ConcurrencyLimit) => "ya tienes tantos tunnels como se permiten",
        (Lang::Es, E::CreateQuotaExceeded) => "has creado demasiados tunnels esta hora",
        (Lang::Es, E::CapacityExhausted) => "NPort está al límite de capacidad",
        (Lang::Es, E::ClientTooOld) => "esta versión de nport es demasiado antigua — actualiza",
        (Lang::Es, E::EdgeConnectFailed) => "no se pudo contactar con el edge de Cloudflare",
        (Lang::Es, E::EdgeDiscoveryFailed) => "no se pudo encontrar el edge de Cloudflare",
        (Lang::Es, E::EdgeProtocolError) => {
            "el edge de Cloudflare respondió de un modo que nport no entiende — actualiza y repórtalo"
        }
        (Lang::Es, E::EdgeRegistrationRefused) => {
            "el edge de Cloudflare rechazó la credencial de este tunnel — puede haber caducado o haber sido revocada"
        }
        (Lang::Es, E::TunnelLost) => "se perdió la conexión del tunnel",
        (Lang::Es, E::LeaseExpired) => "se acabó el tiempo del tunnel",
        (Lang::Es, E::ProvisionFailed) => "no se pudo crear el tunnel",
        (Lang::Es, E::DnsConflict) => "ese nombre ya apunta a otro sitio — prueba otro",
        (Lang::Es, E::TunnelNotFound) => "ese tunnel ya no existe",
        (Lang::Es, E::ChallengeExpired) => "eso tardó demasiado — nport lo intentará de nuevo",
        (Lang::Es, E::ShutdownTimeout) => {
            "algunos requests seguían en curso cuando se agotó el tiempo"
        }
        (Lang::Es, E::ConfigUnreadable) => "no se pudo leer ~/.nport/config.toml",
        (Lang::Es, E::ConfigUnwritable) => "no se pudo escribir ~/.nport/config.toml",
        (Lang::Es, E::UpdateFailed) => "nport no pudo actualizarse — la copia instalada no cambió",
        (Lang::Es, E::NoNodeAvailable) => {
            "ningún node de NPort está disponible ahora — inténtalo pronto, o usa --backend"
        }
        (Lang::Es, E::NodeUnreachable) => "ese node de NPort no respondió",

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
    fn all_messages() -> [Message; 34] {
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

    /// Technical terms stay English in every language (ADR-0104): these are the translations of them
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
