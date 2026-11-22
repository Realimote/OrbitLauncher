//! Orbit Hub Phase 1b spike harness: Tauri transparent window (throwaway).
//!
//! The real transparent ring-sized launcher window runs only on Windows 11
//! 24H2 (Phase 1b). On other platforms this prints a notice and exits. See
//! README.md and LOG-TEMPLATE.md. Tauri dependencies are added in Phase 1b.

fn main() {
    #[cfg(windows)]
    {
        // TODO(Phase 1b): transparent/borderless/topmost/no-taskbar ring-sized
        // window, cursor-centered placement + work-area clamp, per-monitor DPI,
        // focus restore/failure (no focusless window), inside-swallow /
        // outside-pass click semantics, settings window, memory baseline
        // (incl. WebView2 child processes).
        println!("tauri-window spike: implement on Windows 11 24H2 (Phase 1b).");
    }
    #[cfg(not(windows))]
    {
        println!(
            "tauri-window spike must run on Windows 11 24H2 (Phase 1b). \
             No Linux-runnable pure logic in this harness yet."
        );
    }
}
