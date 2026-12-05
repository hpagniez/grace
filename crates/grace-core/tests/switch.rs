//! `src/main/updates/switch.test.ts`: the real `switch.ps1`, started by `updates::switch::start_switch`, on folders
//! under this run's own temporary folder (P5 plan, slice 5). Windows only, as the script is.
//!
//! No libtest harness (`harness = false`): this executable, copied (never linked) as `Grace.exe`, is also the
//! stand-in Grace, as Electron Grace's tests used `node.exe` with a stub. It acts as one only when it is named
//! `Grace.exe` and its environment says so. A stand-in quits when this run's process ends, so a switch that outlives a
//! stopped run starts a Grace that quits at once; and every stand-in a test started is killed before the next test.
//! Every process is started without a window.

#[cfg(not(windows))]
fn main() {}

#[cfg(windows)]
fn main() {
    win::main();
}

#[cfg(windows)]
mod win {
    use std::cell::RefCell;
    use std::ffi::{OsStr, OsString};
    use std::fs::{self, File, OpenOptions};
    use std::io::{BufRead, BufReader, Write as _};
    use std::os::windows::fs::OpenOptionsExt;
    use std::os::windows::io::AsRawHandle;
    use std::os::windows::process::CommandExt;
    use std::panic::{self, AssertUnwindSafe};
    use std::path::{Path, PathBuf};
    use std::process::{Child, Command, Stdio};
    use std::thread;
    use std::time::{Duration, Instant, SystemTime};

    use grace_core::model::updates::UpdateSettings;
    use grace_core::updates::startup::{SwitchResult, take_result};
    use grace_core::updates::switch::{SCRIPT, SwitchPlan, start_switch};
    use windows::Win32::Foundation::{CloseHandle, HANDLE, WAIT_TIMEOUT};
    use windows::Win32::System::JobObjects::{
        AssignProcessToJobObject, CreateJobObjectW, IsProcessInJob, JOB_OBJECT_LIMIT_BREAKAWAY_OK,
        JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE, JOBOBJECT_EXTENDED_LIMIT_INFORMATION, JobObjectExtendedLimitInformation,
        SetInformationJobObject,
    };
    use windows::Win32::System::Threading::{
        CREATE_NO_WINDOW, INFINITE, OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_SYNCHRONIZE,
        PROCESS_TERMINATE, TerminateProcess, WaitForSingleObject,
    };
    use windows::core::{BOOL, PCWSTR};

    /// What a stand-in does: `1` acts as Grace, `handover` as a Grace that hands over to the script.
    const STAND_IN: &str = "GRACE_STAND_IN";
    /// The id of this run's process: a stand-in quits once it ends.
    const TEST_PID: &str = "GRACE_TEST_PID";
    /// A stand-in quits by itself after this many milliseconds.
    const LIFE_MS: &str = "GRACE_LIFE_MS";
    /// The data folder of a `handover` stand-in's plan.
    const DATA: &str = "GRACE_DATA";

    const SETTINGS: &str = r#"{"theme":"Zoë"}"#;
    const RC2: &str = "1.0.0-rc.2";
    const RC3: &str = "1.0.0-rc.3";
    const RC4: &str = "1.0.0-rc.4";
    const RC5: &str = "1.0.0-rc.5";
    const RC6: &str = "1.0.0-rc.6";

    pub fn main() {
        let exe = std::env::current_exe().unwrap();
        // a copy named Grace.exe is always a stand-in: one started without its mode quits, never runs the tests again
        if exe.file_name().is_some_and(|n| n.eq_ignore_ascii_case("Grace.exe")) {
            match std::env::var(STAND_IN) {
                Ok(mode) => stand_in(&exe, &mode),
                Err(_) => std::process::exit(2),
            }
        }
        harness();
    }

    // ---- the stand-in Grace ----

    /// Electron Grace's stub: quits at once with `die.flag` beside it; else writes `started` in its staging folder
    /// unless `noStart.flag` is beside it, then lives until this run ends or `GRACE_LIFE_MS` passes.
    fn stand_in(exe: &Path, mode: &str) -> ! {
        let dir = exe.parent().unwrap();
        if mode == "handover" {
            hand_over(dir);
        }
        if dir.join("die.flag").exists() {
            std::process::exit(1);
        }
        if !dir.join("noStart.flag").exists() {
            let _ = fs::write(beside(dir, ".update").join("started"), "");
        }
        let life = std::env::var(LIFE_MS).ok().and_then(|ms| ms.parse().ok());
        wait_for_test_run(life);
        std::process::exit(0);
    }

    /// The Grace that hands over: waits for a line on its input, starts the switch, says how it went, then runs until
    /// its job or this run ends it.
    fn hand_over(install: &Path) -> ! {
        let mut line = String::new();
        let _ = std::io::stdin().read_line(&mut line);
        let data = PathBuf::from(std::env::var_os(DATA).unwrap());
        let env = std::env::vars_os().map(|(k, v)| if k == STAND_IN { (k, "1".into()) } else { (k, v) });
        let said = match start_switch(&plan(install, &data, std::process::id()), env) {
            Ok(()) => "started".to_owned(),
            Err(e) => e,
        };
        println!("{said}");
        let _ = std::io::stdout().flush();
        wait_for_test_run(None);
        std::process::exit(0);
    }

    /// One wait on this run's process, never a poll; returns at once when it is gone.
    fn wait_for_test_run(limit_ms: Option<u32>) {
        let Some(pid) = std::env::var(TEST_PID).ok().and_then(|p| p.parse().ok()) else {
            return;
        };
        if let Some(p) = open(pid, PROCESS_SYNCHRONIZE) {
            // SAFETY: the handle is open until `p` drops.
            unsafe { WaitForSingleObject(p.0, limit_ms.unwrap_or(INFINITE)) };
        }
    }

    // ---- processes ----

    struct Process(HANDLE);

