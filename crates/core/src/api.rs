//! The control-plane client: everything `crates/core` says to `gw.nport.link`.
//!
//! Five endpoints, one lifecycle (`docs/API.md`): take a challenge, solve it, claim a subdomain,
//! heartbeat every 30 seconds, release on shutdown. **The types are not written here.** They come
//! from `crates/contract`, generated from `packages/contract` (invariant 7), so a field that drifts
//! is a compile error rather than a runtime surprise — which is exactly the bug class v2 shipped.
//!
//! ## Why this speaks HTTP itself
//!
//! ADR-0029. Everything below is built on `tokio-rustls`, `rustls-native-certs`, `aws-lc-rs`, and
//! `serde_json` — all of which the binary already links for the connector. Five JSON endpoints
//! against our own server, with `connection: close` so end-of-socket delimits every response, need
//! roughly a hundred lines that `crates/core` already had in [`crate::proxy`].
//!
//! ## The rules that are not this module's to bend
//!
//! - **The server is authoritative for expiry** (invariant 3). `expiresAt` is displayed and never
//!   enforced locally; v2 enforced its four-hour limit with a client-side `setTimeout`, which meant
//!   the limit was advisory (defect R6).
//! - **`POST /v1/tunnels` is never retried automatically** (`docs/API.md`). It is the one endpoint
//!   that is not idempotent, and a retry that quietly creates a second tunnel spends the caller's
//!   concurrency cap on a tunnel nobody knows about.
//! - **Errors are codes, not prose.** Every failure carries an [`ErrorCode`]; the `message` is kept
//!   only so a bug report can quote it, and matching on it is what ADR-0018 exists to forbid.
//! - **The tunnel token never leaves this module except into a [`TunnelToken`].** It arrives in a
//!   response body, and the only thing done with it is parsing.

use std::sync::Arc;
use std::time::Duration;

use nport_contract::{
    ChallengeResponse, ClientKind, CreateTunnelRequest, CreateTunnelResponse, DeleteTunnelRequest,
    ErrorCode, ErrorEnvelope, HeartbeatRequest, HeartbeatResponse, MetaResponse, NodeListResponse,
};
use tokio::io::{AsyncRead, AsyncWrite, AsyncWriteExt as _};
use tokio::net::TcpStream;

use crate::proxy::{OriginError, ResponseHead, decode_chunked};

/// How long any single request may take.
///
/// Generous for `POST /v1/tunnels`, which makes about four Cloudflare API calls behind the scenes,
/// and short enough that a wedged network does not look like a hung client.
pub const REQUEST_TIMEOUT: Duration = Duration::from_secs(30);

/// The production control plane. Defined in `config` so it builds without `runtime` (ADR-0084).
pub use crate::config::DEFAULT_BACKEND;

/// Ceiling on a response body. The largest of these is a few hundred bytes.
const MAX_RESPONSE_BODY: usize = 256 * 1024;

/// What went wrong talking to the control plane.
#[derive(Debug, thiserror::Error)]
pub enum ApiError {
    /// The backend URL could not be understood.
    #[error("the backend address could not be parsed")]
    Backend,
    /// The connection failed, timed out, or died mid-request.
    #[error("could not reach the control plane")]
    Unreachable(#[source] Box<dyn std::error::Error + Send + Sync>),
    /// The server answered, and said no.
    ///
    /// **Branch on `code`.** `message` is the server's own English or the caller's language, and it
    /// may change freely (ADR-0018).
    #[error("the control plane refused the request: {code:?}")]
    Refused {
        code: ErrorCode,
        status: u16,
        /// Human-readable, for a bug report. Never match on it.
        message: String,
        /// From `Retry-After`, on a `429` or `503`. Honour it rather than inventing a tighter loop.
        retry_after: Option<Duration>,
    },
    /// The response arrived but was not what the contract describes.
    #[error("the control plane's response could not be understood")]
    Malformed(#[source] Box<dyn std::error::Error + Send + Sync>),
}

impl ApiError {
    /// The code a user should see. Codes, never prose — only `apps/cli` knows the language.
    #[must_use]
    pub fn code(&self) -> ErrorCode {
        match self {
            Self::Refused { code, .. } => *code,
            // **`Backend` is the address the user typed, and it never left the machine** (defect
            // 161). It was folded in below on the reasoning that everything else is "we could not
            // talk to the control plane" — true of the other two and false of this one, which is a
            // parse failure before any request exists. `PROVISION_FAILED` publishes *"the saga could
            // not complete and was compensated"* and the action *"Retry. Quote `requestId`"*: no
            // saga ran, there is no `requestId`, and retrying an unparseable URL fails identically
            // forever. `retryable()` below already returns `false` here, so the type contradicted
            // the code it reported.
            Self::Backend => ErrorCode::BackendInvalid,
            // These two are genuinely "we could not talk to the control plane", which is what
            // PROVISION_FAILED describes from the client's side.
            Self::Unreachable(_) | Self::Malformed(_) => ErrorCode::ProvisionFailed,
        }
    }

    /// Whether the caller may try the *same* request again.
    ///
    /// Never consult this for `POST /v1/tunnels`: it is not idempotent, and [`Api::create_tunnel`]
    /// deliberately does not retry.
    #[must_use]
    pub fn retryable(&self) -> bool {
        match self {
            Self::Refused { status, .. } => matches!(status, 429 | 500..=599),
            Self::Unreachable(_) => true,
            Self::Backend | Self::Malformed(_) => false,
        }
    }

    /// How long the server asked us to wait, if it did.
    #[must_use]
    pub fn retry_after(&self) -> Option<Duration> {
        match self {
            Self::Refused { retry_after, .. } => *retry_after,
            _ => None,
        }
    }
}

/// Where the control plane lives, taken apart once so every request does not re-parse it.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Backend {
    tls: bool,
    host: String,
    port: u16,
    /// Any path the base URL carried, without a trailing slash. Usually empty.
    prefix: String,
}

impl Backend {
    /// Parses `https://gw.nport.link`, `http://localhost:8787` or `http://[::1]:8787`.
    ///
    /// Plaintext is supported on purpose: `pnpm dev` serves over HTTP, and `--backend` points at
    /// it (`docs/SELF_HOSTING.md`). It is opt-in through the URL and never a fallback — a scheme
    /// that silently downgraded would put a tunnel token on the wire in the clear.
    ///
    /// **The host is stored unbracketed** — `::1`, not `[::1]` — because that is the form
    /// [`TcpStream::connect`] and rustls' `ServerName` both want. The brackets go back on only where
    /// the wire asks for them, which is the `host` header; see [`Backend::host_header`].
    fn parse(base: &str) -> Result<Self, ApiError> {
        let (scheme, rest) = base.split_once("://").ok_or(ApiError::Backend)?;
        let tls = match scheme {
            "https" => true,
            "http" => false,
            _ => return Err(ApiError::Backend),
        };

        let (authority, path) = rest.split_once('/').map_or((rest, ""), |(a, p)| (a, p));
        if authority.is_empty() {
            return Err(ApiError::Backend);
        }
        let default_port = if tls { 443 } else { 80 };

        // **An IPv6 literal is delimited by its brackets, and only a colon *after* the closing one
        // is a port.** Splitting the authority on its last colon — which is what this did — reads
        // `[::1]` as the host `[:` and the port `1]`, and refuses a perfectly good address; and it
        // reads `[::1]:8787` as one long host with the default port, silently connecting to 80.
        // Neither had a test, because both need a bracket to reproduce (defect 59).
        let (host, port) = if let Some(rest) = authority.strip_prefix('[') {
            let (inside, after) = rest.split_once(']').ok_or(ApiError::Backend)?;
            let port = match after {
                "" => default_port,
                _ => after
                    .strip_prefix(':')
                    .ok_or(ApiError::Backend)?
                    .parse()
                    .map_err(|_| ApiError::Backend)?,
            };
            (inside.to_owned(), port)
        } else {
            match authority.rsplit_once(':') {
                Some((host, port)) => (
                    host.to_owned(),
                    port.parse().map_err(|_| ApiError::Backend)?,
                ),
                None => (authority.to_owned(), default_port),
            }
        };

        if host.is_empty() {
            return Err(ApiError::Backend);
        }

        Ok(Self {
            tls,
            host,
            port,
            prefix: format!("/{path}").trim_end_matches('/').to_owned(),
        })
    }

