//! `SwitchDialog.test.tsx`, test for test, on the app's window with GPUI Kit's `Root` around it, where the dialog
//! opens. What a screen reader is told is the e2e tests' (`grace-e2e/tests/updates.rs`).
use super::*;
use crate::testing::{self, Harness, release, update_view};
use crate::window::GraceWindow;
use gpui::{Modifiers, TestAppContext, VisualTestContext};
use gpui_component::Root;
use grace_core::state::AppState;

const RUNNING: &str = "1.0.0-rc.5";

fn window(cx: &mut TestAppContext) -> (Harness, VisualTestContext) {
    let mut state = AppState::new();
    state.loaded = true;
    state.updates = Some(update_view(RUNNING, &["1.0.0-rc.6", RUNNING, "1.0.0-rc.4"]));
    let data_dir = std::env::temp_dir().join(format!("grace-switch-{}", std::process::id()));
    let (h, _) = testing::open_in(cx, data_dir, 1200., state, |_, _, _| {
        Box::new(|_, _, _| gpui::div().into_any_element())
    });
    let grace = h.grace.clone();
    let window = cx.add_window(move |window, cx| {
        let view = cx.new(|cx| GraceWindow::with_grace(grace, window, cx));
        Root::new(view, window, cx)
    });
    let mut vcx = VisualTestContext::from_window(window.into(), cx);
    vcx.simulate_resize(gpui::size(px(1200.), px(700.)));
    h.update(&mut vcx, |s| s.loaded = true);
    (h, vcx)
}

/// local noon, so the local date is the same in every time zone
fn copy(version: &str) -> Backup {
    use chrono::TimeZone;
    Backup {
        version: version.into(),
        saved_at: chrono::Local
            .with_ymd_and_hms(2026, 10, 29, 12, 0, 0)
            .unwrap()
            .to_rfc3339(),
    }
}

/// The dialog for `target`, open, with the app's window behind it.
fn show(
    cx: &mut TestAppContext,
    target: &str,
    backup: Option<Backup>,
) -> (Harness, VisualTestContext, Entity<SwitchDialog>) {
    let (h, mut vcx) = window(cx);
    let grace = h.grace.clone();
    let target = release(target);
    let view = vcx.update(|window, cx| open(&grace, target, RUNNING.into(), backup, window, cx));
    vcx.run_until_parked();
    (h, vcx, view)
}

fn up(cx: &mut VisualTestContext) -> bool {
    cx.debug_bounds("switch-dialog").is_some()
}

fn click(cx: &mut VisualTestContext, id: &'static str) {
    let b = cx.debug_bounds(id).unwrap_or_else(|| panic!("{id} is drawn"));
    cx.simulate_click(b.center(), Modifiers::none());
    cx.run_until_parked();
}

fn focused(
    cx: &mut VisualTestContext,
    view: &Entity<SwitchDialog>,
    focus: impl Fn(&SwitchDialog) -> FocusHandle,
) -> bool {
    let handle = view.read_with(cx, |d, _| focus(d));
    cx.update(|window, _| handle.is_focused(window))
}

fn calls(h: &Harness) -> Vec<String> {
    h.backend.calls()
}

/// R7: "says what the saved copy restores and warns about the backup of the running version"
#[gpui::test]
fn says_what_the_saved_copy_restores_and_warns_about_the_backup_of_the_running_version(cx: &mut TestAppContext) {
    let (_h, mut cx, _view) = show(cx, "1.0.0-rc.4", Some(copy("1.0.0-rc.4")));
    assert!(up(&mut cx));
    assert_eq!(title_text(true, "1.0.0-rc.4"), "Roll back to 1.0.0-rc.4?");
    assert_eq!(
        rollback_text("1.0.0-rc.4", Some(&copy("1.0.0-rc.4"))),
        "Grace backs up your current data, then restores the data saved when you last used 1.0.0-rc.4 (2026-10-29)."
    );
    assert_eq!(
        warning_text(RUNNING, Some(&copy("1.0.0-rc.4"))),
        "Going back to an older version may break your data. Runs, settings and secrets added since then are not in the \
         restored copy; they stay in the backup of 1.0.0-rc.5, and come back if you install 1.0.0-rc.5 again and use its \
         saved data."
    );
    assert!(cx.debug_bounds("switch-warning").is_some());
}

/// "focuses Cancel"
#[gpui::test]
fn focuses_cancel(cx: &mut TestAppContext) {
    let (_h, mut cx, view) = show(cx, "1.0.0-rc.4", Some(copy("1.0.0-rc.4")));
    assert!(focused(&mut cx, &view, |d| d.cancel_focus.clone()));
}

/// "says the target starts from the current data when no copy exists"
#[gpui::test]
fn says_the_target_starts_from_the_current_data_when_no_copy_exists(cx: &mut TestAppContext) {
    let (_h, mut cx, _view) = show(cx, "1.0.0-rc.4", None);
    assert_eq!(
        rollback_text("1.0.0-rc.4", None),
        "Grace backs up your current data. 1.0.0-rc.4 has no saved data on this computer, so it starts from your \
         current data, which it may not read correctly."
    );
    // only the first sentence of the warning
    assert_eq!(
        warning_text(RUNNING, None),
        "Going back to an older version may break your data."
    );
    assert!(cx.debug_bounds("switch-warning").is_some());
}