    impl Drop for Process {
        fn drop(&mut self) {
            // SAFETY: the handle came from `OpenProcess` and is closed once, here.
            let _ = unsafe { CloseHandle(self.0) };
        }
    }

    fn open(pid: u32, access: windows::Win32::System::Threading::PROCESS_ACCESS_RIGHTS) -> Option<Process> {
        // SAFETY: no pointer is passed; a failure is an error, never a handle.
        unsafe { OpenProcess(access, false, pid) }.ok().map(Process)
    }

    /// Waits up to `limit` for the process to end; true when it has, or names none.
    fn ended(pid: u32, limit: Duration) -> bool {
        let Some(p) = open(pid, PROCESS_SYNCHRONIZE) else {
            return true;
        };
        // SAFETY: the handle is open until `p` drops.
        unsafe { WaitForSingleObject(p.0, limit.as_millis() as u32) != WAIT_TIMEOUT }
    }

    fn alive(pid: u32) -> bool {
        !ended(pid, Duration::ZERO)
    }

    fn kill(pid: u32) {
        if let Some(p) = open(pid, PROCESS_TERMINATE) {
            // SAFETY: the handle is open until `p` drops and has `PROCESS_TERMINATE`.
            let _ = unsafe { TerminateProcess(p.0, 1) };
        }
    }

    fn powershell() -> PathBuf {
        let root = std::env::var_os("SystemRoot").unwrap_or_else(|| "C:\\Windows".into());
        Path::new(&root).join(r"System32\WindowsPowerShell\v1.0\powershell.exe")
    }

    /// Ids of the processes whose exe lives under `folder`.
    fn pids_under(folder: &Path) -> Vec<u32> {
        let mut under = folder.as_os_str().to_owned();
        under.push("\\");
        let out = Command::new(powershell())
            .args([
                "-NoProfile",
                "-NonInteractive",
                "-Command",
                // Path is read once: see "Get-Grace" (#160)
                "Get-Process | Where-Object { $p = $_.Path; $p -and $p.StartsWith($env:UNDER, 'OrdinalIgnoreCase') } | ForEach-Object { $_.Id }",
            ])
            .env("UNDER", under)
            .creation_flags(CREATE_NO_WINDOW.0)
            .stdin(Stdio::null())
            .stderr(Stdio::null())
            .output()
            .unwrap();
        String::from_utf8_lossy(&out.stdout)
            .split_whitespace()
            .filter_map(|p| p.parse().ok())
            .collect()
    }

    // ---- files ----

    fn beside(dir: &Path, suffix: &str) -> PathBuf {
        let mut s = dir.as_os_str().to_owned();
        s.push(suffix);
        s.into()
    }

