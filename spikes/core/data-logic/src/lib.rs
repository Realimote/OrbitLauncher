//! Platform-independent data logic for Orbit Hub (Phase 1a).
//!
//! Lifted into `src-tauri/src/{config,search}/` after the Phase 1b spike closes.
//! No Windows API dependencies; file IO is behind traits so tests run
//! hermetically on Linux.
//!
//! Modules:
//! - [`config`]: config schema types, validation, migration, round-trip,
//!   atomic-write logic (per docs/DATA-MODEL.md).
//! - [`ranking`]: search ranking, matchTier, dedup, pinyin-initials layer
//!   (per docs/SEARCH.md).

pub mod config;
pub mod ranking;
