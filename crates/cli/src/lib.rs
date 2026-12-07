//! The `nport` CLI's library: flags, the config file, i18n, and turning `TunnelEvent`s into lines.
//!
//! **The binary is `apps/cli`, and it is thin** — `main`, the runtime, signals and printing — the
//! same split as `crates/ui` and `apps/desktop` (ADR-0087). Everything worth importing lives here.
//!
//! `crates/xtask` reads `Args`'s clap definition from here to generate the CLI flag reference on the
//! site, which is why this was a library before it was a separate crate: a bin-only crate exports
//! nothing, so three `CLAUDE.md` files could claim the reference was generated while nothing
//! generated it (defect 38).
//!
//! The headless rule applies in the other direction: this crate may format for humans, and
//! `crates/core` may not. A dependency from `core` to here would be the regression that matters.

#![forbid(unsafe_code)]

pub mod args;
pub mod config;
pub mod i18n;
pub mod mcp;
pub mod render;
pub mod update;
