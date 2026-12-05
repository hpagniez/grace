//! `src/main/updates/startup.test.ts`, test for test, on slice 1's fixtures where the script's own bytes matter. Each
//! test works in a temporary folder of its own, never beside a real install.
use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::process::{Child, Command};
use std::time::{Duration, SystemTime};

use serde_json::{Value, json};
use tempfile::TempDir;

use super::*;
use crate::model::updates::{Channel, UpdateSettings};
use crate::model::version::parse_version;

const BOM: &str = "\u{feff}";

fn v(s: &str) -> Option<crate::model::version::Version> {
    parse_version(s)
}

fn carried() -> UpdateSettings {
    UpdateSettings {
        channel: Some(Channel::Prerelease),
        check_at_startup: false,
        auto_update: true,
        skipped: v("1.0.0-rc.4"),
        failed: None,
        last_checked: Some("2026-10-28T10:00:00.000Z".into()),
    }
}

fn restored() -> UpdateSettings {
    UpdateSettings {
        channel: Some(Channel::Stable),
        check_at_startup: true,
        auto_update: false,
        skipped: None,
        failed: None,
        last_checked: None,
    }
}

fn ok(from: &str, to: &str) -> SwitchResult {
    SwitchResult {
        from: from.into(),
        to: to.into(),
        rollback: false,
        ok: true,
        reverted: false,
        error: None,
        updates: Some(carried()),
    }
}

fn failed(from: &str, to: &str, error: &str) -> SwitchResult {
    SwitchResult {
        ok: false,
        error: Some(error.into()),
        ..ok(from, to)
    }
}

/// A result as the script writes it: the TypeScript tests' `JSON.stringify` of a `SwitchResult`.
fn json_of(r: &SwitchResult) -> Value {
    let updates = r.updates.as_ref().map(|u| serde_json::to_value(u).unwrap());
    json!({
        "from": r.from, "to": r.to, "rollback": r.rollback, "ok": r.ok, "reverted": r.reverted,
        "error": r.error, "updates": updates,
    })
}

fn fixture(name: &str) -> Vec<u8> {
    fs::read(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../test/fixtures/updates")
            .join(name),
    )
    .unwrap()
}

/// A process that waits until it is killed, reading its input, which never ends; in `dir` when given, which it then
/// holds the way Windows does (`holdFolder`). Returns once the process runs, not once it is started: it opens its
/// working folder while it starts, so a move right after the start usually wins the race.
#[cfg(windows)]
fn waiting(dir: Option<&Path>) -> Child {
    use std::io::{BufRead, BufReader};
    use std::process::Stdio;
    let mut cmd = Command::new(Path::new(&std::env::var_os("SystemRoot").unwrap()).join(r"System32\cmd.exe"));
    cmd.args(["/d", "/c", "echo ready&set /p x="]);
    if let Some(dir) = dir {
        cmd.current_dir(dir);
    }
    let mut c = cmd.stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().unwrap();
    let mut line = String::new();
    BufReader::new(c.stdout.as_mut().unwrap()).read_line(&mut line).unwrap();
    assert_eq!(line.trim(), "ready");
    c
}

/// A process that has exited, kept so its id cannot be given to another one while a test holds it: on Windows its
/// handle stays open, the case of a script that ended while something still holds it.
struct Ended(Child);

impl Ended {
    fn id(&self) -> u32 {
        self.0.id()
    }
}

fn dead() -> Ended {
    let mut c = if cfg!(windows) {
        Command::new(Path::new(&std::env::var_os("SystemRoot").unwrap()).join(r"System32\cmd.exe"))
            .args(["/c", "exit"])
            .spawn()
            .unwrap()
    } else {
        Command::new("true").spawn().unwrap()
    };
    c.wait().unwrap();
    Ended(c)
}

mod results {
    use super::*;

