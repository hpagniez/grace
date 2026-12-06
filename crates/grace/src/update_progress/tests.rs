//! `UpdateProgress.test.tsx`, test for test, on the app's window with GPUI Kit's `Root` around it, where the dialog
//! opens. What a screen reader is told is the e2e tests' (`grace-e2e/tests/updates.rs`).
use super::*;
use crate::testing::{self, Harness, update_view};
use crate::window::GraceWindow;
use gpui::{TestAppContext, VisualTestContext};
use gpui_component::Root;
use grace_core::model::updates::UpdateStep;
use grace_core::state::AppState;

fn window(cx: &mut TestAppContext, progress: Option<UpdateProgress>) -> (Harness, VisualTestContext) {
    let mut state = AppState::new();
    state.loaded = true;
    state.updates = Some(update_view("1.0.0-rc.5", &["1.0.0-rc.6", "1.0.0-rc.5"]));
    let data_dir = std::env::temp_dir().join(format!("grace-progress-{}", std::process::id()));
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
    if progress.is_some() {
        set(&h, &mut vcx, progress);
    }
    (h, vcx)
}

fn set(h: &Harness, cx: &mut VisualTestContext, progress: Option<UpdateProgress>) {
    h.update(cx, |s| s.update_progress = progress);
    cx.run_until_parked();
}

fn step(step: UpdateStep, received: u64, rollback: bool) -> UpdateProgress {
    UpdateProgress::Step {
        version: if rollback { "1.0.0-rc.4" } else { "1.0.0-rc.6" }.into(),
        rollback,
        step,
        received,
        total: 218_557_130,
    }
}

fn download(received: u64) -> UpdateProgress {
    step(UpdateStep::Download, received, false)
}

fn failed(error: &str) -> UpdateProgress {
    UpdateProgress::Error {
        version: "1.0.0-rc.6".into(),
        rollback: false,
        error: error.into(),
    }
}

fn up(cx: &mut VisualTestContext) -> bool {
    cx.debug_bounds("update-progress").is_some()
}

fn click(cx: &mut VisualTestContext, id: &'static str) {
    let b = cx.debug_bounds(id).unwrap_or_else(|| panic!("{id} is drawn"));
    cx.simulate_click(b.center(), gpui::Modifiers::none());
    cx.run_until_parked();
}

fn view(cx: &mut VisualTestContext) -> Entity<UpdateProgressView> {
    cx.update(|window, cx| {
        let root = window.root::<Root>().flatten().expect("the root");
        let me = root
            .read(cx)
            .view()
            .clone()
            .downcast::<GraceWindow>()
            .expect("Grace's window");
        me.read(cx)
            .update_progress
            .as_ref()
            .expect("the dialog is up")
            .1
            .clone()
    })
}

fn cancel_focused(cx: &mut VisualTestContext) -> bool {
    let handle = view(cx).read_with(cx, |v, _| v.cancel_focus.clone());
    cx.update(|window, _| handle.is_focused(window))
}

/// "is closed until an install is under way"
#[gpui::test]
fn is_closed_until_an_install_is_under_way(cx: &mut TestAppContext) {
    let (h, mut cx) = window(cx, None);
    assert!(!up(&mut cx));
    set(&h, &mut cx, Some(download(0)));
    assert!(up(&mut cx));
    set(&h, &mut cx, None);
    assert!(!up(&mut cx));
}

/// "names an update and a rollback"
#[test]
fn names_an_update_and_a_rollback() {
    assert_eq!(title_text(&download(0)), "Updating to 1.0.0-rc.6");
    assert_eq!(
        title_text(&step(UpdateStep::Download, 0, true)),
        "Rolling back to 1.0.0-rc.4"
    );
}

/// "shows the download in whole MB, then the check and the unpack (R8)"
#[test]
fn shows_the_download_in_whole_mb_then_the_check_and_the_unpack() {
    let p = download(92_000_000);
    assert_eq!(step_text(&p), "Downloading… 92 of 219 MB");
    assert_eq!(bar_value(&p), Some(42));
    let check = step(UpdateStep::Check, 0, false);
    assert_eq!(step_text(&check), "Checking…");
    let unpack = step(UpdateStep::Unpack, 0, false);
    assert_eq!(step_text(&unpack), "Unpacking…");
    assert_eq!(bar_value(&unpack), None);
    assert_eq!(bar_value(&download(u64::MAX)), Some(100));
}

