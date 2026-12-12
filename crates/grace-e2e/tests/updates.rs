//! The updater's part of the window at start (app updates R2 to R4, R10.7): the status bar's version and marker, the
//! startup modal, the last switch's result and the check's requests. The e2e build is not packaged (R13.1): it checks
//! and shows, never installs, and reads `GRACE_UPDATE_FEED`, a file or a server on 127.0.0.1; a test that gives none
//! reads an empty feed, never GitHub (`App::launch`). The packaged tests, that a copy of the build laid out as an
//! install writes `started` once its window shows (R10.6), run on Windows only, where the updater ships. These tests
//! start the app, so they are ignored by `cargo test --workspace`; `scripts/e2e-gpui.sh` runs them.
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use grace_e2e::updates::feed_file;
use grace_e2e::{App, Key, Node, Role, fresh_data_dir, project};
use serde_json::{Value, json};

const WAIT: Duration = Duration::from_secs(30);
const FEED: &str = "GRACE_UPDATE_FEED";
const RC99: [(&str, bool); 1] = [("1.0.0-rc.99", true)];
const PACKAGED_ONLY: &str = "Updates install only in the packaged app";

/// The version the e2e build runs as: `package.json`'s, which `build.rs` gives it.
fn version() -> String {
    let file = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../package.json");
    let package: Value = serde_json::from_str(&fs::read_to_string(file).unwrap()).unwrap();
    package["version"].as_str().unwrap().to_owned()
}

fn feed(releases: &[(&str, bool)]) -> String {
    feed_file(releases).to_string_lossy().into_owned()
}

fn marker_name() -> String {
    format!("Grace {}, 1.0.0-rc.99 available", version())
}

fn has(tree: &Node, role: Role, name: &str) -> bool {
    tree.find(&role, name).is_some()
}

/// The startup modal is up: its two buttons are in the tree.
fn modal_up(tree: &Node) -> bool {
    has(tree, Role::Button, "Update and restart") && has(tree, Role::Button, "Skip this version")
}

fn modal_gone(tree: &Node) -> bool {
    !has(tree, Role::Button, "Update and restart") && !has(tree, Role::Button, "Skip this version")
}

/// The saved `updates` key of `settings.json`.
fn saved(app: &App) -> Value {
    app.settings()["updates"].clone()
}

/// A data folder holding the result of a switch, as the script writes it.
fn after_a_switch(result: Value) -> PathBuf {
    let data = fresh_data_dir().unwrap();
    fs::write(data.join("update-result.json"), result.to_string()).unwrap();
    data
}

fn updated_to(to: &str) -> Value {
    json!({ "from": "1.0.0-rc.2", "to": to, "rollback": false, "ok": true, "reverted": false, "error": null, "updates": null })
}

/// Waits a while for what must not happen: the check has no signal of its own that it ended and found nothing. A
/// bounded wait for an absence is the only way to see one; each test first waits for a positive sign that the window
/// is up.
fn nothing_appears(app: &App, what: &str, absent: impl Fn(&Node) -> bool) {
    let start = std::time::Instant::now();
    while start.elapsed() < Duration::from_secs(3) {
        assert!(absent(&app.tree().unwrap()), "{what}");
        std::thread::sleep(Duration::from_millis(250));
    }
}

/// E-updates-01: the status bar shows the version on every view (R3.1).
#[test]
#[ignore = "starts the app; run with scripts/e2e-gpui.sh"]
fn the_status_bar_shows_the_version_on_every_view() {
    let name = format!("Grace {}", version());
    let dir = project("clean").unwrap();
    let app = App::launch().unwrap();
    app.wait_for("the version on the home screen", WAIT, |t| has(t, Role::Button, &name))
        .unwrap();
    assert!(has(&app.tree().unwrap(), Role::Button, "Settings"));
    app.stop();
    let app = App::launch_with_settings(&json!({ "lastProject": dir.to_string_lossy() }), &[]).unwrap();
    let tree = app
        .wait_for("the project and the version", WAIT, |t| {
            has(t, Role::Button, &name) && t.all().iter().any(|n| n.name.starts_with("tests, "))
        })
        .unwrap();
    assert!(!tree.all().iter().any(|n| n.name.ends_with(" available")), "no marker");
    app.press_named(Role::Button, "Settings").unwrap();
    app.wait_for("the version under the Settings page", WAIT, |t| {
        has(t, Role::Button, &name) && has(t, Role::Button, "Back")
    })
    .unwrap();
}