    #[test]
    fn words_the_notices() {
        assert_eq!(
            result_notice(&ok("1.0.0-rc.5", "1.0.0-rc.6"), "1.0.0-rc.6"),
            "Updated to 1.0.0-rc.6."
        );
        let back = SwitchResult {
            rollback: true,
            ..ok("1.0.0-rc.6", "1.0.0-rc.5")
        };
        assert_eq!(result_notice(&back, "1.0.0-rc.5"), "Rolled back to 1.0.0-rc.5.");
        assert_eq!(
            result_notice(&failed("1.0.0-rc.5", "1.0.0-rc.6", "a file is in use"), "1.0.0-rc.5"),
            "Couldn't switch to 1.0.0-rc.6: a file is in use. You are still on 1.0.0-rc.5."
        );
        // not in the TypeScript: a result with no error names none
        let unknown = SwitchResult {
            error: None,
            ..failed("1.0.0-rc.5", "1.0.0-rc.6", "")
        };
        assert_eq!(
            result_notice(&unknown, "1.0.0-rc.5"),
            "Couldn't switch to 1.0.0-rc.6: an unknown error. You are still on 1.0.0-rc.5."
        );
    }

    #[test]
    fn does_not_claim_the_old_version_when_the_new_one_stayed_installed() {
        assert_eq!(
            result_notice(&failed("1.0.0-rc.5", "1.0.0-rc.6", "x"), "1.0.0-rc.6"),
            "Couldn't switch to 1.0.0-rc.6 cleanly: x. You are on 1.0.0-rc.6."
        );
    }

    #[test]
    fn holds_a_rollback_carried_settings_auto_update_off_from_skipped() {
        let r = SwitchResult {
            rollback: true,
            ..ok("1.0.0-rc.6", "1.0.0-rc.5")
        };
        assert_eq!(
            settings_after(&r, &restored()),
            UpdateSettings {
                auto_update: false,
                skipped: v("1.0.0-rc.6"),
                ..carried()
            }
        );
    }

    #[test]
    fn carries_the_settings_over_an_update_that_restored_saved_data() {
        assert_eq!(settings_after(&ok("1.0.0-rc.5", "1.0.0-rc.6"), &restored()), carried());
    }

    #[test]
    fn keeps_the_current_settings_after_a_failure_and_remembers_a_version_that_did_not_start() {
        let f = failed("1.0.0-rc.5", "1.0.0-rc.6", "x");
        assert_eq!(settings_after(&f, &restored()), restored());
        let reverted = SwitchResult { reverted: true, ..f };
        assert_eq!(
            settings_after(&reverted, &restored()),
            UpdateSettings {
                failed: v("1.0.0-rc.6"),
                ..restored()
            }
        );
    }

    mod take_result {
        use super::*;

        fn file(dir: &TempDir) -> PathBuf {
            dir.path().join("update-result.json")
        }

        #[test]
        fn reads_a_result_with_a_bom_and_deletes_it() {
            let dir = TempDir::new().unwrap();
            let r = ok("1.0.0-rc.5", "1.0.0-rc.6");
            fs::write(file(&dir), format!("{BOM}{}", json_of(&r))).unwrap();
            assert_eq!(take_result(dir.path()), Some(r));
            assert!(!file(&dir).exists());
        }

        #[test]
        fn reads_a_result_without_reverted_which_r10_5_does_not_list_as_not_reverted() {
            let dir = TempDir::new().unwrap();
            let r = failed("1.0.0-rc.5", "1.0.0-rc.6", "x");
            let mut j = json_of(&r);
            j.as_object_mut().unwrap().remove("reverted");
            fs::write(file(&dir), j.to_string()).unwrap();
            assert_eq!(take_result(dir.path()), Some(r));
        }

        #[test]
        fn is_none_without_a_file() {
            let dir = TempDir::new().unwrap();
            assert_eq!(take_result(dir.path()), None);
        }

        #[test]
        fn is_none_and_deleted_when_malformed() {
            let good = json_of(&ok("1.0.0-rc.5", "1.0.0-rc.6"));
            let with = |k: &str, x: Option<Value>| {
                let mut j = good.clone();
                match x {
                    Some(x) => j[k] = x,
                    None => {
                        j.as_object_mut().unwrap().remove(k);
                    }
                }
                j.to_string()
            };
            let cases = [
                ("not JSON", "{oops".to_owned()),
                ("not an object", "[1]".to_owned()),
                ("a bad version", with("to", Some(json!("1.0")))),
                ("a string for a boolean", with("ok", Some(json!("yes")))),
                ("a missing field", with("rollback", None)),
                ("a reverted that is not a boolean", with("reverted", Some(json!("no")))),
                ("an error that is not text", with("error", Some(json!(3)))),
                // not in the TypeScript: JSON has no `undefined`, so only a missing `reverted` defaults, and a missing
                // `error` is no error's text
                ("a null reverted", with("reverted", Some(Value::Null))),
                ("a missing error", with("error", None)),
            ];
            let dir = TempDir::new().unwrap();
            for (name, text) in cases {
                fs::write(file(&dir), text).unwrap();
                assert_eq!(take_result(dir.path()), None, "{name}");
                assert!(!file(&dir).exists(), "{name}");
            }
        }

