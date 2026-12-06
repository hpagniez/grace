//! `src/main/updates/updater.test.ts`, test for test, on fakes: nothing here makes a request, starts a process or quits.
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc;
use std::sync::{Arc, Mutex, OnceLock};
use std::thread;
use std::time::{Duration, SystemTime};

use serde_json::{Value, json};
use tempfile::TempDir;

use super::*;
use crate::model::events::AppEvent;
use crate::model::updates::{Channel, Release, UpdateProgress, UpdateStep, download_prefix, zip_name};
use crate::model::version::Version;
use crate::settings::{load_update_settings, save_update_settings};
use crate::updates::preflight;
use crate::updates::startup::{SwitchResult, take_result};
use crate::updates::switch::SwitchPlan;

const RUNNING: &str = "1.0.0-rc.5";
const SIZE: u64 = 1000;
const DAMAGED: &str = "The download was damaged. Try again, or get it from the release page.";

fn v(text: &str) -> Version {
    text.parse().unwrap()
}

fn rel(version: &str) -> Release {
    Release {
        version: v(version),
        prerelease: true,
        published_at: "2026-10-28T10:00:00Z".into(),
        url: download_prefix(version) + &zip_name(version),
        size: SIZE,
        sha256: "ab".repeat(32),
    }
}

fn releases() -> Vec<Release> {
    vec![rel("1.0.0-rc.6"), rel(RUNNING), rel("1.0.0-rc.4")]
}

/// What the real download leaves: the staging folder with the zip in it.
fn write_zip(dest: &Path) {
    fs::create_dir_all(dest.parent().unwrap()).unwrap();
    fs::write(dest, "zip").unwrap();
}

type Hook<F> = Mutex<Arc<F>>;
type Fetch = dyn Fn() -> Result<Vec<Release>, String> + Send + Sync;
type Preflight = dyn Fn(&Path, u64) -> io::Result<Option<String>> + Send + Sync;
type Download = dyn Fn(&Path, &Abort, &mut dyn FnMut(u64)) -> Result<(), String> + Send + Sync;
type Verify = dyn Fn() -> io::Result<bool> + Send + Sync;
type Plain = dyn Fn() -> Result<(), String> + Send + Sync;
type Wait = dyn Fn() -> bool + Send + Sync;
type Leftovers = dyn Fn() + Send + Sync;

fn hook<F: ?Sized>(h: &Hook<F>) -> Arc<F> {
    h.lock().unwrap().clone()
}

fn set<F: ?Sized>(h: &Hook<F>, f: Arc<F>) {
    *h.lock().unwrap() = f;
}

/// The fakes: what each does, and what was asked of it.
struct Fake {
    events: Mutex<Vec<AppEvent>>,
    /// Each call that would reach outside, in order.
    calls: Mutex<Vec<String>>,
    plans: Mutex<Vec<SwitchPlan>>,
    busy: AtomicBool,
    /// The fake clock's milliseconds.
    millis: AtomicU64,
    fetch: Hook<Fetch>,
    preflight: Hook<Preflight>,
    download: Hook<Download>,
    verify: Hook<Verify>,
    unpack: Hook<Plain>,
    switch: Hook<Plain>,
    wait_idle: Hook<Wait>,
    leftovers: Hook<Leftovers>,
    on_quit: Hook<Leftovers>,
}

impl Default for Fake {
    fn default() -> Self {
        Fake {
            events: Mutex::default(),
            calls: Mutex::default(),
            plans: Mutex::default(),
            busy: AtomicBool::new(false),
            millis: AtomicU64::new(0),
            fetch: Mutex::new(Arc::new(|| Ok(releases()))),
            preflight: Mutex::new(Arc::new(|_: &Path, _| Ok(None))),
            download: Mutex::new(Arc::new(downloads)),
            verify: Mutex::new(Arc::new(|| Ok(true))),
            unpack: Mutex::new(Arc::new(|| Ok(()))),
            switch: Mutex::new(Arc::new(|| Ok(()))),
            wait_idle: Mutex::new(Arc::new(|| true)),
            leftovers: Mutex::new(Arc::new(|| {})),
            on_quit: Mutex::new(Arc::new(|| {})),
        }
    }
}

fn downloads(dest: &Path, _: &Abort, on: &mut dyn FnMut(u64)) -> Result<(), String> {
    write_zip(dest);
    on(SIZE);
    Ok(())
}

impl Fake {
    fn call(&self, what: impl Into<String>) {
        self.calls.lock().unwrap().push(what.into());
    }

    /// The calls whose text starts with `name`.
    fn called(&self, name: &str) -> Vec<String> {
        self.calls
            .lock()
            .unwrap()
            .iter()
            .filter(|c| c.starts_with(name))
            .cloned()
            .collect()
    }
}

struct Deps_(Arc<Fake>);