/// E-updates-02: out of date on the pre-release channel shows the marker (R3.2).
#[test]
#[ignore = "starts the app; run with scripts/e2e-gpui.sh"]
fn out_of_date_on_the_pre_release_channel_shows_the_marker() {
    let app = App::launch_with(&[(FEED, &feed(&RC99))]).unwrap();
    app.wait_for("the marker", WAIT, |t| has(t, Role::Button, &marker_name()))
        .unwrap();
    // the startup modal makes the page inert: close it first (Escape saves nothing)
    app.wait_for("the modal", WAIT, modal_up).unwrap();
    app.key(Key::Escape).unwrap();
    let tree = app.wait_for("the modal gone", WAIT, modal_gone).unwrap();
    // e2e runs a build that is not packaged (R13.1)
    let update = tree.find(&Role::Button, "Update").expect("Update").clone();
    // On Linux the pinned AccessKit adapter drops a button's disabled state: a test there reads the tooltip only
    if cfg!(windows) {
        assert!(!update.states.enabled, "Update is off");
    }
    // a disabled button still explains itself
    app.hover(&update).unwrap();
    app.wait_for_node(Role::Tooltip, PACKAGED_ONLY).unwrap();
}

/// E-updates-03: the startup check reads an http feed once (R2.1). Windows only: the client is WinHTTP.
#[cfg(windows)]
#[test]
#[ignore = "starts the app; run with scripts/e2e-gpui.sh"]
fn the_startup_check_reads_an_http_feed_once() {
    let server = grace_e2e::updates::FeedServer::start(&RC99);
    let app = App::launch_with(&[(FEED, &server.url)]).unwrap();
    app.wait_for("the marker", WAIT, |t| has(t, Role::Button, &marker_name()))
        .unwrap();
    assert_eq!(server.requests(), 1);
}

/// E-updates-04: the last switch's result shows as a notice once the window is ready (R10.7), and is deleted. AU-22
/// and AU-23 end with it: a failed switch that went back says so, and remembers the version as failed.
#[test]
#[ignore = "starts the app; run with scripts/e2e-gpui.sh"]
fn the_last_switchs_result_shows_as_a_notice_once_the_window_is_ready() {
    let data = after_a_switch(updated_to(&version()));
    let app = App::launch_in(data.clone(), &[]).unwrap();
    app.wait_for_node(Role::Status, &format!("Updated to {}.", version()))
        .unwrap();
    assert!(!data.join("update-result.json").exists(), "applied once");
    app.stop();

    // AU-22, AU-23: the switch failed and went back to the old version
    let failed = json!({
        "from": version(), "to": "1.0.0-rc.99", "rollback": false, "ok": false, "reverted": true,
        "error": "the copy failed", "updates": null,
    });
    let app = App::launch_in(after_a_switch(failed), &[]).unwrap();
    app.wait_for_node(
        Role::Status,
        &format!(
            "Couldn't switch to 1.0.0-rc.99: the copy failed. You are still on {}.",
            version()
        ),
    )
    .unwrap();
    app.wait_until("the failed version saved", WAIT, || {
        saved(&app)["failed"] == "1.0.0-rc.99"
    })
    .unwrap();
}

/// E-updates-05: the last switch's result outlasts the last project's reopening (R10.7).
#[test]
#[ignore = "starts the app; run with scripts/e2e-gpui.sh"]
fn the_last_switchs_result_outlasts_the_last_projects_reopening() {
    let dir = project("clean").unwrap();
    let data = after_a_switch(updated_to(&version()));
    fs::write(
        data.join("settings.json"),
        json!({ "lastProject": dir.to_string_lossy() }).to_string(),
    )
    .unwrap();
    let app = App::launch_in(data, &[]).unwrap();
    app.wait_for("the project", WAIT, |t| {
        t.all().iter().any(|n| n.name.starts_with("tests, "))
    })
    .unwrap();
    app.wait_for_node(Role::Status, &format!("Updated to {}.", version()))
        .unwrap();
}

