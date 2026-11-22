//! Platform-independent provider logic for Orbit Hub (Phase 1a).
//!
//! Lifted into `src-tauri/src/search/providers/` after the Phase 1b spike
//! closes. No Windows API dependencies and no real network in tests: transports
//! are behind traits with mocks. Everything is IPC-only (no HTTP); Listary HTTP
//! types/URL only (real reqwest transport lands in Phase 2).
//!
//! Modules:
//! - [`everything_ipc`]: Everything WM_COPYDATA / COPYDATASTRUCT message framing.
//! - [`listary`]: Listary request/response types + URL (default port 38431).
//! - [`explorer`]: Explorer `search-ms:` fallback URL builder (an action, not a
//!   result source).
//! - [`probe_cache`]: provider probe cache / backoff state machine.

#![forbid(unsafe_code)]

pub mod everything_ipc;
pub mod explorer;
pub mod listary;
pub mod probe_cache;