impl Deps for Deps_ {
    fn emit(&self, e: AppEvent) {
        self.0.events.lock().unwrap().push(e);
    }
    fn is_busy(&self) -> bool {
        self.0.busy.load(Ordering::SeqCst)
    }
    fn wait_idle(&self, limit: Duration) -> bool {
        self.0.call(format!("wait_idle {}", limit.as_secs()));
        hook(&self.0.wait_idle)()
    }
    fn leftovers(&self) {
        hook(&self.0.leftovers)()
    }
    fn quit(&self) {
        self.0.call("quit");
        hook(&self.0.on_quit)()
    }
    fn open_url(&self, url: &str) {
        self.0.call(format!("open_url {url}"));
    }
    fn now(&self) -> SystemTime {
        SystemTime::UNIX_EPOCH + Duration::from_millis(1_790_000_000_000 + self.0.millis.load(Ordering::SeqCst))
    }
    fn fetch_releases(&self, feed: &str) -> Result<Vec<Release>, String> {
        self.0.call(format!("fetch {feed}"));
        hook(&self.0.fetch)()
    }
    fn preflight(&self, install: &Path, size: u64) -> io::Result<Option<String>> {
        self.0.call("preflight");
        hook(&self.0.preflight)(install, size)
    }
    fn download(
        &self,
        url: &str,
        dest: &Path,
        size: u64,
        abort: &Abort,
        on: &mut dyn FnMut(u64),
    ) -> Result<(), String> {
        self.0.call(format!("download {url} {} {size}", dest.display()));
        hook(&self.0.download)(dest, abort, on)
    }
    fn verify(&self, _: &Path, _: u64, _: &str) -> io::Result<bool> {
        hook(&self.0.verify)()
    }
    fn unpack(&self, zip: &Path, dir: &Path) -> Result<(), String> {
        self.0.call(format!("unpack {} {}", zip.display(), dir.display()));
        hook(&self.0.unpack)()
    }
    fn start_switch(&self, plan: &SwitchPlan) -> Result<(), String> {
        self.0.call("switch");
        self.0.plans.lock().unwrap().push(plan.clone());
        hook(&self.0.switch)()
    }
}

struct Test {
    _root: TempDir,
    data: PathBuf,
    install: PathBuf,
    staging: PathBuf,
    fake: Arc<Fake>,
}

impl Test {
    fn new() -> Test {
        let root = TempDir::new().unwrap();
        let data = root.path().join("data");
        let install = root.path().join("Grace");
        let staging = root.path().join("Grace.update");
        fs::create_dir(&install).unwrap();
        Test {
            data,
            install,
            staging,
            fake: Arc::default(),
            _root: root,
        }
    }

    fn make_with(&self, running: &str, packaged: bool) -> Updater {
        let config = Config {
            data_dir: self.data.clone(),
            install_dir: self.install.clone(),
            running: v(running),
            packaged,
            feed: "https://example.test/releases".into(),
        };
        Updater::new(config, Arc::new(Deps_(self.fake.clone())))
    }

    fn make(&self) -> Updater {
        self.make_with(RUNNING, true)
    }

    /// An Updater that has checked, so its releases are known.
    fn checked_with(&self, packaged: bool) -> Updater {
        let u = self.make_with(RUNNING, packaged);
        u.check();
        self.fake.events.lock().unwrap().clear();
        u
    }

    fn checked(&self) -> Updater {
        self.checked_with(true)
    }

    fn events(&self) -> Vec<Value> {
        let events = self.fake.events.lock().unwrap();
        events.iter().map(|e| serde_json::to_value(e).unwrap()).collect()
    }

    fn of_type(&self, kind: &str) -> Vec<Value> {
        self.events().into_iter().filter(|e| e["type"] == kind).collect()
    }

    fn notices(&self) -> Vec<String> {
        self.of_type("notice")
            .iter()
            .map(|e| e["message"].as_str().unwrap().into())
            .collect()
    }

    fn prompts(&self) -> Vec<String> {
        let prompts = self.of_type("updatePrompt");
        prompts
            .iter()
            .map(|e| e["release"]["version"].as_str().unwrap().into())
            .collect()
    }

    fn progresses(&self) -> Vec<Option<UpdateProgress>> {
        let events = self.fake.events.lock().unwrap();
        let progresses = events.iter().filter_map(|e| match e {
            AppEvent::UpdateProgress { progress } => Some(progress.clone()),
            _ => None,
        });
        progresses.collect()
    }

    fn save(&self, change: impl FnOnce(&mut crate::model::updates::UpdateSettings)) {
        let mut s = load_update_settings(&self.data);
        change(&mut s);
        save_update_settings(&self.data, &s).unwrap();
    }

    fn auto_update(&self) {
        self.save(|s| s.auto_update = true);
    }

    fn backup(&self, version: &str) {
        let dir = self.data.join("backups").join(version);
        fs::create_dir_all(&dir).unwrap();
        let meta = json!({ "version": version, "savedAt": "2026-10-27T10:00:00Z" });
        fs::write(dir.join("backup.json"), meta.to_string()).unwrap();
    }