/// E-updates-07: skipping a version keeps the marker but not the modal (R4.3).
#[test]
#[ignore = "starts the app; run with scripts/e2e-gpui.sh"]
fn skipping_a_version_keeps_the_marker_but_not_the_modal() {
    let env = [(FEED, feed(&RC99))];
    let env: Vec<(&str, &str)> = env.iter().map(|(k, v)| (*k, v.as_str())).collect();
    let first = App::launch_with(&env).unwrap();
    let tree = first.wait_for("the modal", WAIT, modal_up).unwrap();
    assert!(
        has(&tree, Role::Other("Heading".into()), "Grace 1.0.0-rc.99 is available")
            || tree.all().iter().any(|n| n.name == "Grace 1.0.0-rc.99 is available")
    );
    assert!(
        tree.all().iter().any(|n| n.name
            == format!(
                "You have {}. Download: 219 MB. Your data is backed up before Grace restarts.",
                version()
            )),
        "{}",
        tree.dump()
    );
    // A dialog in a window that is not the active one never takes the focus (#301), and under Xvfb no click has made
    // this one active: the focus is proved on Windows here, and headless by `update_modal::tests`
    if cfg!(windows) {
        first
            .wait_for("Update and restart focused", WAIT, |t| {
                t.find(&Role::Button, "Update and restart")
                    .is_some_and(|b| b.states.focused)
            })
            .unwrap();
    }
    first.press_named(Role::Button, "Skip this version").unwrap();
    first.wait_for("the modal gone", WAIT, modal_gone).unwrap();
    first
        .wait_until("the skip saved", WAIT, || saved(&first)["skipped"] == "1.0.0-rc.99")
        .unwrap();
    let again = first.relaunch(&env).unwrap();
    again
        .wait_for("the marker", WAIT, |t| has(t, Role::Button, &marker_name()))
        .unwrap();
    nothing_appears(&again, "no modal for a skipped version", modal_gone);
}

/// E-updates-08: a newer version after a skip shows the modal again.
#[test]
#[ignore = "starts the app; run with scripts/e2e-gpui.sh"]
fn a_newer_version_after_a_skip_shows_the_modal_again() {
    let rc98 = feed(&[("1.0.0-rc.98", true)]);
    let first = App::launch_with(&[(FEED, &rc98)]).unwrap();
    first.wait_for("the modal", WAIT, modal_up).unwrap();
    first.press_named(Role::Button, "Skip this version").unwrap();
    first
        .wait_until("the skip saved", WAIT, || saved(&first)["skipped"] == "1.0.0-rc.98")
        .unwrap();
    let again = first.relaunch(&[(FEED, &feed(&RC99))]).unwrap();
    again.wait_for("the modal", WAIT, modal_up).unwrap();
    again
        .wait_for_node(Role::Other("Heading".into()), "Grace 1.0.0-rc.99 is available")
        .ok();
}

/// E-updates-09: closing the modal without a choice asks again (R4.5).
#[test]
#[ignore = "starts the app; run with scripts/e2e-gpui.sh"]
fn closing_the_modal_without_a_choice_asks_again() {
    let rc99 = feed(&RC99);
    let first = App::launch_with(&[(FEED, &rc99)]).unwrap();
    first.wait_for("the modal", WAIT, modal_up).unwrap();
    first
        .press_named(Role::CheckBox, "Update automatically at startup from now on")
        .unwrap(); // ticked, but nothing is saved
    first
        .wait_for("the box ticked", WAIT, |t| {
            t.find(&Role::CheckBox, "Update automatically at startup from now on")
                .is_some_and(|b| b.states.checked)
        })
        .unwrap();
    first.key(Key::Escape).unwrap();
    // the marker stays: the version is out, only the question is closed
    let tree = first.wait_for("the modal gone", WAIT, modal_gone).unwrap();
    assert!(has(&tree, Role::Button, &marker_name()));
    let saved = saved(&first);
    assert_eq!(
        (saved["skipped"].clone(), saved["autoUpdate"].as_bool().unwrap_or(false)),
        (Value::Null, false)
    );
    let again = first.relaunch(&[(FEED, &rc99)]).unwrap();
    let tree = again.wait_for("the modal", WAIT, modal_up).unwrap();
    assert!(
        tree.find(&Role::CheckBox, "Update automatically at startup from now on")
            .is_some_and(|b| !b.states.checked)
    );
}

