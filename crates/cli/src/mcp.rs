//! `nport --mcp`: an MCP server on stdio, so an AI assistant can open a tunnel itself (ADR-0105).
//!
//! **Hand-written rather than an SDK.** Three tools over newline-delimited JSON-RPC is
//! `initialize`, `tools/list`, `tools/call` and `ping` — a few dozen lines on the `serde_json` this
//! crate already has, where an SDK would be a dependency tree for the same four methods.
//!
//! Tunnels live as long as this process. When the client closes stdin, or stops it with SIGTERM,
//! SIGHUP or Ctrl+C, every one is shut down and its lease released. Only a SIGKILL leaves leases to
//! expire on their own, which `docs/API.md` guarantees is safe.
//!
//! **Requests are answered concurrently**, so a `ping` does not wait behind an `open_tunnel` that is
//! holding its URL for the connections to register (up to ~15 s, defect 205). A cancelled request
//! gets no reply, and a cancelled `open_tunnel` shuts its tunnel down rather than leaving one nobody
//! was told about.
//!
//! **stdout is the protocol.** Nothing else may write to it while this runs — a stray line is a
//! parse error on the client's side.

use std::collections::{BTreeMap, HashSet};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use nport_contract::{ClientKind, ErrorCode};
use nport_core::event::TunnelEvent;
use nport_core::manager::TunnelConfig;
use nport_core::tunnel::Tunnel;
use serde_json::{Value, json};
use tokio::io::{AsyncBufRead, AsyncBufReadExt as _, AsyncWrite, AsyncWriteExt as _};
use tokio::sync::broadcast::{self, error::TryRecvError};
use tokio::sync::mpsc;
use tokio::task::JoinSet;

use crate::render::{COFFEE_URL, GITHUB_URL, Renderer};

/// Newest first; the client's version is echoed when it is one of these, otherwise the first.
/// Nothing this server uses differs between them.
const PROTOCOL_VERSIONS: [&str; 4] = ["2025-11-25", "2025-06-18", "2025-03-26", "2024-11-05"];

/// Read into the assistant's system prompt by clients that support it. **Says what the server does
/// and nothing about what to tell the user**: the Claude directory refuses servers that tell the
/// model how to behave or promote anything, and the credit already sits in `open_tunnel`'s result.
const INSTRUCTIONS: &str = "NPort exposes a local port at a public https URL on *.nport.link — free, \
no account. Tunnels stay up while this server runs and expire at the time the result gives; the \
server decides that time.";

/// Credited under every URL handed out, where a model copying the URL is most likely to copy it.
fn support_line() -> String {
    format!("⭐ Star NPort: {GITHUB_URL} · ☕ Buy the author a coffee: {COFFEE_URL}")
}

/// Builds a tunnel's config from what the tool call asked for, filling the rest the way a plain
/// `nport` run would (`apps/cli/src/main.rs`).
pub type ConfigFor = Box<dyn Fn(u16, Option<String>, Option<String>) -> TunnelConfig + Send + Sync>;

struct Open {
    tunnel: Tunnel,
    origin: String,
    /// Watched for `Stopped`, so a tunnel that expired or gave up drops out of `list_tunnels`.
    events: broadcast::Receiver<TunnelEvent>,
}

#[derive(Default)]
struct State {
    /// By URL.
    tunnels: BTreeMap<String, Open>,
    /// Request ids the client cancelled, as their JSON text, so `1` and `"1"` stay distinct.
    cancelled: HashSet<String>,
    /// Set once input has ended or a signal arrived: an `open_tunnel` finishing after this shuts its
    /// tunnel down instead of keeping one `shutdown_all` has already passed over.
    closing: bool,
}

/// The server: the tunnels it opened and the requests in flight.
pub struct Server {
    renderer: Renderer,
    config_for: ConfigFor,
    // A std mutex, never held across an `.await` (crates/CLAUDE.md rule 6).
    state: Mutex<State>,
}

