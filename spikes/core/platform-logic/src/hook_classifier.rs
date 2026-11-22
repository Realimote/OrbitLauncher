//! Bare-Win / Win+S key-event classification state machine (pure logic).
//!
//! Phase 1a target: classify a stream of synthetic key events into actions
//! (toggle ring, open search, pass-through combo, etc.) per DECISIONS
//! T-001..T-004 and docs/ARCHITECTURE.md hook rules. Detect bare-Win tap vs
//! Win+combo, Win+S, stuck-Win. No Win32 calls; the hook callback only enqueues
//! events, this module decides what they mean.
//!
//! # Rules implemented
//!
//! - A bare Win tap (Win down, Win up with no chord key in between) toggles the
//!   main ring. The Win key-up must be swallowed and Start masked (the caller
//!   injects an unassigned VK; see [`HookAction::ToggleRing`]).
//! - Win+S opens Search: the `S` key-down is swallowed and Start is masked
//!   ([`HookAction::OpenSearch`]). The paired `S` key-up and any auto-repeat `S`
//!   downs are swallowed too. The Win key-up is *passed through*: Start was
//!   already masked while Win was held, and swallowing the release would risk a
//!   stuck Win key.
//! - Any other key pressed while Win is held is a chord (`Win+E`, `Win+L`,
//!   `Win+Shift+S`, ...). Chords are passed through untouched: the Win key is
//!   never swallowed for a chord ([`HookAction::ComboPassThrough`]).
//! - Auto-repeat key-downs are absorbed: a repeated Win down only refreshes the
//!   press timestamp and repeated `S` downs inside the same chord are swallowed.
//! - If the Win key-up is lost (hook detached, focus change), [`poll`] reports
//!   one [`HookAction::StuckWin`] after [`ClassifierConfig::stuck_timeout_ms`]
//!   and clears the tracking state, so the next tap classifies from scratch.
//!   [`feed`] silently self-heals the same stale state before classifying a new
//!   event.
//! - [`reset`] drops all state after pause/resume, unlock, sleep/resume or hook
//!   re-install.
//!
//! The classifier returns *intent*, not UI state: whether the ring is open or
//! the coordinator should close it instead (DECISIONS X-011) is handled by the
//! coordinator. Timestamps are caller-supplied monotonic milliseconds (e.g.
//! `GetTickCount64`); arithmetic saturates, so backward clocks cannot panic.
//!
//! Assumption (docs give no number, tuned in Phase 1b): the default stuck-Win
//! timeout is [`DEFAULT_STUCK_TIMEOUT_MS`].
//!
//! [`poll`]: HookClassifier::poll
//! [`feed`]: HookClassifier::feed
//! [`reset`]: HookClassifier::reset

/// Default stuck-Win timeout: a Win key-down without a matching key-up for this
/// long is treated as a lost key-up. Not specified by the docs; tune in the
/// Phase 1b Windows hook spike.
pub const DEFAULT_STUCK_TIMEOUT_MS: u64 = 5_000;

/// A key that matters to bare-Win / Win+S classification.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Key {
    /// Left or right Windows key (`VK_LWIN` / `VK_RWIN`); both are equivalent.
    Win,
    /// The `S` key (`VK_S`). Win+S opens Search (DECISIONS T-001).
    S,
    /// Any other key, carrying its virtual-key code for diagnostics/logging.
    Other(u16),
}

/// Key down or key up.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum KeyTransition {
    /// Key pressed (`WM_KEYDOWN` / `WM_SYSKEYDOWN`).
    Down,
    /// Key released (`WM_KEYUP` / `WM_SYSKEYUP`).
    Up,
}

/// One key event as enqueued by the low-level hook callback.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct KeyEvent {
    /// Which key.
    pub key: Key,
    /// Down or up.
    pub transition: KeyTransition,
    /// Caller-supplied monotonic timestamp in milliseconds.
    pub at_ms: u64,
}

impl KeyEvent {
    /// Build a key-down event.
    #[must_use]
    pub const fn down(key: Key, at_ms: u64) -> Self {
        Self {
            key,
            transition: KeyTransition::Down,
            at_ms,
        }
    }