    /// The host as the `host` header spells it: an IPv6 literal wears its brackets there.
    ///
    /// RFC 3986 needs them to keep the address's own colons apart from a port's.
    fn host_header(&self) -> String {
        if self.host.contains(':') {
            format!("[{}]", self.host)
        } else {
            self.host.clone()
        }
    }
}

/// A client for the NPort control plane.
#[derive(Debug, Clone)]
pub struct Api {
    backend: Backend,
    version: String,
}

impl Api {
    /// A client against `base`, e.g. [`DEFAULT_BACKEND`].
    ///
    /// # Errors
    ///
    /// [`ApiError::Backend`] if the URL is not an `http`/`https` address.
    pub fn new(base: &str) -> Result<Self, ApiError> {
        Ok(Self {
            backend: Backend::parse(base)?,
            version: env!("CARGO_PKG_VERSION").to_owned(),
        })
    }

    /// A challenge to solve. Free and stateless server-side — issuing them cannot be exhausted.
    ///
    /// # Errors
    ///
    /// See [`ApiError`].
    pub async fn challenge(&self) -> Result<ChallengeResponse, ApiError> {
        self.send("GET", "/v1/challenge", None::<&()>).await
    }

    /// The server's current limits, so nothing here has to hardcode them.
    ///
    /// # Errors
    ///
    /// See [`ApiError`].
    pub async fn meta(&self) -> Result<MetaResponse, ApiError> {
        self.send("GET", "/v1/meta", None::<&()>).await
    }

    /// The node directory, from a **registry** rather than from a node.
    ///
    /// The odd one out: every other method here talks to a node, and this one talks to the directory
    /// that lists nodes (ADR-0031). Reusing this client for it is deliberate — the two services speak
    /// the same HTTP, carry the same error envelope, and gate on the same client version, so a second
    /// client would be three hundred duplicated lines and a second place for `connection: close`
    /// handling to be subtly wrong.
    ///
    /// **Since ADR-0049 they are also behind the same hostname**, which strengthens the reuse and
    /// weakens what it used to imply. The earlier note here argued from separate hosts; that argument
    /// is gone. They are still two services, still holding different proof-of-work secrets, and still
    /// answering disjoint path spaces — which is why the registry's challenge lives at
    /// `/v1/nodes/challenge` and not alongside the node's, and why they keep separate OpenAPI
    /// documents (ADR-0046, ADR-0049).
    ///
    /// # Errors
    ///
    /// See [`ApiError`]. A registry that is unreachable is an ordinary failure here — the caller falls
    /// back to its cached list, which is what makes a single directory not a single point of failure.
    pub async fn nodes(&self) -> Result<NodeListResponse, ApiError> {
        self.send("GET", "/v1/nodes", None::<&()>).await
    }

    /// Takes a challenge, solves it, and claims `subdomain` — or a generated name if `None`.
    ///
    /// **Not retried, at any level.** `POST /v1/tunnels` is the one endpoint in the API that is not
    /// idempotent (`docs/API.md`), so a retry can leave a provisioned tunnel nobody holds the tokens
    /// for — which also spends a slot against the caller's concurrency cap until it expires. A
    /// caller that decides to try again must take a **fresh challenge**, which is what calling this
    /// method again does.
    ///
    /// # Errors
    ///
    /// See [`ApiError`]. `POW_REQUIRED` or `CHALLENGE_EXPIRED` means the solve took too long to
    /// arrive — retrying is safe, because no lease was claimed.
    pub async fn create_tunnel(
        &self,
        subdomain: Option<String>,
        client: ClientKind,
    ) -> Result<CreateTunnelResponse, ApiError> {
        let challenge = self.challenge().await?;
        let difficulty = u32::try_from(challenge.difficulty)
            .map_err(|error| ApiError::Malformed(Box::new(error)))?;

        // Blocking work — a 20-bit solve is ~100 ms of hashing — so it goes to a blocking thread
        // rather than stalling the runtime that is also serving a tunnel. `docs/conventions/rust.md`
        // forbids blocking inside an `async fn`, and this is what it means in practice.
        let solving = challenge.challenge.clone();
        let nonce = tokio::task::spawn_blocking(move || solve(&solving, difficulty))
            .await
            .map_err(|error| ApiError::Unreachable(Box::new(error)))?;

        self.send(
            "POST",
            "/v1/tunnels",
            Some(&CreateTunnelRequest {
                challenge: challenge.challenge,
                client,
                nonce,
                subdomain,
            }),
        )
        .await
    }

    /// Renews the lease. Idempotent, cheap, and the only thing keeping the tunnel alive.
    ///
    /// # Errors
    ///
    /// See [`ApiError`]. `TUNNEL_NOT_FOUND` means the lease is gone and the tunnel is over — the
    /// caller should stop rather than keep beating.
    pub async fn heartbeat(
        &self,
        subdomain: &str,
        owner_token: &str,
    ) -> Result<HeartbeatResponse, ApiError> {
        self.send(
            "POST",
            &format!("/v1/tunnels/{subdomain}/heartbeat"),
            Some(&HeartbeatRequest {
                owner_token: owner_token.to_owned(),
            }),
        )
        .await
    }

    /// Releases the lease and tears the tunnel down. Idempotent — a second delete is not an error.
    ///
    /// Skipping this is safe; the lease expires on its own (`docs/API.md`). That is what makes it
    /// correct for a shutdown path to give up on this after one try rather than delaying an exit.
    ///
    /// # Errors
    ///
    /// See [`ApiError`].
    pub async fn delete_tunnel(&self, subdomain: &str, owner_token: &str) -> Result<(), ApiError> {
        let _: Empty = self
            .send(
                "DELETE",
                &format!("/v1/tunnels/{subdomain}"),
                Some(&DeleteTunnelRequest {
                    owner_token: owner_token.to_owned(),
                }),
            )
            .await?;
        Ok(())
    }

