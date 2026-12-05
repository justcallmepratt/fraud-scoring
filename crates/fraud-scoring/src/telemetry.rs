//! Structured JSON logs. `LOG_LEVEL` (or `RUST_LOG`) sets the filter; default `info`.

use tracing_subscriber::{EnvFilter, fmt};

/// Installs the global JSON log subscriber. Call once, first thing in `main`.
pub fn init() {
    let filter = std::env::var("RUST_LOG")
        .or_else(|_| std::env::var("LOG_LEVEL"))
        .ok()
        .and_then(|level| EnvFilter::try_new(level).ok())
        .unwrap_or_else(|| EnvFilter::new("info"));
    fmt()
        .json()
        .with_env_filter(filter)
        .with_current_span(false)
        .init();
}
