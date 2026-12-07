//! `TunnelManager`: provision → connect → proxy → teardown, plus the connection pool,
//! reconnect logic, local proxy, event stream, and the optional traffic inspector.
//!
//! **Phase 2b, in progress.** The connector reaches the live edge; the traffic inspector, the API
//! client, and the CLI are what remain (`docs/ROADMAP.md`).
//!
//! This crate is **headless** (invariant 5). It emits `TunnelEvent`s; `apps/cli` and
//! `apps/desktop` render them. The lints below make that mechanical rather than a rule
//! someone has to remember: a stray `println!` here corrupts the desktop app's IPC
//! channel, and `process::exit` from a library makes the GUI vanish without a dialog.
//! If you want to say something from `core`, add a `TunnelEvent` variant.

#![forbid(unsafe_code)]
#![deny(clippy::print_stdout, clippy::print_stderr, clippy::exit)]

// The types the UI renders: these build for every target, the browser included (ADR-0084).
pub mod config;
pub mod event;
pub mod inspector;

// Everything that touches the network, behind `runtime` (on by default).
#[cfg(feature = "runtime")]
pub mod api;
#[cfg(feature = "runtime")]
pub mod connector;
#[cfg(feature = "runtime")]
pub mod discovery;
#[cfg(feature = "runtime")]
pub mod exchange;
#[cfg(feature = "runtime")]
pub mod local_runtime;
#[cfg(feature = "runtime")]
pub mod manager;
#[cfg(feature = "runtime")]
pub mod proxy;
#[cfg(feature = "runtime")]
pub mod retry;
#[cfg(feature = "runtime")]
pub mod supervisor;
#[cfg(feature = "runtime")]
pub mod tunnel;
#[cfg(feature = "runtime")]
pub mod update;
