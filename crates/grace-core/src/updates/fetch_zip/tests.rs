// `fetchZip.test.ts` test for test, and `original-fs.test.ts`'s intent (#131). Its "uses the fetch it is given" has
// no counterpart (P5 plan, Redesigns, `updates` (download)).
use super::*;
use sha2::{Digest, Sha256};
use std::fs;
use tempfile::TempDir;

fn tmp() -> TempDir {
    tempfile::Builder::new().prefix("grace-fetchzip-").tempdir().unwrap()
}

#[test]
fn verifies_size_and_sha256() {
    let t = tmp();
    let file = t.path().join("Zoë app.zip");
    // more than one read's worth
    let bytes: Vec<u8> = (0..200_000u32).map(|i| i as u8).collect();
    fs::write(&file, &bytes).unwrap();
    let sha: String = Sha256::digest(&bytes).iter().map(|b| format!("{b:02x}")).collect();
    let size = bytes.len() as u64;
    assert!(verify(&file, size, &sha).unwrap());
    assert!(verify(&file, size, &sha.to_uppercase()).unwrap());
    assert!(!verify(&file, size, &"0".repeat(64)).unwrap());
    assert!(!verify(&file, size + 1, &sha).unwrap());
}

#[cfg(windows)]
mod download {
    use super::*;
    use crate::updates::test_server::{RELEASES, base, serial};

    const SIZE: u64 = RELEASES.len() as u64;

    fn get(path: &str, dest: &Path, max: u64) -> Result<(), String> {
        download(
            &format!("{}{path}", base()),
            dest,
            max,
            &http::Cancel::default(),
            |_| {},
        )
    }

    #[test]
    fn downloads_with_progress_and_follows_a_redirect() {
        let _one = serial();
        let t = tmp();
        let dest = t.path().join("new folder Łukasz").join("dl.zip");
        let mut seen = Vec::new();
        let url = format!("{}/redirect", base());
        download(&url, &dest, SIZE, &http::Cancel::default(), |n| seen.push(n)).unwrap();
        assert_eq!(fs::read(&dest).unwrap(), RELEASES);
        assert_eq!(seen.last(), Some(&SIZE));
    }

    #[test]
    fn deletes_the_partial_file_on_cancel() {
        let _one = serial();
        let t = tmp();
        let dest = t.path().join("cancelled.zip");
        let cancel = http::Cancel::default();
        let mut seen = 0;
        // cancel once the first bytes arrive: the file exists and is incomplete
        let r = download(&format!("{}/stall", base()), &dest, 1000, &cancel, |n| {
            seen = n;
            cancel.cancel();
        });
        assert_eq!(r.unwrap_err(), "The download was cancelled");
        assert!(seen > 0);
        assert!(!dest.exists());
    }

    #[test]
    fn rejects_a_non_2xx_answer_and_leaves_no_file() {
        let _one = serial();
        let t = tmp();
        let dest = t.path().join("missing.zip");
        assert_eq!(get("/nope", &dest, SIZE).unwrap_err(), "The download answered 404");
        assert!(!dest.exists());
    }

    #[test]
    fn stops_and_leaves_no_file_once_the_download_grows_past_the_size_it_is_given() {
        let _one = serial();
        let t = tmp();
        let dest = t.path().join("too big.zip");
        let mut seen = Vec::new();
        let url = format!("{}/ok", base());
        let r = download(&url, &dest, SIZE - 1, &http::Cancel::default(), |n| seen.push(n));
        assert_eq!(r.unwrap_err(), "The download is bigger than the release says");
        // the piece that goes past the size is neither written nor reported
        assert!(seen.iter().all(|n| *n < SIZE), "{seen:?}");
        assert!(!dest.exists());
        get("/ok", &dest, SIZE).unwrap();
        assert_eq!(fs::read(&dest).unwrap(), RELEASES);
    }
}

#[cfg(windows)]
mod unpack {
    use super::*;
    use crate::karate::process::tar;
    use std::path::PathBuf;
    use std::process::Command;

    /// `<root>\<name>.zip` of those files, made with the same tar the app uses. tar runs in the source folder, so no
    /// path outside the ANSI code page is on its command line.
    fn zip(root: &Path, name: &str, files: &[&str]) -> PathBuf {
        let src = root.join(name);
        for f in files {
            let file = src.join(f);
            fs::create_dir_all(file.parent().unwrap()).unwrap();
            fs::write(file, "x").unwrap();
        }
        let out = format!("{name}.zip");
        let status = Command::new(tar())
            .args(["-a", "-cf", &format!("..\\{out}"), "."])
            .current_dir(&src)
            .status()
            .unwrap();
        assert!(status.success());
        root.join(out)
    }

