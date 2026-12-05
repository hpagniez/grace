// preflight.test.ts test for test, the free space given by the test as there; the folder rules on both systems, the
// read-only parent and the real free space on Windows. Then what the TypeScript did not test: the released zip's
// `app-files.json`, `own_staging` on names Unicode folds to ASCII, a size past `u64`.
use super::*;
use std::path::PathBuf;

const RELEASED_APP_FILES: &[u8] = include_bytes!("../../../../../test/fixtures/updates/app-files.json");

fn roomy(_: &Path) -> io::Result<u64> {
    Ok(1_000_000_000)
}

struct Install {
    _parent: tempfile::TempDir,
    parent: PathBuf,
    dir: PathBuf,
}

/// `<temp>/grace-preflight-*/Grace` with `Grace.exe`, `locales` and a list of them.
fn install() -> Install {
    let parent = tempfile::Builder::new().prefix("grace-preflight-").tempdir().unwrap();
    let dir = parent.path().join("Grace");
    fs::create_dir_all(dir.join("resources")).unwrap();
    fs::write(dir.join("Grace.exe"), "").unwrap();
    fs::write(
        dir.join("resources").join(APP_FILES),
        r#"["Grace.exe","resources","locales"]"#,
    )
    .unwrap();
    fs::create_dir(dir.join("locales")).unwrap();
    Install {
        parent: parent.path().to_owned(),
        _parent: parent,
        dir,
    }
}

fn check(i: &Install, zip_size: u64) -> Option<String> {
    preflight(&i.dir, zip_size, roomy).unwrap()
}

fn plus(dir: &Path, suffix: &str) -> PathBuf {
    beside(dir, suffix)
}

#[test]
fn passes_a_folder_that_holds_only_graces_files() {
    assert_eq!(check(&install(), 100), None);
}

#[test]
fn ignores_desktop_ini_and_thumbs_db() {
    let i = install();
    fs::write(i.dir.join("desktop.ini"), "").unwrap();
    fs::write(i.dir.join("Thumbs.db"), "").unwrap();
    assert_eq!(check(&i, 100), None);
}

#[test]
fn compares_names_without_regard_to_case() {
    let i = install();
    fs::write(
        i.dir.join("resources").join(APP_FILES),
        r#"["GRACE.EXE","Resources","LOCALES"]"#,
    )
    .unwrap();
    assert_eq!(check(&i, 100), None);
}

#[test]
fn refuses_a_folder_shared_with_other_files() {
    let i = install();
    fs::write(i.dir.join("taxes.xlsx"), "").unwrap();
    assert_eq!(
        check(&i, 100).unwrap(),
        "Grace's folder also holds other files (taxes.xlsx). Put Grace's files in a folder of their own to update it."
    );
}

#[test]
fn names_at_most_3_other_files_sorted() {
    let i = install();
    for n in ["e.txt", "d.txt", "c.txt", "b.txt", "a.txt"] {
        fs::write(i.dir.join(n), "").unwrap();
    }
    assert_eq!(
        check(&i, 100).unwrap(),
        "Grace's folder also holds other files (a.txt, b.txt, c.txt). Put Grace's files in a folder of their own to \
         update it."
    );
}

#[test]
fn refuses_without_a_file_list_naming_the_first_3_entries() {
    let i = install();
    fs::remove_file(i.dir.join("resources").join(APP_FILES)).unwrap();
    assert_eq!(
        check(&i, 100).unwrap(),
        "Grace's folder also holds other files (Grace.exe, locales, resources). Put Grace's files in a folder of their \
         own to update it."
    );
}

#[test]
fn refuses_an_unreadable_file_list() {
    let i = install();
    fs::write(i.dir.join("resources").join(APP_FILES), "not json").unwrap();
    assert!(
        check(&i, 100)
            .unwrap()
            .starts_with("Grace's folder also holds other files")
    );
}

/// Folders next to the install that an update uses (R8.2, R10.3, R10.6).
mod beside_the_install {
    use super::*;