    /// One request, start to finish.
    async fn send<B: serde::Serialize, T: serde::de::DeserializeOwned>(
        &self,
        method: &str,
        path: &str,
        body: Option<&B>,
    ) -> Result<T, ApiError> {
        let request = self.request_bytes(method, path, body)?;

        let answer = tokio::time::timeout(
            REQUEST_TIMEOUT,
            round_trip(&self.backend, &request, MAX_RESPONSE_BODY),
        )
        .await
        .map_err(|error| ApiError::Unreachable(Box::new(error)))??;

        let (head, body) = answer;
        if head.status >= 400 {
            return Err(refusal(&head, &body));
        }

        // `204 No Content` is a real answer with nothing in it, which `serde_json` cannot parse as a
        // struct — so an empty body becomes `null`, which deserializes into a unit-like type.
        let body = if body.is_empty() {
            b"null".to_vec()
        } else {
            body
        };
        serde_json::from_slice(&body).map_err(|error| ApiError::Malformed(Box::new(error)))
    }

    /// Builds the request head and body.
    fn request_bytes<B: serde::Serialize>(
        &self,
        method: &str,
        path: &str,
        body: Option<&B>,
    ) -> Result<Vec<u8>, ApiError> {
        let payload = match body {
            Some(body) => {
                serde_json::to_vec(body).map_err(|error| ApiError::Malformed(Box::new(error)))?
            }
            None => Vec::new(),
        };

        let mut head = format!(
            "{method} {}{path} HTTP/1.1\r\n\
             host: {}\r\n\
             user-agent: {USER_AGENT_PREFIX}{}\r\n\
             accept: application/json\r\n\
             connection: close\r\n",
            self.backend.prefix,
            self.backend.host_header(),
            self.version
        );
        if !payload.is_empty() {
            head.push_str("content-type: application/json\r\n");
            head.push_str(&format!("content-length: {}\r\n", payload.len()));
        }
        head.push_str("\r\n");

        let mut request = head.into_bytes();
        request.extend_from_slice(&payload);
        Ok(request)
    }
}

/// Connects, writes the request, reads the whole answer, refusing a body larger than `cap`.
async fn round_trip(
    backend: &Backend,
    request: &[u8],
    cap: usize,
) -> Result<(ResponseHead, Vec<u8>), ApiError> {
    let socket = TcpStream::connect((backend.host.as_str(), backend.port))
        .await
        .map_err(|error| ApiError::Unreachable(Box::new(error)))?;
    // Nagle would hold a small request back waiting for more; there is no more.
    let _ = socket.set_nodelay(true);

    if backend.tls {
        let connector = tokio_rustls::TlsConnector::from(Arc::new(tls_config()?));
        let name = rustls::pki_types::ServerName::try_from(backend.host.clone())
            .map_err(|error| ApiError::Unreachable(Box::new(error)))?;
        let stream = connector
            .connect(name, socket)
            .await
            .map_err(|error| ApiError::Unreachable(Box::new(error)))?;
        exchange(stream, request, cap).await
    } else {
        exchange(socket, request, cap).await
    }
}

/// Ceiling on a [`download`]. A desktop build is tens of megabytes.
pub const MAX_DOWNLOAD: usize = 512 * 1024 * 1024;

/// How long a whole [`download`] may take, redirects included.
const DOWNLOAD_TIMEOUT: Duration = Duration::from_secs(15 * 60);

/// GitHub's release links redirect once, to a signed storage URL. Five is generous.
const MAX_REDIRECTS: usize = 5;

/// The bytes at `url`, following redirects: for files that are not the control plane's JSON, such
/// as the desktop app's update manifest and the build it names.
///
/// **Authenticates nothing beyond TLS.** A caller that installs what this returns must check it
/// against a signature it trusts, as `nport-ui`'s updater does.
///
/// # Errors
///
/// [`ApiError::Backend`] for a URL that cannot be parsed, [`ApiError::Refused`] for a 4xx/5xx,
/// [`ApiError::Malformed`] for a body over `max_bytes` or too many redirects, and
/// [`ApiError::Unreachable`] for the network or the timeout.
pub async fn download(url: &str, max_bytes: usize) -> Result<Vec<u8>, ApiError> {
    tokio::time::timeout(DOWNLOAD_TIMEOUT, follow(url.to_owned(), max_bytes))
        .await
        .map_err(|error| ApiError::Unreachable(Box::new(error)))?
}

async fn follow(mut url: String, max_bytes: usize) -> Result<Vec<u8>, ApiError> {
    for _ in 0..=MAX_REDIRECTS {
        let target = Backend::parse(&url)?;
        let path = if target.prefix.is_empty() {
            "/"
        } else {
            target.prefix.as_str()
        };
        let request = format!(
            "GET {path} HTTP/1.1\r\n\
             host: {}\r\n\
             user-agent: {USER_AGENT_PREFIX}{}\r\n\
             accept: */*\r\n\
             connection: close\r\n\r\n",
            target.host_header(),
            env!("CARGO_PKG_VERSION"),
        );
        let (head, body) = round_trip(&target, request.as_bytes(), max_bytes).await?;
        match head.status {
            200 => return Ok(body),
            301 | 302 | 303 | 307 | 308 => url = redirect(&head, &target)?,
            _ => return Err(refusal(&head, &body)),
        }
    }
    Err(ApiError::Malformed("too many redirects".into()))
}

/// Where a redirect points, made absolute against the URL that answered it.
fn redirect(head: &ResponseHead, from: &Backend) -> Result<String, ApiError> {
    let location = head
        .headers
        .iter()
        .find(|(name, _)| name.eq_ignore_ascii_case("location"))
        .map(|(_, value)| value.trim())
        .ok_or_else(|| ApiError::Malformed("a redirect with no location".into()))?;
    if location.contains("://") {
        return Ok(location.to_owned());
    }
    let scheme = if from.tls { "https" } else { "http" };
    let port = match (from.tls, from.port) {
        (true, 443) | (false, 80) => String::new(),
        (_, port) => format!(":{port}"),
    };
    let path = if location.starts_with('/') {
        location.to_owned()
    } else {
        format!("/{location}")
    };
    Ok(format!("{scheme}://{}{port}{path}", from.host_header()))
}

/// What every request from this client identifies itself as, minus the version.
///
/// **`apps/gateway`'s client gate parses this and refuses anything it cannot** — a request with no
/// recognisable `user-agent` is `INVALID_REQUEST` with `reason: "unrecognised client"`.
pub(crate) const USER_AGENT_PREFIX: &str = "nport/";

impl Api {
    /// A plain `GET` of `path` under the base URL, decoded as JSON.
    ///
    /// The one general-purpose call, for a client that needs an anonymous read from somewhere
    /// other than the control plane — the desktop app's GitHub star count (ADR-0062) — without
    /// linking a second HTTP and TLS stack beside this one. Same timeout, size bound and refusal
    /// typing as every other call.
    ///
    /// # Errors
    ///
    /// See [`ApiError`].
    pub async fn get<T: serde::de::DeserializeOwned>(&self, path: &str) -> Result<T, ApiError> {
        self.send::<(), T>("GET", path, None).await
    }
}

/// A response with no body. `DELETE` answers `204`.
#[derive(Debug, serde::Deserialize)]
struct Empty;

/// Writes the request and reads the response off one stream.
async fn exchange<S>(
    mut stream: S,
    request: &[u8],
    cap: usize,
) -> Result<(ResponseHead, Vec<u8>), ApiError>
where
    S: AsyncRead + AsyncWrite + Unpin,
{
    stream
        .write_all(request)
        .await
        .map_err(|error| ApiError::Unreachable(Box::new(error)))?;
    stream
        .flush()
        .await
        .map_err(|error| ApiError::Unreachable(Box::new(error)))?;

    let head = ResponseHead::read(&mut stream)
        .await
        .map_err(|error| ApiError::Unreachable(Box::new(error)))?;

    // `connection: close` was sent, so end-of-socket delimits the body and no length is needed to
    // know where it stops. Bounded anyway: a control plane that answers with a gigabyte is one this
    // client should refuse rather than follow.
    let mut raw = head.leftover.clone();
    let mut scratch = vec![0u8; 8 * 1024];
    loop {
        use tokio::io::AsyncReadExt as _;
        // A stated length ends the body without waiting for the close.
        if head
            .content_length
            .is_some_and(|length| raw.len() >= length)
        {
            break;
        }
        let read = match stream.read(&mut scratch).await {
            Ok(read) => read,
            // Cloudflare's edge closes some connections without a TLS close_notify, which rustls
            // reports as UnexpectedEof. Taken as the end of the body: the content-length check
            // below and the chunked decoder's terminal chunk still catch a truncated one.
            Err(error) if error.kind() == std::io::ErrorKind::UnexpectedEof => 0,
            Err(error) => return Err(ApiError::Unreachable(Box::new(error))),
        };
        if read == 0 {
            break;
        }
        raw.extend_from_slice(&scratch[..read]);
        if raw.len() > cap {
            return Err(ApiError::Malformed(Box::new(OriginError::HeadTooLarge)));
        }
    }
    if let Some(length) = head.content_length {
        if raw.len() < length {
            return Err(ApiError::Unreachable(Box::new(std::io::Error::from(
                std::io::ErrorKind::UnexpectedEof,
            ))));
        }
        raw.truncate(length);
    }

    // Workers answer chunked when they stream a response, which they do for anything not built from
    // a fixed string. Buffered rather than streamed here — these bodies are a few hundred bytes.
    let body = if head.chunked {
        decode_chunked(&raw).map_err(|error| ApiError::Malformed(Box::new(error)))?
    } else {
        raw
    };

    Ok((head, body))
}

/// Turns a 4xx/5xx into a typed refusal.
///
/// A response that is not the documented envelope still becomes a refusal rather than a parse
/// error: the status is real, and reporting "malformed" would hide a `503` from a proxy or a
/// Cloudflare error page in front of the API.
fn refusal(head: &ResponseHead, body: &[u8]) -> ApiError {
    let retry_after = head
        .headers
        .iter()
        .find(|(name, _)| name.eq_ignore_ascii_case("retry-after"))
        .and_then(|(_, value)| value.trim().parse().ok())
        .map(Duration::from_secs);

    if let Ok(envelope) = serde_json::from_slice::<ErrorEnvelope>(body) {
        return ApiError::Refused {
            code: envelope.error.code,
            status: head.status,
            message: envelope.error.message,
            retry_after,
        };
    }

    // The full envelope requires `requestId` and `docsUrl`, and the code is the only field anything
    // branches on. Losing `SUBDOMAIN_IN_USE` because a proxy stripped a documentation link would be
    // precisely the brittleness ADR-0018 exists to remove, so the code is read on its own before
    // the body is given up on.
    if let Ok(minimal) = serde_json::from_slice::<MinimalEnvelope>(body) {
        return ApiError::Refused {
            code: minimal.error.code,
            status: head.status,
            message: minimal.error.message.unwrap_or_default(),
            retry_after,
        };
    }

    ApiError::Refused {
        code: match head.status {
            429 => ErrorCode::RateLimited,
            // Not `UPSTREAM_CLOUDFLARE_ERROR`: that code means *the API* had trouble talking to
            // Cloudflare, which is a claim this client cannot make about a body it could not read.
            _ => ErrorCode::ProvisionFailed,
        },
        status: head.status,
        message: String::new(),
        retry_after,
    }
}

/// Just the code, for a body that is nearly the envelope. See [`refusal`].
#[derive(Debug, serde::Deserialize)]
struct MinimalEnvelope {
    error: MinimalError,
}

#[derive(Debug, serde::Deserialize)]
struct MinimalError {
    code: ErrorCode,
    #[serde(default)]
    message: Option<String>,
}

/// TLS against the public root store. No pinning: `gw.nport.link` uses an ordinary public
/// certificate, unlike the QUIC edge (`docs/PROTOCOL.md` §5).
pub(crate) fn tls_config() -> Result<rustls::ClientConfig, ApiError> {
    let mut roots = rustls::RootCertStore::empty();
    let native = rustls_native_certs::load_native_certs();
    for cert in native.certs {
        // Platform stores routinely hold oddities; one unparseable root is not a reason to fail.
        let _ = roots.add(cert);
    }
    if roots.is_empty() {
        return Err(ApiError::Unreachable(Box::new(std::io::Error::other(
            "no system certificate roots are available",
        ))));
    }

    Ok(rustls::ClientConfig::builder_with_provider(Arc::new(
        rustls::crypto::aws_lc_rs::default_provider(),
    ))
    .with_safe_default_protocol_versions()
    .map_err(|error| ApiError::Unreachable(Box::new(error)))?
    .with_root_certificates(roots)
    .with_no_client_auth())
}

/// Finds a nonce whose `SHA-256("<challenge>.<nonce>")` starts with `bits` zero bits.
///
/// **Bit-level, not "N leading hex zeros"**, and the two are not interchangeable: hex digits can
/// only express multiples of four, which turns the difficulty dial into a 16x jump between 16 and 20
/// bits. The server raises this gradually under load (ADR-0028), so the granularity is the point.
///
/// Blocking, deliberately: it is a hash loop with no I/O in it. [`Api::create_tunnel`] runs it on a
/// blocking thread.
#[must_use]
pub fn solve(challenge: &str, bits: u32) -> String {
    let mut nonce = 0u64;
    loop {
        let candidate = nonce.to_string();
        if satisfies(challenge, &candidate, bits) {
            return candidate;
        }
        nonce += 1;
    }
}

/// Whether `SHA-256("<challenge>.<nonce>")` starts with at least `bits` zero bits.
#[must_use]
pub fn satisfies(challenge: &str, nonce: &str, bits: u32) -> bool {
    let digest = aws_lc_rs::digest::digest(
        &aws_lc_rs::digest::SHA256,
        format!("{challenge}.{nonce}").as_bytes(),
    );

    let mut remaining = bits;
    for byte in digest.as_ref() {
        if remaining == 0 {
            return true;
        }
        if remaining >= 8 {
            if *byte != 0 {
                return false;
            }
            remaining -= 8;
            continue;
        }
        // The final partial byte: its top `remaining` bits must be zero.
        return byte >> (8 - remaining) == 0;
    }
    remaining == 0
}

#[cfg(test)]
mod tests {
    use tokio::io::AsyncReadExt as _;
    use tokio::net::TcpListener;

