//! Platform-independent pure logic for the Orbit Hub Win-hook spike (Phase 1a).
//!
//! Lifted into `src-tauri/src/{platform,state,launch}/` after the Phase 1b
//! Windows spike closes. No Windows API dependencies: all OS/file IO is behind
//! traits so unit tests run hermetically on Linux.
//!
//! Modules:
//! - [`hook_classifier`]: bare-Win / Win+S key-event classification state machine.
//! - [`session_lock`]: session.lock / clean-exit / safe-mode decision logic.
//! - [`command_line`]: `CommandLineBuilder` (argv escaping + cmd metacharacters).

pub mod command_line;
pub mod hook_classifier;
pub mod session_lock;
