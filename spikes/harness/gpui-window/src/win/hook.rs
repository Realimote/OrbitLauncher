//! Low-level keyboard and mouse hooks, on their own thread (T-003, AGENTS.md §3).
//!
//! The hook callback does exactly three things: read the OS event, feed the
//! pure `platform-logic` classifier, and either swallow the event or let it
//! through. It never blocks, touches the UI, the disk, or the network; the
//! resulting command is handed to the GPUI thread over an unbounded `flume`
//! channel.
//!
//! **Implemented, pending real-Windows verification** (A-004): the hook thread
//! is cross-compiled and linked, but was never executed on Windows here.

use std::cell::RefCell;
use std::io;
use std::sync::mpsc;
use std::sync::Arc;
use std::thread;

use platform_logic::hook_classifier::{
    ClassifierConfig, HookAction, HookClassifier, Key, KeyEvent, KeyTransition,
};
use windows::Win32::Foundation::{LPARAM, LRESULT, WPARAM};
use windows::Win32::System::SystemInformation::GetTickCount64;
use windows::Win32::UI::Input::KeyboardAndMouse::{VK_LWIN, VK_RWIN, VK_S};
use windows::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, DispatchMessageW, GetMessageW, SetTimer, SetWindowsHookExW, TranslateMessage,
    UnhookWindowsHookEx, HHOOK, KBDLLHOOKSTRUCT, LLKHF_INJECTED, MSG, MSLLHOOKSTRUCT,
    WH_KEYBOARD_LL, WH_MOUSE_LL, WM_KEYDOWN, WM_KEYUP, WM_LBUTTONDOWN, WM_MBUTTONDOWN,
    WM_RBUTTONDOWN, WM_SYSKEYDOWN, WM_SYSKEYUP, WM_TIMER,
};

use super::command::{Command, TriggerKind};
use super::error::{SpikeError, SpikeResult};
use super::interop;
use super::state::SharedWindowState;

/// Thread-local state for the hook callbacks.
///
/// The callbacks execute on the thread that installed the hook, so a
/// `thread_local!` (not a mutex) gives lock-free access with no contention.
struct HookContext {
    classifier: HookClassifier,
    state: Arc<SharedWindowState>,
    commands: flume::Sender<Command>,
}

thread_local! {
    static CONTEXT: RefCell<Option<HookContext>> = const { RefCell::new(None) };
}

/// Run `f` with the hook context; `None` if the hooks are not installed.
fn with_context<T>(f: impl FnOnce(&mut HookContext) -> T) -> Option<T> {
    CONTEXT.with(|cell| cell.borrow_mut().as_mut().map(f))
}

/// The installed hooks. `None` means the hook is currently missing and will be
/// retried by the periodic re-install (T-003, every 60 s).
struct Hooks {
    keyboard: Option<HHOOK>,
    mouse: Option<HHOOK>,
}

/// Install the keyboard + mouse hooks on a dedicated thread and pump messages.
///
/// Returns once both hooks are installed; an `Err` means the hotkey path is
/// degraded and the caller must surface that (tray "Show launcher" still works).
pub fn spawn(state: Arc<SharedWindowState>, commands: flume::Sender<Command>) -> SpikeResult<()> {
    let (ready_tx, ready_rx) = mpsc::channel::<SpikeResult<()>>();
    thread::Builder::new()
        .name("gpui-window-hook".to_owned())
        .spawn(move || match install(&state, &commands) {
            Ok(hooks) => {
                let _ = ready_tx.send(Ok(()));
                pump(hooks);
            }
            Err(err) => {
                let _ = ready_tx.send(Err(err));
            }
        })
        .map_err(|source| SpikeError::Thread {
            name: "gpui-window-hook",
            source,
        })?;

    ready_rx.recv().map_err(|_| SpikeError::Thread {
        name: "gpui-window-hook",
        source: io::Error::other("hook thread exited before reporting installation"),
    })?
}

