//! Windows implementation of the A-007 minimal GPUI launcher window.
//!
//! One GPUI window is created hidden at startup and kept alive for the whole
//! process life, so GPUI's message-based executor always has a window to deliver
//! wake-ups to. Each trigger repositions it under the cursor (cursor monitor,
//! per-monitor DPI, work-area clamp) and verifies keyboard focus before
//! revealing it. Closing hides the launcher and returns focus when appropriate.
//!
//! Everything here is **implemented, pending real-Windows verification**
//! (A-004: this box is Linux; the exe is cross-compiled, not executed).

pub mod command;
pub mod error;
pub mod hook;
pub mod interop;
pub mod state;
pub mod tray;
mod view;

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

use gpui::{
    point, px, size, App, AppContext, Application, AsyncApp, Bounds, WindowBackgroundAppearance,
    WindowBounds, WindowHandle, WindowKind, WindowOptions,
};
use windows::Win32::Foundation::HWND;

use command::{Command, TriggerKind};
use error::{SpikeError, SpikeResult};
use state::SharedWindowState;
use tray::TrayControl;
use view::RingView;

use crate::layout::{self, RING_DIAMETER_LOGICAL};

/// Run the spike until the user quits (tray "Quit").
pub fn run() -> SpikeResult<()> {
    let outcome = Rc::new(RefCell::new(None::<SpikeError>));
    let outcome_slot = Rc::clone(&outcome);
    Application::new().run(move |cx: &mut App| {
        if let Err(err) = start(cx) {
            *outcome_slot.borrow_mut() = Some(err);
            cx.quit();
        }
    });

    let init_error = outcome.borrow_mut().take();
    match init_error {
        Some(err) => Err(err),
        None => Ok(()),
    }
}

/// Build the window, start the hook + tray threads, and spawn the controller.
fn start(cx: &mut App) -> SpikeResult<()> {
    let (command_tx, command_rx) = flume::unbounded::<Command>();
    let shared = Arc::new(SharedWindowState::new());

    let (window, hwnd) = create_window(cx, command_tx.clone())?;

    // The tray is the always-available fallback (AGENTS.md §3); a failure is
    // degraded but not fatal for the spike.
    let tray = match tray::spawn(command_tx.clone()) {
        Ok(tray) => Some(tray),
        Err(err) => {
            eprintln!("gpui-window: tray unavailable: {err}");
            None
        }
    };

    // The keyboard hook is a degradable accelerator (bare Win / Win+S).
    if let Err(err) = hook::spawn(Arc::clone(&shared), command_tx.clone()) {
        eprintln!("gpui-window: keyboard hook unavailable: {err}");
        if let Some(tray) = &tray {
            let _ = tray.send(TrayControl::Toast {
                title: "Win-key trigger unavailable".to_owned(),
                body: "Use Alt+Space or the tray icon to show the launcher.".to_owned(),
            });
        }
    }

    let launcher = Launcher {
        window,
        hwnd,
        shared,
        previous_foreground: None,
        tray,
        visible: false,
    };

    cx.spawn(async move |cx: &mut AsyncApp| {
        run_controller(cx, launcher, command_rx).await;
    })
    .detach();

    Ok(())
}

