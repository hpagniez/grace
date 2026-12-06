//! `src/main/updates/updater.ts`: checks, the startup modal, auto-update and installs (app updates R2, R4, R5, R8,
//! R9.3).
//!
//! Every method that does work blocks until it is done: the app calls them off the UI thread. No thread, timer or poll
//! of its own (ADR 0030). No lock is held while a dependency is called, `emit` aside, which only sends.
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, SystemTime};

use chrono::{DateTime, SecondsFormat, Utc};

use super::preflight::{beside, own_staging};
use super::startup::{self, SwitchResult, list_backups, result_notice, settings_after, switch_running};
use super::switch::{EXIT_TIMEOUT_SEC, KEEP_BACKUPS, START_TIMEOUT_SEC, SwitchPlan};
use super::{check, fetch_zip};
use crate::model::events::AppEvent;
use crate::model::updates::{
    Channel, Release, UpdateProgress, UpdateSettings, UpdateStep, UpdateView, auto_update_to, prompt_for, release_page,
    zip_name,
};
use crate::model::version::Version;
use crate::settings::{load_update_settings, save_update_settings};

const DAMAGED: &str = "The download was damaged. Try again, or get it from the release page.";
const BUSY: &str = "Finish or cancel the run first";
const UNKNOWN: &str = "Grace can't install that version. Check for updates and try again.";
/// Download progress goes to the window at most this often.
const PROGRESS: Duration = Duration::from_millis(100);
/// How long auto-update waits for the runner to be idle.
const IDLE_WAIT: Duration = Duration::from_secs(120);

#[cfg(not(windows))]
const NO_UPDATER: &str = "Grace can't update itself on this system";

/// Stops the install under way. The download gives it what stops a read that is blocked.
#[derive(Clone, Default)]
pub struct Abort(Arc<Mutex<Stop>>);

#[derive(Default)]
struct Stop {
    aborted: bool,
    stop: Option<Box<dyn FnOnce() + Send>>,
}

impl Abort {
    pub fn abort(&self) {
        let stop = {
            let mut s = lock(&self.0);
            s.aborted = true;
            s.stop.take()
        };
        if let Some(stop) = stop {
            stop();
        }
    }

    pub fn is_aborted(&self) -> bool {
        lock(&self.0).aborted
    }

    /// `stop` runs at the abort, or now when it has come already.
    pub fn on_abort(&self, stop: impl FnOnce() + Send + 'static) {
        let mut s = lock(&self.0);
        if s.aborted {
            drop(s);
            stop();
        } else {
            s.stop = Some(Box::new(stop));
        }
    }
}

/// The updater's outside world (`UpdaterDeps`; P5 plan, porting rule 1). The app gives what only it knows; the rest
/// is the real thing unless a test gives a fake.
pub trait Deps: Send + Sync + 'static {
    /// Must only send: never block, and never call back into the `Updater`, which holds its own locks over it.
    fn emit(&self, event: AppEvent);
    /// Whether the runner is discovering or running: an update would kill it.
    fn is_busy(&self) -> bool;
    /// Waits up to `limit` for the runner to be idle; whether it is.
    fn wait_idle(&self, limit: Duration) -> bool;
    /// Waits for the startup removal of what the last switch left (R10.8): an install must not race it.
    fn leftovers(&self);
    fn quit(&self);
    fn open_url(&self, url: &str);

    fn now(&self) -> SystemTime {
        SystemTime::now()
    }

    fn fetch_releases(&self, feed: &str) -> Result<Vec<Release>, String> {
        check::fetch_releases(feed, |url| {
            #[cfg(windows)]
            return check::get(url, check::LIMIT);
            #[cfg(not(windows))]
            {
                let _ = url;
                Err(NO_UPDATER.into())
            }
        })
    }

    fn preflight(&self, install: &Path, zip_size: u64) -> io::Result<Option<String>> {
        #[cfg(windows)]
        return super::preflight::preflight(install, zip_size, super::preflight::free_space);
        #[cfg(not(windows))]
        {
            let _ = (install, zip_size);
            Err(io::Error::other(NO_UPDATER))
        }
    }

    fn download(
        &self,
        url: &str,
        dest: &Path,
        size: u64,
        abort: &Abort,
        on_progress: &mut dyn FnMut(u64),
    ) -> Result<(), String> {
        #[cfg(windows)]
        {
            let cancel = super::http::Cancel::default();
            let stop = cancel.clone();
            abort.on_abort(move || stop.cancel());
            fetch_zip::download(url, dest, size, &cancel, on_progress)
        }
        #[cfg(not(windows))]
        {
            let _ = (url, dest, size, abort, on_progress);
            Err(NO_UPDATER.into())
        }
    }

    fn verify(&self, zip: &Path, size: u64, sha256: &str) -> io::Result<bool> {
        fetch_zip::verify(zip, size, sha256)
    }

    fn unpack(&self, zip: &Path, dir: &Path) -> Result<(), String> {
        #[cfg(windows)]
        return fetch_zip::unpack(zip, dir);
        #[cfg(not(windows))]
        {
            let _ = (zip, dir);
            Err(NO_UPDATER.into())
        }
    }

    fn start_switch(&self, plan: &SwitchPlan) -> Result<(), String> {
        #[cfg(windows)]
        return super::switch::start_switch(plan, std::env::vars_os());
        #[cfg(not(windows))]
        {
            let _ = plan;
            Err(NO_UPDATER.into())
        }
    }
}