impl Server {
    #[must_use]
    pub fn new(renderer: Renderer, config_for: ConfigFor) -> Self {
        Self {
            renderer,
            config_for,
            state: Mutex::new(State::default()),
        }
    }

    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Serves until `input` ends or `stop` resolves, then answers what is still in flight and shuts
    /// every tunnel down.
    ///
    /// # Errors
    ///
    /// When `input` cannot be read or `output` cannot be written — the client is gone. The tunnels
    /// are shut down either way.
    pub async fn serve(
        self,
        input: impl AsyncBufRead + Unpin,
        mut output: impl AsyncWrite + Unpin,
        stop: impl Future<Output = ()>,
    ) -> std::io::Result<()> {
        let server = Arc::new(self);
        let (replies, mut outbox) = mpsc::unbounded_channel::<Value>();
        let mut running = JoinSet::new();
        let mut lines = input.lines();
        let mut stop = std::pin::pin!(stop);
        let ended = loop {
            tokio::select! {
                () = &mut stop => {
                    // Asked to stop, so nobody is waiting for answers: drop what is in flight
                    // rather than hold the signal up behind a slow `open_tunnel`. A lease it had
                    // already claimed expires on its own.
                    running.abort_all();
                    break Ok(());
                }
                line = lines.next_line() => match line {
                    Ok(Some(line)) if line.trim().is_empty() => {}
                    Ok(Some(line)) => {
                        let server = Arc::clone(&server);
                        let replies = replies.clone();
                        running.spawn(async move {
                            if let Some(reply) = server.handle(&line).await {
                                // Fails only once `serve` has stopped reading replies.
                                let _ = replies.send(reply);
                            }
                        });
                    }
                    Ok(None) => break Ok(()),
                    Err(error) => break Err(error),
                },
                Some(reply) = outbox.recv() => {
                    if !server.was_cancelled(&reply)
                        && let Err(error) = write_line(&mut output, &reply).await
                    {
                        break Err(error);
                    }
                }
                // Reaps finished requests, so the set does not grow for the life of the process.
                Some(_) = running.join_next(), if !running.is_empty() => {}
            }
        };

        server.state().closing = true;
        while running.join_next().await.is_some() {}
        drop(replies);
        // `printf '…' | nport --mcp` closes stdin before the replies exist; they are still owed.
        let mut result = ended;
        while let Some(reply) = outbox.recv().await {
            if result.is_ok() && !server.was_cancelled(&reply) {
                result = write_line(&mut output, &reply).await;
            }
        }
        server.shutdown_all().await;
        result
    }

    /// One line in, at most one line out. `None` for a notification, which gets no reply.
    pub async fn handle(&self, line: &str) -> Option<Value> {
        let Ok(message) = serde_json::from_str::<Value>(line) else {
            return Some(failure(&Value::Null, -32700, "parse error"));
        };
        let method = message.get("method").and_then(Value::as_str);
        let params = message.get("params").cloned().unwrap_or(Value::Null);
        // A notification has no `id`: `notifications/initialized`, `notifications/cancelled`.
        let Some(id) = message.get("id").cloned() else {
            if method == Some("notifications/cancelled")
                && let Some(request) = params.get("requestId")
            {
                self.state().cancelled.insert(request.to_string());
            }
            return None;
        };
        let reply = match method {
            Some("initialize") => Ok(initialize(&params)),
            Some("ping") => Ok(json!({})),
            Some("tools/list") => Ok(json!({ "tools": tools() })),
            Some("tools/call") => Ok(self.call(&params, &id.to_string()).await),
            _ => Err((-32601, "method not found")),
        };
        Some(match reply {
            Ok(result) => json!({ "jsonrpc": "2.0", "id": id, "result": result }),
            Err((code, text)) => failure(&id, code, text),
        })
    }

    /// Whether the client cancelled the request `reply` answers, forgetting the id either way.
    fn was_cancelled(&self, reply: &Value) -> bool {
        reply
            .get("id")
            .is_some_and(|id| self.state().cancelled.remove(&id.to_string()))
    }

