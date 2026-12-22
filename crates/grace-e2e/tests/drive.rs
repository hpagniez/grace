//! `grace-drive`, the bench's helper (P6 plan, slices 1, 3 and 5b): `locate` finds Run all where a real click starts the
//! run, `key` and `wheel` reach the window, `ping` times its answers, `watch` times a click to the screen's pixels and
//! `show` minimises the window. Windows only, as the helper. They start the real app, so they are ignored by
//! `cargo test --workspace`; `scripts/e2e-gpui.sh` runs them.
#![cfg(windows)]
use std::io::{BufRead as _, BufReader};
use std::process::{Command, Stdio};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use grace_e2e::{App, Node, Role, many_features, project};
use serde_json::json;
use windows::Win32::Foundation::POINT;
use windows::Win32::UI::WindowsAndMessaging::GetCursorPos;

const RUN: Duration = Duration::from_secs(60);

fn drive(args: &[&str]) -> String {
    let out = Command::new(env!("CARGO_BIN_EXE_grace-drive"))
        .args(args)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "grace-drive {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).unwrap().trim().to_owned()
}

/// The time `click`, `key` or `wheel` printed is now, in Unix ms.
fn check_sent_now(printed: &str) {
    let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis();
    let sent: u128 = printed.parse().unwrap();
    assert!(sent <= now && now - sent < 10_000, "{sent} is not now ({now})");
}

fn pointer() -> (i32, i32) {
    let mut p = POINT::default();
    // SAFETY: the call writes one POINT to the pointer it is given
    unsafe { GetCursorPos(&mut p) }.unwrap();
    (p.x, p.y)
}

fn focused(tree: &Node) -> Option<String> {
    tree.all()
        .into_iter()
        .find(|n| n.states.focused)
        .map(|n| format!("{:?} {}", n.role, n.name))
}

fn open() -> App {
    let dir = project("clean").unwrap();
    let app = App::launch_with_settings(&json!({ "lastProject": dir.to_string_lossy() }), &[]).unwrap();
    app.wait_for_node(Role::Button, "Run all").unwrap();
    app
}

#[test]
#[ignore = "starts the app; run with scripts/e2e-gpui.sh"]
fn a_click_where_locate_finds_run_all_runs_the_tests() {
    let app = open();
    let pid = app.pid().to_string();
    let found: serde_json::Value = serde_json::from_str(&drive(&["locate", &pid, "Button:Run all"])).unwrap();
    let r = &found["Button:Run all"];
    let at = |k: &str| r[k].as_i64().unwrap();
    let (x, y) = (at("x") + at("width") / 2, at("y") + at("height") / 2);
    let before = pointer();
    check_sent_now(&drive(&["click", &pid, &x.to_string(), &y.to_string()]));
    // the pointer goes back: left on Run all, it would hover it through the bench's next starts
    assert_eq!(pointer(), before);
    app.wait_for("the run Finished", RUN, |t| {
        t.all().into_iter().any(|n| n.name == "Finished")
    })
    .unwrap();
}

#[test]
#[ignore = "starts the app; run with scripts/e2e-gpui.sh"]
fn a_key_reaches_the_window() {
    let app = open();
    let before = focused(&app.tree().unwrap());
    check_sent_now(&drive(&["key", &app.pid().to_string(), "Tab"]));
    app.wait_for("the focus to move", Duration::from_secs(15), |t| {
        focused(t).is_some() && focused(t) != before
    })
    .unwrap();
}