/// What does not change while Grace runs.
pub struct Config {
    pub data_dir: PathBuf,
    /// The folder of `Grace.exe`.
    pub install_dir: PathBuf,
    pub running: Version,
    pub packaged: bool,
    pub feed: String,
}

/// The settings a person changes; `None` leaves one as it is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SettingsPatch {
    pub channel: Option<Channel>,
    pub check_at_startup: Option<bool>,
    pub auto_update: Option<bool>,
}

struct State {
    settings: UpdateSettings,
    /// The installable releases of the last successful check in this session (R2.7).
    releases: Option<Vec<Release>>,
    error: Option<String>,
    checking: bool,
    /// The checks that have ended: a check made during one waits for this to move.
    checks: u64,
    #[cfg(test)]
    waiting: usize,
    /// The install under way, until its staging folder is settled: `cancel` aborts it.
    job: Option<Job>,
}

struct Job {
    abort: Abort,
    /// The hand-over has begun, which cannot be stopped (R8.5).
    handing_over: bool,
}

struct Inner {
    config: Config,
    deps: Arc<dyn Deps>,
    state: Mutex<State>,
    checked: Condvar,
    /// The progress shown. Held over its event, so no step follows a cancel's `None`. Taken before `state`.
    shown: Mutex<Option<UpdateProgress>>,
    /// Held over an `updates` event, so a view built earlier is never sent later.
    sending: Mutex<()>,
}

#[derive(Clone)]
pub struct Updater(Arc<Inner>);

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

/// A message that names the step (R8.6), unless the step's own message already does.
fn named(step: &str, e: impl ToString) -> String {
    let e = e.to_string();
    if e.starts_with(step) {
        e
    } else {
        format!("{step} failed: {e}")
    }
}

/// Ends the check or the install however its work ends, a panic included.
struct Ends<'a>(&'a Inner, fn(&Inner));

impl Drop for Ends<'_> {
    fn drop(&mut self) {
        (self.1)(self.0);
    }
}

impl Updater {
    pub fn new(config: Config, deps: Arc<dyn Deps>) -> Updater {
        let state = State {
            settings: load_update_settings(&config.data_dir),
            releases: None,
            error: None,
            checking: false,
            checks: 0,
            #[cfg(test)]
            waiting: 0,
            job: None,
        };
        Updater(Arc::new(Inner {
            config,
            deps,
            state: Mutex::new(state),
            checked: Condvar::new(),
            shown: Mutex::new(None),
            sending: Mutex::new(()),
        }))
    }

    pub fn view(&self) -> UpdateView {
        let config = &self.0.config;
        let backups = list_backups(&config.data_dir);
        let s = lock(&self.0.state);
        UpdateView {
            running: config.running.to_string(),
            packaged: config.packaged,
            settings: s.settings.clone(),
            releases: s.releases.clone(),
            checking: s.checking,
            error: s.error.clone(),
            backups,
        }
    }

    pub fn progress(&self) -> Option<UpdateProgress> {
        lock(&self.0.shown).clone()
    }

    /// The last switch's result (R10.7), then the startup check (R2.2), then auto-update (R5.2) or the modal (R4.1).
    pub fn startup(&self, result: Option<SwitchResult>) {
        let deps = &self.0.deps;
        let running = self.0.config.running;
        if let Some(r) = &result {
            self.store(|s| settings_after(r, s));
            deps.emit(AppEvent::Notice {
                message: result_notice(r, &running.to_string()),
                success: Some(r.ok),
                build: false,
            });
            self.send();
        }
        if !lock(&self.0.state).settings.check_at_startup {
            return;
        }
        self.check();
        let Some(releases) = lock(&self.0.state).releases.clone() else {
            return;
        };
        // R5.3: never right after a failed switch, so a file held open cannot loop downloads and restarts
        let failed = result.is_some_and(|r| !r.ok);
        let auto = || {
            let settings = lock(&self.0.state).settings.clone();
            if failed || !settings.check_at_startup {
                return None;
            }
            auto_update_to(&releases, &settings, &running).cloned()
        };
        let mut release = auto();
        // a build that is not packaged never installs, and a runner still busy after the wait (the reopen's
        // discovery, a run) is not killed: the person then decides through the modal
        if release.is_some() && self.0.config.packaged {
            let idle = deps.wait_idle(IDLE_WAIT);
            release = auto(); // the settings may have changed during the wait
            if let Some(r) = &release
                && idle
            {
                return self.install(r.version, false);
            }
        }
        let release = release.or_else(|| prompt_for(&releases, &lock(&self.0.state).settings, &running).cloned());
        if let Some(release) = release {
            deps.emit(AppEvent::UpdatePrompt { release });
        }
    }