    fn plan(&self) -> SwitchPlan {
        self.fake.plans.lock().unwrap().last().cloned().unwrap()
    }
}

fn failed_with(version: &str, error: &str) -> Option<UpdateProgress> {
    Some(UpdateProgress::Error {
        version: version.into(),
        rollback: false,
        error: error.into(),
    })
}

fn result(from: &str, to: &str, rollback: bool, ok: bool) -> SwitchResult {
    SwitchResult {
        from: from.into(),
        to: to.into(),
        rollback,
        ok,
        reverted: false,
        error: None,
        updates: None,
    }
}

/// Waits until `done`, 10 s at most.
fn wait_until(done: impl Fn() -> bool) {
    for _ in 0..1000 {
        if done() {
            return;
        }
        thread::sleep(Duration::from_millis(10));
    }
    panic!("waited 10 s in vain");
}

/// A hook that blocks until the sender sends or is dropped.
fn gate() -> (mpsc::Sender<()>, Arc<dyn Fn() + Send + Sync>) {
    let (tx, rx) = mpsc::channel();
    let rx = Mutex::new(rx);
    (
        tx,
        Arc::new(move || {
            // bounded, so a failed assertion fails the test instead of hanging it
            let _ = rx.lock().unwrap().recv_timeout(Duration::from_secs(10));
        }),
    )
}

mod startup {
    use super::*;

    #[test]
    fn applies_the_result_then_checks_then_prompts_r2_2_r4_1() {
        let t = Test::new();
        let mut r = result("1.0.0-rc.4", RUNNING, false, true);
        let mut carried = load_update_settings(&t.data);
        carried.channel = Some(Channel::Prerelease);
        r.updates = Some(carried);
        let u = t.make();
        u.startup(Some(r));
        let kinds: Vec<_> = t
            .events()
            .iter()
            .map(|e| e["type"].as_str().unwrap().to_owned())
            .collect();
        assert_eq!(kinds, ["notice", "updates", "updates", "updates", "updatePrompt"]);
        assert_eq!(t.notices(), ["Updated to 1.0.0-rc.5."]);
        assert_eq!(t.of_type("notice")[0]["success"], true);
        assert_eq!(t.prompts(), ["1.0.0-rc.6"]);
        assert_eq!(u.view().releases, Some(releases()));
        assert!(t.fake.called("download").is_empty());
    }

    #[test]
    fn no_check_and_no_request_when_check_at_startup_is_off_r2_3() {
        let t = Test::new();
        t.save(|s| s.check_at_startup = false);
        t.make().startup(None);
        assert!(t.fake.called("fetch").is_empty());
        assert!(t.prompts().is_empty());
    }

    #[test]
    fn auto_update_installs_instead_of_prompting_r5_2() {
        let t = Test::new();
        t.save(|s| {
            s.auto_update = true;
            s.skipped = Some(v("1.0.0-rc.6"));
        });
        t.make().startup(None);
        assert_eq!(t.plan().to, "1.0.0-rc.6");
        assert_eq!(t.fake.called("quit").len(), 1);
        assert!(t.prompts().is_empty());
    }

    #[test]
    fn auto_update_waits_for_the_runner_to_be_idle_then_installs() {
        let t = Test::new();
        t.auto_update();
        t.fake.busy.store(true, Ordering::SeqCst);
        let fake = Arc::downgrade(&t.fake);
        set(
            &t.fake.wait_idle,
            Arc::new(move || {
                fake.upgrade().unwrap().busy.store(false, Ordering::SeqCst);
                true
            }),
        );
        t.make().startup(None);
        // once, up to 120 s: no poll
        assert_eq!(t.fake.called("wait_idle"), ["wait_idle 120"]);
        assert_eq!(t.plan().to, "1.0.0-rc.6");
        assert!(t.notices().is_empty());
    }

    #[test]
    fn auto_update_re_reads_the_settings_after_the_wait() {
        let t = Test::new();
        t.auto_update();
        let updater = Arc::new(OnceLock::<Updater>::new());
        let inside = updater.clone();
        set(
            &t.fake.wait_idle,
            Arc::new(move || {
                inside.get().unwrap().set_settings(SettingsPatch {
                    auto_update: Some(false),
                    ..SettingsPatch::default()
                });
                true
            }),
        );
        let _ = updater.set(t.make());
        updater.get().unwrap().startup(None);
        assert!(t.fake.called("download").is_empty());
        assert_eq!(t.prompts(), ["1.0.0-rc.6"]);
    }

    #[test]
    fn auto_update_prompts_instead_when_the_runner_stays_busy() {
        let t = Test::new();
        t.auto_update();
        t.fake.busy.store(true, Ordering::SeqCst);
        set(&t.fake.wait_idle, Arc::new(|| false));
        t.make().startup(None);
        assert_eq!(t.prompts(), ["1.0.0-rc.6"]);
        assert!(t.fake.called("download").is_empty());
        assert!(t.notices().is_empty());
    }

