//! Orbit Hub Phase 1b spike harness: provider + icon extraction (throwaway).
//!
//! The Windows console probe checks Shell icon extraction independently of the
//! provider integration. See README.md and LOG-TEMPLATE.md.

#[cfg(windows)]
mod windows_icons;

#[cfg(windows)]
fn main() -> std::process::ExitCode {
    let paths = std::env::args_os()
        .skip(1)
        .map(std::path::PathBuf::from)
        .collect();
    match windows_icons::probe(paths) {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("provider-icon: {err}");
            std::process::ExitCode::FAILURE
        }
    }
}

#[cfg(not(windows))]
fn main() {
    println!(
        "provider-icon spike must run on Windows 11 24H2 (Phase 1b). \
         On Linux run `cargo test -p provider-logic` for the pure logic."
    );
}
