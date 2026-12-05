//! The updater's part of Grace's start (`main.ts`; app updates R10.6, R10.8, R10.9): quit while a switch replaces this
//! install, tell the switch this version's window showed, and remove what an ended switch left.
use std::path::{Path, PathBuf};

use gpui::Global;
use grace_core::updates::preflight::is_grace_folder;
use grace_core::updates::startup::{self, switch_in_progress};

/// The version running, `package.json`'s (`build.rs`), which a switch's plan names.
pub const VERSION: &str = env!("GRACE_VERSION");

/// R10.9's message.
pub const FINISHING: &str = "Grace is finishing an update and starts on its own in a moment.";

/// The folder Grace runs from, which an update replaces (R8.1): `Grace.exe`'s folder as Windows gives it, never
/// canonicalised (P5 plan, porting rule 2).
pub fn install_dir() -> Option<PathBuf> {
    Some(std::env::current_exe().ok()?.parent()?.to_path_buf())
}

/// A packaged Grace has `resources\app-files.json` beside `Grace.exe`, as the release zip lays it out (Redesigns,
/// `updates` (packaged)). A cargo build, the e2e build included, is not packaged.
pub fn packaged(install: &Path) -> bool {
    is_grace_folder(install)
}

/// R10.9: a switch script is replacing this install, and this is not the version it installs. Decided before the
/// single-instance lock: a Grace holding it would make the version the script starts quit, and the script would
/// switch back. Never true for a build that is not packaged.
pub fn must_quit(install: &Path, running: &str) -> bool {
    packaged(install) && switch_in_progress(install, running)
}

/// Set by a packaged Grace: the window writes `started` once its first frame has shown (R10.6).
pub struct MarkStarted(pub PathBuf);

impl Global for MarkStarted {}

/// R10.9: shows `FINISHING`, never blocking, with no window, and quits when it is closed or after 5 s, before the
/// script's swap.
#[cfg(windows)]
pub fn quit_for_the_switch() -> ! {
    sys::message(FINISHING, std::time::Duration::from_secs(5));
    std::process::exit(0)
}

/// R10.8: removes what an ended switch left beside the install folder, on a thread that ends with its work: it waits
/// on the script's process, never polls (ADR 0030; Redesigns, `updates` (waits)).
pub fn remove_leftovers(install: PathBuf) {
    let spawned = std::thread::Builder::new()
        .name("grace-leftovers".into())
        .spawn(move || startup::remove_leftovers(&install, startup::LEFTOVERS_WAIT));
    if let Err(e) = spawned {
        eprintln!("the leftovers of an update are left for the next start: {e}");
    }
}

/// Windows' side: every `unsafe` call of the updater's start.
#[cfg(windows)]
mod sys {
    use std::sync::mpsc;
    use std::time::Duration;

    use windows::Win32::UI::WindowsAndMessaging::{MB_OK, MB_SETFOREGROUND, MessageBoxW};
    use windows::core::{PCWSTR, w};

    /// Shows `text` in a message box on a thread of its own and returns when it is closed or after `limit`, whichever
    /// comes first: the box then goes with the process.
    pub fn message(text: &str, limit: Duration) {
        let wide: Vec<u16> = text.encode_utf16().chain([0]).collect();
        let (closed, wait) = mpsc::channel();
        let shown = std::thread::Builder::new()
            .name("grace-finishing".into())
            .spawn(move || {
                // SAFETY: `wide` and the caption are NUL-terminated and outlive the call, which returns once the box is
                // closed; no owner window.
                unsafe { MessageBoxW(None, PCWSTR(wide.as_ptr()), w!("Grace"), MB_OK | MB_SETFOREGROUND) };
                let _ = closed.send(());
            });
        if shown.is_ok() {
            let _ = wait.recv_timeout(limit);
        }
    }
}

#[cfg(test)]
mod tests;