    #[test]
    fn auto_update_prompts_instead_in_a_build_that_is_not_packaged_r13_1() {
        let t = Test::new();
        t.auto_update();
        t.make_with(RUNNING, false).startup(None);
        assert_eq!(t.prompts(), ["1.0.0-rc.6"]);
        assert!(t.fake.called("preflight").is_empty());
        assert!(t.notices().is_empty());
    }

    #[test]
    fn no_auto_update_right_after_a_failed_switch_r5_3() {
        let t = Test::new();
        t.auto_update();
        let mut r = result(RUNNING, "1.0.0-rc.6", false, false);
        r.error = Some("Grace did not exit within 60 s".into());
        t.make().startup(Some(r));
        assert_eq!(t.fake.called("fetch").len(), 1);
        assert!(t.fake.called("download").is_empty());
        assert!(t.prompts().is_empty());
        assert_eq!(
            t.notices(),
            ["Couldn't switch to 1.0.0-rc.6: Grace did not exit within 60 s. You are still on 1.0.0-rc.5."]
        );
        assert_eq!(t.of_type("notice")[0]["success"], false);
    }

    #[test]
    fn saves_the_results_settings_a_rollback_holds_r10_7() {
        let t = Test::new();
        t.save(|s| {
            s.check_at_startup = false;
            s.auto_update = true;
        });
        let mut r = result("1.0.0-rc.6", RUNNING, true, true);
        r.updates = Some(load_update_settings(&t.data));
        t.make().startup(Some(r));
        let s = load_update_settings(&t.data);
        assert!(!s.auto_update);
        assert_eq!(s.skipped, Some(v("1.0.0-rc.6")));
    }
}

mod check {
    use super::*;

    #[test]
    fn one_at_a_time_r2_4() {
        let t = Test::new();
        let (answer, wait) = gate();
        set(
            &t.fake.fetch,
            Arc::new(move || {
                wait();
                Ok(releases())
            }),
        );
        let u = t.make();
        thread::scope(|s| {
            s.spawn(|| u.check());
            wait_until(|| t.fake.called("fetch").len() == 1);
            s.spawn(|| u.check());
            wait_until(|| u.waiting_checks() == 1);
            assert!(u.view().checking);
            answer.send(()).unwrap();
        });
        assert_eq!(t.fake.called("fetch").len(), 1);
        let view = u.view();
        assert_eq!(
            (view.checking, view.releases, view.error),
            (false, Some(releases()), None)
        );
    }

    #[test]
    fn saves_the_time_of_a_successful_check_r2_6() {
        let t = Test::new();
        t.make().check();
        // as `toISOString` writes it
        assert_eq!(
            load_update_settings(&t.data).last_checked.as_deref(),
            Some("2026-09-21T14:13:20.000Z")
        );
    }

    #[test]
    fn a_failure_keeps_last_checked_and_sets_the_error_r2_5() {
        let t = Test::new();
        let last = Some("2026-10-27T10:00:00.000Z".to_owned());
        t.save(|s| s.last_checked = last.clone());
        set(&t.fake.fetch, Arc::new(|| Err("GitHub answered 403".into())));
        let u = t.make();
        u.check();
        let view = u.view();
        assert_eq!(
            view.error.as_deref(),
            Some("Couldn't check for updates: GitHub answered 403")
        );
        assert_eq!(view.settings.last_checked, last);
        assert_eq!(load_update_settings(&t.data).last_checked, last);
        assert_eq!(view.releases, None);
    }

    // `updater.test.ts`'s "fetches through the fetch it is given" has no counterpart: the feed is what is given.
    #[test]
    fn fetches_the_feed_it_is_given() {
        let t = Test::new();
        t.make().check();
        assert_eq!(t.fake.called("fetch"), ["fetch https://example.test/releases"]);
    }
}

mod settings {
    use super::*;

    #[test]
    fn set_settings_saves_then_emits_updates() {
        let t = Test::new();
        t.make().set_settings(SettingsPatch {
            channel: Some(Channel::Stable),
            auto_update: Some(true),
            ..SettingsPatch::default()
        });
        let s = load_update_settings(&t.data);
        assert_eq!(
            (s.channel, s.auto_update, s.check_at_startup),
            (Some(Channel::Stable), true, true)
        );
        assert_eq!(
            t.of_type("updates").last().unwrap()["view"]["settings"]["channel"],
            "stable"
        );
    }

    // a version that is not one has no counterpart: `skip` takes a `Version`
    #[test]
    fn skip_saves_the_version() {
        let t = Test::new();
        t.make().skip(v("1.0.0-rc.6"));
        assert_eq!(load_update_settings(&t.data).skipped, Some(v("1.0.0-rc.6")));
        assert_eq!(t.of_type("updates").len(), 1);
    }

