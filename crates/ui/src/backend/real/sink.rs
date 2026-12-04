//! Captured traffic on its way to the window (spec §4.6).
//!
//! `record` runs on the connection's task and must not block: it counts, numbers and pushes into an
//! **unbounded** channel. A bounded one would block the tunnel or drop silently; core's preview
//! limit and the window's 1000-row cap are what bound memory.

use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use nport_core::inspector::{Exchange, Observer};
use tokio::sync::{mpsc, oneshot};

use super::Outbox;
use crate::backend::Msg;

pub struct Sink {
    exchanges: mpsc::UnboundedSender<Exchange>,
    /// Requests served, for History's count. Not derived from the stream, which the window caps.
    served: Arc<AtomicU64>,
    next_id: AtomicU64,
}

impl Sink {
    /// A sink, the sender that names it once the claimed subdomain is known, and its counter.
    ///
    /// The forwarding task waits for the name — exchanges captured before it are queued, not lost —
    /// and ends when the sink drops with its tunnel, or when the name never comes.
    /// Must be called inside the runtime.
    pub fn spawn(outbox: Outbox) -> (Sink, oneshot::Sender<String>, Arc<AtomicU64>) {
        let (exchanges, mut received) = mpsc::unbounded_channel::<Exchange>();
        let (name, named) = oneshot::channel::<String>();
        let served = Arc::new(AtomicU64::new(0));
        tokio::spawn(async move {
            let Ok(subdomain) = named.await else {
                return;
            };
            while let Some(exchange) = received.recv().await {
                outbox.send(Msg::Exchange {
                    subdomain: subdomain.clone(),
                    exchange,
                });
            }
        });
        let sink = Sink {
            exchanges,
            served: Arc::clone(&served),
            next_id: AtomicU64::new(1),
        };
        (sink, name, served)
    }
}

impl Observer for Sink {
    fn record(&self, mut exchange: Exchange) {
        // Counted before the send: the window being gone says nothing about what was served.
        self.served.fetch_add(1, Ordering::Relaxed);
        // Observer's contract: the sink assigns the id.
        exchange.id = self.next_id.fetch_add(1, Ordering::Relaxed);
        let _ = self.exchanges.send(exchange);
    }
}

#[cfg(test)]
#[path = "sink_tests.rs"]
mod tests;