    fn in_the_way(dir: &Path) -> String {
        format!(
            "Grace can't update itself while {} exists: it is not a folder Grace made. Move or rename it, then try \
             again.",
            dir.display()
        )
    }

    #[test]
    fn refuses_a_old_or_failed_that_is_not_a_grace_folder_so_it_is_never_deleted() {
        let i = install();
        for suffix in [".old", ".failed"] {
            let dir = plus(&i.dir, suffix);
            fs::create_dir(&dir).unwrap();
            fs::write(dir.join("mine.txt"), "").unwrap();
            assert_eq!(check(&i, 100).unwrap(), in_the_way(&dir));
            fs::remove_dir_all(&dir).unwrap();
            fs::write(&dir, "a file of that name").unwrap();
            assert_eq!(check(&i, 100).unwrap(), in_the_way(&dir));
            fs::remove_file(&dir).unwrap();
        }
    }

    #[test]
    fn refuses_a_update_that_holds_anything_grace_did_not_put_there() {
        let i = install();
        let dir = plus(&i.dir, ".update");
        fs::create_dir(&dir).unwrap();
        fs::write(dir.join("notes.txt"), "").unwrap();
        assert_eq!(check(&i, 100).unwrap(), in_the_way(&dir));
    }

    #[test]
    fn accepts_what_a_switch_or_a_download_leaves() {
        let i = install();
        for suffix in [".old", ".failed"] {
            let dir = plus(&i.dir, suffix);
            fs::create_dir_all(dir.join("resources")).unwrap();
            fs::write(dir.join("resources").join(APP_FILES), "[]").unwrap();
        }
        let staging = plus(&i.dir, ".update");
        // old and failed: moved in by the startup cleanup or the script before they are removed
        for d in ["app", "old", "failed"] {
            fs::create_dir_all(staging.join(d)).unwrap();
        }
        for f in [
            "plan.json",
            "switch.ps1",
            "switching",
            "started",
            "Grace-win32-x64-1.0.0-rc.6.zip",
        ] {
            fs::write(staging.join(f), "").unwrap();
        }
        assert_eq!(check(&i, 100), None);
    }

    // Not in the TypeScript.

    /// A file named `.update` is in the way: only a missing folder counts as Grace's.
    #[test]
    fn refuses_a_file_named_update() {
        let i = install();
        let staging = plus(&i.dir, ".update");
        fs::write(&staging, "").unwrap();
        assert!(!own_staging(&staging));
        assert_eq!(check(&i, 100).unwrap(), in_the_way(&staging));
    }

    /// JavaScript's `/i` without `u` never folds a letter outside ASCII to one inside it; Unicode's folding does
    /// (`ſ` to `s`, the Kelvin sign to `k`). A folder holding `ſtarted` is someone else's, never deleted.
    #[test]
    fn takes_only_graces_own_names_as_javascripts_i_does() {
        let i = install();
        let staging = plus(&i.dir, ".update");
        fs::create_dir(&staging).unwrap();
        for f in ["PLAN.JSON", "Switching", "grace-WIN32-x64-2.zip"] {
            fs::write(staging.join(f), "").unwrap();
        }
        assert!(own_staging(&staging));
        for theirs in [
            "\u{17f}tarted",
            "grace-win32-x64-.zip",
            "grace-win32-x64-1.zip.txt",
            "plan.json.bak",
        ] {
            fs::write(staging.join(theirs), "").unwrap();
            assert!(!own_staging(&staging), "{theirs}");
            fs::remove_file(staging.join(theirs)).unwrap();
        }
        assert!(own_staging(&plus(&i.dir, ".missing")));
    }
}

/// When the parent is read-only.
#[cfg(windows)]
mod read_only_parent {
    use super::*;
    use std::process::Command;

    fn icacls(args: &[&str]) {
        let ok = Command::new("icacls")
            .args(args)
            .output()
            .is_ok_and(|o| o.status.success());
        assert!(ok, "icacls {args:?}");
    }