    #[test]
    fn lists_the_saved_copies_of_the_data_r9() {
        let t = Test::new();
        t.backup("1.0.0-rc.4");
        let backups = t.make().view().backups;
        assert_eq!(
            serde_json::to_value(backups).unwrap(),
            json!([
                { "version": "1.0.0-rc.4", "savedAt": "2026-10-27T10:00:00Z" }
            ])
        );
    }

    #[test]
    fn a_save_that_fails_is_a_notice_and_still_applies() {
        let t = Test::new();
        // a file where the data folder is expected
        fs::write(&t.data, "").unwrap();
        let u = t.make();
        u.skip(v("1.0.0-rc.6"));
        assert_eq!(u.view().settings.skipped, Some(v("1.0.0-rc.6")));
        let notices = t.notices();
        assert_eq!(notices.len(), 1);
        assert!(
            notices[0].starts_with("The update settings could not be saved: "),
            "{}",
            notices[0]
        );
    }
}

mod the_channel_r1_3 {
    use super::*;

    /// The `updates` key as settings.json holds it.
    fn stored(t: &Test) -> Value {
        let text = fs::read_to_string(t.data.join("settings.json")).unwrap();
        serde_json::from_str::<Value>(&text).unwrap()["updates"].clone()
    }

    #[test]
    fn is_never_saved_until_the_person_picks_one() {
        let t = Test::new();
        let u = t.make();
        u.check();
        u.skip(v("1.0.0-rc.6"));
        assert_eq!(stored(&t).get("channel"), None);
        assert_eq!(stored(&t)["skipped"], "1.0.0-rc.6");
        assert_eq!(u.view().settings.channel, None);
    }

    #[test]
    fn is_saved_once_picked_and_kept_by_later_saves() {
        let t = Test::new();
        let u = t.make();
        u.set_settings(SettingsPatch {
            channel: Some(Channel::Stable),
            ..SettingsPatch::default()
        });
        assert_eq!(stored(&t)["channel"], "stable");
        u.check();
        u.set_settings(SettingsPatch {
            auto_update: Some(true),
            ..SettingsPatch::default()
        });
        assert_eq!(stored(&t)["channel"], "stable");
        assert_eq!(stored(&t)["autoUpdate"], true);
        assert_eq!(t.make().view().settings.channel, Some(Channel::Stable));
    }

    #[test]
    fn stays_not_picked_through_a_switch() {
        let t = Test::new();
        t.checked().install(v("1.0.0-rc.6"), false);
        let updates = t.plan().updates;
        assert_eq!(updates.channel, None);
        // what the script writes back: the plan's updates, through JSON
        let written = json!({
            "from": RUNNING, "to": "1.0.0-rc.6", "rollback": false, "ok": true, "error": null, "updates": updates
        });
        fs::write(t.data.join("update-result.json"), written.to_string()).unwrap();
        let after = t.make_with("1.0.0-rc.6", true);
        after.startup(take_result(&t.data));
        assert_eq!(stored(&t).get("channel"), None);
        assert_eq!(after.view().settings.channel, None);
    }
}

mod install {
    use super::*;

    #[test]
    fn refused_while_busy_or_not_packaged_r6_4() {
        let t = Test::new();
        let u = t.checked();
        let dev = t.checked_with(false);
        t.fake.busy.store(true, Ordering::SeqCst);
        u.install(v("1.0.0-rc.6"), false);
        t.fake.busy.store(false, Ordering::SeqCst);
        dev.install(v("1.0.0-rc.6"), false);
        assert_eq!(
            t.notices(),
            [
                "Finish or cancel the run first",
                "Updates install only in the packaged app"
            ]
        );
        assert!(t.fake.called("preflight").is_empty());
        assert!(t.fake.called("download").is_empty());
        assert!(t.progresses().is_empty());
    }

    #[test]
    fn refuses_a_version_the_last_check_did_not_find_and_before_any_check() {
        let t = Test::new();
        let fresh = t.make();
        let u = t.checked();
        fresh.install(v("1.0.0-rc.6"), false);
        u.install(v("1.0.0-rc.9"), false);
        let unknown = "Grace can't install that version. Check for updates and try again.";
        assert_eq!(t.notices(), [unknown, unknown]);
        assert!(t.fake.called("download").is_empty());
    }

    #[test]
    fn refuses_while_a_switch_script_still_runs_and_leaves_its_folder() {
        let t = Test::new();
        fs::create_dir(&t.staging).unwrap();
        fs::write(t.staging.join("switching"), std::process::id().to_string()).unwrap();
        t.checked().install(v("1.0.0-rc.6"), false);
        assert_eq!(
            t.notices(),
            ["Grace is still finishing the last update. Try again in a minute."]
        );
        assert!(t.staging.join("switching").exists());
        assert!(t.fake.called("preflight").is_empty());
    }

