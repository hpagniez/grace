use super::*;
use crate::model::updates::UpdateSettings;
use std::path::PathBuf;

fn fixture() -> Vec<u8> {
    fs::read(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../test/fixtures/updates/plan.json"
    ))
    .unwrap()
}

/// The plan `Updater.install` and `startSwitch` wrote into the fixture, in a folder outside the ANSI code page.
fn fixture_plan() -> SwitchPlan {
    // whole strings, never joined: Linux joins with `/` and reads `\` as a plain character, so these serialise the same
    // on both systems
    SwitchPlan {
        pid: 10948,
        from: "1.0.0-rc.8".into(),
        to: "1.0.0-rc.9".into(),
        rollback: false,
        restore: false,
        install_dir: PathBuf::from(r"S:\Temp\agent-work\grace\p5-slice-1\plan\Grâce Zoë"),
        staging_dir: PathBuf::from(r"S:\Temp\agent-work\grace\p5-slice-1\plan\Grâce Zoë.update"),
        data_dir: PathBuf::from(r"S:\Temp\agent-work\grace\p5-slice-1\plan\données"),
        updates: UpdateSettings {
            auto_update: true,
            skipped: Some("1.0.0-rc.7".parse().unwrap()),
            last_checked: Some("2026-12-04T10:00:00.000Z".into()),
            ..UpdateSettings::default()
        },
        exit_timeout_sec: EXIT_TIMEOUT_SEC,
        start_timeout_sec: START_TIMEOUT_SEC,
        keep_backups: KEEP_BACKUPS,
    }
}

#[test]
fn writes_the_plan_electron_grace_writes() {
    assert_eq!(plan_json(&fixture_plan()).unwrap().into_bytes(), fixture());
}

#[test]
fn writes_the_script_byte_for_byte_and_in_ascii() {
    let dir = tempfile::tempdir().unwrap();
    let plan = SwitchPlan {
        staging_dir: dir.path().to_owned(),
        ..fixture_plan()
    };
    // files left by an earlier try would pass for this one running (R10.9) or the new version starting (R10.6)
    fs::write(dir.path().join("switching"), "999999").unwrap();
    fs::write(dir.path().join("started"), "").unwrap();
    write_files(&plan).unwrap();
    assert!(!dir.path().join("switching").exists());
    assert!(!dir.path().join("started").exists());
    let script = fs::read(dir.path().join("switch.ps1")).unwrap();
    let electron = fs::read(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../src/main/updates/switch.ps1"
    ))
    .unwrap();
    assert_eq!(script, electron);
    // Windows PowerShell reads a script without a BOM in the ANSI code page
    assert!(
        script
            .iter()
            .all(|&b| b == b'\t' || b == b'\n' || b == b'\r' || (b' '..=b'~').contains(&b))
    );
    assert_eq!(
        fs::read(dir.path().join("plan.json")).unwrap(),
        plan_json(&plan).unwrap().into_bytes()
    );
}