    /// Removes the deny entry however the test ends, so the temp folder can be deleted.
    struct Denied<'a>(&'a str, String);

    impl Drop for Denied<'_> {
        fn drop(&mut self) {
            let _ = Command::new("icacls").args([self.0, "/remove:d", &self.1]).output();
        }
    }

    #[test]
    fn refuses_a_parent_it_cannot_write_to() {
        let i = install();
        let parent = i.parent.to_str().unwrap();
        let user = std::env::var("USERNAME").unwrap();
        // `W` and `AD` deny adding files and folders; the install folder keeps its own rights
        icacls(&[parent, "/deny", &format!("{user}:(W,AD)")]);
        let _undo = Denied(parent, user);
        // an elevated user (GitHub's Windows runner) still writes past the deny entry
        let probe = i.parent.join("probe");
        match fs::create_dir(&probe) {
            Ok(()) => {
                fs::remove_dir(&probe).unwrap();
                eprintln!("skipped: this user writes past a deny entry, so the parent cannot be made read-only");
                return;
            }
            Err(e) => assert_eq!(e.kind(), io::ErrorKind::PermissionDenied),
        }
        assert_eq!(
            check(&i, 100).unwrap(),
            format!(
                "Grace can't update itself in {parent}. Move the Grace folder somewhere you can write to, such as your \
                 user folder, or download the new version from the release page."
            )
        );
    }
}

#[test]
fn asks_for_4_times_the_zip_size() {
    let i = install();
    let drive = drive(&i.dir);
    #[cfg(windows)]
    assert_eq!(drive, i.dir.to_str().unwrap()[..1]);
    assert_eq!(
        preflight(&i.dir, 100, |_| Ok(399)).unwrap().unwrap(),
        format!("Not enough free space on {drive}: Grace needs 1 MB to update.")
    );
    assert_eq!(preflight(&i.dir, 100, |_| Ok(400)).unwrap(), None);
}

#[test]
fn rounds_the_space_up_to_whole_mb() {
    let i = install();
    let m = preflight(&i.dir, 218_000_000, |_| Ok(0)).unwrap().unwrap();
    assert!(m.ends_with("needs 872 MB to update."), "{m}");
}

#[cfg(windows)]
#[test]
fn measures_the_real_free_space_by_default() {
    assert_eq!(preflight(&install().dir, 100, free_space).unwrap(), None);
}

// Not in the TypeScript.

/// The `app-files.json` of the released `v1.0.0-rc.9` zip (slice 1's fixture) marks a Grace folder, and its names are
/// the folder's own.
#[test]
fn passes_a_folder_laid_out_as_the_released_zip() {
    let i = install();
    fs::remove_dir_all(&i.dir).unwrap();
    fs::create_dir_all(i.dir.join("resources")).unwrap();
    fs::write(i.dir.join("resources").join(APP_FILES), RELEASED_APP_FILES).unwrap();
    let names: Vec<String> = serde_json::from_slice(RELEASED_APP_FILES).unwrap();
    for n in names.iter().filter(|n| *n != "resources") {
        fs::write(i.dir.join(n), "").unwrap();
    }
    assert!(is_grace_folder(&i.dir));
    assert_eq!(check(&i, 100), None);
    fs::write(i.dir.join("notes.txt"), "").unwrap();
    assert!(check(&i, 100).unwrap().contains("(notes.txt)"));
}

/// A size from the network near `u64::MAX` asks for more than any drive has, and does not overflow.
#[test]
fn a_huge_zip_size_asks_for_more_than_any_drive_has() {
    let m = preflight(&install().dir, u64::MAX / 2, |_| Ok(u64::MAX - 1))
        .unwrap()
        .unwrap();
    assert!(m.starts_with("Not enough free space on "), "{m}");
}

#[test]
fn fails_when_the_install_folder_cannot_be_read() {
    let i = install();
    assert!(preflight(&i.dir.join("missing"), 100, roomy).is_err());
}