    #[test]
    fn waits_for_the_startup_cleanup_before_it_touches_the_staging_folder_r10_8() {
        let t = Test::new();
        let (cleaned, wait) = gate();
        let entered = Arc::new(AtomicBool::new(false));
        let inside = entered.clone();
        set(
            &t.fake.leftovers,
            Arc::new(move || {
                inside.store(true, Ordering::SeqCst);
                wait();
            }),
        );
        fs::create_dir(&t.staging).unwrap();
        let u = t.checked();
        thread::scope(|s| {
            s.spawn(|| u.install(v("1.0.0-rc.6"), false));
            wait_until(|| entered.load(Ordering::SeqCst));
            assert!(t.fake.called("preflight").is_empty());
            assert!(t.fake.called("download").is_empty());
            assert!(t.staging.exists());
            cleaned.send(()).unwrap();
        });
        assert_eq!(t.fake.called("switch").len(), 1);
    }

    #[test]
    fn refuses_a_second_install_while_one_runs() {
        let t = Test::new();
        let (release, wait) = gate();
        set(
            &t.fake.preflight,
            Arc::new(move |_: &Path, _| {
                wait();
                Ok(None)
            }),
        );
        let u = t.checked();
        thread::scope(|s| {
            s.spawn(|| u.install(v("1.0.0-rc.6"), false));
            wait_until(|| t.fake.called("preflight").len() == 1);
            u.install(v("1.0.0-rc.6"), false);
            assert_eq!(t.notices(), ["Grace is already installing a version."]);
            release.send(()).unwrap();
        });
        assert_eq!(t.fake.called("switch").len(), 1);
    }

    #[test]
    fn a_damaged_download_changes_nothing_r8_3() {
        let t = Test::new();
        set(&t.fake.verify, Arc::new(|| Ok(false)));
        let u = t.checked();
        u.install(v("1.0.0-rc.6"), false);
        assert_eq!(u.progress(), failed_with("1.0.0-rc.6", DAMAGED));
        assert!(t.fake.called("switch").is_empty());
        assert!(!t.staging.exists());
        assert!(t.fake.called("quit").is_empty());
    }

    #[test]
    fn a_verify_that_fails_counts_as_a_damaged_download() {
        let t = Test::new();
        set(&t.fake.verify, Arc::new(|| Err(io::ErrorKind::NotFound.into())));
        let u = t.checked();
        u.install(v("1.0.0-rc.6"), false);
        assert_eq!(u.progress(), failed_with("1.0.0-rc.6", DAMAGED));
    }

    #[test]
    fn never_removes_a_staging_folder_or_file_grace_did_not_make_when_it_refuses_r8_1() {
        let t = Test::new();
        set(
            &t.fake.preflight,
            Arc::new(|dir: &Path, size| preflight::preflight(dir, size, |_| Ok(1_000_000_000_000))),
        );
        let u = t.checked();
        let refused = format!(
            "Grace can't update itself while {} exists: it is not a folder Grace made. Move or rename it, then try \
             again.",
            t.staging.display()
        );
        fs::create_dir(&t.staging).unwrap();
        fs::write(t.staging.join("notes.txt"), "mine").unwrap();
        u.install(v("1.0.0-rc.6"), false);
        assert_eq!(u.progress(), failed_with("1.0.0-rc.6", &refused));
        assert_eq!(fs::read_to_string(t.staging.join("notes.txt")).unwrap(), "mine");
        fs::remove_dir_all(&t.staging).unwrap();
        fs::write(&t.staging, "mine").unwrap();
        u.install(v("1.0.0-rc.6"), false);
        assert_eq!(u.progress(), failed_with("1.0.0-rc.6", &refused));
        assert_eq!(fs::read_to_string(&t.staging).unwrap(), "mine");
        assert!(t.fake.called("download").is_empty());
    }

    #[test]
    fn removes_a_leftover_staging_folder_before_the_download_r8_2() {
        let t = Test::new();
        fs::create_dir(&t.staging).unwrap();
        fs::write(t.staging.join("old.zip"), "old").unwrap();
        t.checked().install(v("1.0.0-rc.6"), false);
        assert!(!t.staging.join("old.zip").exists());
        let zip = t.staging.join(zip_name("1.0.0-rc.6"));
        // never more than the asset's size
        let url = rel("1.0.0-rc.6").url;
        assert_eq!(
            t.fake.called("download"),
            [format!("download {url} {} {SIZE}", zip.display())]
        );
        let app = t.staging.join("app");
        assert_eq!(
            t.fake.called("unpack"),
            [format!("unpack {} {}", zip.display(), app.display())]
        );
    }