    fn write(file: &Path, text: &str) {
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, text).unwrap();
    }

    fn read(dir: &Path, file: &str) -> String {
        fs::read_to_string(dir.join(file)).unwrap_or_else(|e| panic!("{}: {e}", dir.join(file).display()))
    }

    /// Opens `file` without sharing, as Explorer or an antivirus can; dropping the file releases it.
    fn hold(file: &Path) -> File {
        OpenOptions::new().read(true).share_mode(0).open(file).unwrap()
    }

    /// `remove_dir_all` retried: a process killed a moment ago holds its exe and folder until it has fully exited.
    fn remove(dir: &Path) {
        for _ in 0..20 {
            if fs::remove_dir_all(dir).is_ok() || !dir.exists() {
                return;
            }
            thread::sleep(Duration::from_millis(250));
        }
        eprintln!("could not remove {}", dir.display());
    }

    fn updates() -> UpdateSettings {
        UpdateSettings {
            skipped: Some(RC4.parse().unwrap()),
            ..UpdateSettings::default()
        }
    }

    fn plan(install: &Path, data: &Path, pid: u32) -> SwitchPlan {
        SwitchPlan {
            pid,
            from: RC5.into(),
            to: RC6.into(),
            rollback: false,
            restore: false,
            install_dir: install.to_owned(),
            staging_dir: beside(install, ".update"),
            data_dir: data.to_owned(),
            updates: updates(),
            exit_timeout_sec: 10,
            start_timeout_sec: 20,
            keep_backups: 3,
        }
    }

    // ---- one test's folders ----

    struct T {
        dir: PathBuf,
        install: PathBuf,
        staging: PathBuf,
        data: PathBuf,
        env: Vec<(OsString, OsString)>,
        children: RefCell<Vec<Child>>,
        result_text: RefCell<Option<String>>,
    }

    impl T {
        /// `beforeEach`: a space, a non-ASCII letter and a wildcard in every path.
        fn new(root: &Path) -> T {
            let dir = tempfile::Builder::new().prefix("t-").tempdir_in(root).unwrap().keep();
            let install = dir.join("Grace [dir] Zoë");
            let staging = beside(&install, ".update");
            let data = dir.join("Grace [data] Zoë");
            // the script logs failed renames in the temp folder: each test's own
            let mut env: Vec<(OsString, OsString)> = std::env::vars_os()
                .filter(|(k, _)| {
                    ![STAND_IN, TEST_PID, LIFE_MS, DATA, "TMP"]
                        .iter()
                        .any(|n| k.eq_ignore_ascii_case(n))
                })
                .collect();
            env.push((STAND_IN.into(), "1".into()));
            env.push((TEST_PID.into(), std::process::id().to_string().into()));
            env.push(("TMP".into(), dir.clone().into()));
            let t = T {
                dir,
                install,
                staging,
                data,
                env,
                children: RefCell::default(),
                result_text: RefCell::default(),
            };
            t.app(&t.install, RC5);
            // the old version starting again must not look like the new one starting
            write(&t.install.join("noStart.flag"), "");
            t.app(&t.staging.join("app"), RC6);
            write(&t.data.join("settings.json"), SETTINGS);
            write(&t.data.join(r"projects\p\runs\r\run.json"), "{}");
            write(&t.data.join(r"Cache\x"), "");
            write(&t.data.join(r"Local Storage\y"), "");
            t
        }

        /// A stand-in Grace of `version`: this executable copied as `Grace.exe`.
        fn app(&self, dir: &Path, version: &str) {
            fs::create_dir_all(dir.join("resources")).unwrap();
            fs::copy(std::env::current_exe().unwrap(), dir.join("Grace.exe")).unwrap();
            write(&dir.join("v.txt"), version);
            write(&dir.join(r"resources\app.asar"), "");
        }

        fn old(&self) -> PathBuf {
            beside(&self.install, ".old")
        }

        fn failed(&self) -> PathBuf {
            beside(&self.install, ".failed")
        }

        fn saved_copy(&self, version: &str, saved_at: &str, files: &[(&str, &str)]) {
            let dir = self.data.join("backups").join(version);
            write(
                &dir.join("backup.json"),
                &format!(r#"{{"version":"{version}","savedAt":"{saved_at}"}}"#),
            );
            for (f, text) in files {
                write(&dir.join(f), text);
            }
        }

        fn plan(&self, pid: u32) -> SwitchPlan {
            plan(&self.install, &self.data, pid)
        }

        /// Starts the stand-in in `exe`'s folder, as Explorer does.
        fn spawn(&self, exe: &Path, cwd: &Path, extra: &[(&str, &str)]) -> u32 {
            let child = Command::new(exe)
                .current_dir(cwd)
                .env_clear()
                .envs(self.env.iter().map(|(k, v)| (k.as_os_str(), v.as_os_str())))
                .envs(extra.iter().map(|(k, v)| (OsStr::new(k), OsStr::new(v))))
                .creation_flags(CREATE_NO_WINDOW.0)
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
                .unwrap();
            let pid = child.id();
            self.children.borrow_mut().push(child);
            pid
        }

        fn grace(&self) -> u32 {
            self.spawn(&self.install.join("Grace.exe"), &self.install, &[])
        }

        /// Starts the old Grace, hands over to the script, and quits Grace unless `quit` is false. Returns the
        /// script's id, read from `switching`.
        fn start(&self, change: impl FnOnce(&mut SwitchPlan), quit: bool) -> u32 {
            let old = self.grace();
            let mut p = self.plan(old);
            change(&mut p);
            start_switch(&p, self.env.clone()).unwrap();
            // R10.9: the script runs on its own and holds its id in switching, though the launcher is gone
            let pid: u32 = read(&self.staging, "switching").parse().unwrap();
            assert!(alive(pid));
            if quit {
                thread::sleep(Duration::from_millis(300));
                kill(old);
            }
            pid
        }

        /// Waits until the script has finished.
        fn wait(&self, pid: u32) {
            assert!(ended(pid, Duration::from_secs(45)), "the switch script did not finish");
            assert!(!self.staging.join("switching").exists());
        }

        fn run(&self, change: impl FnOnce(&mut SwitchPlan)) {
            let pid = self.start(change, true);
            self.wait(pid);
        }

        /// `update-result.json` as the script wrote it, every key: `take_result` reads a missing `reverted` as false and
        /// fills in `updates`.
        fn raw_result(&self) -> serde_json::Value {
            serde_json::from_str(&read(&self.data, "update-result.json")).unwrap()
        }

        /// `update-result.json`, read with `take_result`, which deletes it.
        fn result(&self) -> SwitchResult {
            let text = fs::read_to_string(self.data.join("update-result.json")).ok();
            *self.result_text.borrow_mut() = text;
            take_result(&self.data).expect("a well-formed update-result.json")
        }

        /// `afterEach`: the switch's own error when the test failed, then every process it started stopped.
        fn end(self, failed: bool) {
            if failed
                && let Some(text) = self
                    .result_text
                    .borrow()
                    .clone()
                    .or_else(|| fs::read_to_string(self.data.join("update-result.json")).ok())
            {
                eprintln!("update-result.json: {text}");
            }
            for mut c in self.children.borrow_mut().drain(..) {
                let _ = c.kill();
                let _ = c.wait();
            }
            if let Ok(pid) = read_switching(&self.staging) {
                kill(pid);
            }
            for pid in pids_under(&self.dir) {
                kill(pid);
            }
            remove(&self.dir);
        }
    }

    fn read_switching(staging: &Path) -> Result<u32, ()> {
        fs::read_to_string(staging.join("switching"))
            .map_err(|_| ())?
            .trim()
            .parse()
            .map_err(|_| ())
    }

    fn until(check: impl Fn() -> bool) {
        let end = Instant::now() + Duration::from_secs(15);
        while Instant::now() < end {
            if check() {
                return;
            }
            thread::sleep(Duration::from_millis(200));
        }
        panic!("timed out");
    }

    fn saved_at_is_now(saved_at: &str) -> bool {
        let Ok(at) = chrono::DateTime::parse_from_rfc3339(saved_at) else {
            return false;
        };
        let at = SystemTime::from(at);
        SystemTime::now()
            .duration_since(at)
            .is_ok_and(|d| d < Duration::from_secs(60))
    }

    // ---- the tests ----

    fn swaps_the_install_folder_and_starts_the_new_version(t: &T) {
        t.run(|_| {});
        assert_eq!(read(&t.install, "v.txt"), RC6);
        assert_eq!(read(&t.old(), "v.txt"), RC5);
        assert!(!t.staging.join("app").exists());
        assert_eq!(
            t.raw_result(),
            serde_json::json!({
                "from": RC5, "to": RC6, "rollback": false, "ok": true, "reverted": false, "error": null,
                "updates": updates(),
            })
        );
        assert_eq!(
            t.result(),
            SwitchResult {
                from: RC5.into(),
                to: RC6.into(),
                rollback: false,
                ok: true,
                reverted: false,
                error: None,
                updates: Some(updates()),
            }
        );
        until(|| t.staging.join("started").exists());
        // the data stays on an update (R9.4)
        assert_eq!(read(&t.data, "settings.json"), SETTINGS);
    }

    fn backs_up_the_data_before_the_swap_without_caches(t: &T) {
        write(&t.data.join(r"projects\p\Cache\z"), "");
        write(&t.data.join(r"Code Cache\c"), "");
        write(&t.data.join("lockfile"), "");
        write(&t.data.join("update-result.json"), "{}");
        t.saved_copy(RC5, "2026-01-01T00:00:00.000Z", &[("stale.txt", "")]);
        t.run(|_| {});
        let b = t.data.join(r"backups").join(RC5);
        assert!(b.join(r"projects\p\runs\r\run.json").exists());
        assert!(b.join(r"projects\p\Cache\z").exists());
        assert!(b.join(r"Local Storage\y").exists());
        assert_eq!(read(&b, "settings.json"), SETTINGS);
        for left in [
            "Cache",
            "Code Cache",
            "lockfile",
            "update-result.json",
            "backups",
            "stale.txt",
        ] {
            assert!(!b.join(left).exists(), "{left}");
        }
        let meta: serde_json::Value = serde_json::from_str(&read(&b, "backup.json")).unwrap();
        assert_eq!(meta["version"], RC5);
        let saved_at = meta["savedAt"].as_str().unwrap();
        let form = regex::Regex::new(r"^\d{4}-\d\d-\d\dT\d\d:\d\d:\d\d\.\d{3}Z$").unwrap();
        assert!(form.is_match(saved_at), "{saved_at}");
        assert!(saved_at_is_now(saved_at), "{saved_at}");
    }

    fn restores_the_targets_saved_data_when_the_plan_says_so(t: &T) {
        write(&t.staging.join(r"app\v.txt"), RC4);
        t.saved_copy(
            RC4,
            "2026-01-01T00:00:00.000Z",
            &[("settings.json", "rc.4"), (r"Local Storage\old", "")],
        );
        t.run(|p| {
            p.to = RC4.into();
            p.rollback = true;
            p.restore = true;
        });
        let r = t.result();
        assert_eq!((r.to.as_str(), r.rollback, r.ok), (RC4, true, true));
        assert_eq!(read(&t.data, "settings.json"), "rc.4");
        assert!(t.data.join(r"Local Storage\old").exists());
        assert!(!t.data.join("projects").exists());
        assert!(!t.data.join("backup.json").exists());
        // backups\ itself untouched, plus the copy of the running version
        let backups = t.data.join("backups");
        assert_eq!(read(&backups.join(RC4), "settings.json"), "rc.4");
        assert!(backups.join(RC4).join("backup.json").exists());
        assert_eq!(read(&backups.join(RC5), "settings.json"), SETTINGS);
    }

    fn leaves_the_data_when_the_target_has_no_saved_copy(t: &T) {
        t.run(|p| p.restore = true);
        assert!(t.result().ok);
        assert_eq!(read(&t.data, "settings.json"), SETTINGS);
        assert!(t.data.join(r"projects\p\runs\r\run.json").exists());
    }

    // AU-26
    fn keeps_the_copies_of_the_3_most_recently_backed_up_versions(t: &T) {
        // saved in another order than their versions: the date decides
        t.saved_copy(RC2, "2026-03-01T00:00:00.000Z", &[]);
        t.saved_copy(RC3, "2026-01-01T00:00:00.000Z", &[]);
        t.saved_copy(RC4, "2026-02-01T00:00:00.000Z", &[]);
        t.run(|_| {});
        let kept: Vec<_> = [RC2, RC3, RC4, RC5]
            .into_iter()
            .filter(|v| t.data.join("backups").join(v).exists())
            .collect();
        assert_eq!(kept, [RC2, RC4, RC5]);
    }

    /// The checks of a rollback whose swap failed: everything as it was, the old version started again.
    fn assert_put_back(t: &T) {
        assert_eq!(read(&t.install, "v.txt"), RC5);
        assert!(!t.old().exists());
        assert_eq!(read(&t.staging.join("app"), "v.txt"), RC4);
        let r = t.result();
        assert_eq!((r.ok, r.reverted), (false, false));
        assert!(r.error.is_some());
        // the running version's data, put back from the copy just made
        assert_eq!(read(&t.data, "settings.json"), SETTINGS);
        assert!(t.data.join(r"projects\p\runs\r\run.json").exists());
        // the old version started again
        assert!(!pids_under(&t.install).is_empty());
    }

    fn rollback_with_a_held_file(t: &T, held: &Path) {
        write(&t.staging.join(r"app\v.txt"), RC4);
        t.saved_copy(RC4, "2026-01-01T00:00:00.000Z", &[("settings.json", "rc.4")]);
        let _held = hold(held);
        t.run(|p| {
            p.to = RC4.into();
            p.rollback = true;
            p.restore = true;
        });
        assert_put_back(t);
    }

    fn puts_the_old_folder_and_data_back_when_a_rename_fails(t: &T) {
        rollback_with_a_held_file(t, &t.install.join(r"resources\app.asar"));
    }

    fn retries_a_rename_while_a_file_is_held_for_a_moment(t: &T) {
        let log = t.dir.join("grace-switch.log");
        let held = hold(&t.install.join(r"resources\app.asar"));
        let pid = t.start(|_| {}, true);
        // released only once a try has failed, so the switch goes on after a failed rename
        until(|| log.exists());
        drop(held);
        t.wait(pid);
        let r = t.result();
        assert_eq!((r.ok, r.error), (true, None));
        assert_eq!(read(&t.install, "v.txt"), RC6);
        assert_eq!(read(&t.old(), "v.txt"), RC5);
        let line =
            regex::Regex::new(r"^\S+ moving .+Grace \[dir\] Zoë to .+Grace \[dir\] Zoë\.old failed: .+\r\n").unwrap();
        let text = fs::read_to_string(&log).unwrap();
        assert!(line.is_match(&text), "{text}");
    }

    fn puts_the_old_folder_back_when_the_second_rename_fails(t: &T) {
        rollback_with_a_held_file(t, &t.staging.join(r"app\resources\app.asar"));
    }

    fn stops_before_the_swap_when_the_backup_fails(t: &T) {
        let _held = hold(&t.data.join("settings.json"));
        t.run(|_| {});
        assert_eq!(read(&t.install, "v.txt"), RC5);
        assert!(!t.old().exists());
        let r = t.result();
        assert_eq!((r.ok, r.reverted), (false, false));
        assert!(
            r.error.as_deref().is_some_and(|e| e.contains("robocopy")),
            "{:?}",
            r.error
        );
        // no half copy left behind
        assert!(!t.data.join("backups").join(RC5).exists());
        assert!(!pids_under(&t.install).is_empty());
    }

    fn gives_up_when_grace_does_not_exit(t: &T) {
        let pid = t.start(|p| p.exit_timeout_sec = 2, false);
        t.wait(pid);
        let r = t.result();
        assert_eq!((r.ok, r.reverted), (false, false));
        assert_eq!(read(&t.install, "v.txt"), RC5);
        assert!(!t.old().exists());
        assert!(t.staging.join(r"app\Grace.exe").exists());
        assert!(!t.data.join("backups").exists());
    }

    fn refuses_a_leftover_that_is_not_a_grace_folder(t: &T, suffix: &str) {
        let mine = beside(&t.install, suffix);
        write(&mine.join("mine.txt"), "mine");
        t.run(|_| {});
        let r = t.result();
        assert_eq!((r.ok, r.reverted), (false, false));
        assert_eq!(
            r.error.unwrap(),
            format!(
                "{}{suffix} is in the way and Grace didn't make it; move or rename it, then try again",
                t.install.display()
            )
        );
        assert_eq!(read(&mine, "mine.txt"), "mine");
        assert_eq!(read(&t.install, "v.txt"), RC5);
        assert!(t.staging.join(r"app\Grace.exe").exists());
        assert!(!t.data.join("backups").exists());
        // the old version started again
        assert!(!pids_under(&t.install).is_empty());
    }

    fn refuses_a_old_that_is_not_a_grace_folder(t: &T) {
        refuses_a_leftover_that_is_not_a_grace_folder(t, ".old");
    }

    fn refuses_a_failed_that_is_not_a_grace_folder(t: &T) {
        refuses_a_leftover_that_is_not_a_grace_folder(t, ".failed");
    }

    fn removes_a_old_left_by_an_earlier_switch(t: &T) {
        write(&t.old().join(r"resources\app-files.json"), "[]");
        write(&t.old().join("left.txt"), "");
        t.run(|_| {});
        let r = t.result();
        assert_eq!((r.ok, r.error), (true, None));
        assert_eq!(read(&t.old(), "v.txt"), RC5);
        assert!(!t.old().join("left.txt").exists());
    }

    fn waits_for_a_grace_started_during_the_backup_to_quit_before_the_swap(t: &T) {
        // the backup retries a held file for about 2 s: time to start a Grace after the exit wait
        let held = hold(&t.data.join("settings.json"));
        let pid = t.start(|_| {}, true);
        until(|| t.data.join("backups").join(RC5).exists());
        // it shows its message, then quits by itself a few seconds later
        t.spawn(&t.install.join("Grace.exe"), &t.install, &[(LIFE_MS, "3000")]);
        drop(held);
        t.wait(pid);
        let r = t.result();
        assert_eq!((r.ok, r.error), (true, None));
        assert_eq!(read(&t.install, "v.txt"), RC6);
    }

    fn leaves_a_held_old_whole_never_without_its_file_list(t: &T) {
        let old = t.old();
        write(&old.join(r"resources\app-files.json"), "[]");
        // removed after resources\ in place, so the file list would go first
        write(&old.join("zz.txt"), "");
        let _held = hold(&old.join("zz.txt"));
        t.run(|_| {});
        let r = t.result();
        assert_eq!((r.ok, r.reverted), (false, false));
        assert!(old.join(r"resources\app-files.json").exists());
        assert_eq!(read(&t.install, "v.txt"), RC5);
        assert!(!pids_under(&t.install).is_empty());
    }

    fn removes_a_failed_left_by_an_earlier_switch_when_it_switches_back(t: &T) {
        write(&t.failed().join(r"resources\app-files.json"), "[]");
        write(&t.failed().join("left.txt"), "");
        write(&t.staging.join(r"app\noStart.flag"), "");
        t.run(|p| p.start_timeout_sec = 3);
        let r = t.result();
        assert_eq!((r.ok, r.reverted), (false, true));
        assert_eq!(read(&t.failed(), "v.txt"), RC6);
        assert!(!t.failed().join("left.txt").exists());
    }

    fn puts_the_new_version_back_in_staging_when_an_earlier_failed_cannot_be_moved(t: &T) {
        write(&t.failed().join(r"resources\app-files.json"), "[]");
        write(&t.staging.join(r"app\noStart.flag"), "");
        // a process whose current folder is .failed keeps Windows from moving it: a stand-in outside the install
        let holder = t.dir.join("holder");
        t.app(&holder, RC5);
        t.spawn(&holder.join("Grace.exe"), &t.failed(), &[]);
        // the move is retried for exitTimeoutSec (10 s) first
        t.run(|p| p.start_timeout_sec = 3);
        let r = t.result();
        assert_eq!((r.ok, r.reverted), (false, true));
        let clearing = regex::Regex::new(r"clearing .*\.failed failed").unwrap();
        assert!(
            clearing.is_match(r.error.as_deref().unwrap_or_default()),
            "{:?}",
            r.error
        );
        assert_eq!(read(&t.install, "v.txt"), RC5);
        assert_eq!(read(&t.staging.join("app"), "v.txt"), RC6);
    }

    fn writes_update_result_json_and_backup_json_without_a_byte_order_mark(t: &T) {
        t.run(|_| {});
        assert_ne!(fs::read(t.data.join("update-result.json")).unwrap()[0], 0xef);
        assert_ne!(
            fs::read(t.data.join("backups").join(RC5).join("backup.json")).unwrap()[0],
            0xef
        );
    }

    fn switches_back_when_the_new_version_does_not_start_in_time(t: &T) {
        write(&t.staging.join(r"app\noStart.flag"), "");
        // the new version's saved data, restored before the swap, must go again
        t.saved_copy(RC6, "2026-01-01T00:00:00.000Z", &[("settings.json", "rc.6")]);
        // files left by an earlier try prove nothing about this one
        write(&t.staging.join("started"), "");
        write(&t.staging.join("switching"), "999999");
        t.run(|p| {
            p.restore = true;
            p.start_timeout_sec = 3;
        });
        assert_eq!(read(&t.install, "v.txt"), RC5);
        assert_eq!(read(&t.failed(), "v.txt"), RC6);
        assert!(!t.old().exists());
        // data put back from backups\1.0.0-rc.5
        assert_eq!(read(&t.data, "settings.json"), SETTINGS);
        assert!(t.data.join(r"projects\p\runs\r\run.json").exists());
        assert_eq!(
            t.raw_result(),
            serde_json::json!({
                "from": RC5, "to": RC6, "rollback": false, "ok": false, "reverted": true,
                "error": "1.0.0-rc.6 didn't start within 2 minutes", "updates": updates(),
            })
        );
        assert_eq!(
            t.result(),
            SwitchResult {
                from: RC5.into(),
                to: RC6.into(),
                rollback: false,
                ok: false,
                reverted: true,
                error: Some("1.0.0-rc.6 didn't start within 2 minutes".into()),
                updates: Some(updates()),
            }
        );
        // the new version stopped, the old one started again
        assert!(pids_under(&t.failed()).is_empty());
        assert!(!pids_under(&t.install).is_empty());
    }

    fn switches_back_at_once_when_the_new_version_quits_without_starting(t: &T) {
        write(&t.staging.join(r"app\die.flag"), "");
        let start = Instant::now();
        t.run(|p| p.start_timeout_sec = 40);
        assert!(start.elapsed() < Duration::from_secs(20));
        assert_eq!(read(&t.install, "v.txt"), RC5);
        let r = t.result();
        assert_eq!((r.ok, r.reverted), (false, true));
        // reverted: Grace saves it as failed, as after a timeout (R10.6)
        assert_eq!(r.error.as_deref(), Some("1.0.0-rc.6 quit right after starting"));
    }

    fn deletes_old_backups_only_after_the_new_version_started(t: &T) {
        write(&t.staging.join(r"app\noStart.flag"), "");
        t.saved_copy(RC2, "2026-01-01T00:00:00.000Z", &[]);
        t.saved_copy(RC3, "2026-02-01T00:00:00.000Z", &[]);
        t.saved_copy(RC4, "2026-03-01T00:00:00.000Z", &[]);
        t.run(|p| p.start_timeout_sec = 3);
        let r = t.result();
        assert_eq!((r.ok, r.reverted), (false, true));
        for v in [RC2, RC3, RC4, RC5] {
            assert!(t.data.join("backups").join(v).join("backup.json").exists(), "{v}");
        }
    }

    fn keeps_a_version_installed_when_the_old_folder_cannot_be_put_back(t: &T) {
        write(&t.staging.join(r"app\noStart.flag"), "");
        let old = t.old();
        let pid = t.start(|p| p.start_timeout_sec = 5, true);
        until(|| old.join(r"resources\app.asar").exists());
        let _held = hold(&old.join(r"resources\app.asar"));
        t.wait(pid);
        assert_eq!(read(&t.install, "v.txt"), RC6);
        assert_eq!(read(&old, "v.txt"), RC5);
        let r = t.result();
        assert_eq!((r.ok, r.reverted), (false, true));
        // the failure to undo is reported: Grace must not say the old version is back
        let error = regex::Regex::new(
            r"^1\.0\.0-rc\.6 didn't start within 2 minutes; putting 1\.0\.0-rc\.5 back failed: .+, so 1\.0\.0-rc\.6 stays installed$",
        )
        .unwrap();
        assert!(error.is_match(r.error.as_deref().unwrap_or_default()), "{:?}", r.error);
        assert_eq!(read(&t.data, "settings.json"), SETTINGS);
    }

    fn writes_a_failure_result_when_something_unexpected_fails_before_the_swap(t: &T) {
        let old = t.grace();
        // a wait no date can hold: `AddSeconds` throws, where the TypeScript test gave a word for a number
        let p = SwitchPlan {
            exit_timeout_sec: u64::MAX,
            ..t.plan(old)
        };
        // the script fails at once, so it may be done before the launcher sees `switching`: then Grace is told it
        // did not start and stays, which is what it should do either way
        if let Err(e) = start_switch(&p, t.env.clone()) {
            assert!(e.contains("did not start"), "{e}");
        }
        until(|| t.data.join("update-result.json").exists() && !t.staging.join("switching").exists());
        let r = t.result();
        assert_eq!((r.ok, r.reverted), (false, false));
        assert!(r.error.is_some());
        assert_eq!(read(&t.install, "v.txt"), RC5);
        assert!(t.staging.join(r"app\Grace.exe").exists());
    }

    fn removes_an_old_copys_backup_json_first(t: &T) {
        t.saved_copy(RC2, "2026-01-01T00:00:00.000Z", &[("a.txt", "")]);
        t.saved_copy(RC3, "2026-02-01T00:00:00.000Z", &[]);
        t.saved_copy(RC4, "2026-03-01T00:00:00.000Z", &[]);
        let copy = t.data.join("backups").join(RC2);
        let _held = hold(&copy.join("a.txt"));
        t.run(|_| {});
        assert!(t.result().ok);
        assert!(copy.join("a.txt").exists());
        assert!(!copy.join("backup.json").exists());
    }

    /// #160: a process's Path is a script property that asks the process on each read: one that exits as Get-Grace
    /// lists it has no path at a second read, and a method called on it throws.
    fn get_grace_reads_each_processs_path_once(_: &T) {
        let get_grace = regex::Regex::new(r"(?ms)^function Get-Grace \{.*?^\}").unwrap();
        let get_grace = get_grace.find(SCRIPT).unwrap().as_str();
        let command = format!(
            r#"$ErrorActionPreference = 'Stop'
Set-StrictMode -Version 2
$install = 'C:\grace'
$script:reads = 0
function Get-Process {{
  $p = New-Object PSObject
  $p | Add-Member -MemberType ScriptProperty -Name Path -Value {{
    $script:reads++
    if ($script:reads -eq 1) {{ 'C:\grace\Grace.exe' }}
  }}
  $p
}}
{get_grace}
@(Get-Grace).Count"#
        );
        let out = Command::new(powershell())
            .args(["-NoProfile", "-NonInteractive", "-Command", &command])
            .creation_flags(CREATE_NO_WINDOW.0)
            .stdin(Stdio::null())
            .output()
            .unwrap();
        assert_eq!(
            String::from_utf8_lossy(&out.stdout).trim(),
            "1",
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
    }

    /// A job that kills what is in it when closed; `breakaway` lets a process started from it leave it.
    fn job(breakaway: bool) -> HANDLE {
        let mut flags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
        if breakaway {
            flags |= JOB_OBJECT_LIMIT_BREAKAWAY_OK;
        }
        // SAFETY: plain Win32 calls on a handle made here; `info` lives across the call that reads it.
        unsafe {
            let job = CreateJobObjectW(None, PCWSTR::null()).unwrap();
            let mut info = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
            info.BasicLimitInformation.LimitFlags = flags;
            SetInformationJobObject(
                job,
                JobObjectExtendedLimitInformation,
                (&raw const info).cast(),
                size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
            )
            .unwrap();
            job
        }
    }

    /// Starts the Grace that hands over in `job`, before it starts anything, and lets it start the switch. Returns
    /// the script's id and whether the script is in `job`.
    fn hand_over_in(t: &T, job: HANDLE) -> (u32, bool) {
        let mut grace = Command::new(t.install.join("Grace.exe"))
            .current_dir(&t.install)
            .env_clear()
            .envs(t.env.iter().map(|(k, v)| (k.as_os_str(), v.as_os_str())))
            .env(STAND_IN, "handover")
            .env(DATA, &t.data)
            .creation_flags(CREATE_NO_WINDOW.0)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        // SAFETY: both handles are open: the job's until the caller closes it, the child's while `grace` lives.
        unsafe { AssignProcessToJobObject(job, HANDLE(grace.as_raw_handle())) }.unwrap();
        writeln!(grace.stdin.take().unwrap(), "go").unwrap();
        let mut said = String::new();
        BufReader::new(grace.stdout.take().unwrap())
            .read_line(&mut said)
            .unwrap();
        t.children.borrow_mut().push(grace);
        assert_eq!(said.trim(), "started");
        let pid: u32 = read(&t.staging, "switching").parse().unwrap();
        let script = open(pid, PROCESS_QUERY_LIMITED_INFORMATION).expect("the script runs");
        let mut in_job = BOOL(0);
        // SAFETY: both handles are open; `in_job` outlives the call.
        unsafe { IsProcessInJob(script.0, Some(job), &mut in_job) }.unwrap();
        (pid, in_job.as_bool())
    }

    /// Not in the TypeScript tests: Grace's Java runs in a job that ends with Grace (`karate::process`), and Grace
    /// itself may run in one (some terminals, CI). The script must outlive it: the Grace that hands over runs here in a
    /// job that kills what is in it when closed, and the job is closed once the script has started.
    fn outlives_the_job_of_the_grace_that_hands_over(t: &T) {
        let job = job(true);
        let (pid, in_job) = hand_over_in(t, job);
        assert!(!in_job, "the script is in the job of the Grace that started it");
        // SAFETY: the job's handle is closed once, here: it kills the Grace that handed over.
        unsafe { CloseHandle(job) }.unwrap();
        t.wait(pid);
        let r = t.result();
        assert_eq!((r.ok, r.error), (true, None));
        assert_eq!(read(&t.install, "v.txt"), RC6);
    }

    /// Not in the TypeScript tests: in a job that forbids leaving it, the script still starts, inside that job.
    fn starts_in_a_job_that_forbids_leaving_it(t: &T) {
        let job = job(false);
        let (pid, in_job) = hand_over_in(t, job);
        assert!(in_job);
        // SAFETY: the job's handle is closed once, here: it ends the Grace that handed over and the script with it.
        unsafe { CloseHandle(job) }.unwrap();
        assert!(ended(pid, Duration::from_secs(10)));
    }

    // ---- the harness ----

    type Test = (&'static str, fn(&T));

    const TESTS: &[Test] = &[
        (
            "swaps the install folder and starts the new version",
            swaps_the_install_folder_and_starts_the_new_version,
        ),
        (
            "backs up the data before the swap, without caches (R9.1)",
            backs_up_the_data_before_the_swap_without_caches,
        ),
        (
            "restores the target's saved data when the plan says so (R9.3)",
            restores_the_targets_saved_data_when_the_plan_says_so,
        ),
        (
            "leaves the data when the target has no saved copy (R9.3)",
            leaves_the_data_when_the_target_has_no_saved_copy,
        ),
        (
            "keeps the copies of the 3 most recently backed-up versions (R9.5, AU-26)",
            keeps_the_copies_of_the_3_most_recently_backed_up_versions,
        ),
        (
            "puts the old folder and data back when a rename fails (R10.4)",
            puts_the_old_folder_and_data_back_when_a_rename_fails,
        ),
        (
            "retries a rename while a file is held for a moment (#145)",
            retries_a_rename_while_a_file_is_held_for_a_moment,
        ),
        (
            "puts the old folder back when the second rename fails (R10.4)",
            puts_the_old_folder_back_when_the_second_rename_fails,
        ),
        (
            "stops before the swap when the backup fails (R9.6)",
            stops_before_the_swap_when_the_backup_fails,
        ),
        (
            "gives up when Grace does not exit (R10.2)",
            gives_up_when_grace_does_not_exit,
        ),
        (
            "refuses a .old that is not a Grace folder and changes nothing",
            refuses_a_old_that_is_not_a_grace_folder,
        ),
        (
            "refuses a .failed that is not a Grace folder and changes nothing",
            refuses_a_failed_that_is_not_a_grace_folder,
        ),
        (
            "removes a .old left by an earlier switch",
            removes_a_old_left_by_an_earlier_switch,
        ),
        (
            "waits for a Grace started during the backup to quit before the swap (R10.9)",
            waits_for_a_grace_started_during_the_backup_to_quit_before_the_swap,
        ),
        (
            "leaves a held .old whole, never without its file list (R10.8)",
            leaves_a_held_old_whole_never_without_its_file_list,
        ),
        (
            "removes a .failed left by an earlier switch when it switches back",
            removes_a_failed_left_by_an_earlier_switch_when_it_switches_back,
        ),
        (
            "puts the new version back in staging when an earlier .failed cannot be moved",
            puts_the_new_version_back_in_staging_when_an_earlier_failed_cannot_be_moved,
        ),
        (
            "writes update-result.json and backup.json without a byte order mark",
            writes_update_result_json_and_backup_json_without_a_byte_order_mark,
        ),
        (
            "switches back when the new version does not start in time (R10.6)",
            switches_back_when_the_new_version_does_not_start_in_time,
        ),
        (
            "switches back at once when the new version quits without starting (R10.6)",
            switches_back_at_once_when_the_new_version_quits_without_starting,
        ),
        (
            "deletes old backups only after the new version started (R9.5)",
            deletes_old_backups_only_after_the_new_version_started,
        ),
        (
            "keeps a version installed when the old folder cannot be put back",
            keeps_a_version_installed_when_the_old_folder_cannot_be_put_back,
        ),
        (
            "writes a failure result when something unexpected fails before the swap",
            writes_a_failure_result_when_something_unexpected_fails_before_the_swap,
        ),
        (
            "removes an old copy's backup.json first: a half-removed copy is never trusted",
            removes_an_old_copys_backup_json_first,
        ),
        (
            "Get-Grace reads each process's path once (#160)",
            get_grace_reads_each_processs_path_once,
        ),
        (
            "outlives the job of the Grace that hands over",
            outlives_the_job_of_the_grace_that_hands_over,
        ),
        (
            "starts in a job that forbids leaving it",
            starts_in_a_job_that_forbids_leaving_it,
        ),
    ];

    /// Runs the tests one at a time, those whose name holds the first argument that is not a flag; `--list` lists
    /// them as libtest does.
    fn harness() {
        let args: Vec<String> = std::env::args().skip(1).collect();
        // libtest's filter, `--skip <name>` and `--exact`; the value of `--format`, `--test-threads` and the like is no filter
        let mut filters = Vec::new();
        let mut skips = Vec::new();
        let mut it = args.iter();
        while let Some(a) = it.next() {
            match a.as_str() {
                "--skip" => skips.extend(it.next().cloned()),
                "--format" | "--test-threads" | "--color" | "-Z" | "--logfile" | "--report-time" => {
                    it.next();
                }
                _ if !a.starts_with('-') => filters.push(a.clone()),
                _ => {}
            }
        }
        let exact = args.iter().any(|a| a == "--exact");
        let matches = |name: &str, f: &String| if exact { name == f } else { name.contains(f.as_str()) };
        let tests: Vec<&Test> = TESTS
            .iter()
            .filter(|(name, _)| filters.is_empty() || filters.iter().any(|f| matches(name, f)))
            .filter(|(name, _)| !skips.iter().any(|s| matches(name, s)))
            .collect();
        if args.iter().any(|a| a == "--list") {
            for (name, _) in &tests {
                println!("{name}: test");
            }
            return;
        }
        // a run stopped during a test leaves its folder behind: remove those of runs over an hour old
        let temp = std::env::temp_dir();
        for entry in fs::read_dir(&temp).into_iter().flatten().flatten() {
            let old = entry
                .metadata()
                .and_then(|m| m.modified())
                .ok()
                .and_then(|m| m.elapsed().ok());
            if entry.file_name().to_string_lossy().starts_with("grace-switch-")
                && old.is_some_and(|o| o > Duration::from_secs(3600))
            {
                let _ = fs::remove_dir_all(entry.path());
            }
        }
        let root = tempfile::Builder::new()
            .prefix("grace-switch-")
            .tempdir()
            .unwrap()
            .keep();
        let count = tests.len();
        println!("\nrunning {count} tests");
        let started = Instant::now();
        let mut failed = Vec::new();
        for (name, test) in tests {
            let t = T::new(&root);
            let at = Instant::now();
            let ok = panic::catch_unwind(AssertUnwindSafe(|| test(&t))).is_ok();
            t.end(!ok);
            println!(
                "test {name} ... {} ({:.1} s)",
                if ok { "ok" } else { "FAILED" },
                at.elapsed().as_secs_f64()
            );
            if !ok {
                failed.push(*name);
            }
        }
        remove(&root);
        println!(
            "\ntest result: {}. {} passed; {} failed; finished in {:.1} s",
            if failed.is_empty() { "ok" } else { "FAILED" },
            count - failed.len(),
            failed.len(),
            started.elapsed().as_secs_f64()
        );
        if !failed.is_empty() {
            for name in failed {
                println!("    {name}");
            }
            std::process::exit(101);
        }
    }
}