    use super::*;

    /// A one-shot HTTP server that records the request and answers with `response`.
    async fn server(response: &'static str) -> (String, tokio::task::JoinHandle<String>) {
        let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
        let addr = listener.local_addr().expect("addr");

        let served = tokio::spawn(async move {
            let (mut socket, _) = listener.accept().await.expect("accept");
            let seen = read_request(&mut socket).await;
            socket
                .write_all(response.as_bytes())
                .await
                .expect("respond");
            socket.shutdown().await.expect("shutdown");
            seen
        });

        (format!("http://{addr}"), served)
    }

    /// Reads exactly one request: the head, then as many body bytes as it declared.
    ///
    /// **Not `read_to_end`.** The client keeps its half of the connection open while it waits for an
    /// answer — as any HTTP client does — so reading to end here would wait for a close that only
    /// comes after the response this function has not sent yet.
    async fn read_request(socket: &mut tokio::net::TcpStream) -> String {
        let mut seen = Vec::new();
        let mut byte = [0u8; 1];

        while !seen.ends_with(b"\r\n\r\n") {
            if socket.read(&mut byte).await.expect("read") == 0 {
                return String::from_utf8_lossy(&seen).into_owned();
            }
            seen.extend_from_slice(&byte);
        }

        let length = String::from_utf8_lossy(&seen)
            .to_lowercase()
            .split("content-length:")
            .nth(1)
            .and_then(|rest| rest.split("\r\n").next())
            .and_then(|value| value.trim().parse::<usize>().ok());
        if let Some(length) = length {
            let mut body = vec![0u8; length];
            socket.read_exact(&mut body).await.expect("read body");
            seen.extend_from_slice(&body);
        }

        String::from_utf8_lossy(&seen).into_owned()
    }