    /// Build a key-up event.
    #[must_use]
    pub const fn up(key: Key, at_ms: u64) -> Self {
        Self {
            key,
            transition: KeyTransition::Up,
            at_ms,
        }
    }
}

/// What the hook callback should do with the current event.
///
/// "Swallow" means return `1` from the `WH_KEYBOARD_LL` callback so Windows
/// never sees the event; "mask Start" means injecting an unassigned virtual key
/// with `SendInput` before the Win key-up (docs/ARCHITECTURE.md §4.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum HookAction {
    /// Forward the event unchanged. The default for every non-trigger event.
    PassThrough,
    /// Swallow the event without triggering anything and without masking Start.
    /// Used for the `S` key-up paired with a swallowed Win+S and for repeated
    /// `S` downs inside the same trigger.
    Consume,
    /// Swallow the Win key-up and mask Start, then toggle the main ring.
    ToggleRing,
    /// Swallow the `S` key-down and mask Start, then open Search.
    OpenSearch,
    /// A chord key was pressed while Win was held. Forward it; never swallow
    /// the Win key for a chord (docs/ARCHITECTURE.md §4.1 rule 2).
    ComboPassThrough,
    /// Reported once by [`HookClassifier::poll`] when a tracked Win key-down had
    /// no matching key-up for the stuck timeout. The tracking state was reset;
    /// the hook should log this and may re-install itself.
    StuckWin,
}

impl HookAction {
    /// Whether the current event must be swallowed from Windows.
    #[must_use]
    pub const fn consumes_event(self) -> bool {
        matches!(self, Self::Consume | Self::ToggleRing | Self::OpenSearch)
    }

    /// Whether the action asks the caller to mask the Start menu for this event.
    #[must_use]
    pub const fn masks_start(self) -> bool {
        matches!(self, Self::ToggleRing | Self::OpenSearch)
    }
}

/// Classifier tuning.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ClassifierConfig {
    /// A Win key-down without a key-up for at least this many milliseconds is
    /// treated as a stuck/lost Win key. Must be greater than zero.
    pub stuck_timeout_ms: u64,
}

impl Default for ClassifierConfig {
    fn default() -> Self {
        Self {
            stuck_timeout_ms: DEFAULT_STUCK_TIMEOUT_MS,
        }
    }
}

/// Why a classifier configuration is invalid.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum ClassifierConfigError {
    /// A zero timeout would report every Win press as stuck immediately.
    #[error("stuck-Win timeout must be greater than zero milliseconds")]
    ZeroTimeout,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct WinPress {
    down_at_ms: u64,
    combo_seen: bool,
    search_triggered: bool,
}

/// Pure state machine that turns [`KeyEvent`]s into [`HookAction`]s.
///
/// The hook thread owns one instance and feeds it the events it dequeues; the
/// instance is cheap (`Copy`) and holds no OS handles.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HookClassifier {
    stuck_timeout_ms: u64,
    win: Option<WinPress>,
    swallow_s_up: bool,
}

impl Default for HookClassifier {
    fn default() -> Self {
        Self {
            stuck_timeout_ms: DEFAULT_STUCK_TIMEOUT_MS,
            win: None,
            swallow_s_up: false,
        }
    }
}

impl HookClassifier {
    /// Create a classifier from an explicit configuration.
    ///
    /// # Errors
    ///
    /// Returns [`ClassifierConfigError::ZeroTimeout`] when the configured
    /// timeout is zero.
    pub fn new(config: ClassifierConfig) -> Result<Self, ClassifierConfigError> {
        if config.stuck_timeout_ms == 0 {
            return Err(ClassifierConfigError::ZeroTimeout);
        }
        Ok(Self {
            stuck_timeout_ms: config.stuck_timeout_ms,
            win: None,
            swallow_s_up: false,
        })
    }

    /// The configured stuck-Win timeout in milliseconds.
    #[must_use]
    pub const fn stuck_timeout_ms(&self) -> u64 {
        self.stuck_timeout_ms
    }

    /// Whether a Win key-down is currently tracked.
    #[must_use]
    pub const fn is_win_down(&self) -> bool {
        self.win.is_some()
    }