    const GPUI: [&str; 2] = ["Grace.exe", r"resources\app-files.json"];
    const ELECTRON: [&str; 4] = [
        "Grace.exe",
        r"resources\app-files.json",
        r"resources\app.asar",
        r"resources\app.asar.unpacked\a.node",
    ];

    #[test]
    fn unpacks_into_a_path_with_spaces_and_non_ascii_letters() {
        let t = tmp();
        let dir = t.path().join("Zoë dir").join("out");
        unpack(&zip(t.path(), "app", &ELECTRON), &dir).unwrap();
        for f in ELECTRON {
            assert!(dir.join(f).is_file(), "{f}");
        }
    }

    // Windows' tar reads its arguments in the ANSI code page: ł would become l, 報 a ?
    #[test]
    fn unpacks_from_and_into_paths_outside_the_ansi_code_page() {
        let t = tmp();
        let user = t.path().join("Łukasz 報告");
        fs::create_dir(&user).unwrap();
        let there = user.join("отчёт.zip");
        fs::copy(zip(t.path(), "app", &GPUI), &there).unwrap();
        let dir = user.join("staging").join("app");
        unpack(&there, &dir).unwrap();
        let mut names: Vec<_> = fs::read_dir(&dir).unwrap().map(|e| e.unwrap().file_name()).collect();
        names.sort();
        assert_eq!(names, ["Grace.exe", "resources"]);
    }

    /// ADR 0034: the empty `app.asar` is for Electron Grace's updater only.
    #[test]
    fn accepts_a_gpui_layout_with_and_without_the_app_asar_marker() {
        let t = tmp();
        unpack(&zip(t.path(), "without", &GPUI), &t.path().join("a")).unwrap();
        let with = [GPUI[0], GPUI[1], r"resources\app.asar"];
        unpack(&zip(t.path(), "with", &with), &t.path().join("b")).unwrap();
    }

    #[test]
    fn rejects_a_zip_without_grace_exe_or_the_file_list() {
        let t = tmp();
        let other = zip(t.path(), "other", &["other.txt"]);
        assert_eq!(
            unpack(&other, &t.path().join("a")).unwrap_err(),
            "The unpacked update has no Grace.exe"
        );
        let unlisted = zip(t.path(), "unlisted", &["Grace.exe", r"resources\app.asar"]);
        assert_eq!(
            unpack(&unlisted, &t.path().join("b")).unwrap_err(),
            r"The unpacked update has no resources\app-files.json"
        );
    }

    #[test]
    fn rejects_a_file_that_is_not_a_zip() {
        let t = tmp();
        let bad = t.path().join("bad.zip");
        fs::write(&bad, "not a zip").unwrap();
        let e = unpack(&bad, &t.path().join("out")).unwrap_err();
        assert!(e.starts_with("Unpacking failed: "), "{e}");
    }

    #[test]
    fn never_writes_outside_the_target_folder() {
        let t = tmp();
        // an entry named ../f.txt, which would land beside the target folder (-P keeps the "..")
        let sub = t.path().join("evil").join("sub");
        fs::create_dir_all(&sub).unwrap();
        fs::write(sub.parent().unwrap().join("f.txt"), "x").unwrap();
        let made = Command::new(tar())
            .args(["-a", "-cf", r"..\..\evil.zip", "-P", "../f.txt"])
            .current_dir(&sub)
            .status()
            .unwrap();
        assert!(made.success());
        let evil = t.path().join("evil.zip");
        // prove the archive really holds the escaping entry
        let list = Command::new(tar())
            .arg("-tf")
            .arg("evil.zip")
            .current_dir(t.path())
            .output()
            .unwrap();
        assert!(String::from_utf8_lossy(&list.stdout).contains("../f.txt"));
        let dir = t.path().join("evil target").join("inner");
        let e = unpack(&evil, &dir).unwrap_err();
        assert!(e.starts_with("Unpacking failed: "), "{e}");
        assert!(!t.path().join("evil target").join("f.txt").exists());
    }

    /// #131: Electron's `fs` took `app.asar` for a folder, so the update hung at Unpacking. Rust's has no such layer.
    #[test]
    fn unpacks_and_removes_an_electron_install_whole() {
        let t = tmp();
        let dir = t.path().join("Grace.update").join("app");
        unpack(&zip(t.path(), "app", &ELECTRON), &dir).unwrap();
        fs::remove_dir_all(t.path().join("Grace.update")).unwrap();
        assert!(!t.path().join("Grace.update").exists());
    }
}