    /// A body-carrying response, with the length filled in — the shape a Worker returns.
    macro_rules! json_response {
        ($status:expr, $body:expr) => {
            concat!(
                "HTTP/1.1 ",
                $status,
                "\r\ncontent-type: application/json\r\nconnection: close\r\n\r\n",
                $body
            )
        };
    }

    #[test]
    fn a_backend_url_is_taken_apart_once() {
        let https = Backend::parse("https://gw.nport.link").expect("parses");
        assert!(https.tls);
        assert_eq!(https.port, 443);
        assert_eq!(https.prefix, "");

        // `pnpm dev` serves plaintext, and `--backend` points at it.
        let local = Backend::parse("http://localhost:8787").expect("parses");
        assert!(!local.tls);
        assert_eq!(local.port, 8787);

        let prefixed = Backend::parse("https://example.test/nport/").expect("parses");
        assert_eq!(prefixed.prefix, "/nport");
    }

    /// Defect 59: splitting the authority on its last colon mangles both of these.
    #[test]
    fn an_ipv6_literal_keeps_its_address_and_its_port_apart() {
        let with_port = Backend::parse("http://[::1]:8787").expect("parses");
        // Unbracketed, because that is what `TcpStream::connect` and rustls both take. Before the
        // fix this was the whole authority and the port silently became 80.
        assert_eq!(with_port.host, "::1");
        assert_eq!(with_port.port, 8787);

        // A bare literal was refused outright: `[::1]` split into `[:` and `1]`, and `1]` is not a
        // port.
        let bare = Backend::parse("http://[2001:db8::1]").expect("parses");
        assert_eq!(bare.host, "2001:db8::1");
        assert_eq!(bare.port, 80);

        let secure = Backend::parse("https://[2001:db8::1]/nport").expect("parses");
        assert_eq!(secure.port, 443);
        assert_eq!(secure.prefix, "/nport");
    }

    /// The colons in the address would otherwise be indistinguishable from a port's.
    #[test]
    fn the_host_header_brackets_an_ipv6_literal_and_nothing_else() {
        assert_eq!(
            Backend::parse("http://[::1]:8787")
                .expect("parses")
                .host_header(),
            "[::1]"
        );
        assert_eq!(
            Backend::parse("https://gw.nport.link")
                .expect("parses")
                .host_header(),
            "gw.nport.link"
        );
    }

    /// An address the user typed is not a failure of the control plane (defect 161).
    ///
    /// `PROVISION_FAILED` publishes a cause about tunnel setup failing partway and an action to retry
    /// and quote the `requestId`. For a URL that never parsed there is no saga, no
    /// `requestId`, and retrying it unchanged fails the same way — which `retryable()` already knew
    /// while `code()` said otherwise. The pairing is asserted here so the two cannot drift apart
    /// again.
    #[test]
    fn an_unparseable_backend_is_not_reported_as_a_failed_provision() {
        let typo = Backend::parse("localhost:8787").expect_err("no scheme");
        assert_eq!(typo.code(), ErrorCode::BackendInvalid);
        assert!(
            !typo.retryable(),
            "a code whose published action is `Retry` must not be reported for an unretryable error"
        );
    }

    /// The other two arms keep the code they had, so the split above narrowed one case and moved no
    /// others.
    #[test]
    fn a_failure_to_reach_the_control_plane_is_still_a_failed_provision() {
        let unreachable = ApiError::Unreachable(Box::new(std::io::Error::other("refused")));
        assert_eq!(unreachable.code(), ErrorCode::ProvisionFailed);
        assert!(unreachable.retryable());

        let malformed = ApiError::Malformed(Box::new(std::io::Error::other("not json")));
        assert_eq!(malformed.code(), ErrorCode::ProvisionFailed);
    }

    /// The corpus `apps/desktop`'s mirror reads too (defect 162).
    ///
    /// `checkBackend` exists so Settings cannot write a config the CLI refuses (UI-12), and the two
    /// agreed only by hand — with *different* cases each side, so a string only one of them tested
    /// was a string neither compared. A padded URL was accepted there and refused here, which is the
    /// failure UI-12 was built to prevent, one layer up.
    ///
    /// Hand-authored, never generated: a corpus produced by this parser would agree with it by
    /// construction.
    #[test]
    fn every_shared_backend_case_parses_as_the_fixture_says() {
        #[derive(serde::Deserialize)]
        struct Case {
            input: String,
            valid: bool,
            why: String,
        }
        #[derive(serde::Deserialize)]
        struct Corpus {
            cases: Vec<Case>,
        }

        let raw = include_str!("../tests/fixtures/backends.json");
        let corpus: Corpus = serde_json::from_str(raw).expect("the fixture is JSON");
        assert!(corpus.cases.len() >= 20, "the corpus lost cases");

        for case in corpus.cases {
            assert_eq!(
                Backend::parse(&case.input).is_ok(),
                case.valid,
                "{:?} — {}",
                case.input,
                case.why
            );
        }
    }

    #[test]
    fn a_malformed_authority_is_refused() {
        for base in [
            "http://[::1",       // never closed
            "http://[::1]x",     // something other than a port after the bracket
            "http://[::1]:port", // not a number
            "http://[]:80",      // no address
            "http://:8787",      // no host
        ] {
            assert!(
                matches!(Backend::parse(base), Err(ApiError::Backend)),
                "{base} should not parse"
            );
        }
    }

    #[test]
    fn a_scheme_that_is_not_http_is_refused_rather_than_guessed() {
        // A downgrade here would put a tunnel token on the wire in the clear, so an unknown scheme
        // fails rather than falling back to something.
        assert!(matches!(Backend::parse("ftp://x"), Err(ApiError::Backend)));
        assert!(matches!(
            Backend::parse("gw.nport.link"),
            Err(ApiError::Backend)
        ));
    }