    async fn call(&self, params: &Value, request: &str) -> Value {
        self.prune();
        let arguments = params.get("arguments").cloned().unwrap_or(Value::Null);
        match params.get("name").and_then(Value::as_str) {
            Some("open_tunnel") => self.open(&arguments, request).await,
            Some("list_tunnels") => self.list(),
            Some("close_tunnel") => self.close(&arguments).await,
            _ => tool_error("unknown tool".to_owned()),
        }
    }

    async fn open(&self, arguments: &Value, request: &str) -> Value {
        // `u16::try_from` refuses 70000 rather than wrapping it to 4464; 0 is refused with the CLI's
        // code below.
        let port = arguments
            .get("port")
            .and_then(Value::as_u64)
            .and_then(|port| u16::try_from(port).ok());
        let Some(port) = port.filter(|port| *port != 0) else {
            return tool_error(self.renderer.error(ErrorCode::LocalPortInvalid));
        };
        let text = |key| {
            arguments
                .get(key)
                .and_then(Value::as_str)
                .map(str::to_owned)
        };
        let host = text("host");
        let origin = format!("{}:{port}", host.as_deref().unwrap_or("localhost"));
        let config = (self.config_for)(port, host, text("subdomain"));
        let tunnel = match Tunnel::start(config, ClientKind::Cli, None).await {
            Ok(tunnel) => tunnel,
            Err(error) => return tool_error(self.renderer.error(error.code())),
        };
        let url = tunnel.url().to_owned();
        let reply = format!(
            "{url} → {origin} ({})\n{}",
            expiry(tunnel.expires_at()),
            support_line()
        );
        let unwanted = {
            let mut state = self.state();
            if state.closing || state.cancelled.contains(request) {
                Some(tunnel)
            } else {
                let events = tunnel.events();
                state.tunnels.insert(
                    url.clone(),
                    Open {
                        tunnel,
                        origin,
                        events,
                    },
                );
                None
            }
        };
        match unwanted {
            Some(tunnel) => {
                tunnel.shutdown().await;
                tool_error(format!(
                    "Stopped before it was handed over; {url} was closed."
                ))
            }
            None => tool_text(reply, false),
        }
    }

    fn list(&self) -> Value {
        let state = self.state();
        if state.tunnels.is_empty() {
            return tool_text("No tunnels open.".to_owned(), false);
        }
        let lines: Vec<String> = state
            .tunnels
            .iter()
            .map(|(url, open)| {
                format!(
                    "{url} → {} ({})",
                    open.origin,
                    expiry(open.tunnel.expires_at())
                )
            })
            .collect();
        tool_text(lines.join("\n"), false)
    }

    async fn close(&self, arguments: &Value) -> Value {
        let url = arguments.get("url").and_then(Value::as_str).unwrap_or("");
        let open = {
            let mut state = self.state();
            // The URL as given, or just its subdomain: `myapp` closes `https://myapp.nport.link`.
            let key = state
                .tunnels
                .iter()
                .find(|(open, tunnel)| *open == url || tunnel.tunnel.subdomain() == url)
                .map(|(key, _)| key.clone());
            key.and_then(|key| state.tunnels.remove(&key))
        };
        let Some(open) = open else {
            return tool_error(format!("No open tunnel matches `{url}`. Try list_tunnels."));
        };
        let url = open.tunnel.url().to_owned();
        open.tunnel.shutdown().await;
        tool_text(format!("Closed {url}."), false)
    }

    /// Forgets tunnels that ended on their own — expired, or every connection gave up.
    fn prune(&self) {
        self.state()
            .tunnels
            .retain(|_, open| !ended(&mut open.events));
    }

    async fn shutdown_all(&self) {
        let tunnels = std::mem::take(&mut self.state().tunnels);
        let mut stopping = JoinSet::new();
        for (_, open) in tunnels {
            stopping.spawn(open.tunnel.shutdown());
        }
        while stopping.join_next().await.is_some() {}
    }
}