        #[test]
        fn reads_the_carried_update_settings_with_the_shared_rules_and_none_as_none() {
            let dir = TempDir::new().unwrap();
            let r = json_of(&ok("1.0.0-rc.5", "1.0.0-rc.6"));
            let with = |updates: Value| {
                let mut j = r.clone();
                j["updates"] = updates;
                fs::write(file(&dir), j.to_string()).unwrap();
                take_result(dir.path()).unwrap().updates
            };
            // a channel that is not valid, or null as a plan carries one not picked, reads as not picked
            assert_eq!(
                with(json!({"channel": "nightly", "skipped": "soon"})),
                Some(UpdateSettings::default())
            );
            assert_eq!(with(json!({"channel": null})), Some(UpdateSettings::default()));
            assert_eq!(with(serde_json::to_value(carried()).unwrap()), Some(carried()));
            for updates in [Value::Null, json!([]), json!(["stable"])] {
                assert_eq!(with(updates.clone()), None, "{updates}");
            }
        }

        /// Not in the TypeScript: the result as Windows PowerShell 5.1's `ConvertTo-Json` writes it (slice 1).
        #[test]
        fn reads_the_scripts_own_results() {
            let dir = TempDir::new().unwrap();
            let carried = UpdateSettings {
                channel: None,
                check_at_startup: true,
                auto_update: true,
                skipped: v("1.0.0-rc.7"),
                failed: None,
                last_checked: Some("2026-12-04T10:00:00.000Z".into()),
            };
            fs::write(file(&dir), fixture("update-result.json")).unwrap();
            assert_eq!(
                take_result(dir.path()),
                Some(SwitchResult {
                    from: "1.0.0-rc.8".into(),
                    to: "1.0.0-rc.9".into(),
                    rollback: false,
                    ok: false,
                    reverted: true,
                    error: Some("1.0.0-rc.9 didn't start within 2 minutes".into()),
                    updates: Some(carried.clone()),
                })
            );
            fs::write(file(&dir), fixture("update-result-ok.json")).unwrap();
            let r = take_result(dir.path()).unwrap();
            assert!(r.ok && !r.reverted && r.error.is_none(), "{r:?}");
            assert_eq!(r.updates, Some(carried));
        }
    }
}

/// A Grace install in a temporary folder: `<root>\Grace`, its staging folder `<root>\Grace.update` made.
struct Disk {
    root: TempDir,
    install: PathBuf,
    staging: PathBuf,
}

impl Disk {
    fn new() -> Disk {
        let root = TempDir::new().unwrap();
        let install = root.path().join("Grace");
        let staging = root.path().join("Grace.update");
        fs::create_dir(&staging).unwrap();
        Disk { root, install, staging }
    }

    fn switching(&self) -> PathBuf {
        self.staging.join("switching")
    }

    fn write_switching(&self, text: impl AsRef<[u8]>) {
        fs::write(self.switching(), text).unwrap();
    }

    /// Sets the `switching` file's modified time `by` back.
    fn age(&self, by: Duration) {
        File::options()
            .write(true)
            .open(self.switching())
            .unwrap()
            .set_modified(SystemTime::now() - by)
            .unwrap();
    }

    fn plan(&self, to: &str) {
        fs::write(self.staging.join("plan.json"), json!({ "to": to }).to_string()).unwrap();
    }

    fn old(&self) -> PathBuf {
        self.root.path().join("Grace.old")
    }

    fn aside(&self) -> PathBuf {
        self.root.path().join("Grace.failed")
    }

    /// What a switch of this install leaves: both folders, and its plan in the staging folder.
    fn leftovers(&self) {
        grace_folder(&self.old());
        grace_folder(&self.aside());
        self.plan_for(&self.install.to_string_lossy());
        fs::write(self.staging.join("Grace-win32-x64-1.0.0-rc.6.zip"), "partial").unwrap();
    }

    fn plan_for(&self, install: &str) {
        fs::write(
            self.staging.join("plan.json"),
            json!({ "to": "1.0.0-rc.6", "installDir": install }).to_string(),
        )
        .unwrap();
    }
}

