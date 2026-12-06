//! The updater's part of Grace's start (`main.ts`; app updates R10.6, R10.8, R10.9): quit while a switch replaces this
//! install, tell the switch this version's window showed, and remove what an ended switch left.
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread::JoinHandle;
use std::time::Duration;

use gpui::Global;
use grace_core::model::events::AppEvent;
use grace_core::runner::Runner;
use grace_core::updates::check::update_feed;
use grace_core::updates::preflight::is_grace_folder;
use grace_core::updates::startup::{self, switch_in_progress};
use grace_core::updates::{Config, Deps, Updater};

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

/// The updater's asks to quit, once it has handed over to the switch script: the window answers each with its close
/// path (`window::watch_quit`).
pub struct QuitRequests(pub async_channel::Receiver<()>);

impl Global for QuitRequests {}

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

/// R10.8: the removal of what an ended switch left beside the install folder, on a thread that ends with its work: it
/// waits on the script's process, never polls (ADR 0030; Redesigns, `updates` (waits)). An install waits for it
/// (`Deps::leftovers`).
#[derive(Default)]
pub struct Leftovers(Mutex<Option<JoinHandle<()>>>);

impl Leftovers {
    pub fn start(&self, install: PathBuf) {
        let spawned = std::thread::Builder::new()
            .name("grace-leftovers".into())
            .spawn(move || startup::remove_leftovers(&install, startup::LEFTOVERS_WAIT));
        match spawned {
            Ok(thread) => *self.0.lock().unwrap_or_else(PoisonError::into_inner) = Some(thread),
            Err(e) => eprintln!("the leftovers of an update are left for the next start: {e}"),
        }
    }

    /// Returns once the removal has ended; at once when none was started (an unpackaged build).
    pub fn wait(&self) {
        let thread = self.0.lock().unwrap_or_else(PoisonError::into_inner).take();
        if let Some(thread) = thread {
            let _ = thread.join();
        }
    }
}

/// What the updater is given for this start (`main.ts`): the install folder, whether it is packaged and the feed.
/// `feed` is `GRACE_UPDATE_FEED`'s value.
pub fn config(data_dir: &Path, install: &Path, feed: Option<&str>) -> Config {
    let packaged = packaged(install);
    Config {
        data_dir: data_dir.to_path_buf(),
        install_dir: install.to_path_buf(),
        // package.json's, which `build.rs` checks is a version
        running: VERSION.parse().expect("GRACE_VERSION is a version"),
        packaged,
        feed: update_feed(feed, packaged),
    }
}

/// The updater's outside world in the app: events to the window's channel, the runner's busy state, the removal of
/// the last switch's leftovers, and links through the platform's seam (the UI thread, which `open_url` hops to).
struct AppDeps {
    runner: Runner,
    events: crate::app::Events,
    leftovers: Arc<Leftovers>,
    links: async_channel::Sender<String>,
    quits: async_channel::Sender<()>,
}

impl Deps for AppDeps {
    fn emit(&self, event: AppEvent) {
        let _ = self.events.try_send(event); // unbounded: never blocks, as the updater needs
    }
    fn is_busy(&self) -> bool {
        self.runner.is_busy()
    }
    fn wait_idle(&self, limit: Duration) -> bool {
        self.runner.wait_idle(limit)
    }
    fn leftovers(&self) {
        self.leftovers.wait();
    }
    // Asks the window to close by its own path (`window::watch_quit`, on the UI thread) and never returns, as the
    // process exit it replaces never did: the install's job (`handing_over`) must stay until Grace is gone, so a cancel
    // or a second install cannot slip in while the window closes. The send never blocks, and the thread holds no lock.
    fn quit(&self) {
        let _ = self.quits.try_send(());
        loop {
            std::thread::park();
        }
    }
    fn open_url(&self, url: &str) {
        let _ = self.links.try_send(url.to_owned());
    }
}

/// Gives `runner` its updater and returns the receiver of the links it opens, which the UI thread answers. None where
/// Grace has no updater: Linux, which is not released, has one in the e2e build only (P5 plan, porting rule 4).
pub fn attach(
    runner: &Runner,
    data_dir: &Path,
    events: crate::app::Events,
    leftovers: Arc<Leftovers>,
) -> Option<(async_channel::Receiver<String>, QuitRequests)> {
    if !cfg!(any(windows, feature = "e2e")) {
        return None;
    }
    let config = config(
        data_dir,
        &install_dir()?,
        std::env::var("GRACE_UPDATE_FEED").ok().as_deref(),
    );
    let (links, opened) = async_channel::unbounded();
    let (quits, quit_requests) = async_channel::unbounded();
    let deps = AppDeps {
        runner: runner.clone(),
        events,
        leftovers,
        links,
        quits,
    };
    runner.attach_updater(Updater::new(config, Arc::new(deps)));
    Some((opened, QuitRequests(quit_requests)))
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