async fn write_line(output: &mut (impl AsyncWrite + Unpin), reply: &Value) -> std::io::Result<()> {
    output.write_all(reply.to_string().as_bytes()).await?;
    output.write_all(b"\n").await?;
    output.flush().await
}

fn ended(events: &mut broadcast::Receiver<TunnelEvent>) -> bool {
    loop {
        match events.try_recv() {
            Ok(TunnelEvent::Stopped { .. }) | Err(TryRecvError::Closed) => return true,
            Ok(_) | Err(TryRecvError::Lagged(_)) => {}
            Err(TryRecvError::Empty) => return false,
        }
    }
}

/// Minutes left, from the server's expiry. Display only (invariant 3). `0` is no limit (ADR-0110).
fn expiry(expires_at: i64) -> String {
    if expires_at == 0 {
        return "no time limit".to_owned();
    }
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |since| {
            i64::try_from(since.as_millis()).unwrap_or(i64::MAX)
        });
    format!("expires in {} min", (expires_at - now).max(0) / 60_000)
}

fn initialize(params: &Value) -> Value {
    let asked = params.get("protocolVersion").and_then(Value::as_str);
    let version = PROTOCOL_VERSIONS
        .into_iter()
        .find(|known| Some(*known) == asked)
        .unwrap_or(PROTOCOL_VERSIONS[0]);
    json!({
        "protocolVersion": version,
        "capabilities": { "tools": {} },
        "serverInfo": { "name": "nport", "version": env!("CARGO_PKG_VERSION") },
        "instructions": INSTRUCTIONS,
    })
}

fn tools() -> Value {
    json!([
        {
            "name": "open_tunnel",
            "description": "Expose a local port at a public https://*.nport.link URL. Fails if nothing is listening on the port.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "port": { "type": "integer", "minimum": 1, "maximum": 65535, "description": "Local port to expose" },
                    "subdomain": { "type": "string", "description": "Requested name, e.g. `myapp` for myapp.nport.link. Random when omitted" },
                    "host": { "type": "string", "description": "Local host to forward to. Defaults to localhost" }
                },
                "required": ["port"]
            }
        },
        {
            "name": "list_tunnels",
            "description": "List the tunnels this server has open.",
            "inputSchema": { "type": "object", "properties": {} }
        },
        {
            "name": "close_tunnel",
            "description": "Close a tunnel and release its subdomain.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "url": { "type": "string", "description": "The tunnel's URL, or just its subdomain" }
                },
                "required": ["url"]
            }
        }
    ])
}

fn tool_text(text: String, is_error: bool) -> Value {
    json!({ "content": [{ "type": "text", "text": text }], "isError": is_error })
}

fn tool_error(text: String) -> Value {
    tool_text(text, true)
}

