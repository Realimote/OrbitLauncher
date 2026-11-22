//! Orbit Hub Phase 1b spike harness: provider + icon extraction (throwaway).
//!
//! Real Everything IPC / Listary HTTP / Shell icon extraction runs only on
//! Windows 11 24H2 (Phase 1b). On other platforms this prints a notice and
//! exits. Pure framing/URL/cache logic lives in `core/provider-logic`
//! (Linux-tested). See README.md and LOG-TEMPLATE.md.

fn main() {
    #[cfg(windows)]
    {
        // TODO(Phase 1b): Everything IPC only (no HTTP, no auto-start), Listary
        // HTTP (38431), Explorer search-ms fallback, probe cache, Shell icons
        // (exe/lnk/UWP/folder), favicon /favicon.ico + letter avatar + cache.
        // Identify UIPI failure when Everything runs elevated.
        println!("provider-icon spike: implement on Windows 11 24H2 (Phase 1b).");
    }
    #[cfg(not(windows))]
    {
        println!(
            "provider-icon spike must run on Windows 11 24H2 (Phase 1b). \
             On Linux run `cargo test -p provider-logic` for the pure logic."
        );
    }
}
