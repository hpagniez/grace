//! `grace-drive`, the bench's helper (P6 plan, slice 1): `locate` finds Run all where a real click starts the run, and
//! `key` reaches the window. Windows only, as the helper. They start the real app, so they are ignored by
//! `cargo test --workspace`; `scripts/e2e-gpui.sh` runs them.
#![cfg(windows)]
use std::process::Command;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use grace_e2e::{App, Node, Role, project};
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

/// The time `click` or `key` printed is now, in Unix ms.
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
fn a_click_off_the_window_is_refused() {
    let app = open();
    let out = Command::new(env!("CARGO_BIN_EXE_grace-drive"))
        .args(["click", &app.pid().to_string(), "-30000", "-30000"])
        .output()
        .unwrap();
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("is not on process"));
}