/// A Grace install: its file list is inside.
fn grace_folder(dir: &Path) {
    fs::create_dir_all(dir.join("resources")).unwrap();
    fs::write(dir.join("resources").join("app-files.json"), "[]").unwrap();
}

const SECOND: Duration = Duration::from_secs(1);
const MINUTE: Duration = Duration::from_secs(60);

mod switch_in_progress {
    use super::*;

    #[test]
    fn sees_a_live_switch_and_ignores_a_dead_one() {
        let d = Disk::new();
        d.plan("1.0.0-rc.6");
        d.write_switching(std::process::id().to_string());
        assert!(switch_in_progress(&d.install, "1.0.0-rc.5"));
        let gone = dead();
        d.write_switching(gone.id().to_string());
        assert!(!switch_in_progress(&d.install, "1.0.0-rc.5"));
    }

    #[test]
    fn never_stops_the_version_the_plan_installs() {
        let d = Disk::new();
        d.plan("1.0.0-rc.6");
        d.write_switching(std::process::id().to_string());
        assert!(!switch_in_progress(&d.install, "1.0.0-rc.6"));
    }

    #[test]
    fn counts_a_live_switch_whose_plan_cannot_be_read() {
        let d = Disk::new();
        d.write_switching(std::process::id().to_string());
        assert!(switch_in_progress(&d.install, "1.0.0-rc.6"));
    }

    #[test]
    fn is_false_without_a_switching_file_or_a_staging_folder() {
        let d = Disk::new();
        d.plan("1.0.0-rc.6");
        assert!(!switch_in_progress(&d.install, "1.0.0-rc.5"));
        assert!(!switch_in_progress(&d.root.path().join("Other"), "1.0.0-rc.5"));
    }

    #[test]
    fn trusts_an_empty_file_for_30_seconds_the_script_writes_it_non_atomically() {
        let d = Disk::new();
        d.plan("1.0.0-rc.6");
        d.write_switching("");
        assert!(switch_in_progress(&d.install, "1.0.0-rc.5"));
        d.age(MINUTE);
        assert!(!switch_in_progress(&d.install, "1.0.0-rc.5"));
        d.write_switching("not a pid");
        d.age(MINUTE);
        assert!(!switch_in_progress(&d.install, "1.0.0-rc.5"));
    }

    #[test]
    fn ignores_a_switching_file_older_than_30_minutes_even_one_naming_a_live_pid() {
        let d = Disk::new();
        d.plan("1.0.0-rc.6");
        d.write_switching(std::process::id().to_string());
        d.age(29 * MINUTE);
        assert!(switch_in_progress(&d.install, "1.0.0-rc.5"));
        // a killed script's id since given to another process
        d.age(31 * MINUTE);
        assert!(!switch_in_progress(&d.install, "1.0.0-rc.5"));
    }

    /// Not in the TypeScript: the id as the script writes it, and what JavaScript's `trim` and `Number` made of others.
    #[test]
    fn reads_the_id_as_the_script_writes_it() {
        let d = Disk::new();
        d.plan("1.0.0-rc.6");
        // the fixture is `Write-Utf8 $switching "$PID"`'s bytes: the id alone
        assert!(fixture("switching").iter().all(u8::is_ascii_digit));
        let me = std::process::id();
        for text in [format!("{BOM}{me}\r\n"), format!(" {me}\n")] {
            d.write_switching(&text);
            assert!(switch_in_progress(&d.install, "1.0.0-rc.5"), "{text:?}");
        }
        // an id past what any process has names none, even within 30 s; 0 names none either, and counts as empty
        d.write_switching("99999999999999999999");
        assert!(!switch_in_progress(&d.install, "1.0.0-rc.5"));
        d.write_switching("0");
        assert!(switch_in_progress(&d.install, "1.0.0-rc.5"));
        d.age(MINUTE);
        assert!(!switch_in_progress(&d.install, "1.0.0-rc.5"));
        // a folder where the file should be
        fs::remove_file(d.switching()).unwrap();
        fs::create_dir(d.switching()).unwrap();
        assert!(!switch_in_progress(&d.install, "1.0.0-rc.5"));
    }