    /// Timestamp of the currently tracked Win key-down, if any.
    #[must_use]
    pub const fn win_down_since_ms(&self) -> Option<u64> {
        match self.win {
            Some(press) => Some(press.down_at_ms),
            None => None,
        }
    }

    /// Drop all tracked state. Call after pause/resume, unlock, sleep/resume or
    /// hook re-install, when events may have been missed.
    pub fn reset(&mut self) {
        self.win = None;
        self.swallow_s_up = false;
    }

    /// Time-based stuck-Win check. Call from the hook thread's timer.
    ///
    /// Returns `Some(HookAction::StuckWin)` at most once per stuck episode (the
    /// tracking state is reset as a side effect), otherwise `None`.
    pub fn poll(&mut self, now_ms: u64) -> Option<HookAction> {
        let press = self.win?;
        if now_ms.saturating_sub(press.down_at_ms) >= self.stuck_timeout_ms {
            self.win = None;
            Some(HookAction::StuckWin)
        } else {
            None
        }
    }

    /// Classify one key event.
    ///
    /// Before classifying, stale tracking (Win key-down older than the stuck
    /// timeout, i.e. a lost key-up) is dropped silently; use
    /// [`HookClassifier::poll`] to observe that as [`HookAction::StuckWin`].
    pub fn feed(&mut self, event: KeyEvent) -> HookAction {
        if let Some(press) = self.win {
            let elapsed = event.at_ms.saturating_sub(press.down_at_ms);
            if elapsed >= self.stuck_timeout_ms {
                self.win = None;
            }
        }
        match event.key {
            Key::Win => self.feed_win(event),
            Key::S => self.feed_s(event),
            Key::Other(_) => self.feed_other(event),
        }
    }

    fn feed_win(&mut self, event: KeyEvent) -> HookAction {
        match event.transition {
            KeyTransition::Down => {
                if let Some(press) = self.win.as_mut() {
                    // Auto-repeat while held (or a lost key-up): refresh the
                    // press time but keep the chord/search state intact.
                    press.down_at_ms = event.at_ms;
                } else {
                    // A fresh Win press starts a new trigger; any pending swallow
                    // from a lost key-up of the previous trigger is stale.
                    self.swallow_s_up = false;
                    self.win = Some(WinPress {
                        down_at_ms: event.at_ms,
                        combo_seen: false,
                        search_triggered: false,
                    });
                }
                HookAction::PassThrough
            }
            KeyTransition::Up => match self.win.take() {
                None => HookAction::PassThrough,
                // Chords and Win+S: Start was masked while Win was held, so the
                // release passes through (never swallow it: a swallowed key-up
                // can leave the Win modifier stuck for other apps).
                Some(press) if press.combo_seen || press.search_triggered => {
                    HookAction::PassThrough
                }
                // Bare Win tap: swallow the release and mask Start.
                Some(_) => HookAction::ToggleRing,
            },
        }
    }

    fn feed_s(&mut self, event: KeyEvent) -> HookAction {
        match event.transition {
            KeyTransition::Up => {
                if self.swallow_s_up {
                    self.swallow_s_up = false;
                    HookAction::Consume
                } else {
                    HookAction::PassThrough
                }
            }
            KeyTransition::Down => {
                let Some(press) = self.win.as_mut() else {
                    return HookAction::PassThrough;
                };
                if press.combo_seen {
                    // Part of a larger chord such as Win+Shift+S.
                    return HookAction::ComboPassThrough;
                }
                if press.search_triggered {
                    // Auto-repeat of the triggering S: swallow the repeat.
                    return HookAction::Consume;
                }
                press.search_triggered = true;
                self.swallow_s_up = true;
                HookAction::OpenSearch
            }
        }
    }

