//! Orbit Hub Phase 1b spike harness: Win hook (throwaway experiment).
//!
//! The real low-level keyboard hook runs only on Windows 11 24H2 (Phase 1b).
//! On other platforms this prints a notice and exits. Platform-independent
//! classification logic lives in `core/platform-logic` and is unit-tested on
//! Linux. See README.md and LOG-TEMPLATE.md.

fn main() {
    #[cfg(windows)]
    {
        // TODO(Phase 1b): install WH_KEYBOARD_LL on its own thread, enqueue
        // events (never block the callback), drive the classifier from
        // core/platform-logic, record focus 100/100, safe mode, clean exit,
        // 60s re-install, IME/fullscreen/elevated foreground.
        println!("win-hook spike: implement on Windows 11 24H2 (Phase 1b).");
    }
    #[cfg(not(windows))]
    {
        println!(
            "win-hook spike must run on Windows 11 24H2 (Phase 1b). \
             On Linux run `cargo test -p platform-logic` for the pure logic."
        );
    }
}