    /// `startup.ts` counts `EPERM` alive: a process that is not ours to open still runs. CI's runner is an
    /// administrator, so no real process is sure to refuse it: the mapping is tested.
    #[cfg(windows)]
    #[test]
    fn counts_a_process_the_system_denies_access_to_as_alive() {
        use windows::Win32::Foundation::{ERROR_ACCESS_DENIED, ERROR_INVALID_PARAMETER};
        assert!(sys::alive_after(&ERROR_ACCESS_DENIED.into()));
        assert!(!sys::alive_after(&ERROR_INVALID_PARAMETER.into()));
    }
}

mod switch_running {
    use super::*;

    #[test]
    fn sees_a_live_script_whatever_version_runs_never_a_dead_or_stale_one() {
        let d = Disk::new();
        d.plan("1.0.0-rc.6");
        d.write_switching(std::process::id().to_string());
        assert!(switch_running(&d.install));
        d.age(31 * MINUTE);
        assert!(!switch_running(&d.install));
        let gone = dead();
        d.write_switching(gone.id().to_string());
        assert!(!switch_running(&d.install));
    }
}

mod mark_started {
    use super::*;

    #[test]
    fn marks_the_start_only_for_the_version_the_plan_installs() {
        let d = Disk::new();
        d.plan("1.0.0-rc.6");
        mark_started(&d.install, "1.0.0-rc.5");
        assert!(!d.staging.join("started").exists());
        mark_started(&d.install, "1.0.0-rc.6");
        assert!(d.staging.join("started").exists());
    }

    #[test]
    fn does_nothing_and_does_not_fail_without_a_plan_or_a_staging_folder() {
        let d = Disk::new();
        mark_started(&d.install, "1.0.0-rc.6");
        mark_started(&d.root.path().join("Other"), "1.0.0-rc.6");
        assert!(!d.staging.join("started").exists());
        assert!(!d.root.path().join("Other.update").exists());
    }

    /// Not in the TypeScript: the plan as `startSwitch` writes it (slice 1's fixture).
    #[test]
    fn reads_the_plan_electron_grace_writes() {
        let d = Disk::new();
        fs::write(d.staging.join("plan.json"), fixture("plan.json")).unwrap();
        mark_started(&d.install, "1.0.0-rc.8");
        assert!(!d.staging.join("started").exists());
        mark_started(&d.install, "1.0.0-rc.9");
        assert!(d.staging.join("started").exists());
    }
}

mod remove_leftovers {
    use super::*;

    const FAST: Duration = Duration::from_millis(200);

    fn gone(d: &Disk) {
        for p in [d.old(), d.aside(), d.staging.clone()] {
            assert!(!p.exists(), "{}", p.display());
        }
    }

    #[test]
    fn removes_what_a_switch_of_this_install_left() {
        let d = Disk::new();
        d.leftovers();
        // the plan names the folder with a trailing separator, and on Windows in another case
        let named = d.install.to_string_lossy().into_owned();
        let named = if cfg!(windows) { named.to_uppercase() } else { named };
        d.plan_for(&format!("{named}{}", std::path::MAIN_SEPARATOR));
        remove_leftovers(&d.install, FAST);
        gone(&d);
    }

    #[test]
    fn removes_a_copy_the_script_moved_into_staging_but_could_not_delete() {
        let d = Disk::new();
        d.leftovers();
        // an earlier .failed, moved in by the script, whose removal an antivirus cut short
        grace_folder(&d.staging.join("failed"));
        fs::write(d.staging.join("failed").join("left.txt"), "").unwrap();
        remove_leftovers(&d.install, FAST);
        gone(&d);
    }

    #[test]
    fn removes_a_partial_download_left_by_a_killed_grace() {
        let d = Disk::new();
        fs::write(d.staging.join("Grace-win32-x64-1.0.0-rc.6.zip"), "partial").unwrap();
        fs::create_dir(d.staging.join("app")).unwrap();
        remove_leftovers(&d.install, FAST);
        assert!(!d.staging.exists());
    }

    #[test]
    fn never_removes_a_old_or_failed_that_is_not_a_grace_folder() {
        let d = Disk::new();
        d.leftovers();
        for p in [d.old(), d.aside()] {
            fs::remove_dir_all(&p).unwrap();
            fs::create_dir(&p).unwrap();
            fs::write(p.join("mine.txt"), "").unwrap();
        }
        remove_leftovers(&d.install, FAST);
        for p in [d.old(), d.aside()] {
            assert!(p.join("mine.txt").exists(), "{}", p.display());
        }
        assert!(!d.staging.exists());
    }