/// Create the classifier and install both low-level hooks.
fn install(
    state: &Arc<SharedWindowState>,
    commands: &flume::Sender<Command>,
) -> SpikeResult<Hooks> {
    // The classifier only rejects a zero timeout, and the default is non-zero.
    let classifier = HookClassifier::new(ClassifierConfig::default())
        .map_err(|err| SpikeError::Classifier(err.to_string()))?;
    CONTEXT.with(|cell| {
        *cell.borrow_mut() = Some(HookContext {
            classifier,
            state: Arc::clone(state),
            commands: commands.clone(),
        });
    });

    // SAFETY: installing process-wide low-level hooks from this thread, which
    // then pumps messages. None HINSTANCE is correct for WH_*_LL hooks.
    let keyboard = unsafe { SetWindowsHookExW(WH_KEYBOARD_LL, Some(keyboard_hook), None, 0) }
        .map_err(|source| SpikeError::Win32 {
            call: "SetWindowsHookExW(WH_KEYBOARD_LL)",
            source,
        })?;
    // SAFETY: same as above.
    let mouse =
        unsafe { SetWindowsHookExW(WH_MOUSE_LL, Some(mouse_hook), None, 0) }.map_err(|source| {
            // SAFETY: balancing the keyboard hook installed above.
            let _ = unsafe { UnhookWindowsHookEx(keyboard) };
            SpikeError::Win32 {
                call: "SetWindowsHookExW(WH_MOUSE_LL)",
                source,
            }
        })?;

    // SAFETY: an id-less timer posts WM_TIMER to this thread's queue, which
    // `pump` consumes to re-install the hooks every 60 s.
    let timer = unsafe { SetTimer(None, REINSTALL_TIMER_ID, REINSTALL_INTERVAL_MS, None) };
    if timer == 0 {
        // SAFETY: balancing the hooks installed above.
        unsafe {
            let _ = UnhookWindowsHookEx(keyboard);
            let _ = UnhookWindowsHookEx(mouse);
        }
        return Err(SpikeError::False {
            call: "SetTimer(hook re-install)",
        });
    }

    Ok(Hooks {
        keyboard: Some(keyboard),
        mouse: Some(mouse),
    })
}

/// Message loop for the hook thread. Never returns on its own in normal
/// operation (the process exits first).
fn pump(mut hooks: Hooks) {
    let mut message = MSG::default();
    loop {
        // SAFETY: `message` is a valid out-parameter; None = this thread's queue.
        let result = unsafe { GetMessageW(&mut message, None, 0, 0) };
        if result.0 <= 0 {
            // 0 = WM_QUIT, -1 = error; either way stop pumping.
            break;
        }
        if message.message == WM_TIMER {
            reinstall(&mut hooks);
            continue;
        }
        // SAFETY: `message` was filled in by GetMessageW.
        unsafe {
            let _ = TranslateMessage(&message);
            DispatchMessageW(&message);
        }
    }

    // SAFETY: unhooking hooks that this thread installed.
    unsafe {
        if let Some(keyboard) = hooks.keyboard {
            let _ = UnhookWindowsHookEx(keyboard);
        }
        if let Some(mouse) = hooks.mouse {
            let _ = UnhookWindowsHookEx(mouse);
        }
    }
}

/// Re-install the hooks (T-003: every 60 s, so a dropped hook self-heals).
fn reinstall(hooks: &mut Hooks) {
    let installed = hooks.keyboard.is_some() && hooks.mouse.is_some();
    if installed {
        // SAFETY: both hooks were installed by this thread.
        unsafe {
            if let Some(keyboard) = hooks.keyboard {
                let _ = UnhookWindowsHookEx(keyboard);
            }
            if let Some(mouse) = hooks.mouse {
                let _ = UnhookWindowsHookEx(mouse);
            }
        }
        hooks.keyboard = None;
        hooks.mouse = None;
    }

    if hooks.keyboard.is_none() {
        // SAFETY: same parameters as the first installation.
        hooks.keyboard =
            unsafe { SetWindowsHookExW(WH_KEYBOARD_LL, Some(keyboard_hook), None, 0) }.ok();
    }
    if hooks.mouse.is_none() {
        // SAFETY: same parameters as the first installation.
        hooks.mouse = unsafe { SetWindowsHookExW(WH_MOUSE_LL, Some(mouse_hook), None, 0) }.ok();
    }
    if hooks.keyboard.is_none() || hooks.mouse.is_none() {
        // Not in the callback, so logging here does not violate the no-I/O rule
        // for hook callbacks. The next WM_TIMER retries.
        eprintln!("gpui-window: hook re-install failed; hotkeys degraded, retrying in 60s");
    }
}

/// Map a virtual-key code to the classifier's key space.
fn map_key(vk: u32) -> Key {
    let left_win = u32::from(VK_LWIN.0);
    let right_win = u32::from(VK_RWIN.0);
    if vk == left_win || vk == right_win {
        Key::Win
    } else if vk == u32::from(VK_S.0) {
        Key::S
    } else {
        Key::Other(u16::try_from(vk).unwrap_or(u16::MAX))
    }
}