    /// R2.4: one check at a time; a call during a check waits for it.
    pub fn check(&self) {
        let inner = &*self.0;
        {
            let mut s = lock(&inner.state);
            if s.checking {
                let before = s.checks;
                #[cfg(test)]
                {
                    s.waiting += 1;
                }
                drop(inner.checked.wait_while(s, |s| s.checks == before));
                return;
            }
            s.checking = true;
        }
        let ends = Ends(inner, |inner| {
            let mut s = lock(&inner.state);
            s.checking = false;
            s.checks += 1;
            drop(s);
            inner.checked.notify_all();
        });
        self.send();
        self.load();
        drop(ends);
        self.send();
    }

    #[cfg(test)]
    fn waiting_checks(&self) -> usize {
        lock(&self.0.state).waiting
    }

    fn load(&self) {
        match self.0.deps.fetch_releases(&self.0.config.feed) {
            Ok(releases) => {
                {
                    let mut s = lock(&self.0.state);
                    s.releases = Some(releases);
                    s.error = None;
                }
                // as `toISOString` writes it
                let now = DateTime::<Utc>::from(self.0.deps.now()).to_rfc3339_opts(SecondsFormat::Millis, true);
                self.store(|s| UpdateSettings {
                    last_checked: Some(now),
                    ..s.clone()
                });
            }
            Err(e) => lock(&self.0.state).error = Some(format!("Couldn't check for updates: {e}")),
        }
    }

    pub fn set_settings(&self, patch: SettingsPatch) {
        self.store(|s| UpdateSettings {
            channel: patch.channel.or(s.channel),
            check_at_startup: patch.check_at_startup.unwrap_or(s.check_at_startup),
            auto_update: patch.auto_update.unwrap_or(s.auto_update),
            ..s.clone()
        });
        self.send();
    }

    /// R4.3: the modal shows again only for a version above it.
    pub fn skip(&self, version: Version) {
        self.store(|s| UpdateSettings {
            skipped: Some(version),
            ..s.clone()
        });
        self.send();
    }

    /// R4.2: the URL is built from the version, never taken from the response.
    pub fn whats_new(&self, version: Version) {
        self.0.deps.open_url(&release_page(version));
    }

    /// R8: preflight, download, check, unpack, then hand over to the switch script and quit. A refusal is a notice; a
    /// failure is a progress error, the staging folder removed and nothing else changed.
    pub fn install(&self, version: Version, use_saved_data: bool) {
        let Config {
            install_dir,
            running,
            packaged,
            ..
        } = &self.0.config;
        let deps = &self.0.deps;
        let busy = deps.is_busy();
        let switching = switch_running(install_dir);
        let abort = Abort::default();
        let release = {
            let mut s = lock(&self.0.state);
            let release = s.releases.iter().flatten().find(|r| r.version == version).cloned();
            let refusal = if s.job.is_some() {
                Some("Grace is already installing a version.")
            } else if !packaged {
                Some("Updates install only in the packaged app")
            } else if busy {
                Some(BUSY)
            } else if switching {
                Some("Grace is still finishing the last update. Try again in a minute.")
            } else {
                None
            };
            match (refusal, release) {
                (None, Some(release)) => {
                    s.job = Some(Job {
                        abort: abort.clone(),
                        handing_over: false,
                    });
                    release
                }
                (refusal, _) => {
                    drop(s);
                    deps.emit(AppEvent::notice(refusal.unwrap_or(UNKNOWN)));
                    return;
                }
            }
        };
        let job = Ends(&self.0, |inner| lock(&inner.state).job = None);

        let rollback = version < *running;
        let staging = beside(install_dir, ".update");
        if let Err(error) = self.hand_over(&release, rollback, use_saved_data, &staging, &abort) {
            // only what Grace put there: a refusal may name a folder or file of someone else's (R8.1)
            if own_staging(&staging) {
                let _ = startup::remove(&staging);
            }
            let failed = UpdateProgress::Error {
                version: version.to_string(),
                rollback,
                error,
            };
            self.show(&abort, failed);
            return;
        }
        // the job stays until Grace has quit: a cancel then still finds the hand-over begun
        deps.quit();
        drop(job);
    }