    #[tokio::test]
    async fn a_challenge_is_fetched_and_read() {
        let (base, served) = server(json_response!(
            "200 OK",
            r#"{"challenge":"abc.def","difficulty":4,"expiresAt":1785000000000}"#
        ))
        .await;

        let api = Api::new(&base).expect("backend");
        let challenge = api.challenge().await.expect("a challenge");
        let request = served.await.expect("server task");

        assert!(
            request.starts_with("GET /v1/challenge HTTP/1.1\r\n"),
            "{request}"
        );
        assert!(
            request.to_lowercase().contains("user-agent: nport/"),
            "{request}"
        );
        // **The number, not just the shape** (defect 163). `env!` is evaluated in the crate it is
        // written in, so this header carries *this* crate's version — and nothing wrote it, while
        // `next-version.mjs` moved the CLI's. A release would have shipped a binary printing `3.0.0`
        // for `--version` and sending `3.0.0-dev` here, under a production `MIN_CLIENT_VERSION` of
        // `3.0.0` that sorts every pre-release below it: every client refused, by a number no
        // release note mentions. The script writes every crate now; this fails if that stops being
        // true, on the one carrier a user never sees.
        assert!(
            request
                .to_lowercase()
                .contains(&format!("user-agent: nport/{}", env!("CARGO_PKG_VERSION"))),
            "the wire version must be this crate's own: {request}"
        );
        assert_eq!(challenge.challenge, "abc.def");
        assert_eq!(challenge.difficulty, 4);
    }

    #[tokio::test]
    async fn a_plain_get_reads_json_under_the_base_path_and_types_a_refusal() {
        #[derive(serde::Deserialize)]
        struct Repo {
            stargazers_count: u64,
        }
        let (base, served) = server(json_response!(
            "200 OK",
            r#"{"stargazers_count":777,"x":1}"#
        ))
        .await;
        let api = Api::new(&format!("{base}/repos/o/r")).expect("backend");
        let repo: Repo = api.get("").await.expect("an answer");
        let request = served.await.expect("server task");
        assert!(
            request.starts_with("GET /repos/o/r HTTP/1.1\r\n"),
            "{request}"
        );
        assert!(
            request.to_lowercase().contains("user-agent: nport/"),
            "{request}"
        );
        assert_eq!(repo.stargazers_count, 777);

        let (base, _served) = server("HTTP/1.1 404 Not Found\r\nconnection: close\r\n\r\n").await;
        let missing = Api::new(&base).expect("backend").get::<Repo>("/x").await;
        assert!(missing.is_err());
    }

    /// Every crate whose version a release moves must agree, because one of them is on the wire.
    ///
    /// `Cargo.toml`'s `[workspace.dependencies]` pins `nport-core`'s version as a requirement too,
    /// and `cargo` refuses to publish a path dependency whose requirement does not match the package
    /// — so this catches a partial bump from the direction `next-version.mjs` cannot see.
    #[test]
    fn the_workspace_agrees_on_one_version() {
        let workspace = include_str!("../../../Cargo.toml");
        let mine = env!("CARGO_PKG_VERSION");
        for name in ["nport-contract", "nport-core", "nport-protocol"] {
            // No closing brace: an entry may go on, as `nport-core`'s does with `default-features`.
            let needle = format!("{name} = {{ path = \"crates/{}\", version = \"{mine}\"", {
                name.strip_prefix("nport-").expect("prefixed")
            });
            assert!(
                workspace.contains(&needle),
                "expected `{needle}` in the workspace manifest"
            );
        }
    }

    #[tokio::test]
    async fn creating_a_tunnel_solves_the_challenge_first() {
        // Two requests on one client: the challenge, then the create carrying a nonce that actually
        // satisfies it. The listener below serves them in order.
        let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
        let addr = listener.local_addr().expect("addr");

        let served = tokio::spawn(async move {
            let mut requests = Vec::new();
            for response in [
                json_response!(
                    "200 OK",
                    r#"{"challenge":"c.h","difficulty":8,"expiresAt":1785000000000}"#
                ),
                json_response!(
                    "201 Created",
                    r#"{"expiresAt":1785000000000,"ownerToken":"owner","subdomain":"myapp","tunnelId":"t","tunnelToken":"tok","url":"https://myapp.nport.link"}"#
                ),
            ] {
                let (mut socket, _) = listener.accept().await.expect("accept");
                let seen = read_request(&mut socket).await;
                socket
                    .write_all(response.as_bytes())
                    .await
                    .expect("respond");
                socket.shutdown().await.expect("shutdown");
                requests.push(seen);
            }
            requests
        });

        let api = Api::new(&format!("http://{addr}")).expect("backend");
        let created = api
            .create_tunnel(Some("myapp".to_owned()), ClientKind::Cli)
            .await
            .expect("a tunnel");
        let requests = served.await.expect("server task");

        assert_eq!(created.url, "https://myapp.nport.link");
        assert_eq!(created.subdomain, "myapp");

        let create = &requests[1];
        assert!(
            create.starts_with("POST /v1/tunnels HTTP/1.1\r\n"),
            "{create}"
        );
        let body: CreateTunnelRequest =
            serde_json::from_str(create.split("\r\n\r\n").nth(1).expect("a body")).expect("json");
        assert_eq!(body.subdomain.as_deref(), Some("myapp"));
        assert!(
            satisfies("c.h", &body.nonce, 8),
            "the nonce sent must actually solve the challenge, got {:?}",
            body.nonce
        );
    }

    #[tokio::test]
    async fn omitting_the_subdomain_omits_the_field_rather_than_sending_null() {
        // `nport 3000` — no `-s`, the most common invocation and the one the README leads with.
        //
        // The contract says `subdomain: requestedSubdomainSchema.optional()`, and zod's `.optional()`
        // accepts a **missing key**; `null` is `.nullable()`, a different thing. Without
        // `skip_serializing_if` on the generated struct, `None` went out as `"subdomain": null` and
        // every backend answered 400 INVALID_REQUEST.
        //
        // Asserted on the raw JSON on purpose. Deserializing into `CreateTunnelRequest` maps both
        // `null` and absent to `None`, so a round-trip through the struct cannot see this at all —
        // which is why every existing test passed while the command was broken.
        let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
        let addr = listener.local_addr().expect("addr");

        let served = tokio::spawn(async move {
            let mut requests = Vec::new();
            for response in [
                json_response!(
                    "200 OK",
                    r#"{"challenge":"c.h","difficulty":4,"expiresAt":1785000000000}"#
                ),
                json_response!(
                    "201 Created",
                    r#"{"expiresAt":1785000000000,"ownerToken":"owner","subdomain":"auto-name","tunnelId":"t","tunnelToken":"tok","url":"https://auto-name.nport.link"}"#
                ),
            ] {
                let (mut socket, _) = listener.accept().await.expect("accept");
                let seen = read_request(&mut socket).await;
                socket
                    .write_all(response.as_bytes())
                    .await
                    .expect("respond");
                socket.shutdown().await.expect("shutdown");
                requests.push(seen);
            }
            requests
        });

        let api = Api::new(&format!("http://{addr}")).expect("backend");
        api.create_tunnel(None, ClientKind::Cli)
            .await
            .expect("a generated name");
        let requests = served.await.expect("server task");

        let body = requests[1]
            .split("\r\n\r\n")
            .nth(1)
            .expect("a body")
            .to_owned();
        assert!(
            !body.contains("subdomain"),
            "an omitted subdomain must not appear in the body at all, got {body}"
        );
        assert!(
            !body.contains("null"),
            "no field may serialize as null: {body}"
        );
    }