/// "shows the hand-over without Cancel: it cannot be stopped (R8.5)"
#[gpui::test]
fn shows_the_hand_over_without_cancel(cx: &mut TestAppContext) {
    let restart = step(UpdateStep::Restart, 0, false);
    assert_eq!(step_text(&restart), "Restarting Grace…");
    let (h, mut cx) = window(cx, Some(restart));
    assert!(up(&mut cx));
    assert!(cx.debug_bounds("update-cancel").is_none());
    cx.simulate_keystrokes("escape");
    assert!(up(&mut cx));
    assert!(!h.backend.calls().contains(&"cancel_update".to_string()));
}

/// "focuses Close when the hand-over fails (R4.6)"
#[gpui::test]
fn focuses_close_when_the_hand_over_fails(cx: &mut TestAppContext) {
    let (h, mut cx) = window(cx, Some(step(UpdateStep::Restart, 0, false)));
    set(&h, &mut cx, Some(failed("The switch script did not start")));
    assert!(cx.debug_bounds("update-cancel").is_some());
    assert_eq!(button_text(Some(&failed("x"))), "Close");
    assert!(cancel_focused(&mut cx));
}

/// "Cancel stops the install"
#[gpui::test]
fn cancel_stops_the_install(cx: &mut TestAppContext) {
    let (h, mut cx) = window(cx, Some(download(1)));
    assert_eq!(button_text(Some(&download(1))), "Cancel");
    assert!(cancel_focused(&mut cx));
    click(&mut cx, "update-cancel");
    assert_eq!(h.backend.calls(), ["cancel_update"]);
}

/// "Escape does nothing while a step runs"
#[gpui::test]
fn escape_does_nothing_while_a_step_runs(cx: &mut TestAppContext) {
    let (h, mut cx) = window(cx, Some(download(1)));
    cx.simulate_keystrokes("escape");
    cx.simulate_keystrokes("escape");
    assert!(up(&mut cx));
    assert_eq!(h.backend.calls(), Vec::<String>::new());
}

/// "shows a failure with its release page and Close"
#[gpui::test]
fn shows_a_failure_with_its_release_page_and_close(cx: &mut TestAppContext) {
    let (h, mut cx) = window(cx, Some(download(1)));
    let error = "The download was damaged. Try again, or use the release page.";
    set(&h, &mut cx, Some(failed(error)));
    assert!(cx.debug_bounds("update-error").is_some());
    assert!(cx.debug_bounds("update-bar").is_none());
    click(&mut cx, "update-release-page");
    assert_eq!(h.backend.calls(), ["whats_new 1.0.0-rc.6"]);
    assert!(cancel_focused(&mut cx)); // the focused Cancel became Close
    click(&mut cx, "update-cancel");
    assert_eq!(h.backend.calls(), ["whats_new 1.0.0-rc.6", "cancel_update"]);
}

/// "Escape closes a failure's message"
#[gpui::test]
fn escape_closes_a_failures_message(cx: &mut TestAppContext) {
    let (h, mut cx) = window(cx, Some(failed("Nope")));
    cx.simulate_keystrokes("escape");
    assert_eq!(h.backend.calls(), ["cancel_update"]);
}

/// R4.6: "gives focus back to where it was when it closes"
#[gpui::test]
fn gives_focus_back_to_where_it_was_when_it_closes(cx: &mut TestAppContext) {
    let (h, mut cx) = window(cx, None);
    let before = cx.update(|window, cx| {
        let root = window.root::<Root>().flatten().expect("the root");
        let me = root.read(cx).view().clone().downcast::<GraceWindow>().unwrap();
        let focus = me.read(cx).focus.clone();
        window.focus(&focus, cx);
        focus
    });
    set(&h, &mut cx, Some(download(0)));
    assert!(cancel_focused(&mut cx));
    set(&h, &mut cx, None);
    assert!(cx.update(|window, _| before.is_focused(window)));
}

/// "is a dialog-style box with a 16 px title and the run's bar (spec R19.1, R14.1)": the download fills the bar, the
/// other steps cross it with the waiting stripe
#[gpui::test]
fn the_download_fills_the_bar_and_the_other_steps_show_the_stripe(cx: &mut TestAppContext) {
    let (h, mut cx) = window(cx, Some(download(92_000_000)));
    assert!(cx.debug_bounds("update-fill").is_some());
    assert!(cx.debug_bounds("update-stripe").is_none());
    let bar = cx.debug_bounds("update-bar").unwrap();
    let fill = cx.debug_bounds("update-fill").unwrap();
    assert!((fill.size.width / bar.size.width - 0.42).abs() < 0.01);
    set(&h, &mut cx, Some(step(UpdateStep::Unpack, 0, false)));
    assert!(cx.debug_bounds("update-fill").is_none());
    assert!(cx.debug_bounds("update-stripe").is_some());
}