    #[test]
    fn never_removes_a_grace_folder_that_no_switch_of_this_install_made() {
        let d = Disk::new();
        d.leftovers();
        // a plan of another install
        d.plan_for(&d.root.path().join("Other").to_string_lossy());
        remove_leftovers(&d.install, FAST);
        for p in [d.old(), d.aside()] {
            assert!(p.exists(), "{}", p.display());
        }
        // no plan at all
        fs::create_dir(&d.staging).unwrap();
        remove_leftovers(&d.install, FAST);
        for p in [d.old(), d.aside()] {
            assert!(p.exists(), "{}", p.display());
        }
    }

    /// Not in the TypeScript: a plan that cannot be read, or whose `installDir` is not text, proves nothing.
    #[test]
    fn never_removes_a_grace_folder_for_a_plan_it_cannot_read() {
        for plan in [
            b"{oops".to_vec(),
            json!({"to": "1.0.0-rc.6", "installDir": 3}).to_string().into_bytes(),
            json!(["installDir"]).to_string().into_bytes(),
        ] {
            let d = Disk::new();
            d.leftovers();
            fs::write(d.staging.join("plan.json"), &plan).unwrap();
            remove_leftovers(&d.install, FAST);
            for p in [d.old(), d.aside()] {
                assert!(p.join("resources").join("app-files.json").exists(), "{}", p.display());
            }
        }
    }

    /// Not in the TypeScript: a file where a folder is expected is someone else's, whatever its name.
    #[test]
    fn never_removes_a_file_where_a_folder_is_expected() {
        let d = Disk::new();
        d.leftovers();
        for p in [d.old(), d.aside()] {
            fs::remove_dir_all(&p).unwrap();
            fs::write(&p, "mine").unwrap();
        }
        remove_leftovers(&d.install, FAST);
        for p in [d.old(), d.aside()] {
            assert_eq!(fs::read_to_string(&p).unwrap(), "mine", "{}", p.display());
        }
        // a file named .update, beside .old and .failed of Grace's
        let d = Disk::new();
        d.leftovers();
        fs::remove_dir_all(&d.staging).unwrap();
        fs::write(&d.staging, "mine").unwrap();
        remove_leftovers(&d.install, FAST);
        assert_eq!(fs::read_to_string(&d.staging).unwrap(), "mine");
        assert!(d.old().exists() && d.aside().exists());
    }

    #[test]
    fn leaves_a_staging_folder_that_holds_anything_else_and_the_folders_its_plan_names() {
        let d = Disk::new();
        d.leftovers();
        fs::write(d.staging.join("notes.txt"), "mine").unwrap();
        remove_leftovers(&d.install, FAST);
        assert!(d.staging.join("notes.txt").exists());
        assert!(d.staging.join("plan.json").exists());
        for p in [d.old(), d.aside()] {
            assert!(p.exists(), "{}", p.display());
        }
    }

    /// A process whose current folder is `.old` keeps Windows from moving it (`holdFolder`).
    #[cfg(windows)]
    #[test]
    fn keeps_the_plan_for_the_next_start_when_a_folder_cannot_be_moved_away() {
        let d = Disk::new();
        d.leftovers();
        let mut hold = waiting(Some(&d.old()));
        remove_leftovers(&d.install, FAST);
        let kept = d.old().join("resources").join("app-files.json").exists();
        let plan = d.staging.join("plan.json").exists();
        hold.kill().unwrap();
        hold.wait().unwrap();
        assert!(kept && plan, "kept .old: {kept}, kept the plan: {plan}");
    }

    /// The wait is on the script's process (Redesigns, `updates` (waits)): Windows only, where the script runs.
    #[cfg(windows)]
    #[test]
    fn waits_for_a_live_script_to_end_then_removes() {
        let d = Disk::new();
        d.leftovers();
        let mut script = waiting(None);
        d.write_switching(script.id().to_string());
        let install = d.install.clone();
        let done = std::thread::spawn(move || remove_leftovers(&install, 30 * SECOND));
        std::thread::sleep(Duration::from_millis(300));
        assert!(d.staging.exists() && !done.is_finished());
        script.kill().unwrap();
        script.wait().unwrap();
        done.join().unwrap();
        gone(&d);
    }

    #[test]
    fn removes_nothing_when_the_script_outlives_the_wait() {
        let d = Disk::new();
        d.leftovers();
        d.write_switching(std::process::id().to_string());
        remove_leftovers(&d.install, FAST);
        assert!(d.old().exists());
        assert!(d.staging.exists());
    }