    #[tokio::test]
    async fn a_refusal_carries_its_code_and_not_its_message() {
        // ADR-0018, in one assertion. v2 matched substrings like "currently in use"; this returns a
        // code a caller can branch on, and keeps the message only for a bug report.
        let (base, served) = server(json_response!(
            "409 Conflict",
            r#"{"error":{"code":"SUBDOMAIN_IN_USE","message":"That subdomain is currently in use","requestId":"r1","docsUrl":"https://nport.link/errors/subdomain-in-use"}}"#
        ))
        .await;

        let api = Api::new(&base).expect("backend");
        let error = api.challenge().await.expect_err("a refusal");
        let _ = served.await;

        assert_eq!(error.code(), ErrorCode::SubdomainInUse);
        assert!(
            !error.retryable(),
            "a taken name does not free up by retrying"
        );
    }

    #[tokio::test]
    async fn a_rate_limit_reports_how_long_to_wait() {
        // `docs/API.md`: every 429 and 503 carries Retry-After, and a client must honour it rather
        // than inventing a tighter loop.
        let (base, served) = server(
            "HTTP/1.1 429 Too Many Requests\r\nretry-after: 42\r\ncontent-type: application/json\r\nconnection: close\r\n\r\n{\"error\":{\"code\":\"RATE_LIMITED\",\"message\":\"slow down\"}}",
        )
        .await;

        let api = Api::new(&base).expect("backend");
        let error = api.challenge().await.expect_err("a refusal");
        let _ = served.await;

        assert_eq!(error.code(), ErrorCode::RateLimited);
        assert!(error.retryable());
        assert_eq!(error.retry_after(), Some(Duration::from_secs(42)));
    }

    #[tokio::test]
    async fn a_code_is_read_even_from_a_partial_envelope() {
        // The code is the only field anything branches on. Refusing to recognise SUBDOMAIN_IN_USE
        // because `docsUrl` was missing would be the brittleness ADR-0018 exists to remove.
        let (base, served) = server(json_response!(
            "409 Conflict",
            r#"{"error":{"code":"SUBDOMAIN_IN_USE"}}"#
        ))
        .await;

        let api = Api::new(&base).expect("backend");
        let error = api.challenge().await.expect_err("a refusal");
        let _ = served.await;

        assert_eq!(error.code(), ErrorCode::SubdomainInUse);
    }

    #[tokio::test]
    async fn an_answer_that_is_not_the_envelope_is_still_a_refusal() {
        // A proxy or an error page in front of the API. Reporting "malformed" would hide a real 503
        // behind a parse error and send whoever is debugging in the wrong direction.
        let (base, served) = server(
            "HTTP/1.1 503 Service Unavailable\r\ncontent-type: text/html\r\nconnection: close\r\n\r\n<html>nope</html>",
        )
        .await;

        let api = Api::new(&base).expect("backend");
        let error = api.challenge().await.expect_err("a refusal");
        let _ = served.await;

        assert!(matches!(error, ApiError::Refused { status: 503, .. }));
        assert!(error.retryable());
    }

    /// The seam between an unreadable refusal and the rule that failover must not multiply a cap.
    ///
    /// [`refusal`] guesses a code when the body is not the envelope, and
    /// `discovery::may_try_another_node` then decides from that guess. Both halves are careful on
    /// their own and **nothing asserted the composition**, which is where a per-source cap could have
    /// been defeated by a body the client could not read.
    ///
    /// The guess is safe because the two caller caps — `CONCURRENCY_LIMIT` and
    /// `CREATE_QUOTA_EXCEEDED` — are both `429`, and `429` is the one status this function does not
    /// fall through on. Everything that does fall through (`403` from a WAF, `502`, `503`) is a
    /// refusal about the *node*, where trying another one is the right move. That is a property of
    /// the status table, not of this code, so it is pinned here: giving either cap a non-429 status
    /// in `packages/contract` would silently open the hole.
    #[test]
    fn an_unreadable_refusal_never_becomes_a_reason_to_shop_for_another_node() {
        let head = |status: u16| ResponseHead {
            status,
            headers: Vec::new(),
            leftover: Vec::new(),
            chunked: false,
            content_length: None,
        };

        // Not the envelope — a proxy page, a WAF block, an empty body.
        let unreadable = b"<html>nope</html>";

        // The statuses the caller's own caps arrive on. `crates/core` must not fail over on these
        // even when it cannot read why it was refused.
        assert_eq!(
            refusal(&head(429), unreadable).code(),
            ErrorCode::RateLimited,
            "a 429 with an unreadable body must not become a code failover accepts"
        );

        // And the contract still puts both caps on 429, which is what makes the line above enough.
        for code in [ErrorCode::ConcurrencyLimit, ErrorCode::CreateQuotaExceeded] {
            assert_eq!(
                code.http_status(),
                Some(429),
                "{code} moved off 429, which opens the failover hole this guards"
            );
        }
    }

    /// Yields `bytes`, then fails the way rustls does when the peer skips close_notify.
    struct NoCloseNotify(std::io::Cursor<Vec<u8>>);

    impl tokio::io::AsyncRead for NoCloseNotify {
        fn poll_read(
            mut self: std::pin::Pin<&mut Self>,
            cx: &mut std::task::Context<'_>,
            buf: &mut tokio::io::ReadBuf<'_>,
        ) -> std::task::Poll<std::io::Result<()>> {
            if self.0.position() as usize == self.0.get_ref().len() {
                return std::task::Poll::Ready(Err(std::io::ErrorKind::UnexpectedEof.into()));
            }
            std::pin::Pin::new(&mut self.0).poll_read(cx, buf)
        }
    }

    impl tokio::io::AsyncWrite for NoCloseNotify {
        fn poll_write(
            self: std::pin::Pin<&mut Self>,
            _: &mut std::task::Context<'_>,
            buf: &[u8],
        ) -> std::task::Poll<std::io::Result<usize>> {
            std::task::Poll::Ready(Ok(buf.len()))
        }
        fn poll_flush(
            self: std::pin::Pin<&mut Self>,
            _: &mut std::task::Context<'_>,
        ) -> std::task::Poll<std::io::Result<()>> {
            std::task::Poll::Ready(Ok(()))
        }
        fn poll_shutdown(
            self: std::pin::Pin<&mut Self>,
            _: &mut std::task::Context<'_>,
        ) -> std::task::Poll<std::io::Result<()>> {
            std::task::Poll::Ready(Ok(()))
        }
    }

    #[tokio::test]
    async fn a_close_without_close_notify_still_reads_a_complete_body() {
        // gw.nport.link's edge began doing this in December 2026, and every 3.0.4 call failed.
        let stream = NoCloseNotify(std::io::Cursor::new(
            b"HTTP/1.1 200 OK\r\ncontent-length: 2\r\nconnection: close\r\n\r\n{}".to_vec(),
        ));
        let (head, body) = exchange(stream, b"GET / HTTP/1.1\r\n\r\n", MAX_RESPONSE_BODY)
            .await
            .expect("a complete body");
        assert_eq!((head.status, body.as_slice()), (200, b"{}".as_slice()));

        let chunked = NoCloseNotify(std::io::Cursor::new(
            b"HTTP/1.1 200 OK\r\ntransfer-encoding: chunked\r\n\r\n2\r\n{}\r\n0\r\n\r\n".to_vec(),
        ));
        let (_, body) = exchange(chunked, b"GET / HTTP/1.1\r\n\r\n", MAX_RESPONSE_BODY)
            .await
            .expect("a complete chunked body");
        assert_eq!(body, b"{}");
    }

