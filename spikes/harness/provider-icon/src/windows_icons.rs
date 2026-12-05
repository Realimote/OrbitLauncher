use std::collections::VecDeque;
use std::io::{self, Write};
use std::mem::size_of;
use std::os::windows::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::sync::{mpsc, Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use windows::core::PCWSTR;
use windows::Win32::Storage::FileSystem::{FILE_ATTRIBUTE_NORMAL, FILE_FLAGS_AND_ATTRIBUTES};
use windows::Win32::System::Com::{CoInitializeEx, CoUninitialize, COINIT_APARTMENTTHREADED};
use windows::Win32::UI::Shell::{
    SHGetFileInfoW, SHFILEINFOW, SHGFI_FLAGS, SHGFI_ICON, SHGFI_SMALLICON, SHGFI_USEFILEATTRIBUTES,
};
use windows::Win32::UI::WindowsAndMessaging::DestroyIcon;

const WORKER_COUNT: usize = 2;
const ICON_WAIT: Duration = Duration::from_secs(3);

/// Display result rows first, then report each Shell icon as it becomes ready.
/// The console stands in for the future search view during the Windows spike.
pub fn probe(paths: Vec<PathBuf>) -> io::Result<()> {
    if paths.is_empty() {
        println!("Usage: provider-icon.exe <path> [<path> ...]");
        return Ok(());
    }

    let start = Instant::now();
    let mut stdout = io::stdout().lock();
    for (index, path) in paths.iter().enumerate() {
        writeln!(stdout, "{:>3}  placeholder  {}", index + 1, path.display())?;
    }
    stdout.flush()?;
    let deadline = Instant::now() + ICON_WAIT;

    let jobs = Arc::new(Mutex::new(
        paths.iter().cloned().enumerate().collect::<VecDeque<_>>(),
    ));
    let (results, receiver) = mpsc::channel();
    for index in 0..WORKER_COUNT.min(paths.len()) {
        let jobs = Arc::clone(&jobs);
        let results = results.clone();
        thread::Builder::new()
            .name(format!("shell-icon-{index}"))
            .spawn(move || {
                // SAFETY: each fresh worker owns its COM apartment.
                let initialized = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) }.ok();
                loop {
                    // Release the queue lock before calling into the Shell.
                    let job = jobs.lock().ok().and_then(|mut jobs| jobs.pop_front());
                    let Some((row, path)) = job else { break };
                    let status = match &initialized {
                        Ok(()) => extract_icon(&path),
                        Err(_) => "COM unavailable",
                    };
                    if results.send((row, status)).is_err() {
                        break;
                    }
                }
                if initialized.is_ok() {
                    // SAFETY: balances this worker's successful CoInitializeEx.
                    unsafe { CoUninitialize() };
                }
            })?;
    }
    drop(results);

    let mut pending = vec![true; paths.len()];
    for _ in 0..paths.len() {
        let remaining = deadline.saturating_duration_since(Instant::now());
        let Ok((row, status)) = receiver.recv_timeout(remaining) else {
            break;
        };
        pending[row] = false;
        writeln!(
            stdout,
            "{:>3}  {status}  {} ms",
            row + 1,
            start.elapsed().as_millis()
        )?;
        stdout.flush()?;
    }
    for (row, pending) in pending.into_iter().enumerate() {
        if pending {
            writeln!(
                stdout,
                "{:>3}  placeholder retained (icon did not return)",
                row + 1
            )?;
        }
    }
    stdout.flush()
}

fn extract_icon(path: &Path) -> &'static str {
    if has_icon(path, FILE_FLAGS_AND_ATTRIBUTES(0), SHGFI_FLAGS(0)) {
        return "Shell icon";
    }
    // The file-type fallback uses a filename and attributes, without opening
    // the original path again.
    if path.file_name().is_some_and(|name| {
        has_icon(
            Path::new(name),
            FILE_ATTRIBUTE_NORMAL,
            SHGFI_USEFILEATTRIBUTES,
        )
    }) {
        "generic file icon"
    } else {
        "placeholder retained (no icon)"
    }
}

fn has_icon(path: &Path, attributes: FILE_FLAGS_AND_ATTRIBUTES, flags: SHGFI_FLAGS) -> bool {
    let mut wide: Vec<u16> = path.as_os_str().encode_wide().collect();
    // SHGetFileInfoW takes a NUL-terminated path up to MAX_PATH.
    if wide.is_empty() || wide.len() >= 260 || wide.contains(&0) {
        return false;
    }
    wide.push(0);
    let mut info = SHFILEINFOW::default();
    // SAFETY: initialized COM on this thread, terminated path and writable output.
    let result = unsafe {
        SHGetFileInfoW(
            PCWSTR(wide.as_ptr()),
            attributes,
            Some(&mut info),
            size_of::<SHFILEINFOW>() as u32,
            SHGFI_ICON | SHGFI_SMALLICON | flags,
        )
    };
    if info.hIcon.is_invalid() {
        return false;
    }
    // SAFETY: the Shell transfers ownership of the HICON when SHGFI_ICON is set.
    let _ = unsafe { DestroyIcon(info.hIcon) };
    result != 0
}