    /// The steps of an install, up to the switch script running on its own.
    fn hand_over(
        &self,
        release: &Release,
        rollback: bool,
        use_saved_data: bool,
        staging: &Path,
        abort: &Abort,
    ) -> Result<(), String> {
        let config = &self.0.config;
        let deps = &self.0.deps;
        let version = release.version.to_string();
        let progress = |step, received| UpdateProgress::Step {
            version: version.clone(),
            rollback,
            step,
            received,
            total: release.size,
        };
        // an error of an aborted install is never shown
        let aborted = || if abort.is_aborted() { Err(String::new()) } else { Ok(()) };
        let zip = staging.join(zip_name(release.version));

        self.show(abort, progress(UpdateStep::Download, 0));
        // a background delete of the staging folder must not race this download
        deps.leftovers();
        let why = deps
            .preflight(&config.install_dir, release.size)
            .map_err(|e| named("The folder check", e))?;
        if let Some(why) = why {
            return Err(why);
        }
        startup::remove(staging).map_err(|e| named("The download", e))?;
        let mut sent: Option<SystemTime> = None;
        deps.download(&release.url, &zip, release.size, abort, &mut |received| {
            let now = deps.now();
            // a clock set back sends
            let soon = sent.is_some_and(|at| now.duration_since(at).is_ok_and(|d| d < PROGRESS));
            if received != release.size && soon {
                return;
            }
            sent = Some(now);
            self.show(abort, progress(UpdateStep::Download, received));
        })
        .map_err(|e| named("The download", e))?;
        aborted()?;
        self.show(abort, progress(UpdateStep::Check, 0));
        if !deps.verify(&zip, release.size, &release.sha256).unwrap_or(false) {
            return Err(DAMAGED.into());
        }
        aborted()?;
        self.show(abort, progress(UpdateStep::Unpack, 0));
        deps.unpack(&zip, &staging.join("app"))
            .map_err(|e| named("Unpacking", e))?;
        aborted()?;
        // quitting would kill a run started during the download
        if deps.is_busy() {
            return Err(BUSY.into());
        }
        // from here no cancel: one that came first is seen, one that comes after is ignored
        {
            let mut shown = lock(&self.0.shown);
            aborted()?;
            if let Some(job) = lock(&self.0.state).job.as_mut() {
                job.handing_over = true;
            }
            self.put(&mut shown, Some(progress(UpdateStep::Restart, 0)));
        }
        let saved = list_backups(&config.data_dir).iter().any(|b| b.version == version);
        // a guard in the plan's expression would be held over the hand-over
        let updates = lock(&self.0.state).settings.clone();
        deps.start_switch(&SwitchPlan {
            pid: std::process::id(),
            from: config.running.to_string(),
            to: version.clone(),
            rollback,
            // R7.6, R9.3: a rollback restores the target's copy; an update only when asked
            restore: saved && (rollback || use_saved_data),
            install_dir: config.install_dir.clone(),
            staging_dir: staging.to_path_buf(),
            data_dir: config.data_dir.clone(),
            updates,
            exit_timeout_sec: EXIT_TIMEOUT_SEC,
            start_timeout_sec: START_TIMEOUT_SEC,
            keep_backups: KEEP_BACKUPS,
        })
        .map_err(|e| named("The switch script", e))
    }

    /// R8.6: stops the install under way, or closes a failed one's message. Nothing during the hand-over.
    pub fn cancel(&self) {
        let mut shown = lock(&self.0.shown);
        let abort = match &lock(&self.0.state).job {
            Some(job) if job.handing_over => return,
            job => job.as_ref().map(|j| j.abort.clone()),
        };
        if let Some(abort) = abort {
            abort.abort();
        }
        if shown.is_some() {
            self.put(&mut shown, None);
        }
    }

    /// Shows a step or a failure of the install of `abort`, unless it was cancelled.
    fn show(&self, abort: &Abort, progress: UpdateProgress) {
        let mut shown = lock(&self.0.shown);
        if !abort.is_aborted() {
            self.put(&mut shown, Some(progress));
        }
    }

    fn put(&self, shown: &mut Option<UpdateProgress>, progress: Option<UpdateProgress>) {
        shown.clone_from(&progress);
        self.0.deps.emit(AppEvent::UpdateProgress { progress });
    }

    fn send(&self) {
        let _sending = lock(&self.0.sending);
        self.0.deps.emit(AppEvent::Updates { view: self.view() });
    }

    /// Applies the change even if it cannot be saved: a disk error must not undo it.
    fn store(&self, change: impl FnOnce(&UpdateSettings) -> UpdateSettings) {
        let saved = {
            let mut s = lock(&self.0.state);
            s.settings = change(&s.settings);
            save_update_settings(&self.0.config.data_dir, &s.settings)
        };
        if let Err(e) = saved {
            self.0
                .deps
                .emit(AppEvent::notice(format!("The update settings could not be saved: {e}")));
        }
    }
}

#[cfg(test)]
mod tests;