    fn feed_other(&mut self, event: KeyEvent) -> HookAction {
        if event.transition == KeyTransition::Down {
            if let Some(press) = self.win.as_mut() {
                press.combo_seen = true;
                return HookAction::ComboPassThrough;
            }
        }
        HookAction::PassThrough
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn classifier() -> HookClassifier {
        HookClassifier::default()
    }

    fn down(classifier: &mut HookClassifier, key: Key, at_ms: u64) -> HookAction {
        classifier.feed(KeyEvent::down(key, at_ms))
    }

    fn up(classifier: &mut HookClassifier, key: Key, at_ms: u64) -> HookAction {
        classifier.feed(KeyEvent::up(key, at_ms))
    }

    #[test]
    fn bare_win_tap_toggles_ring() {
        let mut classifier = classifier();
        assert_eq!(down(&mut classifier, Key::Win, 0), HookAction::PassThrough);
        assert!(classifier.is_win_down());
        assert_eq!(classifier.win_down_since_ms(), Some(0));
        let action = up(&mut classifier, Key::Win, 90);
        assert_eq!(action, HookAction::ToggleRing);
        assert!(action.consumes_event());
        assert!(action.masks_start());
        assert!(!classifier.is_win_down());
    }

    #[test]
    fn win_s_opens_search_and_swallows_the_pair() {
        let mut classifier = classifier();
        assert_eq!(down(&mut classifier, Key::Win, 0), HookAction::PassThrough);
        assert_eq!(down(&mut classifier, Key::S, 40), HookAction::OpenSearch);
        assert_eq!(up(&mut classifier, Key::S, 90), HookAction::Consume);
        // Win is released normally: Start was masked when S was swallowed.
        assert_eq!(up(&mut classifier, Key::Win, 130), HookAction::PassThrough);
        assert!(!classifier.is_win_down());
    }

    #[test]
    fn s_up_after_win_up_is_still_swallowed() {
        let mut classifier = classifier();
        assert_eq!(down(&mut classifier, Key::Win, 0), HookAction::PassThrough);
        assert_eq!(down(&mut classifier, Key::S, 10), HookAction::OpenSearch);
        assert_eq!(up(&mut classifier, Key::Win, 20), HookAction::PassThrough);
        assert_eq!(up(&mut classifier, Key::S, 30), HookAction::Consume);
    }

    #[test]
    fn win_s_masks_start_at_the_trigger_not_at_win_release() {
        let mut classifier = classifier();
        assert_eq!(down(&mut classifier, Key::Win, 0), HookAction::PassThrough);
        let trigger = down(&mut classifier, Key::S, 10);
        assert_eq!(trigger, HookAction::OpenSearch);
        assert!(
            trigger.masks_start(),
            "Start must be masked while Win is held"
        );
        assert!(trigger.consumes_event());
        let release = up(&mut classifier, Key::Win, 20);
        assert_eq!(release, HookAction::PassThrough);
        assert!(
            !release.masks_start(),
            "the Win release must not need a second mask"
        );
        assert!(!release.consumes_event());
    }

    #[test]
    fn lost_s_up_does_not_leak_into_a_later_s_release() {
        let mut classifier = classifier();
        assert_eq!(down(&mut classifier, Key::Win, 0), HookAction::PassThrough);
        assert_eq!(down(&mut classifier, Key::S, 10), HookAction::OpenSearch);
        // The S key-up is lost (hook detached, focus change).
        assert_eq!(up(&mut classifier, Key::Win, 20), HookAction::PassThrough);
        // A new Win press clears the stale pending swallow...
        assert_eq!(
            down(&mut classifier, Key::Win, 1_000),
            HookAction::PassThrough
        );
        assert_eq!(up(&mut classifier, Key::Win, 1_050), HookAction::ToggleRing);
        // ...so an unrelated S release later is not swallowed.
        assert_eq!(up(&mut classifier, Key::S, 2_000), HookAction::PassThrough);
    }

    #[test]
    fn win_e_chord_passes_through_without_toggle() {
        let mut classifier = classifier();
        assert_eq!(down(&mut classifier, Key::Win, 0), HookAction::PassThrough);
        assert_eq!(
            down(&mut classifier, Key::Other(0x45), 30),
            HookAction::ComboPassThrough
        );
        assert_eq!(
            up(&mut classifier, Key::Other(0x45), 120),
            HookAction::PassThrough
        );
        assert_eq!(up(&mut classifier, Key::Win, 160), HookAction::PassThrough);
        assert!(!classifier.is_win_down());
    }

    #[test]
    fn win_shift_s_is_a_chord_not_search() {
        let mut classifier = classifier();
        assert_eq!(down(&mut classifier, Key::Win, 0), HookAction::PassThrough);
        assert_eq!(
            down(&mut classifier, Key::Other(0x10), 10),
            HookAction::ComboPassThrough
        );
        assert_eq!(
            down(&mut classifier, Key::S, 20),
            HookAction::ComboPassThrough
        );
        assert_eq!(up(&mut classifier, Key::S, 30), HookAction::PassThrough);
        assert_eq!(
            up(&mut classifier, Key::Other(0x10), 40),
            HookAction::PassThrough
        );
        assert_eq!(up(&mut classifier, Key::Win, 50), HookAction::PassThrough);
    }

    #[test]
    fn quick_double_tap_toggles_twice() {
        let mut classifier = classifier();
        assert_eq!(down(&mut classifier, Key::Win, 0), HookAction::PassThrough);
        assert_eq!(up(&mut classifier, Key::Win, 50), HookAction::ToggleRing);
        assert_eq!(
            down(&mut classifier, Key::Win, 100),
            HookAction::PassThrough
        );
        assert_eq!(up(&mut classifier, Key::Win, 140), HookAction::ToggleRing);
    }

    #[test]
    fn stuck_win_is_reported_once_by_poll() {
        let mut classifier = classifier();
        assert_eq!(
            down(&mut classifier, Key::Win, 1_000),
            HookAction::PassThrough
        );
        assert_eq!(classifier.poll(5_999), None);
        assert_eq!(classifier.poll(6_000), Some(HookAction::StuckWin));
        assert_eq!(classifier.poll(7_000), None);
        assert!(!classifier.is_win_down());
        // The Win key-up that arrives late is a stray event now.
        assert_eq!(
            up(&mut classifier, Key::Win, 7_100),
            HookAction::PassThrough
        );
    }

    #[test]
    fn feed_self_heals_a_stale_win_press() {
        let mut classifier = classifier();
        assert_eq!(down(&mut classifier, Key::Win, 0), HookAction::PassThrough);
        // A key-up after the timeout must not toggle; the press is stale.
        assert_eq!(
            up(&mut classifier, Key::Win, 6_000),
            HookAction::PassThrough
        );
        assert!(!classifier.is_win_down());
        // And the next tap is classified cleanly.
        assert_eq!(
            down(&mut classifier, Key::Win, 6_100),
            HookAction::PassThrough
        );
        assert_eq!(up(&mut classifier, Key::Win, 6_150), HookAction::ToggleRing);
    }

    #[test]
    fn duplicate_win_down_is_auto_repeat() {
        let mut classifier = classifier();
        assert_eq!(down(&mut classifier, Key::Win, 0), HookAction::PassThrough);
        assert_eq!(
            down(&mut classifier, Key::Win, 400),
            HookAction::PassThrough
        );
        assert_eq!(classifier.win_down_since_ms(), Some(400));
        assert_eq!(up(&mut classifier, Key::Win, 500), HookAction::ToggleRing);
    }

    #[test]
    fn auto_repeat_win_down_keeps_chord_state() {
        let mut classifier = classifier();
        assert_eq!(down(&mut classifier, Key::Win, 0), HookAction::PassThrough);
        assert_eq!(
            down(&mut classifier, Key::Other(0x45), 20),
            HookAction::ComboPassThrough
        );
        // Auto-repeat of Win while the chord is held must not forget the combo.
        assert_eq!(
            down(&mut classifier, Key::Win, 400),
            HookAction::PassThrough
        );
        assert_eq!(up(&mut classifier, Key::Win, 500), HookAction::PassThrough);
    }

    #[test]
    fn repeated_s_down_after_trigger_is_swallowed() {
        let mut classifier = classifier();
        assert_eq!(down(&mut classifier, Key::Win, 0), HookAction::PassThrough);
        assert_eq!(down(&mut classifier, Key::S, 10), HookAction::OpenSearch);
        assert_eq!(down(&mut classifier, Key::S, 60), HookAction::Consume);
        assert_eq!(down(&mut classifier, Key::S, 110), HookAction::Consume);
        assert_eq!(up(&mut classifier, Key::S, 160), HookAction::Consume);
        assert_eq!(up(&mut classifier, Key::Win, 200), HookAction::PassThrough);
    }

    #[test]
    fn unrelated_keys_alone_pass_through() {
        let mut classifier = classifier();
        assert_eq!(down(&mut classifier, Key::S, 0), HookAction::PassThrough);
        assert_eq!(up(&mut classifier, Key::S, 20), HookAction::PassThrough);
        assert_eq!(
            down(&mut classifier, Key::Other(0x41), 40),
            HookAction::PassThrough
        );
        assert_eq!(
            up(&mut classifier, Key::Other(0x41), 60),
            HookAction::PassThrough
        );
    }

    #[test]
    fn s_after_win_tap_is_not_search() {
        let mut classifier = classifier();
        assert_eq!(down(&mut classifier, Key::Win, 0), HookAction::PassThrough);
        assert_eq!(up(&mut classifier, Key::Win, 50), HookAction::ToggleRing);
        assert_eq!(down(&mut classifier, Key::S, 100), HookAction::PassThrough);
    }

    #[test]
    fn reset_drops_tracking_and_pending_swallow() {
        let mut classifier = classifier();
        assert_eq!(down(&mut classifier, Key::Win, 0), HookAction::PassThrough);
        assert_eq!(down(&mut classifier, Key::S, 10), HookAction::OpenSearch);
        classifier.reset();
        assert!(!classifier.is_win_down());
        assert_eq!(up(&mut classifier, Key::S, 20), HookAction::PassThrough);
        assert_eq!(up(&mut classifier, Key::Win, 30), HookAction::PassThrough);
        // Fresh tap still toggles.
        assert_eq!(
            down(&mut classifier, Key::Win, 100),
            HookAction::PassThrough
        );
        assert_eq!(up(&mut classifier, Key::Win, 150), HookAction::ToggleRing);
    }

    #[test]
    fn stray_win_up_passes_through() {
        let mut classifier = classifier();
        assert_eq!(up(&mut classifier, Key::Win, 0), HookAction::PassThrough);
        assert_eq!(classifier.win_down_since_ms(), None);
        assert_eq!(classifier.poll(10_000), None);
    }

    #[test]
    fn combo_then_release_order_does_not_toggle() {
        let mut classifier = classifier();
        assert_eq!(down(&mut classifier, Key::Win, 0), HookAction::PassThrough);
        assert_eq!(
            down(&mut classifier, Key::Other(0x09), 10),
            HookAction::ComboPassThrough
        );
        // Win released before the chord key: still a chord, no toggle.
        assert_eq!(up(&mut classifier, Key::Win, 20), HookAction::PassThrough);
        assert_eq!(
            up(&mut classifier, Key::Other(0x09), 30),
            HookAction::PassThrough
        );
        assert!(!classifier.is_win_down());
    }

    #[test]
    fn zero_timeout_config_is_rejected() {
        let error = HookClassifier::new(ClassifierConfig {
            stuck_timeout_ms: 0,
        })
        .expect_err("zero timeout must be rejected");
        assert_eq!(error, ClassifierConfigError::ZeroTimeout);
        let default = classifier();
        assert_eq!(default.stuck_timeout_ms(), DEFAULT_STUCK_TIMEOUT_MS);
        assert_eq!(default, HookClassifier::default());
    }

    #[test]
    fn non_monotonic_timestamps_do_not_panic() {
        let mut classifier = classifier();
        assert_eq!(
            down(&mut classifier, Key::Win, 1_000),
            HookAction::PassThrough
        );
        // Clock goes backwards: saturating arithmetic treats elapsed as zero.
        assert_eq!(up(&mut classifier, Key::Win, 500), HookAction::ToggleRing);
        assert_eq!(classifier.poll(0), None);
    }

    #[test]
    fn action_flags_are_explicit() {
        assert!(!HookAction::PassThrough.consumes_event());
        assert!(!HookAction::ComboPassThrough.consumes_event());
        assert!(!HookAction::StuckWin.consumes_event());
        assert!(HookAction::Consume.consumes_event());
        assert!(HookAction::ToggleRing.consumes_event());
        assert!(HookAction::OpenSearch.consumes_event());
        assert!(!HookAction::Consume.masks_start());
        assert!(HookAction::ToggleRing.masks_start());
        assert!(HookAction::OpenSearch.masks_start());
    }
}