/// E-updates-10: a failed check is quiet (R2.5): no modal, no marker, no notice.
#[test]
#[ignore = "starts the app; run with scripts/e2e-gpui.sh"]
fn a_failed_check_is_quiet() {
    let missing = fresh_data_dir().unwrap().join("missing.json");
    let app = App::launch_with(&[(FEED, &missing.to_string_lossy())]).unwrap();
    let name = format!("Grace {}", version());
    app.wait_for("the version", WAIT, |t| has(t, Role::Button, &name))
        .unwrap();
    nothing_appears(&app, "a failed check says nothing", |t| {
        modal_gone(t)
            && !t.all().iter().any(|n| n.name.ends_with(" available"))
            && !t
                .all()
                .iter()
                .any(|n| matches!(n.role, Role::Status | Role::Other(_)) && n.name.starts_with("Couldn't"))
    });
}

/// E-updates-16: no network when the startup check is off (R2.3). Windows only: it counts an HTTP feed's requests.
/// Check for updates, on the Settings page, is `check_for_updates_on_the_settings_page_asks_once`.
#[cfg(windows)]
#[test]
#[ignore = "starts the app; run with scripts/e2e-gpui.sh"]
fn no_network_when_the_startup_check_is_off() {
    let server = grace_e2e::updates::FeedServer::start(&RC99);
    let app = App::launch_with_settings(
        &json!({ "updates": { "checkAtStartup": false } }),
        &[(FEED, &server.url)],
    )
    .unwrap();
    let name = format!("Grace {}", version());
    app.wait_for("the version", WAIT, |t| has(t, Role::Button, &name))
        .unwrap();
    nothing_appears(&app, "no marker", |t| !has(t, Role::Button, &marker_name()));
    assert_eq!(server.requests(), 0);
}

#[cfg(windows)]
mod packaged {
    use super::*;
    use grace_e2e::grace_exe;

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
}

/// The settings of a person who skipped rc.99, so the startup modal does not cover the page.
fn skipped_rc99() -> Value {
    json!({ "updates": { "skipped": "1.0.0-rc.99" } })
}

/// Opens the Settings page, which opens on Updates (R6.1), once its check button is in the tree.
fn open_updates(app: &App) -> Node {
    app.press_named(Role::Button, "Settings").unwrap();
    app.wait_for("Settings › Updates", WAIT, |t| {
        has(t, Role::Button, "Check for updates") && has(t, Role::CheckBox, "Update automatically, without asking")
    })
    .unwrap()
}

fn named(tree: &Node, name: &str) -> bool {
    tree.all().iter().any(|n| n.name == name)
}

/// E-updates-11: the default channel follows the running version (R1.3). The e2e build runs a release candidate.
#[test]
#[ignore = "starts the app; run with scripts/e2e-gpui.sh"]
fn the_default_channel_follows_the_running_version() {
    let app = App::launch().unwrap();
    app.wait_for("the version", WAIT, |t| {
        has(t, Role::Button, &format!("Grace {}", version()))
    })
    .unwrap();
    let tree = open_updates(&app);
    let channel = |name: &str| {
        tree.find(&Role::RadioButton, name)
            .unwrap_or_else(|| panic!("{}", tree.dump()))
            .states
            .checked
    };
    assert!(channel("Stable and pre-releases"));
    assert!(!channel("Stable releases only"));
}

/// E-updates-12: the version list and the dev build's Install (R6.3, R6.4): the e2e build is not packaged, so every
/// switch button is off and says why.
#[test]
#[ignore = "starts the app; run with scripts/e2e-gpui.sh"]
fn the_version_list_and_the_dev_builds_install_button() {
    let app = App::launch_with_settings(&skipped_rc99(), &[(FEED, &feed(&RC99))]).unwrap();
    app.wait_for("the marker", WAIT, |t| has(t, Role::Button, &marker_name()))
        .unwrap();
    app.press_named(Role::Button, "Settings").unwrap();
    let tree = app
        .wait_for("the section", WAIT, |t| has(t, Role::Button, "Update to 1.0.0-rc.99"))
        .unwrap();
    // the release and the running version, which no release lists: a row each, with its tags
    assert!(
        named(&tree, "1.0.0-rc.99") && named(&tree, &version()),
        "{}",
        tree.dump()
    );
    assert!(named(&tree, "2026-10-29") && named(&tree, "pre-release") && named(&tree, "installed"));
    let buttons = |name: &str| {
        tree.all()
            .into_iter()
            .filter(|n| n.role == Role::Button && n.name == name)
            .count()
    };
    assert_eq!(
        (buttons("Install"), buttons("Roll back")),
        (1, 0),
        "the running row has no button"
    );
    let install = tree.find(&Role::Button, "Install").expect("Install").clone();
    let update = tree
        .find(&Role::Button, "Update to 1.0.0-rc.99")
        .expect("Update")
        .clone();
    // On Linux the pinned AccessKit adapter drops a button's disabled state: a test there reads the tooltip only
    if cfg!(windows) {
        assert!(!install.states.enabled && !update.states.enabled);
    }
    app.hover(&install).unwrap();
    app.wait_for_node(Role::Tooltip, PACKAGED_ONLY).unwrap();
}

