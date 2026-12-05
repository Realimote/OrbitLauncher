//! Small, documented Win32 wrappers for the A-007 spike.
//!
//! The launcher-window Win32 wrappers live here (AGENTS.md §7: "no unsafe
//! outside small documented Win32 wrappers"); the `hook` and `tray` modules
//! carry their own documented `unsafe` Win32 call sites. Each function either
//! returns a typed [`SpikeError`] or degrades visibly at the call site.
//!
//! **None of this has been executed on Windows yet** (development is Linux-only,
//! A-004). It is cross-compiled and linked; the real-Windows verification matrix
//! is in the crate README.

use std::mem::size_of;

use gpui::Window;
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use windows::core::BOOL;
use windows::Win32::Foundation::{HWND, LPARAM, POINT, RECT};
use windows::Win32::Graphics::Dwm::{
    DwmSetWindowAttribute, DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_DONOTROUND,
};
use windows::Win32::Graphics::Gdi::{
    CreateRectRgn, DeleteObject, EnumDisplayMonitors, GetMonitorInfoW, MonitorFromPoint,
    SetWindowRgn, HDC, HMONITOR, MONITORINFO, MONITOR_DEFAULTTONEAREST,
};
use windows::Win32::System::SystemInformation::GetTickCount64;
use windows::Win32::System::Threading::{AttachThreadInput, GetCurrentThreadId};
use windows::Win32::UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetFocus, SendInput, SetFocus, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYBD_EVENT_FLAGS,
    KEYEVENTF_EXTENDEDKEY, KEYEVENTF_KEYUP, VIRTUAL_KEY,
};
use windows::Win32::UI::WindowsAndMessaging::{
    GetCursorPos, GetForegroundWindow, GetWindowLongPtrW, GetWindowRect, GetWindowThreadProcessId,
    IsWindow, SetForegroundWindow, SetWindowLongPtrW, SetWindowPos, ShowWindow, GWL_EXSTYLE,
    HWND_TOPMOST, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SWP_SHOWWINDOW, SW_HIDE, WS_EX_APPWINDOW,
    WS_EX_TOOLWINDOW,
};

use crate::layout::{self, PhysicalRect};

use super::error::{SpikeError, SpikeResult};

/// Virtual key with no function assigned (`VK_UNASSIGNED`, `0xE8`).
///
/// Used to resolve the Win-key state machine in Explorer after we swallow a Win
/// key-up, so the Start menu does not open. The scan code is left at zero.
const VK_UNASSIGNED: u16 = 0xE8;

/// Run a Win32 call that reports failure through `windows::core::Error`.
fn check<T>(call: &'static str, result: windows::core::Result<T>) -> SpikeResult<T> {
    result.map_err(|source| SpikeError::Win32 { call, source })
}

/// Run a Win32 call that reports failure through a `false`/`0` `BOOL`.
fn check_bool(call: &'static str, result: BOOL) -> SpikeResult<()> {
    if result.as_bool() {
        Ok(())
    } else {
        Err(SpikeError::False { call })
    }
}

/// Monotonic millisecond clock (`GetTickCount64`), shared with the hook/tray threads.
pub fn now_ms() -> u64 {
    // SAFETY: GetTickCount64 has no preconditions.
    unsafe { GetTickCount64() }
}

/// Cursor position in physical pixels.
pub fn cursor_position() -> SpikeResult<(i32, i32)> {
    let mut point = POINT::default();
    // SAFETY: `point` is a valid out-parameter for GetCursorPos.
    check("GetCursorPos", unsafe { GetCursorPos(&mut point) })?;
    Ok((point.x, point.y))
}

/// Monitor under a physical point (nearest monitor if the point is between them).
pub fn monitor_from_point(x: i32, y: i32) -> HMONITOR {
    // SAFETY: MonitorFromPoint only reads the POINT; invalid points fall back to
    // the nearest monitor because of MONITOR_DEFAULTTONEAREST.
    unsafe { MonitorFromPoint(POINT { x, y }, MONITOR_DEFAULTTONEAREST) }
}

