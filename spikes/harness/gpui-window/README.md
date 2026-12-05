# gpui-window — Phase 1b-0 stack-decision spike (A-007, GPUI candidate)

**Status: pending-spike.** This is a *candidate* evaluation, not the adopted stack.
`DECISIONS.md` **A-001 stays locked to Tauri** until this spike passes its criteria
and the maintainer explicitly declares it (Q-009). Do not treat GPUI as adopted.

## Purpose

Answer one question with the smallest possible code: **can a single Rust binary
built on GPUI deliver the Orbit Hub launcher window semantics on Windows 11 24H2?**
If yes, GPUI replaces the A-001 frontend layer (Tauri/React/TS/Vite/Tailwind/Motion/
Zustand/`tauri-specta`) with one Rust binary and no WebView2. The Win32 backend logic
and the `spikes/core/*` pure-logic crates (217 hermetic tests) are stack-independent
and unchanged.

This harness is throwaway spike code (Phase 1), not the app scaffold.

## Design constraints

- `gpui` and the `windows` crate are **`[target.'cfg(windows)'.dependencies]`** so the
  Linux workspace (`cargo test --workspace`) stays green — on Linux this crate is a
  trivial stub; GPUI is only pulled when the target is Windows.
- `src/main.rs`: `#[cfg(windows)]` real path; `#[cfg(not(windows))]` prints
  "run on Windows 11 24H2".
- All Win32 interop (transparency, click-through, focus, tray, hotkey) lives behind
  safe wrappers; reuse `spikes/core/platform-logic` for hook classification /
  session-lock / command-line logic rather than re-implementing it.
- No telemetry, no network, no v0.2 scope, no app scaffold.

## Build (development is Linux-only — A-004)

Two interchangeable paths produce the same Windows exe:

```bash
# Path A — cross-compile from Linux (cargo-xwin)
rustup target add x86_64-pc-windows-msvc      # one-time
cargo install cargo-xwin --locked             # one-time
cd spikes/harness/gpui-window
cargo xwin build --release --target x86_64-pc-windows-msvc

# Path B — CI native build (.github/workflows/windows-build.yml, windows-latest)
# cargo build -p gpui-window --release --target x86_64-pc-windows-msvc
```

> In this sandbox the toolchain lives under the gitignored `.xwin/`
> (`RUSTUP_HOME=.xwin/rustup`, `CARGO_HOME=.xwin/cargo`, `XDG_CACHE_HOME=.xwin/cache`);
> network-heavy steps run faster in the foreground than in a background job.
> On a normal dev machine the default `~/.rustup` / `~/.cargo` are writable and no
> override is needed.

Copy the resulting `gpui-window.exe` to Windows 11 24H2 and run the checklist below.
**A Linux/VM build is never Windows behavior verification.**

## Pass criteria (DECISIONS A-007 — observable, on real Windows 11 24H2)

1. **Build** — cross-compile (Linux) or CI produces a runnable exe.
2. **Window** — transparent + borderless + ring-sized + always-on-top + skip-taskbar;
   appears at the cursor on the cursor's monitor; per-monitor DPI; work-area clamp.
3. **Click** — inside the transparent window area swallows the click and closes;
   outside clicks pass through and close.
4. **Focus** — 100/100 focus acquisition after the hotkey; one `AttachThreadInput`
   retry; on failure do not show + toast; return focus on close.
5. **Trigger / tray** — bare Win / Win+S via `platform-logic`; tray + "Show launcher";
   Alt+Space fallback.
6. **Perf** — measure idle memory + hotkey-to-visible per `docs/TESTING.md` §6;
   re-baseline Q-005 (no WebView2 child processes).

**Failure shape:** A-001 Tauri stays; or evaluate iced / egui / raw Win32+Skia in the
same spike. The maintainer declares pass/fail per Q-009 and records it in
`DECISIONS.md` A-007 + a dated log page (`spikes/logs/`, see `LOG-TEMPLATE.md`).

## If it passes

GPUI becomes the window/UI layer; lift `spikes/core/*` into the backend; the
`tauri-window` harness is superseded by this one. A-001 is marked superseded with a
dated entry; A-002/Q-003/Q-004/Q-005 are amended in the same change.