/// E-updates-13: a channel change follows from the last check without a new request (R6.2). Windows only: it counts
/// an HTTP feed's requests.
#[cfg(windows)]
#[test]
#[ignore = "starts the app; run with scripts/e2e-gpui.sh"]
fn a_channel_change_follows_from_the_last_check_without_a_new_request() {
    let server = grace_e2e::updates::FeedServer::start(&RC99);
    let app = App::launch_with_settings(&skipped_rc99(), &[(FEED, &server.url)]).unwrap();
    app.wait_for("the marker", WAIT, |t| has(t, Role::Button, &marker_name()))
        .unwrap();
    open_updates(&app);
    let stable = app.wait_for_node(Role::RadioButton, "Stable releases only").unwrap();
    app.click(&stable).unwrap();
    app.wait_for("the marker gone", WAIT, |t| {
        !named(t, "1.0.0-rc.99 available") && !named(t, &marker_name()) && !named(t, "1.0.0-rc.99")
    })
    .unwrap();
    app.wait_until("the channel saved", WAIT, || saved(&app)["channel"] == "stable")
        .unwrap();
    assert_eq!(server.requests(), 1);
}

/// E-updates-14: Back returns to the open project unchanged (R6.1), and so does Escape.
#[test]
#[ignore = "starts the app; run with scripts/e2e-gpui.sh"]
fn back_returns_to_the_open_project_unchanged() {
    let dir = project("clean").unwrap();
    let app = App::launch_with_settings(&json!({ "lastProject": dir.to_string_lossy() }), &[]).unwrap();
    let in_project = |t: &Node| t.all().iter().any(|n| n.name.starts_with("tests, "));
    app.wait_for("the project", WAIT, in_project).unwrap();
    open_updates(&app);
    // under the page the project view takes no clicks and no screen reader's attention
    let tree = app.tree().unwrap();
    assert!(
        !in_project(&tree) && !has(&tree, Role::Button, "Run all"),
        "{}",
        tree.dump()
    );
    assert!(
        has(&tree, Role::Button, &format!("Grace {}", version())),
        "the status bar stays"
    );
    app.press_named(Role::Button, "Back").unwrap();
    app.wait_for("the project again", WAIT, |t| {
        in_project(t) && !has(t, Role::Button, "Back")
    })
    .unwrap();
    // Escape goes back too
    open_updates(&app);
    app.key(Key::Escape).unwrap();
    app.wait_for("the project again", WAIT, |t| {
        in_project(t) && !has(t, Role::Button, "Back")
    })
    .unwrap();
}

/// E-updates-15: a failed check shows its reason in the settings (R2.5), and no modal.
#[test]
#[ignore = "starts the app; run with scripts/e2e-gpui.sh"]
fn a_failed_check_shows_its_reason_in_the_settings() {
    let missing = fresh_data_dir().unwrap().join("missing.json");
    let app = App::launch_with(&[(FEED, &missing.to_string_lossy())]).unwrap();
    app.wait_for("the version", WAIT, |t| {
        has(t, Role::Button, &format!("Grace {}", version()))
    })
    .unwrap();
    open_updates(&app);
    app.press_named(Role::Button, "Check for updates").unwrap();
    let tree = app
        .wait_for("the reason", WAIT, |t| {
            t.all()
                .iter()
                .any(|n| n.name.starts_with("Couldn't check for updates: "))
        })
        .unwrap();
    assert!(modal_gone(&tree));
}