/// "keeps its words while it fades out (R5.2)"
#[gpui::test]
fn keeps_its_words_after_the_state_clears(cx: &mut TestAppContext) {
    let (h, mut cx) = window(cx, Some(download(92_000_000)));
    let v = view(&mut cx);
    set(&h, &mut cx, None);
    assert_eq!(v.read_with(&cx, |v, _| v.shown().cloned()), Some(download(92_000_000)));
}

/// "shows a failure as an error notice": drawn, and the bar gone; its alert role is `grace::ui`'s and the e2e test's
#[gpui::test]
fn shows_a_failure_as_an_error_notice(cx: &mut TestAppContext) {
    let (_h, mut cx) = window(cx, Some(failed("Nope")));
    assert!(cx.debug_bounds("update-error").is_some());
    assert!(cx.debug_bounds("update-bar").is_none());
}

/// Escape follows the state: a step ignores it, and once the step failed it closes the message, which a change of
/// the state before the updater's answer does not bring back
#[gpui::test]
fn escape_follows_the_state_and_a_closed_failure_stays_closed(cx: &mut TestAppContext) {
    let (h, mut cx) = window(cx, Some(download(1)));
    cx.simulate_keystrokes("escape");
    assert!(up(&mut cx));
    set(&h, &mut cx, Some(failed("Nope")));
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    assert!(!up(&mut cx));
    assert_eq!(h.backend.calls(), ["cancel_update"]);
    // the fake updater has not answered yet: another change of the state leaves it closed
    h.update(&mut cx, |s| s.loaded = true);
    cx.run_until_parked();
    assert!(!up(&mut cx));
}

/// ADR 0030: the download asks for no frame of its own, and nothing is asked once the dialog is closed
#[gpui::test]
fn asks_for_no_frame_during_a_download_and_after_it_closes(cx: &mut TestAppContext) {
    let (h, mut cx) = window(cx, Some(download(1)));
    // the window follows the machine's own setting when it opens: this test needs the stripe to move
    cx.update(|_, cx| crate::a11y::set_reduce_motion(false, cx));
    let asked = |cx: &mut VisualTestContext| {
        for _ in 0..8 {
            cx.executor().advance_clock(std::time::Duration::from_millis(250));
            cx.run_until_parked();
        }
        cx.update(|_, cx| crate::spin::asked(cx))
    };
    cx.update(|_, cx| crate::spin::forget_asked(cx));
    assert_eq!(asked(&mut cx), 0, "the bar moves on the updater's events");
    set(&h, &mut cx, Some(step(UpdateStep::Unpack, 0, false)));
    cx.update(|_, cx| crate::spin::forget_asked(cx));
    assert!(asked(&mut cx) > 0, "the stripe moves in the marks' steps");
    set(&h, &mut cx, None);
    cx.update(|_, cx| crate::spin::forget_asked(cx));
    assert_eq!(asked(&mut cx), 0, "nothing once the dialog is closed");
}

/// With the system's reduced motion the stripe stands still at the start of the bar and asks for no frame
#[gpui::test]
fn the_stripe_stands_still_with_reduced_motion(cx: &mut TestAppContext) {
    let (_h, mut cx) = window(cx, Some(step(UpdateStep::Unpack, 0, false)));
    cx.update(|_, cx| {
        crate::a11y::set_reduce_motion(true, cx);
        crate::spin::forget_asked(cx);
    });
    cx.run_until_parked(); // the dialog draws again with the setting
    h_redraw(&mut cx);
    for _ in 0..8 {
        cx.executor().advance_clock(std::time::Duration::from_millis(250));
        cx.run_until_parked();
    }
    assert_eq!(cx.update(|_, cx| crate::spin::asked(cx)), 0, "no frame asked for");
    let (bar, stripe) = (
        cx.debug_bounds("update-bar").unwrap(),
        cx.debug_bounds("update-stripe").unwrap(),
    );
    assert_eq!(stripe.origin.x, bar.origin.x, "at the start of the bar");
    assert!(
        (stripe.size.width / bar.size.width - 0.3).abs() < 0.01,
        "30 % wide, as the CSS stripe"
    );
}

/// A change of the setting redraws the dialog: a notify of the app's state, as a window's activation brings
fn h_redraw(cx: &mut VisualTestContext) {
    cx.update(|window, _| window.refresh());
    cx.run_until_parked();
}