#[test]
#[ignore = "starts the app; run with scripts/e2e-gpui.sh"]
fn the_wheel_scrolls_the_tree_and_back() {
    let dir = many_features(300);
    let app = App::launch_with_settings(&json!({ "lastProject": dir.to_string_lossy() }), &[]).unwrap();
    let first = |t: &Node| t.all().into_iter().any(|n| n.name.starts_with("feature-000.feature, "));
    let long = Duration::from_secs(60);
    app.wait_for("the first feature", long, first).unwrap();
    let pid = app.pid().to_string();
    let found: serde_json::Value = serde_json::from_str(&drive(&["locate", &pid, "Tree:Tests"])).unwrap();
    let r = &found["Tree:Tests"];
    let at = |k: &str| r[k].as_i64().unwrap();
    let (x, y) = (at("x") + at("width") / 2, at("y") + at("height") / 2);
    let before = pointer();
    let wheel = |notches: &str| check_sent_now(&drive(&["wheel", &pid, &x.to_string(), &y.to_string(), notches]));
    wheel("-60");
    assert_eq!(pointer(), before);
    app.wait_for("the first feature out of view", long, |t| {
        t.all().into_iter().any(|n| n.name.starts_with("feature-")) && !first(t)
    })
    .unwrap();
    wheel("60");
    app.wait_for("the first feature again", long, first).unwrap();
    drop(app);
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
#[ignore = "starts the app; run with scripts/e2e-gpui.sh"]
fn ping_times_the_windows_answers_until_the_stop_file_or_the_windows_end() {
    let app = open();
    let stop = std::env::temp_dir().join(format!("grace-drive-stop-{}", std::process::id()));
    let _ = std::fs::remove_file(&stop);
    let ping = || {
        let mut child = Command::new(env!("CARGO_BIN_EXE_grace-drive"))
            .args(["ping", &app.pid().to_string()])
            .arg(&stop)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        let mut out = BufReader::new(child.stdout.take().unwrap()).lines();
        assert_eq!(out.next().unwrap().unwrap(), "pinging");
        (child, out)
    };
    let (mut child, mut out) = ping();
    std::fs::write(&stop, "").unwrap();
    let said = out.next().unwrap().unwrap();
    let (longest, asked) = said.split_once(' ').unwrap();
    assert!(longest.parse::<u64>().unwrap() < 20_000, "{longest} ms");
    check_sent_now(asked);
    assert!(child.wait().unwrap().success());
    std::fs::remove_file(&stop).unwrap();
    // no stop file: it ends with the window, not never
    let (child, _out) = ping();
    drop(app);
    let ended = child.wait_with_output().unwrap();
    assert!(!ended.status.success());
    assert!(String::from_utf8_lossy(&ended.stderr).contains("the window is gone"));
}

#[test]
#[ignore = "starts the app; run with scripts/e2e-gpui.sh"]
fn watch_times_a_click_to_the_pixels_and_show_minimises_the_window_and_restores_it() {
    let app = open();
    let pid = app.pid().to_string();
    let tabs = ["Tab:HTTP (0)", "Tab:Console"];
    let found: serde_json::Value = serde_json::from_str(&drive(&["locate", &pid, tabs[0], tabs[1]])).unwrap();
    let at = |tab: &str, k: &str| found[tab][k].as_i64().unwrap();
    let middle = |tab: &str| {
        let half = |k: &str, size: &str| (at(tab, k) + at(tab, size) / 2).to_string();
        [half("x", "width"), half("y", "height")]
    };
    // the click on one tab, seen on the other, which stops looking selected
    let watch = |tab: &str, seen: &str, how: &str| {
        let [x, y] = middle(tab);
        let area = ["x", "y", "width", "height"].map(|k| at(seen, k).to_string());
        let [left, top, width, height] = &area;
        let before = pointer();
        let said = drive(&["watch", &pid, &x, &y, left, top, width, height, how]);
        assert_eq!(pointer(), before);
        let ms: Vec<u128> = said.split(' ').map(|n| n.parse().unwrap()).collect();
        let [sent, shown, longest_look] = ms[..] else {
            panic!("three numbers, not {said:?}")
        };
        check_sent_now(&sent.to_string());
        assert!(sent <= shown && shown - sent < 5_000 && longest_look < 5_000, "{said}");
    };
    watch(tabs[0], tabs[1], "rest");

    check_sent_now(&drive(&["show", &pid, "minimised"]));
    let [x, y] = middle(tabs[1]);
    let out = Command::new(env!("CARGO_BIN_EXE_grace-drive"))
        .args(["click", &pid, &x, &y])
        .output()
        .unwrap();
    assert!(!out.status.success(), "a minimised window takes no click");
    check_sent_now(&drive(&["show", &pid, "restored"]));
    app.wait_for_node(Role::Button, "Run all").unwrap();
    watch(tabs[1], tabs[0], "move");
}

#[test]
#[ignore = "starts the app; run with scripts/e2e-gpui.sh"]
fn a_click_off_the_window_is_refused() {
    let app = open();
    let out = Command::new(env!("CARGO_BIN_EXE_grace-drive"))
        .args(["click", &app.pid().to_string(), "-30000", "-30000"])
        .output()
        .unwrap();
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("is not on process"));
}