/// E-updates-06: what main refused over IPC has no counterpart here (a version is a `Version`, a channel a
/// `Channel`, so an invalid request cannot be made, as E-appearance-06 and OE-07). Its valid half: What's new reaches
/// the system's link seam, a channel change saves and hides the marker, and a build that is not packaged installs
/// nothing.
#[test]
#[ignore = "starts the app; run with scripts/e2e-gpui.sh"]
fn valid_update_requests_reach_the_updater() {
    let app = App::launch_with(&[(FEED, &feed(&RC99))]).unwrap();
    app.wait_for("the modal", WAIT, modal_up).unwrap();
    app.press_named(Role::Button, "What's new").unwrap();
    app.wait_until("the release page", WAIT, || {
        app.opened_urls() == ["https://github.com/hpagniez/grace/releases/tag/v1.0.0-rc.99"]
    })
    .unwrap();
    app.key(Key::Escape).unwrap();
    app.wait_for("the modal gone", WAIT, modal_gone).unwrap();
    open_updates(&app);
    // the dev build installs nothing: Update is off with its reason
    let tree = app.tree().unwrap();
    let update = tree
        .find(&Role::Button, "Update to 1.0.0-rc.99")
        .expect("Update")
        .clone();
    app.hover(&update).unwrap();
    app.wait_for_node(Role::Tooltip, PACKAGED_ONLY).unwrap();
    let stable = app.wait_for_node(Role::RadioButton, "Stable releases only").unwrap();
    app.click(&stable).unwrap();
    app.wait_for("the marker gone", WAIT, |t| !named(t, "1.0.0-rc.99 available"))
        .unwrap();
    app.wait_until("the channel saved", WAIT, || saved(&app)["channel"] == "stable")
        .unwrap();
}

/// E-updates-16's second half, and AU-10: Check for updates asks once, shows the marker and when it checked.
#[cfg(windows)]
#[test]
#[ignore = "starts the app; run with scripts/e2e-gpui.sh"]
fn check_for_updates_on_the_settings_page_asks_once() {
    let server = grace_e2e::updates::FeedServer::start(&RC99);
    let app = App::launch_with_settings(
        &json!({ "updates": { "checkAtStartup": false } }),
        &[(FEED, &server.url)],
    )
    .unwrap();
    let tree = open_updates(&app);
    assert!(
        !tree
            .find(&Role::CheckBox, "Check for updates")
            .expect("the box")
            .states
            .checked
    );
    assert!(named(&tree, "Check for updates to see other versions"));
    nothing_appears(&app, "no request before the click", |_| server.requests() == 0);
    app.press_named(Role::Button, "Check for updates").unwrap();
    let tree = app
        .wait_for("the marker", WAIT, |t| named(t, "1.0.0-rc.99 available"))
        .unwrap();
    assert_eq!(server.requests(), 1);
    assert!(tree.all().iter().any(|n| n.name.starts_with("Last checked ")));
}

/// The Versions table's dialog, which the e2e build opens on `GRACE_E2E_VIEW`: a build that is not packaged leaves
/// every table button off, and a packaged one reads no test feed.
fn dialog(view: &str) -> (App, Node) {
    let app = App::launch_with(&[("GRACE_E2E_VIEW", view)]).unwrap();
    let tree = app
        .wait_for("the dialog", WAIT, |t| has(t, Role::Button, "Cancel"))
        .unwrap();
    (app, tree)
}

/// R7, AU-16: a rollback with a saved copy says what it restores and warns, and Cancel is where the focus starts.
#[test]
#[ignore = "starts the app; run with scripts/e2e-gpui.sh"]
fn the_rollback_dialog_says_what_it_restores_and_warns() {
    let (app, tree) = dialog("switch-rollback");
    assert!(named(&tree, "Roll back to 1.0.0-rc.4?"), "{}", tree.dump());
    assert!(tree.all().iter().any(|n| n.name.starts_with(
        "Grace backs up your current data, then restores the data saved when you last used 1.0.0-rc.4 ("
    )));
    let warning = tree
        .all()
        .into_iter()
        .find(|n| {
            n.name
                .starts_with("Going back to an older version may break your data.")
        })
        .expect("the warning");
    assert!(warning.role == Role::Status, "{warning:?}");
    assert!(has(&tree, Role::Button, "Roll back and restart"));
    // A dialog in a window that is not the active one never takes the focus (#301): proved on Windows here, and
    // headless by `switch_dialog::tests`
    if cfg!(windows) {
        app.wait_for("Cancel focused", WAIT, |t| {
            t.find(&Role::Button, "Cancel").is_some_and(|b| b.states.focused)
        })
        .unwrap();
    }
    app.key(Key::Escape).unwrap();
    app.wait_for("the dialog gone", WAIT, |t| !has(t, Role::Button, "Cancel"))
        .unwrap();
}

