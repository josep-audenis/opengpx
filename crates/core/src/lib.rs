//! OpenGPX routing core.
//!
//! Shared by the native CLI and the WebAssembly build: no I/O, no threads, no
//! global state. See `docs/ARCHITECTURE.md` §3.1.

pub mod geo;
pub mod graph;
pub mod profile;
pub mod route;

/// Version of this crate, as recorded in outputs for reproducibility.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