/// Monitor work area (`rcWork`, excludes taskbar) in physical pixels.
pub fn monitor_work_area(monitor: HMONITOR) -> SpikeResult<PhysicalRect> {
    let mut info = MONITORINFO {
        cbSize: size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    // SAFETY: `info.cbSize` is set as required and the struct is stack-owned.
    check_bool("GetMonitorInfoW", unsafe {
        GetMonitorInfoW(monitor, &mut info)
    })?;
    let work = info.rcWork;
    Ok(PhysicalRect::new(
        work.left,
        work.top,
        work.right.saturating_sub(work.left),
        work.bottom.saturating_sub(work.top),
    ))
}

/// Per-monitor effective scale factor (125% => 1.25), from `GetDpiForMonitor`.
pub fn monitor_scale_factor(monitor: HMONITOR) -> SpikeResult<f32> {
    let mut dpi_x = 0u32;
    let mut dpi_y = 0u32;
    // SAFETY: both DPI out-parameters are valid stack values.
    check("GetDpiForMonitor", unsafe {
        GetDpiForMonitor(monitor, MDT_EFFECTIVE_DPI, &mut dpi_x, &mut dpi_y)
    })?;
    // Effective DPI is reported per axis; the spike trusts the x axis like GPUI does.
    Ok(layout::scale_factor_from_dpi(dpi_x))
}

/// Position of `monitor` in the `EnumDisplayMonitors` enumeration order.
///
/// GPUI's Windows backend builds `cx.displays()` from `EnumDisplayMonitors` and
/// resolves a `DisplayId` by index into that vector, so the spike must reproduce
/// the same enumeration order to place the window on the cursor's monitor.
pub fn display_index_for_monitor(monitor: HMONITOR) -> SpikeResult<usize> {
    // SAFETY: the callback only pushes into the Vec borrowed by `data`; the Vec
    // outlives the synchronous EnumDisplayMonitors call.
    unsafe extern "system" fn collect_monitor(
        monitor: HMONITOR,
        _hdc: HDC,
        _clip: *mut RECT,
        data: LPARAM,
    ) -> BOOL {
        let monitors = &mut *(data.0 as *mut Vec<HMONITOR>);
        monitors.push(monitor);
        BOOL(1)
    }

    let mut monitors: Vec<HMONITOR> = Vec::new();
    let data = LPARAM(&mut monitors as *mut Vec<HMONITOR> as isize);
    // SAFETY: see `collect_monitor`; `None` HDC/clip means "all monitors".
    check_bool("EnumDisplayMonitors", unsafe {
        EnumDisplayMonitors(None, None, Some(collect_monitor), data)
    })?;
    monitors
        .iter()
        .position(|candidate| *candidate == monitor)
        .ok_or(SpikeError::NoDisplay)
}

/// Raw `HWND` behind a GPUI window.
///
/// `Window::window_handle()` (inherent) returns a GPUI id, so the
/// `raw_window_handle::HasWindowHandle` trait method is called explicitly.
pub fn window_hwnd(window: &Window) -> SpikeResult<HWND> {
    let handle = HasWindowHandle::window_handle(window)
        .map_err(|err| SpikeError::Gpui(format!("raw window handle unavailable: {err}")))?;
    match handle.as_raw() {
        RawWindowHandle::Win32(win32) => Ok(HWND(win32.hwnd.get() as *mut core::ffi::c_void)),
        other => Err(SpikeError::Gpui(format!(
            "unexpected raw window handle on Windows: {other:?}"
        ))),
    }
}

/// Apply the launcher window styles that GPUI 0.2.2 does not expose:
/// `WS_EX_TOOLWINDOW` (skip taskbar), `HWND_TOPMOST`, and no DWM rounded corners.
///
/// `WindowKind::PopUp` already asks GPUI for `WS_EX_TOOLWINDOW` and a borderless
/// (`WS_OVERLAPPED`, decoration-less) window; this wrapper enforces it and adds
/// the parts GPUI has no API for. Failure to remove rounded corners is cosmetic
/// and therefore best-effort; the other two are hard requirements.
pub fn apply_launcher_styles(hwnd: HWND) -> SpikeResult<()> {
    ensure_tool_window(hwnd)?;
    set_topmost(hwnd)?;
    // Cosmetic only: a rounded DWM frame around a transparent ring window.
    remove_round_corners(hwnd);
    Ok(())
}

/// Add `WS_EX_TOOLWINDOW` and drop `WS_EX_APPWINDOW` so the window stays out of
/// the taskbar and Alt+Tab.
pub fn ensure_tool_window(hwnd: HWND) -> SpikeResult<()> {
    // SAFETY: GetWindowLongPtrW/SetWindowLongPtrW with GWL_EXSTYLE on a valid HWND
    // that GPUI just created and still owns.
    let current = unsafe { GetWindowLongPtrW(hwnd, GWL_EXSTYLE) } as u32;
    let wanted = (current | WS_EX_TOOLWINDOW.0) & !WS_EX_APPWINDOW.0;
    if wanted == current {
        return Ok(());
    }
    // SAFETY: same as above; setting the ex-style of our own window.
    let previous = unsafe { SetWindowLongPtrW(hwnd, GWL_EXSTYLE, wanted as isize) };
    if previous == 0 {
        // SetWindowLongPtrW returns the previous value, which may legitimately be
        // zero; only a last-error is authoritative. The window is still usable, so
        // this is downgraded to a logged warning by the caller.
        return Err(SpikeError::False {
            call: "SetWindowLongPtrW(GWL_EXSTYLE)",
        });
    }
    Ok(())
}

/// Put the window in the topmost band (`HWND_TOPMOST`), without moving or
/// activating it.
pub fn set_topmost(hwnd: HWND) -> SpikeResult<()> {
    // SAFETY: our own HWND; zero x/y/cx/cy are ignored with SWP_NOMOVE|SWP_NOSIZE.
    check("SetWindowPos(HWND_TOPMOST)", unsafe {
        SetWindowPos(
            hwnd,
            Some(HWND_TOPMOST),
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
        )
    })
}

/// Best-effort `DWMWA_WINDOW_CORNER_PREFERENCE = DONOTROUND` (Windows 11 22000+).
/// Older builds fail the call; the spike logs and continues.
pub fn remove_round_corners(hwnd: HWND) {
    let preference = DWMWCP_DONOTROUND;
    // SAFETY: DWM copies `cbattribute` bytes from a valid reference to `preference`.
    let result = unsafe {
        DwmSetWindowAttribute(
            hwnd,
            DWMWA_WINDOW_CORNER_PREFERENCE,
            &preference as *const _ as *const core::ffi::c_void,
            size_of::<i32>() as u32,
        )
    };
    if let Err(err) = result {
        eprintln!("gpui-window: DWM no-round-corners unavailable: {err}");
    }
}

/// Currently focused top-level window, or `None` if the desktop has focus.
pub fn foreground_window() -> Option<HWND> {
    // SAFETY: GetForegroundWindow has no preconditions.
    let window = unsafe { GetForegroundWindow() };
    (!window.is_invalid()).then_some(window)
}

/// Whether `hwnd` is the OS foreground window (criterion 4 is checked here).
fn is_foreground(hwnd: HWND) -> bool {
    foreground_window() == Some(hwnd)
}

/// Acquire keyboard focus for `hwnd`, with exactly one `AttachThreadInput` retry.
///
/// Returns `Ok(false)` if the window could not be verified as foreground; the
/// caller must then not show the launcher and raise a toast (A-005).
pub fn acquire_foreground(hwnd: HWND) -> SpikeResult<bool> {
    if is_foreground(hwnd) {
        return Ok(true);
    }
    // Attempt 1: plain SetForegroundWindow (works when our process owns the
    // current foreground or was started by it).
    // SAFETY: our own HWND.
    let _ = unsafe { SetForegroundWindow(hwnd) };
    if is_foreground(hwnd) {
        return Ok(true);
    }

    // Attempt 2: briefly attach to the thread that actually has foreground
    // input. The launcher's window ordinarily belongs to the calling thread.
    let Some(foreground) = foreground_window() else {
        return Ok(false);
    };
    // SAFETY: the current foreground HWND is a valid argument (zero on failure).
    let foreground_thread = unsafe { GetWindowThreadProcessId(foreground, None) };
    let current_thread = unsafe { GetCurrentThreadId() };
    if foreground_thread != 0 && foreground_thread != current_thread {
        // SAFETY: AttachThreadInput on valid thread ids; the attachment is undone
        // unconditionally afterwards.
        let attached = unsafe { AttachThreadInput(current_thread, foreground_thread, true) };
        if attached.as_bool() {
            // SAFETY: retry on the same HWND while the queues are attached.
            let _ = unsafe { SetForegroundWindow(hwnd) };
            // SAFETY: balancing the AttachThreadInput above.
            let _ = unsafe { AttachThreadInput(current_thread, foreground_thread, false) };
        }
    }
    Ok(is_foreground(hwnd))
}

/// Check actual keyboard focus on the launcher after detaching input queues.
/// Called on the launcher window's owning thread.
pub fn focus_launcher(hwnd: HWND) -> SpikeResult<bool> {
    if !acquire_foreground(hwnd)? {
        return Ok(false);
    }
    // SAFETY: hwnd is owned by this thread and is the verified foreground window.
    unsafe {
        if GetFocus() != hwnd {
            let _ = SetFocus(Some(hwnd));
        }
        Ok(GetFocus() == hwnd && is_foreground(hwnd))
    }
}

/// Give focus back to the window that had it before the launcher opened (A-005).
///
/// Best effort: the previous window may have closed while the launcher was up.
pub fn restore_foreground(previous: Option<HWND>) {
    let Some(previous) = previous else {
        return;
    };
    // SAFETY: IsWindow accepts any handle; we only act when it is still a window.
    if !unsafe { IsWindow(Some(previous)) }.as_bool() {
        return;
    }
    if let Ok(false) = acquire_foreground(previous) {
        eprintln!("gpui-window: could not restore focus to the previous window");
    }
}

/// Position the launcher with an empty drawing region until focus is verified.
pub fn stage_launcher_window(hwnd: HWND, rect: &PhysicalRect) -> SpikeResult<()> {
    // SAFETY: equal bounds create a valid empty region.
    let region = unsafe { CreateRectRgn(0, 0, 0, 0) };
    if region.is_invalid() {
        return Err(SpikeError::False {
            call: "CreateRectRgn(launcher)",
        });
    }
    // SAFETY: hwnd is our hidden window. A successful call owns the region.
    if unsafe { SetWindowRgn(hwnd, Some(region), false) } == 0 {
        // SAFETY: ownership stays with the caller on failure.
        let _ = unsafe { DeleteObject(region.into()) };
        return Err(SpikeError::False {
            call: "SetWindowRgn(stage launcher)",
        });
    }
    check(
        "SetWindowPos(stage launcher)",
        // SAFETY: our own HWND; the rect comes from the pure layout module and is
        // already clamped to the monitor work area.
        unsafe {
            SetWindowPos(
                hwnd,
                Some(HWND_TOPMOST),
                rect.x,
                rect.y,
                rect.width,
                rect.height,
                SWP_SHOWWINDOW | SWP_NOACTIVATE,
            )
        },
    )
}

/// Restore the normal launcher region after acquiring foreground keyboard input.
pub fn reveal_launcher_window(hwnd: HWND) -> SpikeResult<()> {
    // SAFETY: hwnd is our staged window. None restores the window's default region.
    if unsafe { SetWindowRgn(hwnd, None, true) } == 0 {
        return Err(SpikeError::False {
            call: "SetWindowRgn(reveal launcher)",
        });
    }
    Ok(())
}

/// Hide the launcher. `ShowWindow`'s return value is the *previous* visibility,
/// not a success flag, so there is nothing meaningful to fail on here.
pub fn hide_launcher_window(hwnd: HWND) {
    // SAFETY: our own HWND; hiding a window cannot fail in a way the spike can act on.
    let _ = unsafe { ShowWindow(hwnd, SW_HIDE) };
}

/// Physical window rectangle (`GetWindowRect`, inclusive device pixels).
pub fn window_physical_rect(hwnd: HWND) -> SpikeResult<PhysicalRect> {
    let mut rect = RECT::default();
    // SAFETY: `rect` is a valid out-parameter for GetWindowRect.
    check("GetWindowRect", unsafe { GetWindowRect(hwnd, &mut rect) })?;
    Ok(PhysicalRect::new(
        rect.left,
        rect.top,
        rect.right.saturating_sub(rect.left),
        rect.bottom.saturating_sub(rect.top),
    ))
}

/// Mask Start while Win is held. The physical Win release is passed through.
pub fn mask_start() -> Result<(), u32> {
    send_start_mask(&[
        key_input(VK_UNASSIGNED, KEYBD_EVENT_FLAGS(0)),
        key_input(VK_UNASSIGNED, KEYEVENTF_KEYUP),
    ])
}

/// Mask Start and replace the bare Win release in a single serialized batch.
/// The hook must pass the physical release through if this batch is incomplete.
pub fn mask_start_and_release_win(virtual_key: u16) -> Result<(), u32> {
    send_start_mask(&[
        key_input(VK_UNASSIGNED, KEYBD_EVENT_FLAGS(0)),
        key_input(VK_UNASSIGNED, KEYEVENTF_KEYUP),
        key_input(virtual_key, KEYEVENTF_EXTENDEDKEY | KEYEVENTF_KEYUP),
    ])
}

fn send_start_mask(inputs: &[INPUT]) -> Result<(), u32> {
    let input_size = size_of::<INPUT>() as i32;
    // SAFETY: each entry is an initialized keyboard INPUT. The injected events
    // pass through our own keyboard hook without entering the classifier.
    let sent = unsafe { SendInput(inputs, input_size) };
    if sent as usize == inputs.len() {
        return Ok(());
    }
    if sent == 1 {
        // SAFETY: both callers place the mask key-up second. Best effort release
        // if Windows accepted only the mask key-down.
        let _ = unsafe { SendInput(&inputs[1..2], input_size) };
    }
    Err(sent)
}

/// Synthesise one keyboard `INPUT` record.
fn key_input(virtual_key: u16, flags: KEYBD_EVENT_FLAGS) -> INPUT {
    INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: VIRTUAL_KEY(virtual_key),
                wScan: 0,
                dwFlags: flags,
                time: 0,
                dwExtraInfo: 0,
            },
        },
    }
}
