//! Commands exchanged between the Win32 threads (hook, tray), the GPUI view and
//! the main-thread controller.
//!
//! The hook callback only ever *sends* on this channel; it never runs UI or
//! blocking work (AGENTS.md §3, T-003).

/// What opened the launcher. Recorded in the latency line for the log page.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TriggerKind {
    /// Bare Win tap (classifier `ToggleRing`).
    WinTap,
    /// Win+S (classifier `OpenSearch`); the spike renders the same ring.
    WinSearch,
    /// `Alt+Space` fallback (`RegisterHotKey`).
    AltSpace,
    /// Tray icon "Show launcher".
    Tray,
}

/// Message from a Win32 thread or the view to the main-thread controller.
#[derive(Debug, Clone)]
pub enum Command {
    /// Open (or toggle) the launcher.
    Trigger {
        /// What asked for the launcher.
        kind: TriggerKind,
        /// `GetTickCount64()` timestamp when the trigger was observed; used to
        /// report hotkey-to-visible latency (A-007 criterion 6).
        at_ms: u64,
    },
    /// Windows accepted only part of a Start-mask batch. The key passed through.
    StartMaskFailed {
        kind: TriggerKind,
        sent: u32,
        expected: u32,
    },
    /// A periodic hook replacement failed. Report it outside the hook thread.
    HookRefreshFailed,
    /// Close the launcher.
    Close {
        /// `true` restores the previously focused window (A-005). Outside clicks
        /// deliberately pass focus to the clicked app instead.
        restore_focus: bool,
        /// Short reason recorded in the stderr trace.
        reason: &'static str,
    },
    /// Exit the process.
    Quit,
}