/// R7.6, AU-24: an install with a saved copy asks which data to use, the current data first checked.
#[test]
#[ignore = "starts the app; run with scripts/e2e-gpui.sh"]
fn the_install_dialog_asks_which_data_to_use() {
    let (app, tree) = dialog("switch-install");
    assert!(named(&tree, "Install 1.0.0-rc.99?"), "{}", tree.dump());
    assert!(has(&tree, Role::Button, "Install and restart"));
    assert!(
        !tree.all().iter().any(|n| n.name.starts_with("Going back")),
        "no warning on an install"
    );
    let saved = |t: &Node| {
        t.all()
            .into_iter()
            .find(|n| n.role == Role::RadioButton && n.name.starts_with("Use the data you had in 1.0.0-rc.99 ("))
            .map(|n| n.states.checked)
    };
    assert_eq!(saved(&tree), Some(false));
    assert!(
        tree.find(&Role::RadioButton, "Keep your current data")
            .is_some_and(|r| r.states.checked)
    );
    let radio = tree
        .all()
        .into_iter()
        .find(|n| n.role == Role::RadioButton && n.name.starts_with("Use the data you had in"))
        .unwrap()
        .clone();
    app.click(&radio).unwrap();
    app.wait_for("the saved data chosen", WAIT, |t| saved(t) == Some(true))
        .unwrap();
    app.press_named(Role::Button, "Cancel").unwrap();
    app.wait_for("the dialog gone", WAIT, |t| !has(t, Role::Button, "Cancel"))
        .unwrap();
}

/// TEMPORARY (#461): clicks the install dialog's radio as the test above does, 100 times, and records where the
/// radio was in the tree clicked from, where it was after the click, the pointer and the focus. Always fails, so
/// libtest prints the record.
#[test]
#[ignore = "starts the app; run with scripts/e2e-gpui.sh"]
fn loop_461_install_dialog_click() {
    use std::time::Instant;
    let xdo = |args: &[&str]| -> String {
        std::process::Command::new("xdotool")
            .args(args)
            .output()
            .map(|o| {
                String::from_utf8_lossy(&o.stdout)
                    .split_whitespace()
                    .collect::<Vec<_>>()
                    .join(" ")
            })
            .unwrap_or_else(|e| e.to_string())
    };
    let saved = |t: &Node| {
        t.all()
            .into_iter()
            .find(|n| n.role == Role::RadioButton && n.name.starts_with("Use the data you had in"))
            .cloned()
    };
    let y =
        |r: Option<grace_e2e::Rect>| r.map_or("-".to_string(), |r| format!("{},{} {}x{}", r.x, r.y, r.width, r.height));
    let (mut out, mut passes, mut fails) = (String::new(), 0, 0);
    for i in 0..100 {
        let (app, tree) = dialog("switch-install");
        let seen = Instant::now();
        let radio = saved(&tree).unwrap();
        let dialog_rect = tree
            .all()
            .into_iter()
            .find(|n| n.role == Role::Dialog)
            .and_then(|n| n.rect);
        app.click(&radio).unwrap();
        let clicked = seen.elapsed().as_millis();
        let mouse = xdo(&["getmouselocation", "--shell"]);
        let focus = xdo(&["getwindowfocus"]);
        let geometry = xdo(&["getwindowgeometry", "--shell", &focus]);
        let mut samples = Vec::new();
        while seen.elapsed() < Duration::from_millis(700) {
            if let Ok(t) = app.tree()
                && let Some(r) = saved(&t)
            {
                samples.push(format!(
                    "{}ms:{}{}",
                    seen.elapsed().as_millis(),
                    r.rect.map_or(-1, |r| r.y),
                    if r.states.checked { "*" } else { "" }
                ));
            }
        }
        let ok = app
            .wait_for("checked", Duration::from_secs(3), |t| {
                saved(t).is_some_and(|r| r.states.checked)
            })
            .is_ok();
        let after = app.tree().unwrap();
        let settled = saved(&after).and_then(|r| r.rect);
        let settled_dialog = after
            .all()
            .into_iter()
            .find(|n| n.role == Role::Dialog)
            .and_then(|n| n.rect);
        let focused = after
            .all()
            .into_iter()
            .find(|n| n.states.focused)
            .map_or("-".to_string(), |n| format!("{:?} {:?}", n.role, n.name));
        if ok {
            passes += 1;
        } else {
            fails += 1;
        }
        out.push_str(&format!(
            "#{i} {} clicked-from radio={} dialog={} | settled radio={} dialog={} | click at {clicked}ms | {mouse} | \
             focus={focus} [{geometry}] | focused node {focused} | samples {}\n",
            if ok { "PASS" } else { "FAIL" },
            y(radio.rect),
            y(dialog_rect),
            y(settled),
            y(settled_dialog),
            samples.join(" "),
        ));
    }
    panic!("loop #461: {passes} passed, {fails} failed\n{out}");
}

