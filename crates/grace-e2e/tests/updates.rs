//! What a packaged Grace does at start about a switch (app updates R10.6): it writes `started` once its window shows,
//! only for the version the switch installs. The e2e build is copied into a temporary folder and laid out as an
//! install, `resources\app-files.json` beside `Grace.exe`, with the staging folder a switch leaves beside it. Windows
//! only, where the updater runs. These tests start the app, so they are ignored by `cargo test --workspace`;
//! `scripts/e2e-gpui.sh` runs them.
#![cfg(windows)]

use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use grace_e2e::{App, Node, fresh_data_dir, grace_exe};
use serde_json::{Value, json};

/// The version the e2e build runs as: `package.json`'s, which `build.rs` gives it.
fn version() -> String {
    let file = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../package.json");
    let package: Value = serde_json::from_str(&fs::read_to_string(file).unwrap()).unwrap();
    package["version"].as_str().unwrap().to_owned()
}

/// A temporary folder holding `Grace\` (the build and its file list) and `Grace.update\` with a plan to `to`; removed
/// when dropped.
struct Install {
    root: PathBuf,
    dir: PathBuf,
    staging: PathBuf,
}

impl Install {
    fn new(to: &str) -> Install {
        // a fresh folder, unique as a data folder is: never under `target\`, where `Get-Grace` would match a build
        let root = fresh_data_dir().unwrap();
        let dir = root.join("Grace");
        let staging = root.join("Grace.update");
        fs::create_dir_all(dir.join("resources")).unwrap();
        fs::copy(grace_exe(), dir.join("Grace.exe")).unwrap();
        fs::write(
            dir.join("resources").join("app-files.json"),
            r#"["Grace.exe","resources"]"#,
        )
        .unwrap();
        fs::create_dir(&staging).unwrap();
        fs::write(
            staging.join("plan.json"),
            json!({ "to": to, "installDir": dir }).to_string(),
        )
        .unwrap();
        Install { root, dir, staging }
    }

    fn started(&self) -> bool {
        self.staging.join("started").exists()
    }

    /// The copy started on a data folder that never checks for updates.
    fn launch(&self) -> App {
        let data = fresh_data_dir().unwrap();
        fs::write(
            data.join("settings.json"),
            json!({ "updates": { "checkAtStartup": false } }).to_string(),
        )
        .unwrap();
        App::launch_exe(&self.dir.join("Grace.exe"), data, &[]).unwrap()
    }
}

impl Drop for Install {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

/// Grace's own root is in the window: its first frame has shown.
fn shown(tree: &Node) -> bool {
    tree.children.iter().any(|c| c.all().iter().any(|n| n.name == "Grace"))
}

#[test]
#[ignore = "starts the app; run with scripts/e2e-gpui.sh"]
fn a_packaged_grace_writes_started_once_its_window_shows() {
    let install = Install::new(&version());
    // the switch runs, as it does while it waits for the new version: this test's own process stands in for the
    // script, so the leftovers wait and the staging folder stays
    fs::write(install.staging.join("switching"), std::process::id().to_string()).unwrap();
    let app = install.launch();
    app.wait_for("the window", Duration::from_secs(30), shown).unwrap();
    app.wait_until("started", Duration::from_secs(15), || install.started())
        .unwrap();
    drop(app);
}

#[test]
#[ignore = "starts the app; run with scripts/e2e-gpui.sh"]
fn a_packaged_grace_another_version_is_switching_to_writes_no_started() {
    let install = Install::new("0.0.1");
    // no `switching`, which would make this Grace quit (R10.9): a file of someone else's keeps the staging folder
    // from the leftovers' removal, so a `started` would stay to be seen
    fs::write(install.staging.join("notes.txt"), "mine").unwrap();
    let mut app = install.launch();
    app.wait_for("the window", Duration::from_secs(30), shown).unwrap();
    app.close_and_wait().unwrap();
    assert!(!install.started());
    assert!(install.staging.join("plan.json").exists());
}