/// Create the hidden launcher window on the cursor's monitor.
fn create_window(
    cx: &mut App,
    commands: flume::Sender<Command>,
) -> SpikeResult<(WindowHandle<RingView>, HWND)> {
    let (cursor_x, cursor_y) = interop::cursor_position()?;
    let monitor = interop::monitor_from_point(cursor_x, cursor_y);
    let scale = interop::monitor_scale_factor(monitor)?;
    let work = interop::monitor_work_area(monitor)?;
    let display_index = interop::display_index_for_monitor(monitor)?;
    let display_id = cx
        .displays()
        .get(display_index)
        .ok_or(SpikeError::NoDisplay)?
        .id();

    let physical = layout::physical_ring_size(RING_DIAMETER_LOGICAL, scale);
    let rect = layout::place_at_cursor(cursor_x, cursor_y, physical, &work);
    let logical = layout::to_logical(&rect, scale);
    let bounds = Bounds::new(
        point(px(logical.x), px(logical.y)),
        size(px(logical.width), px(logical.height)),
    );

    let options = WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(bounds)),
        titlebar: None,
        // Focus is acquired manually when the window is shown (criterion 4).
        focus: false,
        // Never flash up at startup: only a hotkey/tray trigger shows it.
        show: false,
        // `PopUp` maps to a borderless overlapped window with WS_EX_TOOLWINDOW
        // (no WS_POPUP, so the Zed #14063 crash mode is avoided).
        kind: WindowKind::PopUp,
        is_movable: false,
        is_resizable: false,
        is_minimizable: false,
        display_id: Some(display_id),
        window_background: WindowBackgroundAppearance::Transparent,
        app_id: None,
        window_min_size: None,
        window_decorations: None,
        tabbing_identifier: None,
    };

    let window = cx
        .open_window(options, move |_window, cx| {
            cx.new(|cx| RingView::new(cx, commands))
        })
        .map_err(|err| SpikeError::Gpui(err.to_string()))?;

    let hwnd = window
        .update(cx, |_view, window, _cx| interop::window_hwnd(window))
        .map_err(|err| SpikeError::Gpui(err.to_string()))??;

    interop::apply_launcher_styles(hwnd)?;
    window
        .update(cx, |view, window, _cx| {
            window.set_background_appearance(WindowBackgroundAppearance::Transparent);
            window.focus(view.focus_handle());
            window.refresh();
        })
        .map_err(|err| SpikeError::Gpui(err.to_string()))?;

    Ok((window, hwnd))
}

/// The launcher window plus the state needed to show/close it on triggers.
struct Launcher {
    window: WindowHandle<RingView>,
    hwnd: HWND,
    shared: Arc<SharedWindowState>,
    previous_foreground: Option<HWND>,
    tray: Option<flume::Sender<TrayControl>>,
    visible: bool,
}

impl Launcher {
    /// Reposition under the cursor and reveal after acquiring focus.
    ///
    /// `Ok(false)` means focus failed. The window stays visually hidden and a
    /// toast reports the failed activation.
    fn open(&mut self, cx: &mut AsyncApp, trigger_at_ms: u64) -> SpikeResult<bool> {
        let (cursor_x, cursor_y) = interop::cursor_position()?;
        let monitor = interop::monitor_from_point(cursor_x, cursor_y);
        let scale = interop::monitor_scale_factor(monitor)?;
        let work = interop::monitor_work_area(monitor)?;
        let physical = layout::physical_ring_size(RING_DIAMETER_LOGICAL, scale);
        let rect = layout::place_at_cursor(cursor_x, cursor_y, physical, &work);

        self.previous_foreground = interop::foreground_window();
        if let Err(err) = interop::stage_launcher_window(self.hwnd, &rect) {
            self.hide(false);
            return Err(err);
        }

        match interop::focus_launcher(self.hwnd) {
            Ok(true) => {
                let focused = self.window.update(cx, |view, window, _cx| {
                    window.focus(view.focus_handle());
                    window.refresh();
                });
                if let Err(err) = focused {
                    self.hide(true);
                    return Err(SpikeError::Gpui(err.to_string()));
                }
                if let Err(err) = interop::reveal_launcher_window(self.hwnd) {
                    self.hide(true);
                    return Err(err);
                }
                // Trust the real window rectangle rather than the requested one:
                // DWM may adjust the invisible frame. The hook and the state must
                // see the same rectangle the OS actually gave us.
                let actual = interop::window_physical_rect(self.hwnd).unwrap_or_else(|err| {
                    eprintln!("gpui-window: GetWindowRect failed: {err}");
                    rect
                });
                self.shared.set_rect(&actual);
                self.shared.set_visible(true);
                self.visible = true;
                // Criterion 6 groundwork: hotkey-to-visible latency in ms.
                eprintln!(
                    "gpui-window: hotkey-to-visible {} ms",
                    interop::now_ms().saturating_sub(trigger_at_ms)
                );
                Ok(true)
            }
            Ok(false) => {
                self.hide(true);
                self.notify(
                    "Launcher focus not acquired",
                    "The launcher was not shown. Try again, or use the tray icon.",
                );
                Ok(false)
            }
            Err(err) => {
                self.hide(true);
                Err(err)
            }
        }
    }