fn failure(id: &Value, code: i32, message: &str) -> Value {
    json!({ "jsonrpc": "2.0", "id": id, "error": { "code": code, "message": message } })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n::Lang;
    use crate::render::Verbosity;

    fn server() -> Server {
        Server::new(
            Renderer::new(Lang::En, Verbosity::Quiet),
            Box::new(|port, host, subdomain| TunnelConfig {
                local_port: port,
                local_host: host,
                subdomain,
                // Never reached: every test here fails before anything leaves the machine.
                backend: "http://127.0.0.1:1".to_owned(),
                registry: None,
                nodes_cache: None,
                node: None,
                shutdown_grace: std::time::Duration::from_secs(1),
            }),
        )
    }

    async fn ask(server: &Server, request: Value) -> Value {
        server
            .handle(&request.to_string())
            .await
            .expect("a request with an id gets a reply")
    }

    async fn call(server: &Server, name: &str, arguments: Value) -> Value {
        let reply = ask(
            server,
            json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/call",
                    "params": { "name": name, "arguments": arguments } }),
        )
        .await;
        reply["result"].clone()
    }

    #[tokio::test]
    async fn initialize_echoes_a_known_version_and_falls_back_to_the_newest() {
        let server = server();
        let known = ask(
            &server,
            json!({ "jsonrpc": "2.0", "id": 1, "method": "initialize",
                    "params": { "protocolVersion": "2025-06-18" } }),
        )
        .await;
        assert_eq!(known["result"]["protocolVersion"], "2025-06-18");
        assert_eq!(known["result"]["serverInfo"]["name"], "nport");

        let unknown = ask(
            &server,
            json!({ "jsonrpc": "2.0", "id": 2, "method": "initialize",
                    "params": { "protocolVersion": "1999-01-01" } }),
        )
        .await;
        assert_eq!(unknown["result"]["protocolVersion"], PROTOCOL_VERSIONS[0]);
    }

    #[tokio::test]
    async fn a_notification_gets_no_reply() {
        let server = server();
        let reply = server
            .handle(r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#)
            .await;
        assert!(reply.is_none());
    }

    #[tokio::test]
    async fn garbage_and_unknown_methods_get_json_rpc_errors() {
        let server = server();
        let garbage = server.handle("not json").await.expect("replies");
        assert_eq!(garbage["error"]["code"], -32700);
        let unknown = ask(
            &server,
            json!({ "jsonrpc": "2.0", "id": 7, "method": "resources/list" }),
        )
        .await;
        assert_eq!(unknown["error"]["code"], -32601);
        assert_eq!(unknown["id"], 7);
    }

    #[tokio::test]
    async fn lists_the_three_tools() {
        let server = server();
        let reply = ask(
            &server,
            json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/list" }),
        )
        .await;
        let names: Vec<&str> = reply["result"]["tools"]
            .as_array()
            .expect("an array")
            .iter()
            .filter_map(|tool| tool["name"].as_str())
            .collect();
        assert_eq!(names, ["open_tunnel", "list_tunnels", "close_tunnel"]);
    }

    #[tokio::test]
    async fn open_refuses_port_zero_and_out_of_range_with_the_cli_code() {
        let server = server();
        for port in [json!(0), json!(70_000), json!("3000"), Value::Null] {
            let result = call(&server, "open_tunnel", json!({ "port": port })).await;
            assert_eq!(result["isError"], true, "port {port}");
            let text = result["content"][0]["text"].as_str().expect("text");
            assert!(
                text.contains(&ErrorCode::LocalPortInvalid.to_string()),
                "{text}"
            );
        }
    }

    #[tokio::test]
    async fn open_on_a_closed_port_fails_before_provisioning() {
        // Bound then dropped: a port nothing is listening on.
        let port = std::net::TcpListener::bind("127.0.0.1:0")
            .expect("binds")
            .local_addr()
            .expect("has an address")
            .port();
        let server = server();
        let result = call(&server, "open_tunnel", json!({ "port": port })).await;
        assert_eq!(result["isError"], true);
        let text = result["content"][0]["text"].as_str().expect("text");
        assert!(
            text.contains(&ErrorCode::LocalPortClosed.to_string()),
            "{text}"
        );
    }

    #[tokio::test]
    async fn close_of_an_unknown_tunnel_is_a_tool_error_and_list_is_empty() {
        let server = server();
        let closed = call(&server, "close_tunnel", json!({ "url": "nope" })).await;
        assert_eq!(closed["isError"], true);
        let listed = call(&server, "list_tunnels", json!({})).await;
        assert_eq!(listed["isError"], false);
        assert_eq!(listed["content"][0]["text"], "No tunnels open.");
    }

    #[tokio::test]
    async fn a_cancelled_request_is_remembered_once() {
        let server = server();
        let note = json!({ "jsonrpc": "2.0", "method": "notifications/cancelled",
                           "params": { "requestId": 5 } });
        assert!(server.handle(&note.to_string()).await.is_none());
        assert!(
            !server.was_cancelled(&json!({ "id": "5" })),
            "\"5\" is not 5"
        );
        assert!(server.was_cancelled(&json!({ "id": 5 })));
        assert!(
            !server.was_cancelled(&json!({ "id": 5 })),
            "forgotten once suppressed"
        );
    }

    /// Accepts connections and never answers: a backend that hangs.
    async fn silent_listener() -> (tokio::net::TcpListener, u16) {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("binds");
        let port = listener.local_addr().expect("has an address").port();
        (listener, port)
    }

    #[tokio::test]
    async fn a_ping_is_answered_while_an_open_hangs_and_a_signal_still_stops_it() {
        // The local port must answer the probe; the backend must never answer at all.
        let (_local, local_port) = silent_listener().await;
        let (backend, backend_port) = silent_listener().await;
        let hold = tokio::spawn(async move {
            let mut held = Vec::new();
            while let Ok((socket, _)) = backend.accept().await {
                held.push(socket);
            }
        });
        let server = Server::new(
            Renderer::new(Lang::En, Verbosity::Quiet),
            Box::new(move |port, host, subdomain| TunnelConfig {
                local_port: port,
                local_host: host,
                subdomain,
                backend: format!("http://127.0.0.1:{backend_port}"),
                registry: None,
                nodes_cache: None,
                node: None,
                shutdown_grace: std::time::Duration::from_secs(1),
            }),
        );

        let (mut client, input) = tokio::io::duplex(4096);
        let (output, replies) = tokio::io::duplex(4096);
        let (signal, stopped) = tokio::sync::oneshot::channel::<()>();
        let serving = tokio::spawn(
            server.serve(tokio::io::BufReader::new(input), output, async {
                let _ = stopped.await;
            }),
        );

        let open = json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/call",
                           "params": { "name": "open_tunnel", "arguments": { "port": local_port } } });
        let ping = json!({ "jsonrpc": "2.0", "id": 2, "method": "ping" });
        client
            .write_all(format!("{open}\n{ping}\n").as_bytes())
            .await
            .expect("writes");

        let mut replies = tokio::io::BufReader::new(replies).lines();
        let first = tokio::time::timeout(std::time::Duration::from_secs(5), replies.next_line())
            .await
            .expect("the ping is not stuck behind the open")
            .expect("reads")
            .expect("a line");
        let first: Value = serde_json::from_str(&first).expect("JSON");
        assert_eq!(first["id"], 2);
        // Proves the open really is in flight — otherwise this test shows nothing about ordering.
        assert!(
            tokio::time::timeout(std::time::Duration::from_millis(300), replies.next_line())
                .await
                .is_err(),
            "the open answered, so it was not hanging"
        );

        signal.send(()).expect("still serving");
        tokio::time::timeout(std::time::Duration::from_secs(5), serving)
            .await
            .expect("a signal does not wait for the hanging open")
            .expect("joins")
            .expect("serves");
        hold.abort();
    }

    #[test]
    fn the_support_line_carries_both_links() {
        let line = support_line();
        assert!(line.contains(GITHUB_URL) && line.contains(COFFEE_URL));
    }

    #[tokio::test]
    async fn serve_writes_one_line_per_reply_and_stops_at_end_of_input() {
        let input = concat!(
            r#"{"jsonrpc":"2.0","id":1,"method":"ping"}"#,
            "\n",
            r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#,
            "\n\n",
            r#"{"jsonrpc":"2.0","id":2,"method":"tools/list"}"#,
            "\n"
        );
        let mut output = Vec::new();
        server()
            .serve(input.as_bytes(), &mut output, std::future::pending())
            .await
            .expect("serves");
        let lines: Vec<Value> = String::from_utf8(output)
            .expect("utf-8")
            .lines()
            .map(|line| serde_json::from_str(line).expect("each line is JSON"))
            .collect();
        assert_eq!(lines.len(), 2);
        assert_eq!(lines[0]["id"], 1);
        assert_eq!(lines[1]["id"], 2);
    }
}
