//! The decisions of Grace's start that read what a switch leaves. The message box itself is never shown here: a unit
//! test tests the decision, not the box.
use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::process::{Child, Command};
use std::time::{Duration, SystemTime};

use serde_json::json;
use tempfile::TempDir;

use super::*;

/// An install in a temporary folder, packaged or not, with a switch to `to` whose `switching` holds `text`.
struct Install {
    _root: TempDir,
    dir: PathBuf,
    staging: PathBuf,
}

impl Install {
    fn new(packaged: bool, to: &str, text: &str) -> Install {
        let root = TempDir::new().unwrap();
        let dir = root.path().join("Grace");
        let staging = root.path().join("Grace.update");
        fs::create_dir_all(dir.join("resources")).unwrap();
        if packaged {
            fs::write(dir.join("resources").join("app-files.json"), "[]").unwrap();
        }
        fs::create_dir(&staging).unwrap();
        fs::write(staging.join("plan.json"), json!({ "to": to }).to_string()).unwrap();
        fs::write(staging.join("switching"), text).unwrap();
        Install {
            _root: root,
            dir,
            staging,
        }
    }

    fn age(&self, by: Duration) {
        File::options()
            .write(true)
            .open(self.staging.join("switching"))
            .unwrap()
            .set_modified(SystemTime::now() - by)
            .unwrap();
    }
}

fn me() -> String {
    std::process::id().to_string()
}

/// A process that has exited, kept so its id is not given to another while the test runs.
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

const OTHER: &str = "0.0.1";
const MINUTE: Duration = Duration::from_secs(60);

#[test]
fn a_packaged_grace_the_switch_does_not_install_quits() {
    let i = Install::new(true, OTHER, &me());
    assert!(must_quit(&i.dir, VERSION));
}

#[test]
fn the_version_the_switch_installs_starts() {
    let i = Install::new(true, VERSION, &me());
    assert!(!must_quit(&i.dir, VERSION));
}

#[test]
fn an_unpackaged_build_never_quits() {
    let i = Install::new(false, OTHER, &me());
    assert!(switch_in_progress(&i.dir, VERSION), "the switch runs");
    assert!(!must_quit(&i.dir, VERSION));
}

#[test]
fn a_stale_switch_never_stops_a_start() {
    // a script that has ended
    let gone = dead();
    let i = Install::new(true, OTHER, &gone.id().to_string());
    assert!(!must_quit(&i.dir, VERSION));
    // an id since given to another process: a file older than 30 minutes, here naming this live one
    let i = Install::new(true, OTHER, &me());
    i.age(31 * MINUTE);
    assert!(!must_quit(&i.dir, VERSION));
    // an empty file: the script's, for 30 s, then no longer
    let i = Install::new(true, OTHER, "");
    assert!(must_quit(&i.dir, VERSION));
    i.age(MINUTE);
    assert!(!must_quit(&i.dir, VERSION));
    // a file that names no id, past its 30 s
    let i = Install::new(true, OTHER, "\u{fffd}garbage");
    i.age(MINUTE);
    assert!(!must_quit(&i.dir, VERSION));
    let i = Install::new(true, OTHER, &me());
    fs::remove_file(i.staging.join("switching")).unwrap();
    fs::create_dir(i.staging.join("switching")).unwrap();
    assert!(!must_quit(&i.dir, VERSION));
}

#[test]
fn no_staging_folder_never_stops_a_start() {
    let i = Install::new(true, OTHER, &me());
    fs::remove_dir_all(&i.staging).unwrap();
    assert!(!must_quit(&i.dir, VERSION));
}

/// P5 plan, porting rule 2: the install folder is the exe's parent as Windows gives it, never canonicalised: a `\\?\`
/// path fails `switch.ps1`'s `Get-Grace` and Electron Grace's `sameFolder`, which compare plain paths.
#[test]
fn the_install_folder_is_the_exes_parent_as_the_system_gives_it() {
    let exe = std::env::current_exe().unwrap();
    let dir = install_dir().unwrap();
    assert_eq!(Some(dir.as_path()), exe.parent());
    assert!(dir.is_absolute(), "{}", dir.display());
    assert!(!dir.to_string_lossy().starts_with(r"\\?\"), "{}", dir.display());
}

#[test]
fn packaged_means_the_file_list_beside_the_exe() {
    assert!(packaged(&Install::new(true, OTHER, "").dir));
    assert!(!packaged(&Install::new(false, OTHER, "").dir));
    // a cargo build, these tests' own
    assert!(!packaged(&install_dir().unwrap()));
}

/// The removal of an ended switch's leftovers runs in the background, and an install waits for it (R10.8,
/// `Deps::leftovers`).
#[test]
fn an_install_waits_for_the_removal_of_what_the_last_switch_left() {
    let gone = dead();
    let i = Install::new(true, OTHER, &gone.id().to_string());
    let leftovers = Leftovers::default();
    leftovers.wait(); // none started: nothing to wait for
    leftovers.start(i.dir.clone());
    leftovers.wait();
    assert!(!i.staging.exists(), "the staging folder is gone once the wait ends");
    leftovers.wait(); // a second wait has nothing left
}

/// An unpackaged build has no updater of the packaged kind: its feed is `GRACE_UPDATE_FEED` (R13.2), never installed.
#[test]
fn the_updater_reads_the_feed_a_build_that_is_not_packaged_is_given() {
    let i = Install::new(false, OTHER, "");
    let config = config(Path::new("data"), &i.dir, Some("/feeds/releases.json"));
    assert_eq!((config.packaged, config.feed.as_str()), (false, "/feeds/releases.json"));
    assert_eq!(config.running.to_string(), VERSION);
    let i = Install::new(true, OTHER, "");
    let config = self::config(Path::new("data"), &i.dir, Some("/feeds/releases.json"));
    assert_eq!(
        (config.packaged, config.feed.as_str()),
        (true, grace_core::model::updates::RELEASES_API),
        "a packaged Grace reads GitHub only"
    );
}