    /// Hide and restore focus only if the launcher still has it.
    fn hide(&mut self, restore_focus: bool) {
        // Hiding can change the foreground window. Check before calling Win32.
        let restore_focus = restore_focus && interop::foreground_window() == Some(self.hwnd);
        interop::hide_launcher_window(self.hwnd);
        self.shared.set_visible(false);
        self.visible = false;
        let previous = self.previous_foreground.take();
        if restore_focus {
            interop::restore_foreground(previous);
        }
    }

    /// Close the launcher and restore the previous foreground window.
    fn close(&mut self, restore_focus: bool, reason: &'static str) {
        if !self.visible {
            return;
        }
        eprintln!("gpui-window: closing launcher ({reason})");
        self.hide(restore_focus);
    }

    /// Show a visible degradation message through the tray balloon.
    fn notify(&self, title: &str, body: &str) {
        if let Some(tray) = &self.tray {
            let _ = tray.send(TrayControl::Toast {
                title: title.to_owned(),
                body: body.to_owned(),
            });
        } else {
            eprintln!("gpui-window: {title}: {body}");
        }
    }

    /// Stop the tray thread and quit GPUI.
    fn quit(&mut self, cx: &mut AsyncApp) {
        if let Some(tray) = &self.tray {
            let _ = tray.send(TrayControl::Shutdown);
        }
        let _ = cx.update(|cx| cx.quit());
    }
}

/// Command loop: one trigger/toggle per command. Runs on the GPUI thread.
async fn run_controller(
    cx: &mut AsyncApp,
    mut launcher: Launcher,
    commands: flume::Receiver<Command>,
) {
    let mut last_mask_notice: Option<u64> = None;
    while let Ok(command) = commands.recv_async().await {
        match command {
            Command::Trigger { kind, at_ms } => {
                if launcher.visible {
                    // A second trigger toggles the launcher closed, like bare Win.
                    let reason = match kind {
                        TriggerKind::WinTap => "win-tap toggle",
                        TriggerKind::WinSearch | TriggerKind::AltSpace | TriggerKind::Tray => {
                            "trigger toggle"
                        }
                    };
                    launcher.close(true, reason);
                    continue;
                }
                match launcher.open(cx, at_ms) {
                    Ok(true) | Ok(false) => {}
                    Err(err) => {
                        eprintln!("gpui-window: could not open launcher: {err}");
                        launcher.notify("Launcher failed to open", &err.to_string());
                    }
                }
            }
            Command::StartMaskFailed { kind, sent, expected } => {
                eprintln!("gpui-window: {kind:?} passed through after SendInput accepted {sent}/{expected} events");
                let now = interop::now_ms();
                if last_mask_notice.is_none_or(|last| now.saturating_sub(last) >= 60_000) {
                    last_mask_notice = Some(now);
                    launcher.notify(
                        "Win-key trigger unavailable",
                        "The key passed through. Use Alt+Space or the tray icon to show the launcher.",
                    );
                }
            }
            Command::HookRefreshFailed => launcher.notify(
                "Could not refresh the input hooks",
                "Orbit Hub will retry in 60 seconds. Alt+Space and the tray icon are still available.",
            ),
            Command::Close {
                restore_focus,
                reason,
            } => launcher.close(restore_focus, reason),
            Command::Quit => {
                launcher.quit(cx);
                break;
            }
        }
    }
}