    #[tokio::test]
    async fn a_close_without_close_notify_before_the_body_ends_is_still_an_error() {
        let short = NoCloseNotify(std::io::Cursor::new(
            b"HTTP/1.1 200 OK\r\ncontent-length: 10\r\n\r\n{}".to_vec(),
        ));
        assert!(matches!(
            exchange(short, b"GET / HTTP/1.1\r\n\r\n", MAX_RESPONSE_BODY).await,
            Err(ApiError::Unreachable(_))
        ));

        let chunked = NoCloseNotify(std::io::Cursor::new(
            b"HTTP/1.1 200 OK\r\ntransfer-encoding: chunked\r\n\r\n5\r\n{}".to_vec(),
        ));
        assert!(matches!(
            exchange(chunked, b"GET / HTTP/1.1\r\n\r\n", MAX_RESPONSE_BODY).await,
            Err(ApiError::Malformed(_))
        ));
    }

    #[tokio::test]
    async fn a_chunked_answer_is_read_like_any_other() {
        // Workers answer chunked whenever they stream, which is most of the time.
        let (base, served) = server(
            "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ntransfer-encoding: chunked\r\nconnection: close\r\n\r\n1b\r\n{\"expiresAt\":1785000000000}\r\n0\r\n\r\n",
        )
        .await;

        let api = Api::new(&base).expect("backend");
        let renewed = api.heartbeat("myapp", "owner").await.expect("a heartbeat");
        let _ = served.await;

        assert_eq!(renewed.expires_at, 1_785_000_000_000);
    }

    #[tokio::test]
    async fn deleting_sends_the_owner_token_and_accepts_an_empty_answer() {
        // 204 is the documented answer, including for a lease that was already gone — a client
        // retrying after a network blip must not see a failure.
        let (base, served) = server("HTTP/1.1 204 No Content\r\nconnection: close\r\n\r\n").await;

        let api = Api::new(&base).expect("backend");
        api.delete_tunnel("myapp", "owner-token")
            .await
            .expect("deletion");
        let request = served.await.expect("server task");

        assert!(
            request.starts_with("DELETE /v1/tunnels/myapp HTTP/1.1\r\n"),
            "{request}"
        );
        assert!(
            request.contains("\"ownerToken\":\"owner-token\""),
            "{request}"
        );
    }

    #[tokio::test]
    async fn a_backend_that_is_not_listening_is_reported_as_unreachable() {
        let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
        let addr = listener.local_addr().expect("addr");
        drop(listener);

        let api = Api::new(&format!("http://{addr}")).expect("backend");
        let error = api.challenge().await.expect_err("nothing is listening");

        assert!(matches!(error, ApiError::Unreachable(_)));
        assert!(error.retryable(), "a network blip is worth another try");
    }

    #[test]
    fn a_solved_challenge_satisfies_the_difficulty_it_was_given() {
        // Round-trips the solver against the checker, which is the same check the server runs.
        let nonce = solve("challenge", 10);
        assert!(satisfies("challenge", &nonce, 10));
    }

    #[test]
    fn difficulty_is_counted_in_bits_not_hex_digits() {
        // The distinction the server's own comment calls out: hex digits can only express multiples
        // of four, and 16 bits to 20 bits would be a 16x jump with nothing in between. A nonce that
        // clears 9 bits need not clear 12.
        let nonce = solve("challenge", 9);
        assert!(satisfies("challenge", &nonce, 9));
        assert!(satisfies("challenge", &nonce, 8));
    }

    #[test]
    fn a_nonce_that_does_not_solve_the_challenge_is_rejected() {
        // Deliberately searched for rather than hardcoded: a fixed nonce like "0" satisfies a small
        // difficulty one time in sixteen, and a test that flakes on the security control is the
        // worst kind. This is the exact mistake `apps/node`'s suite made and had to fix.
        let failing = (0..1000)
            .map(|nonce| nonce.to_string())
            .find(|nonce| !satisfies("challenge", nonce, 12))
            .expect("most nonces do not clear 12 bits");
        assert!(!satisfies("challenge", &failing, 12));
    }

    /// Answers one connection per response, in order, recording each request line.
    async fn servers(responses: Vec<String>) -> (String, tokio::task::JoinHandle<Vec<String>>) {
        let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
        let addr = listener.local_addr().expect("addr");
        let served = tokio::spawn(async move {
            let mut lines = Vec::new();
            for response in responses {
                let (mut socket, _) = listener.accept().await.expect("accept");
                let seen = read_request(&mut socket).await;
                lines.push(seen.lines().next().unwrap_or_default().to_owned());
                socket
                    .write_all(response.as_bytes())
                    .await
                    .expect("respond");
                socket.shutdown().await.expect("shutdown");
            }
            lines
        });
        (format!("http://{addr}"), served)
    }

    #[tokio::test]
    async fn a_download_follows_a_relative_redirect_and_returns_the_raw_bytes() {
        let (base, served) = servers(vec![
            "HTTP/1.1 302 Found\r\nlocation: /real/file.zip?sig=1\r\nconnection: close\r\n\r\n".into(),
            "HTTP/1.1 200 OK\r\ncontent-type: application/zip\r\nconnection: close\r\n\r\nPK\x03\x04bytes".into(),
        ])
        .await;
        let body = download(&format!("{base}/releases/latest.json"), 1024)
            .await
            .expect("downloads");
        assert_eq!(body, b"PK\x03\x04bytes");
        let lines = served.await.expect("served");
        assert_eq!(lines[0], "GET /releases/latest.json HTTP/1.1");
        assert_eq!(lines[1], "GET /real/file.zip?sig=1 HTTP/1.1");
    }

    #[tokio::test]
    async fn a_download_follows_an_absolute_redirect_to_another_host() {
        let (other, served_other) = servers(vec![
            "HTTP/1.1 200 OK\r\nconnection: close\r\n\r\nmoved".into(),
        ])
        .await;
        let (base, _served) = servers(vec![format!(
            "HTTP/1.1 301 Moved\r\nlocation: {other}/x\r\nconnection: close\r\n\r\n"
        )])
        .await;
        assert_eq!(download(&base, 1024).await.expect("downloads"), b"moved");
        assert_eq!(served_other.await.expect("served"), ["GET /x HTTP/1.1"]);
    }

    #[tokio::test]
    async fn a_download_larger_than_its_cap_is_refused() {
        let (base, _served) = servers(vec![format!(
            "HTTP/1.1 200 OK\r\nconnection: close\r\n\r\n{}",
            "x".repeat(4096)
        )])
        .await;
        assert!(matches!(
            download(&base, 1024).await,
            Err(ApiError::Malformed(_))
        ));
    }

    #[tokio::test]
    async fn a_download_that_is_not_found_is_a_refusal_not_a_body() {
        let (base, _served) = servers(vec![
            "HTTP/1.1 404 Not Found\r\nconnection: close\r\n\r\nNot Found".into(),
        ])
        .await;
        assert!(matches!(
            download(&base, 1024).await,
            Err(ApiError::Refused { status: 404, .. })
        ));
    }

    #[tokio::test]
    async fn a_redirect_loop_stops() {
        let loops = (0..=MAX_REDIRECTS)
            .map(|_| "HTTP/1.1 302 Found\r\nlocation: /again\r\nconnection: close\r\n\r\n".into())
            .collect();
        let (base, _served) = servers(loops).await;
        assert!(matches!(
            download(&base, 1024).await,
            Err(ApiError::Malformed(_))
        ));
    }
}