    #[test]
    fn shows_each_step_with_download_progress_at_most_every_100_ms_r8() {
        let t = Test::new();
        let fake = Arc::downgrade(&t.fake);
        // a piece every millisecond for a second
        set(
            &t.fake.download,
            Arc::new(move |dest: &Path, _: &Abort, on: &mut dyn FnMut(u64)| {
                write_zip(dest);
                for n in 1..=SIZE {
                    fake.upgrade().unwrap().millis.fetch_add(1, Ordering::SeqCst);
                    on(n);
                }
                Ok(())
            }),
        );
        t.checked().install(v("1.0.0-rc.6"), false);
        let mut downloads = Vec::new();
        let mut steps = Vec::new();
        for p in t.progresses() {
            let Some(UpdateProgress::Step {
                step, received, total, ..
            }) = p
            else {
                panic!("not a step: {p:?}");
            };
            if step == UpdateStep::Download {
                downloads.push((received, total));
            }
            if steps.last() != Some(&step) {
                steps.push(step);
            }
        }
        // the step's own, then the first piece, one each 100 ms after it, and the last
        assert_eq!(downloads.len(), 12, "{downloads:?}");
        assert_eq!(downloads.last(), Some(&(SIZE, SIZE)));
        assert_eq!(
            steps,
            [
                UpdateStep::Download,
                UpdateStep::Check,
                UpdateStep::Unpack,
                UpdateStep::Restart
            ]
        );
    }

    #[test]
    fn each_failing_step_ends_in_an_error_and_removes_the_staging_folder_r8_6() {
        type Arrange = fn(&Fake);
        let cases: [(Arrange, &str); 6] = [
            (
                |f| {
                    set(
                        &f.preflight,
                        Arc::new(|_: &Path, _| {
                            Ok(Some("Not enough free space on D: Grace needs 4 MB to update.".into()))
                        }),
                    )
                },
                "Not enough free space on D: Grace needs 4 MB to update.",
            ),
            (
                |f| {
                    set(
                        &f.preflight,
                        Arc::new(|_: &Path, _| Err(io::Error::other("EPERM: scandir"))),
                    )
                },
                "The folder check failed: EPERM: scandir",
            ),
            (
                |f| {
                    set(
                        &f.download,
                        Arc::new(|_: &Path, _: &Abort, _: &mut dyn FnMut(u64)| Err("fetch failed".into())),
                    )
                },
                "The download failed: fetch failed",
            ),
            (
                |f| {
                    set(
                        &f.download,
                        Arc::new(|_: &Path, _: &Abort, _: &mut dyn FnMut(u64)| Err("The download answered 404".into())),
                    )
                },
                "The download answered 404",
            ),
            (
                |f| {
                    set(
                        &f.unpack,
                        Arc::new(|| Err("The unpacked update has no Grace.exe".into())),
                    )
                },
                "Unpacking failed: The unpacked update has no Grace.exe",
            ),
            (
                |f| set(&f.switch, Arc::new(|| Err("The switch script did not start".into()))),
                "The switch script did not start",
            ),
        ];
        for (arrange, error) in cases {
            let t = Test::new();
            arrange(&t.fake);
            let u = t.checked();
            u.install(v("1.0.0-rc.6"), false);
            assert_eq!(u.progress(), failed_with("1.0.0-rc.6", error));
            assert!(!t.staging.exists(), "{error}");
            assert!(t.fake.called("quit").is_empty(), "{error}");
        }
    }

    #[test]
    fn does_not_hand_over_when_a_run_started_during_the_download_r6_4() {
        let t = Test::new();
        let fake = Arc::downgrade(&t.fake);
        set(
            &t.fake.download,
            Arc::new(move |dest: &Path, _: &Abort, _: &mut dyn FnMut(u64)| {
                write_zip(dest);
                fake.upgrade().unwrap().busy.store(true, Ordering::SeqCst);
                Ok(())
            }),
        );
        let u = t.checked();
        u.install(v("1.0.0-rc.6"), false);
        assert_eq!(
            u.progress(),
            failed_with("1.0.0-rc.6", "Finish or cancel the run first")
        );
        assert!(!t.staging.exists());
        assert!(t.fake.called("switch").is_empty());
        assert!(t.fake.called("quit").is_empty());
    }

    #[test]
    fn hands_over_with_the_right_plan_then_quits_r8_5() {
        let t = Test::new();
        let u = t.checked();
        let inside = u.clone();
        // no Cancel from here: the hand-over cannot be stopped
        set(
            &t.fake.switch,
            Arc::new(move || {
                inside.cancel();
                let step = match inside.progress() {
                    Some(UpdateProgress::Step { step, .. }) => Some(step),
                    _ => None,
                };
                assert_eq!(step, Some(UpdateStep::Restart));
                Ok(())
            }),
        );
        u.install(v("1.0.0-rc.6"), false);
        let want = json!({
            "pid": std::process::id(),
            "from": RUNNING,
            "to": "1.0.0-rc.6",
            "rollback": false,
            "restore": false,
            "installDir": t.install,
            "stagingDir": t.staging,
            "dataDir": t.data,
            "updates": load_update_settings(&t.data),
            "exitTimeoutSec": 60,
            "startTimeoutSec": 120,
            "keepBackups": 3,
        });
        assert_eq!(serde_json::to_value(t.plan()).unwrap(), want);
        let calls = t.fake.calls.lock().unwrap();
        assert_eq!(calls[calls.len() - 2..], ["switch", "quit"]);
    }

