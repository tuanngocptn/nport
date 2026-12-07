//! `nport --mcp`: an MCP server on stdio, so an AI assistant can open a tunnel itself (ADR-0105).
//!
//! **Hand-written rather than an SDK.** Three tools over newline-delimited JSON-RPC is
//! `initialize`, `tools/list`, `tools/call` and `ping` — a few dozen lines on the `serde_json` this
//! crate already has, where an SDK would be a dependency tree for the same four methods.
//!
//! Tunnels live as long as this process. When the client closes stdin, every one is shut down and
//! its lease released; if the client kills the process instead, the leases expire on their own,
//! which `docs/API.md` guarantees is safe.
//!
//! **stdout is the protocol.** Nothing else may write to it while this runs — a stray line is a
//! parse error on the client's side.

use std::collections::BTreeMap;

use nport_contract::{ClientKind, ErrorCode};
use nport_core::event::TunnelEvent;
use nport_core::manager::TunnelConfig;
use nport_core::tunnel::Tunnel;
use serde_json::{Value, json};
use tokio::io::{AsyncBufRead, AsyncBufReadExt as _, AsyncWrite, AsyncWriteExt as _};
use tokio::sync::broadcast::{self, error::TryRecvError};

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
pub type ConfigFor = Box<dyn Fn(u16, Option<String>, Option<String>) -> TunnelConfig + Send>;

struct Open {
    tunnel: Tunnel,
    origin: String,
    /// Watched for `Stopped`, so a tunnel that expired or gave up drops out of `list_tunnels`.
    events: broadcast::Receiver<TunnelEvent>,
}

/// The server's state: the tunnels it opened, by URL.
pub struct Server {
    renderer: Renderer,
    config_for: ConfigFor,
    tunnels: BTreeMap<String, Open>,
}

impl Server {
    #[must_use]
    pub fn new(renderer: Renderer, config_for: ConfigFor) -> Self {
        Self {
            renderer,
            config_for,
            tunnels: BTreeMap::new(),
        }
    }

    /// Serves until `input` ends, then shuts every tunnel down.
    ///
    /// # Errors
    ///
    /// Only when `output` cannot be written — the client is gone, and so is the point of going on.
    // shortcut: one request at a time, so a `ping` waits behind an `open_tunnel` (up to ~15 s while
    // the connections register); answer concurrently if a client ever times out on that.
    pub async fn serve(
        mut self,
        input: impl AsyncBufRead + Unpin,
        mut output: impl AsyncWrite + Unpin,
    ) -> std::io::Result<()> {
        let mut lines = input.lines();
        let result = async {
            while let Some(line) = lines.next_line().await? {
                if line.trim().is_empty() {
                    continue;
                }
                if let Some(reply) = self.handle(&line).await {
                    output.write_all(reply.to_string().as_bytes()).await?;
                    output.write_all(b"\n").await?;
                    output.flush().await?;
                }
            }
            Ok(())
        }
        .await;
        self.shutdown_all().await;
        result
    }

    /// One line in, at most one line out. `None` for a notification, which gets no reply.
    pub async fn handle(&mut self, line: &str) -> Option<Value> {
        let Ok(message) = serde_json::from_str::<Value>(line) else {
            return Some(failure(&Value::Null, -32700, "parse error"));
        };
        // A notification has no `id`: `notifications/initialized`, `notifications/cancelled`.
        let id = message.get("id")?.clone();
        let params = message.get("params").cloned().unwrap_or(Value::Null);
        let reply = match message.get("method").and_then(Value::as_str) {
            Some("initialize") => Ok(initialize(&params)),
            Some("ping") => Ok(json!({})),
            Some("tools/list") => Ok(json!({ "tools": tools() })),
            Some("tools/call") => Ok(self.call(&params).await),
            _ => Err((-32601, "method not found")),
        };
        Some(match reply {
            Ok(result) => json!({ "jsonrpc": "2.0", "id": id, "result": result }),
            Err((code, text)) => failure(&id, code, text),
        })
    }

    async fn call(&mut self, params: &Value) -> Value {
        self.prune();
        let arguments = params.get("arguments").cloned().unwrap_or(Value::Null);
        match params.get("name").and_then(Value::as_str) {
            Some("open_tunnel") => self.open(&arguments).await,
            Some("list_tunnels") => self.list(),
            Some("close_tunnel") => self.close(&arguments).await,
            _ => tool_error("unknown tool".to_owned()),
        }
    }