    #[test]
    fn does_not_wait_for_a_switching_file_older_than_30_minutes() {
        let d = Disk::new();
        d.leftovers();
        d.write_switching(std::process::id().to_string());
        d.age(31 * MINUTE);
        let start = std::time::Instant::now();
        remove_leftovers(&d.install, 30 * SECOND);
        assert!(start.elapsed() < 10 * SECOND);
        gone(&d);
    }

    #[test]
    fn is_fine_when_there_is_nothing_to_remove() {
        let d = Disk::new();
        fs::remove_dir(&d.staging).unwrap();
        let start = std::time::Instant::now();
        remove_leftovers(&d.install, FAST);
        // no removal tried 5 times 200 ms apart for what is not there
        assert!(start.elapsed() < 3 * FAST);
    }
}

mod list_backups {
    use super::*;

    fn backup(dir: &Path, name: &str, meta: Option<&[u8]>) {
        let folder = dir.join("backups").join(name);
        fs::create_dir_all(&folder).unwrap();
        if let Some(meta) = meta {
            fs::write(folder.join("backup.json"), meta).unwrap();
        }
    }

    fn saved(version: &str, at: &str) -> Backup {
        Backup {
            version: version.into(),
            saved_at: at.into(),
        }
    }

    #[test]
    fn lists_backups_newest_first() {
        let dir = TempDir::new().unwrap();
        let meta = |v: &str, at: &str| json!({"version": v, "savedAt": at}).to_string();
        backup(
            dir.path(),
            "1.0.0-rc.4",
            Some(meta("1.0.0-rc.4", "2026-10-01T09:00:00.000Z").as_bytes()),
        );
        let bom = format!("{BOM}{}", meta("1.0.0-rc.6", "2026-10-27T09:00:00.000Z"));
        backup(dir.path(), "1.0.0-rc.6", Some(bom.as_bytes()));
        backup(
            dir.path(),
            "1.0.0-rc.5",
            Some(meta("1.0.0-rc.5", "2026-10-15T09:00:00.000Z").as_bytes()),
        );
        assert_eq!(
            list_backups(dir.path()),
            [
                saved("1.0.0-rc.6", "2026-10-27T09:00:00.000Z"),
                saved("1.0.0-rc.5", "2026-10-15T09:00:00.000Z"),
                saved("1.0.0-rc.4", "2026-10-01T09:00:00.000Z"),
            ]
        );
    }

    #[test]
    fn skips_folders_without_a_valid_backup_json() {
        let dir = TempDir::new().unwrap();
        let d = dir.path();
        backup(d, "1.0.0-rc.4", None);
        backup(d, "1.0.0-rc.5", Some(b"{oops"));
        let meta = |v: &str, at: &str| json!({"version": v, "savedAt": at}).to_string();
        backup(
            d,
            "1.0.0-rc.6",
            Some(meta("1.0.0-rc.4", "2026-10-27T09:00:00.000Z").as_bytes()),
        );
        backup(d, "1.0.0", Some(meta("1.0.0", "yesterday").as_bytes()));
        backup(
            d,
            "nightly",
            Some(meta("nightly", "2026-10-27T09:00:00.000Z").as_bytes()),
        );
        let extra = json!({"version": "1.1.0", "savedAt": "2026-10-27T09:00:00.000Z", "extra": 1}).to_string();
        backup(d, "1.1.0", Some(extra.as_bytes()));
        fs::write(d.join("backups").join("stray.txt"), "x").unwrap();
        assert_eq!(list_backups(d), [saved("1.1.0", "2026-10-27T09:00:00.000Z")]);
    }

    #[test]
    fn is_empty_without_a_backups_folder() {
        let dir = TempDir::new().unwrap();
        assert_eq!(list_backups(dir.path()), []);
    }

    /// Not in the TypeScript: `backup.json` as the script's own statements write it (slice 1).
    #[test]
    fn reads_the_scripts_own_backup_json() {
        let dir = TempDir::new().unwrap();
        backup(dir.path(), "1.0.0-rc.8", Some(&fixture("backup.json")));
        assert_eq!(
            list_backups(dir.path()),
            [saved("1.0.0-rc.8", "2026-12-04T19:04:53.248Z")]
        );
    }
}