/// The install's progress dialog, which the e2e build opens on `GRACE_E2E_VIEW`: an e2e build is not packaged and
/// installs nothing (R13.1). R8: the title, the bar with its value and name, the step's words, Cancel; none at the
/// hand-over; a failure's message with the release page and Close.
fn progress(view: &str, label: &str) -> (App, Node) {
    let app = App::launch_with(&[("GRACE_E2E_VIEW", view)]).unwrap();
    let tree = app
        .wait_for("the dialog", WAIT, |t| named(t, label))
        .unwrap_or_else(|e| panic!("{e}"));
    (app, tree)
}

#[test]
#[ignore = "starts the app; run with scripts/e2e-gpui.sh"]
fn the_progress_dialog_shows_the_download_and_ignores_escape() {
    let (app, tree) = progress("progress-download", "Downloading… 92 of 219 MB");
    assert!(named(&tree, "Updating to 1.0.0-rc.99"), "{}", tree.dump());
    let bar = tree
        .all()
        .into_iter()
        .find(|n| n.role == Role::ProgressBar && n.name == "Updating to 1.0.0-rc.99")
        .unwrap_or_else(|| panic!("the bar: {}", tree.dump()));
    assert_eq!(bar.value, Some(42.));
    assert!(has(&tree, Role::Button, "Cancel"));
    if cfg!(windows) {
        // proved headless by `update_progress::tests` (#301)
        app.wait_for("Cancel focused", WAIT, |t| {
            t.find(&Role::Button, "Cancel").is_some_and(|b| b.states.focused)
        })
        .unwrap();
    }
    app.key(Key::Escape).unwrap();
    let still = app.tree().unwrap();
    assert!(
        has(&still, Role::Button, "Cancel"),
        "Escape does nothing while a step runs"
    );
}

#[test]
#[ignore = "starts the app; run with scripts/e2e-gpui.sh"]
fn the_progress_dialog_waits_without_a_value_and_has_no_cancel_at_the_hand_over() {
    let (_app, tree) = progress("progress-unpack", "Unpacking…");
    let bar = tree.all().into_iter().find(|n| n.role == Role::ProgressBar).unwrap();
    assert_eq!(bar.value, None);
    assert!(has(&tree, Role::Button, "Cancel"));
    let (_app, tree) = progress("progress-restart", "Restarting Grace…");
    assert!(!has(&tree, Role::Button, "Cancel") && !closes(&tree));
}

#[test]
#[ignore = "starts the app; run with scripts/e2e-gpui.sh"]
fn the_progress_dialog_shows_a_failure_with_the_release_page_and_closes_on_escape() {
    let message = "The download was damaged. Try again, or use the release page.";
    let (app, tree) = progress("progress-failed", message);
    assert!(named(&tree, "Updating to 1.0.0-rc.99"));
    assert!(has(&tree, Role::Button, "release page"));
    assert!(closes(&tree));
    app.key(Key::Escape).unwrap();
    app.wait_for("the dialog gone", WAIT, |t| !closes(t)).unwrap();
}

/// The dialog's own Close button: Windows' title bar has a "Close" button too, which closes the window.
fn closes(tree: &Node) -> bool {
    tree.all()
        .iter()
        .any(|n| n.role == Role::Button && n.name == "Close" && n.description != "Closes the window")
}
