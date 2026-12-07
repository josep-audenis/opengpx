//! OpenGPX routing core.
//!
//! Shared by the native CLI and the WebAssembly build: no I/O, no threads, no
//! global state. See `docs/ARCHITECTURE.md` §3.1.

/// Version of this crate, as recorded in outputs for reproducibility.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        assert!(!super::VERSION.is_empty());
    }
}