    async fn open(&mut self, arguments: &Value) -> Value {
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
        let reply = format!(
            "{} → {origin} ({})\n{}",
            tunnel.url(),
            expiry(tunnel.expires_at()),
            support_line()
        );
        let events = tunnel.events();
        self.tunnels.insert(
            tunnel.url().to_owned(),
            Open {
                tunnel,
                origin,
                events,
            },
        );
        tool_text(reply, false)
    }

    fn list(&self) -> Value {
        if self.tunnels.is_empty() {
            return tool_text("No tunnels open.".to_owned(), false);
        }
        let lines: Vec<String> = self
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

    async fn close(&mut self, arguments: &Value) -> Value {
        let url = arguments.get("url").and_then(Value::as_str).unwrap_or("");
        // The URL as given, or just its subdomain: `myapp` closes `https://myapp.nport.link`.
        let key = self
            .tunnels
            .iter()
            .find(|(open, tunnel)| *open == url || tunnel.tunnel.subdomain() == url)
            .map(|(key, _)| key.clone());
        let Some(open) = key.and_then(|key| self.tunnels.remove(&key)) else {
            return tool_error(format!("No open tunnel matches `{url}`. Try list_tunnels."));
        };
        let url = open.tunnel.url().to_owned();
        open.tunnel.shutdown().await;
        tool_text(format!("Closed {url}."), false)
    }

    /// Forgets tunnels that ended on their own — expired, or every connection gave up.
    fn prune(&mut self) {
        self.tunnels.retain(|_, open| !ended(&mut open.events));
    }

    async fn shutdown_all(&mut self) {
        let mut stopping = tokio::task::JoinSet::new();
        for (_, open) in std::mem::take(&mut self.tunnels) {
            stopping.spawn(open.tunnel.shutdown());
        }
        while stopping.join_next().await.is_some() {}
    }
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

/// Minutes left, from the server's expiry. Display only (invariant 3).
fn expiry(expires_at: i64) -> String {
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

    async fn ask(server: &mut Server, request: Value) -> Value {
        server
            .handle(&request.to_string())
            .await
            .expect("a request with an id gets a reply")
    }

    async fn call(server: &mut Server, name: &str, arguments: Value) -> Value {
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
        let mut server = server();
        let known = ask(
            &mut server,
            json!({ "jsonrpc": "2.0", "id": 1, "method": "initialize",
                    "params": { "protocolVersion": "2025-06-18" } }),
        )
        .await;
        assert_eq!(known["result"]["protocolVersion"], "2025-06-18");
        assert_eq!(known["result"]["serverInfo"]["name"], "nport");

        let unknown = ask(
            &mut server,
            json!({ "jsonrpc": "2.0", "id": 2, "method": "initialize",
                    "params": { "protocolVersion": "1999-01-01" } }),
        )
        .await;
        assert_eq!(unknown["result"]["protocolVersion"], PROTOCOL_VERSIONS[0]);
    }

    #[tokio::test]
    async fn a_notification_gets_no_reply() {
        let mut server = server();
        let reply = server
            .handle(r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#)
            .await;
        assert!(reply.is_none());
    }

    #[tokio::test]
    async fn garbage_and_unknown_methods_get_json_rpc_errors() {
        let mut server = server();
        let garbage = server.handle("not json").await.expect("replies");
        assert_eq!(garbage["error"]["code"], -32700);
        let unknown = ask(
            &mut server,
            json!({ "jsonrpc": "2.0", "id": 7, "method": "resources/list" }),
        )
        .await;
        assert_eq!(unknown["error"]["code"], -32601);
        assert_eq!(unknown["id"], 7);
    }

    #[tokio::test]
    async fn lists_the_three_tools() {
        let mut server = server();
        let reply = ask(
            &mut server,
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
        let mut server = server();
        for port in [json!(0), json!(70_000), json!("3000"), Value::Null] {
            let result = call(&mut server, "open_tunnel", json!({ "port": port })).await;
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
        let mut server = server();
        let result = call(&mut server, "open_tunnel", json!({ "port": port })).await;
        assert_eq!(result["isError"], true);
        let text = result["content"][0]["text"].as_str().expect("text");
        assert!(
            text.contains(&ErrorCode::LocalPortClosed.to_string()),
            "{text}"
        );
    }

    #[tokio::test]
    async fn close_of_an_unknown_tunnel_is_a_tool_error_and_list_is_empty() {
        let mut server = server();
        let closed = call(&mut server, "close_tunnel", json!({ "url": "nope" })).await;
        assert_eq!(closed["isError"], true);
        let listed = call(&mut server, "list_tunnels", json!({})).await;
        assert_eq!(listed["isError"], false);
        assert_eq!(listed["content"][0]["text"], "No tunnels open.");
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
            .serve(input.as_bytes(), &mut output)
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