/// Feed one key event to the classifier and act on the verdict.
///
/// Returns `true` when the OS event must be swallowed.
fn handle_key(context: &mut HookContext, vk: u32, transition: KeyTransition) -> bool {
    // SAFETY: GetTickCount64 is a monotonic millisecond counter with no preconditions.
    let at_ms = unsafe { GetTickCount64() };
    let action = context.classifier.feed(KeyEvent {
        key: map_key(vk),
        transition,
        at_ms,
    });

    match action {
        HookAction::ToggleRing => {
            // Bare Win tap: the real key-up is swallowed, so mask the Start menu
            // and synthesise the key release the OS otherwise never sees.
            interop::inject_unassigned_key();
            if let Ok(key) = u16::try_from(vk) {
                interop::inject_win_keyup(key);
            }
            let _ = context.commands.send(Command::Trigger {
                kind: TriggerKind::WinTap,
                at_ms,
            });
            true
        }
        HookAction::OpenSearch => {
            // Win+S: mask Start while Win is still held; the eventual Win key-up
            // is passed through by the classifier.
            interop::inject_unassigned_key();
            let _ = context.commands.send(Command::Trigger {
                kind: TriggerKind::WinSearch,
                at_ms,
            });
            true
        }
        HookAction::Consume => true,
        // Chords, partial presses and a self-healed lost key-up all pass through.
        HookAction::PassThrough | HookAction::ComboPassThrough | HookAction::StuckWin => false,
    }
}

/// `WH_KEYBOARD_LL` callback. Runs on the hook thread; must never block.
///
/// # Safety
/// Called by the OS with `lparam` pointing to a live `KBDLLHOOKSTRUCT` when
/// `code >= 0`.
unsafe extern "system" fn keyboard_hook(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code < 0 {
        // SAFETY: forwarding unchanged; required by the hook contract.
        return unsafe { CallNextHookEx(None, code, wparam, lparam) };
    }
    // SAFETY: see the function contract; code >= 0 means the struct is valid.
    let info = unsafe { &*(lparam.0 as *const KBDLLHOOKSTRUCT) };
    if info.flags.contains(LLKHF_INJECTED) {
        // Our own Start-menu mask / Win release must not re-enter the classifier.
        // SAFETY: forwarding unchanged.
        return unsafe { CallNextHookEx(None, code, wparam, lparam) };
    }
    let Ok(message) = u32::try_from(wparam.0) else {
        // SAFETY: forwarding unchanged.
        return unsafe { CallNextHookEx(None, code, wparam, lparam) };
    };
    let transition = match message {
        WM_KEYDOWN | WM_SYSKEYDOWN => KeyTransition::Down,
        WM_KEYUP | WM_SYSKEYUP => KeyTransition::Up,
        _ => {
            // SAFETY: forwarding unchanged.
            return unsafe { CallNextHookEx(None, code, wparam, lparam) };
        }
    };

    let swallow =
        with_context(|context| handle_key(context, info.vkCode, transition)).unwrap_or(false);
    if swallow {
        LRESULT(1)
    } else {
        // SAFETY: forwarding unchanged.
        unsafe { CallNextHookEx(None, code, wparam, lparam) }
    }
}

/// `LLMHF_INJECTED` flag of `MSLLHOOKSTRUCT::flags`.
const LLMHF_INJECTED: u32 = 0x01;

/// `WH_MOUSE_LL` callback: close the launcher when the user clicks outside it.
///
/// The click is never swallowed: "outside passes through" (T-004/U-010).
///
/// # Safety
/// Called by the OS with `lparam` pointing to a live `MSLLHOOKSTRUCT` when
/// `code >= 0`.
unsafe extern "system" fn mouse_hook(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code < 0 {
        // SAFETY: forwarding unchanged.
        return unsafe { CallNextHookEx(None, code, wparam, lparam) };
    }
    let Ok(message) = u32::try_from(wparam.0) else {
        // SAFETY: forwarding unchanged.
        return unsafe { CallNextHookEx(None, code, wparam, lparam) };
    };
    if !matches!(message, WM_LBUTTONDOWN | WM_RBUTTONDOWN | WM_MBUTTONDOWN) {
        // SAFETY: forwarding unchanged.
        return unsafe { CallNextHookEx(None, code, wparam, lparam) };
    }
    // SAFETY: see the function contract; code >= 0 means the struct is valid.
    let info = unsafe { &*(lparam.0 as *const MSLLHOOKSTRUCT) };
    if info.flags & LLMHF_INJECTED != 0 {
        // SAFETY: forwarding unchanged.
        return unsafe { CallNextHookEx(None, code, wparam, lparam) };
    }

    let outside = with_context(|context| {
        context.state.is_visible()
            && !context.state.contains(info.pt.x, info.pt.y)
            && context.state.claim_outside_click()
    })
    .unwrap_or(false);
    if outside {
        with_context(|context| {
            let _ = context.commands.send(Command::Close {
                restore_focus: true,
                reason: "outside click",
            });
        });
    }

    // SAFETY: forwarding unchanged: outside clicks must also reach the window
    // the user actually clicked.
    unsafe { CallNextHookEx(None, code, wparam, lparam) }
}

/// Timer id used by the periodic hook re-install.
const REINSTALL_TIMER_ID: usize = 1;

/// `WM_TIMER` period for the hook re-install (T-003: 60 s).
const REINSTALL_INTERVAL_MS: u32 = 60_000;