## Implementation notes / assumptions (2026-11-22)

**Honesty first: nothing below was executed on Windows.** Development is
Linux-only (A-004); this spike was *cross-compiled and linked*, and every
Windows-only behavior is **implemented, pending real-Windows verification**.
The maintainer fills `spikes/logs/<date>-gpui-window.md` from `LOG-TEMPLATE.md`
with the real 24H2 results before A-007 can be declared pass/fail.

### What exists (throwaway spike code)

| File | Contents |
| --- | --- |
| `src/main.rs` | Windows entry → `win::run()`; Linux stub prints the A-007 message. |
| `src/layout.rs` | Pure ring geometry: 480×480 logical ring, six capsule centres (12 o'clock, clockwise), per-monitor DPI scaling, cursor-centred placement, work-area clamp. 10 Linux unit tests. |
| `src/win/interop.rs` | Launcher-window Win32 wrappers (the `hook`/`tray` modules carry their own documented `unsafe` sites): cursor/monitor/work-area/DPI queries, `EnumDisplayMonitors` order → GPUI display index, `HWND` from `raw-window-handle`, `WS_EX_TOOLWINDOW` + `HWND_TOPMOST` + DWM no-round-corners, `SetForegroundWindow` + one `AttachThreadInput` retry, focus restore, show/hide, Start-menu mask key injection, hotkey-to-visible clock. |
| `src/win/hook.rs` | Dedicated `WH_KEYBOARD_LL` + `WH_MOUSE_LL` thread. Classifies input, masks Start, and queues launcher commands. Replaces each hook every 60 s after its replacement is installed. Outside mouse-down closes and passes through. |
| `src/win/tray.rs` | Hidden top-level window, `Shell_NotifyIconW`, tray menu, `Alt+Space`, and balloon toasts. Re-adds the icon on `TaskbarCreated` and retries while Explorer is unavailable. |
| `src/win/view.rs` | GPUI `RingView`: translucent disc + six labelled capsule placeholders; Esc and any inside click send `Close`. |
| `src/win/mod.rs` | Controller: hidden window kept alive (GPUI wake-ups need an open window), per-trigger reposition/show/focus-verify/close/restore, latency log, quit path. |

### Approach decisions (and why)

- **Transparency**: gpui 0.2.2's Windows `set_background_appearance(Transparent)`
  maps to `SetWindowCompositionAttribute(hwnd, {AccentState:
  ACCENT_ENABLE_TRANSPARENTGRADIENT})`. It is composition-based, **not** a
  documented per-pixel-alpha guarantee (`UpdateLayeredWindow`/`WS_EX_LAYERED` is
  not used). The colour-key / layered-window fallback is deliberately **not**
  implemented yet — TODO after the first real-Windows run: if the translucent
  disc shows an opaque black square, add `WS_EX_LAYERED` +
  `SetLayeredWindowAttributes` colour keying (or `UpdateLayeredWindow`) behind
  `interop.rs`.
- **Borderless**: `WindowKind::PopUp` in gpui 0.2.2 → `WS_EX_TOOLWINDOW` +
  `dwStyle = 0` (borderless overlapped window, *not* `WS_POPUP`), which sidesteps
  the Zed #14063 `WS_POPUP` crash path. Skip-taskbar is then enforced through
  `WS_EX_TOOLWINDOW`; no `ITaskbarList::DeleteTab` needed.
- **Show/hide**: gpui 0.2.2 exposes **no** show/hide API on Windows
  (`PlatformWindow::hide` is a no-op; `Window::activate_window` replays a stale
  stored placement, so it cannot be reused per trigger). The spike therefore
  keeps the window open for the process lifetime and toggles it with raw
  `SetWindowPos(..., SWP_SHOWWINDOW)` / `ShowWindow(SW_HIDE)`. Keeping one open
  window is also required for GPUI's `PostMessage`-based executor wake-ups.
- **Focus** uses `SetForegroundWindow` with one retry attached to the current
  foreground thread. After detach, the launcher verifies both foreground and
  native keyboard focus before clearing the temporary empty window region. It
  hides on failure and reports a tray balloon. On close it restores the previous
  window if the launcher still owns the foreground.
- **Trigger**: the hook callback never blocks, never touches UI/disk/network; it
  feeds the Linux-tested `platform-logic` classifier. It masks Start and submits
  the replacement bare Win release in one batch. Incomplete injection preserves
  the physical key event and queues a diagnostic. Normal hook refresh preserves
  key pairs in progress. Confirmed hook loss resets tracking before the next input.
- **Known gpui limitations to weigh in the decision**: no public show/hide, no
  skip-taskbar/topmost API, `HasDisplayHandle` is `unimplemented!()` on Windows,
  no platform accessibility (acceptable per U-014 for v0.1), pre-1.0 API churn.

### Implemented vs. pending real-Windows verification

| Criterion | State |
| --- | --- |
| 1. Build / cross-compile | **VERIFIED on Linux**: exe links (see below). Runnable-on-Windows: **pending**. |
| 2. Window (transparent, borderless, ring-sized, topmost, skip-taskbar, cursor monitor, per-monitor DPI, work-area clamp) | Geometry + raw Win32 **implemented**; visual/DWM result **pending**. |
| 3. Click semantics (inside swallow+close, outside pass-through+close) | Inside via GPUI mouse handler, outside via `WH_MOUSE_LL` (never swallowed) **implemented**; **pending**. |
| 4. Focus 100/100, one retry, no-show+toast on failure, focus restore | **implemented**; **pending** (needs 100 hotkey runs). |
| 5. Bare Win / Win+S, tray "Show launcher", Alt+Space | **implemented**; Start-menu masking and no-stuck-Win **pending**. |
| 6. Perf (idle memory, hotkey-to-visible) | Latency is logged (`gpui-window: hotkey-to-visible N ms`); numbers **pending** real hardware; re-baseline Q-005. |

### Not implemented / deliberately stubbed

- `ITaskbarList::DeleteTab` (unnecessary with `WS_EX_TOOLWINDOW`).
- Layered-window transparency fallback (see above; TODO after the first run).
- Hook re-install after unlock / show / resume (only the 60 s timer is wired).
- Session lock / safe mode / single-instance / settings window (Phase 1b/2, not A-007).
- IME, fullscreen-game suppression, UAC, RDP behavior (out of this spike).

### Verification recorded on this Linux box (exact commands)

```text
# from spikes/ (with the .xwin env exported, see repo notes)
cargo check -p gpui-window                                   # ok
cargo test --workspace                                       # 227 passed (217 core + 10 layout)
cargo fmt --all -- --check                                   # clean
cargo clippy --all-targets --all-features -- -D warnings     # clean
# from spikes/harness/gpui-window
cargo xwin build --target x86_64-pc-windows-msvc             # ok
file .xwin/probe-target/x86_64-pc-windows-msvc/debug/gpui-window.exe
#   PE32+ executable for MS Windows 6.00 (console), x86-64, 7 sections (27 MB debug)
```

Cross-target `cargo xwin clippy --target x86_64-pc-windows-msvc --all-targets -- -D warnings`
is also clean (so the Windows-only modules are lint-clean, not just compiled).
The exe is a console binary so the `eprintln!` diagnostics are visible; the
shipping app would use the Windows subsystem.

### What the maintainer must check on real Windows 11 24H2

1. Run the exe; tray icon appears; "Show launcher" shows the ring.
2. Bare Win tap opens/closes; Start menu does **not** open; no stuck Win key
   afterwards (type into another app). Win+S opens; Win+E still opens Explorer.
3. Ring is genuinely transparent around/behind the disc (no black square).
4. No taskbar button, no Alt+Tab entry; stays above a normal window.
5. Position: cursor monitor at 100 %, 150 %, 200 %, negative-origin secondary
   monitor, and near each work-area edge/taskbar.
6. Esc / inside click closes; clicking another window closes the launcher *and*
   that click reaches the other window.
7. 100 consecutive trigger cycles: every show is focused (typing goes to the
   launcher, not the previous app); on a forced failure a balloon appears and no
   focusless window remains; focus returns to the previously focused app.
8. Latency/memory from `docs/TESTING.md` §6; record in the spike log.