/// "Roll back and restart restores the copy when there is one"
#[gpui::test]
fn roll_back_and_restart_restores_the_copy_when_there_is_one(cx: &mut TestAppContext) {
    let (h, mut cx, _view) = show(cx, "1.0.0-rc.4", Some(copy("1.0.0-rc.4")));
    assert_eq!(confirm_text(true), "Roll back and restart");
    click(&mut cx, "switch-confirm");
    assert_eq!(calls(&h), ["install_update 1.0.0-rc.4 true"]);
    assert!(!up(&mut cx));
}

/// "Roll back and restart keeps the data when there is no copy"
#[gpui::test]
fn roll_back_and_restart_keeps_the_data_when_there_is_no_copy(cx: &mut TestAppContext) {
    let (h, mut cx, _view) = show(cx, "1.0.0-rc.4", None);
    click(&mut cx, "switch-confirm");
    assert_eq!(calls(&h), ["install_update 1.0.0-rc.4 false"]);
}

/// "Cancel and Escape cancel"
#[gpui::test]
fn cancel_and_escape_cancel(cx: &mut TestAppContext) {
    let (h, mut cx, _view) = show(cx, "1.0.0-rc.4", None);
    click(&mut cx, "switch-cancel");
    assert!(!up(&mut cx));
    cx.update(|window, cx| {
        let grace = h.grace.clone();
        {
            open(&grace, release("1.0.0-rc.4"), RUNNING.into(), None, window, cx);
        }
    });
    cx.run_until_parked();
    assert!(up(&mut cx));
    cx.simulate_keystrokes("escape");
    assert!(!up(&mut cx));
    assert!(calls(&h).is_empty());
}

/// R19.1: "is a dialog-style box with a 16 px title, the action first and Cancel last"
#[gpui::test]
fn is_a_dialog_with_the_action_first_and_cancel_last(cx: &mut TestAppContext) {
    let (_h, mut cx, _view) = show(cx, "1.0.0-rc.6", Some(copy("1.0.0-rc.6")));
    let (confirm, cancel) = (
        cx.debug_bounds("switch-confirm").unwrap(),
        cx.debug_bounds("switch-cancel").unwrap(),
    );
    assert!(confirm.right() <= cancel.left());
    assert_eq!(confirm_text(false), "Install and restart");
}

/// "styles Roll back and restart as a danger and its warning as a notice"
#[gpui::test]
fn styles_roll_back_and_restart_as_a_danger_and_its_warning_as_a_notice(cx: &mut TestAppContext) {
    let (_h, mut cx, _view) = show(cx, "1.0.0-rc.4", Some(copy("1.0.0-rc.4")));
    assert!(cx.debug_bounds("switch-warning").is_some());
    assert_eq!(NoticeKind::Warning.role(), Role::Status);
}

/// R7.6: "offers the saved data or the current data, the current data selected"
#[gpui::test]
fn offers_the_saved_data_or_the_current_data_the_current_data_selected(cx: &mut TestAppContext) {
    let (_h, mut cx, view) = show(cx, "1.0.0-rc.6", Some(copy("1.0.0-rc.6")));
    assert_eq!(title_text(false, "1.0.0-rc.6"), "Install 1.0.0-rc.6?");
    assert_eq!(
        saved_text("1.0.0-rc.6", &copy("1.0.0-rc.6")),
        "Use the data you had in 1.0.0-rc.6 (2026-10-29)"
    );
    assert!(cx.debug_bounds("switch-saved").is_some() && cx.debug_bounds("switch-keep").is_some());
    assert!(cx.debug_bounds("switch-saved-dot").is_none());
    assert!(cx.debug_bounds("switch-keep-dot").is_some());
    assert!(cx.debug_bounds("switch-warning").is_none());
    assert!(!view.read_with(&cx, |d, _| d.use_saved));
}

/// "Install and restart keeps the current data by default"
#[gpui::test]
fn install_and_restart_keeps_the_current_data_by_default(cx: &mut TestAppContext) {
    let (h, mut cx, view) = show(cx, "1.0.0-rc.6", Some(copy("1.0.0-rc.6")));
    assert!(focused(&mut cx, &view, |d| d.confirm_focus.clone()));
    click(&mut cx, "switch-confirm");
    assert_eq!(calls(&h), ["install_update 1.0.0-rc.6 false"]);
}

/// "Install and restart restores the saved data when chosen"
#[gpui::test]
fn install_and_restart_restores_the_saved_data_when_chosen(cx: &mut TestAppContext) {
    let (h, mut cx, _view) = show(cx, "1.0.0-rc.6", Some(copy("1.0.0-rc.6")));
    click(&mut cx, "switch-saved");
    assert!(cx.debug_bounds("switch-saved-dot").is_some());
    click(&mut cx, "switch-confirm");
    assert_eq!(calls(&h), ["install_update 1.0.0-rc.6 true"]);
}

/// "Cancel cancels"
#[gpui::test]
fn cancel_cancels(cx: &mut TestAppContext) {
    let (h, mut cx, _view) = show(cx, "1.0.0-rc.6", Some(copy("1.0.0-rc.6")));
    click(&mut cx, "switch-cancel");
    assert!(!up(&mut cx));
    assert!(calls(&h).is_empty());
}