    #[test]
    fn a_rollback_restores_a_saved_copy_an_update_only_when_asked_r7_6_r9_3() {
        let t = Test::new();
        let u = t.checked();
        let plan = |version: &str, use_saved: bool| {
            u.install(v(version), use_saved);
            let p = t.plan();
            (p.to, p.rollback, p.restore)
        };
        assert_eq!(plan("1.0.0-rc.4", false), ("1.0.0-rc.4".into(), true, false));
        t.backup("1.0.0-rc.4");
        t.backup("1.0.0-rc.6");
        assert_eq!(plan("1.0.0-rc.4", false), ("1.0.0-rc.4".into(), true, true));
        assert_eq!(plan("1.0.0-rc.6", false), ("1.0.0-rc.6".into(), false, false));
        assert_eq!(plan("1.0.0-rc.6", true), ("1.0.0-rc.6".into(), false, true));
    }
}

mod cancel {
    use super::*;

    // between steps: the one lock means no step, no hand-over and no error follows the cancel
    #[test]
    fn a_cancel_between_steps_stops_before_the_hand_over() {
        let t = Test::new();
        let updater = Arc::new(OnceLock::<Updater>::new());
        let inside = updater.clone();
        set(
            &t.fake.unpack,
            Arc::new(move || {
                inside.get().unwrap().cancel();
                Ok(())
            }),
        );
        let _ = updater.set(t.checked());
        let u = updater.get().unwrap();
        u.install(v("1.0.0-rc.6"), false);
        assert_eq!(u.progress(), None);
        assert_eq!(t.progresses().last(), Some(&None));
        assert!(t.fake.called("switch").is_empty());
        assert!(t.fake.called("quit").is_empty());
        assert!(!t.staging.exists());
    }

    // the Restarting message stays while Grace quits
    #[test]
    fn a_cancel_while_grace_quits_does_nothing() {
        let t = Test::new();
        let updater = Arc::new(OnceLock::<Updater>::new());
        let inside = updater.clone();
        set(&t.fake.on_quit, Arc::new(move || inside.get().unwrap().cancel()));
        let _ = updater.set(t.checked());
        let u = updater.get().unwrap();
        u.install(v("1.0.0-rc.6"), false);
        assert!(matches!(
            u.progress(),
            Some(UpdateProgress::Step {
                step: UpdateStep::Restart,
                ..
            })
        ));
        assert_ne!(t.progresses().last(), Some(&None));
    }

    #[test]
    fn removes_the_staging_folder_and_clears_progress_r8_6() {
        let t = Test::new();
        set(
            &t.fake.download,
            Arc::new(|dest: &Path, abort: &Abort, on: &mut dyn FnMut(u64)| {
                write_zip(dest);
                let (stopped, stop) = mpsc::channel();
                abort.on_abort(move || {
                    let _ = stopped.send(());
                });
                stop.recv_timeout(Duration::from_secs(10))
                    .map_err(|_| "never stopped")?;
                // a piece already read when the cancel came
                on(SIZE);
                Err("The download was cancelled".into())
            }),
        );
        let u = t.checked();
        thread::scope(|s| {
            s.spawn(|| u.install(v("1.0.0-rc.6"), false));
            wait_until(|| !t.fake.called("download").is_empty());
            u.cancel();
            assert_eq!(u.progress(), None);
        });
        assert!(!t.staging.exists());
        assert_eq!(u.progress(), None);
        assert_eq!(t.progresses().last(), Some(&None));
        assert!(t.fake.called("switch").is_empty());
        assert!(t.fake.called("quit").is_empty());
    }

    #[test]
    fn closes_a_failed_installs_message() {
        let t = Test::new();
        set(&t.fake.verify, Arc::new(|| Ok(false)));
        let u = t.checked();
        u.install(v("1.0.0-rc.6"), false);
        u.cancel();
        assert_eq!(u.progress(), None);
        assert_eq!(t.progresses().last(), Some(&None));
    }

    // a stop registered after the cancel still happens: the cancel may come before the download has its request
    #[test]
    fn a_stop_registered_after_the_abort_runs_at_once() {
        let abort = Abort::default();
        abort.abort();
        let (stopped, stop) = mpsc::channel();
        abort.on_abort(move || {
            let _ = stopped.send(());
        });
        assert!(abort.is_aborted());
        assert_eq!(stop.try_recv(), Ok(()));
    }
}

#[test]
fn whats_new_opens_the_release_page_r4_2() {
    let t = Test::new();
    t.make().whats_new(v("1.0.0-rc.6"));
    assert_eq!(
        t.fake.called("open_url"),
        ["open_url https://github.com/hpagniez/grace/releases/tag/v1.0.0-rc.6"]
    );
}
