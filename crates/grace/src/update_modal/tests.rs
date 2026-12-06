//! `UpdateModal.test.tsx`, test for test, on the app's window with GPUI Kit's `Root` around it, where the dialog opens.
//! What a screen reader is told (names, the dialog's role) is the e2e tests' (`grace-e2e/tests/updates.rs`).
use super::*;
use crate::testing::{self, Harness, release, update_view};
use crate::window::GraceWindow;
use gpui::{Modifiers, TestAppContext, VisualTestContext};
use gpui_component::Root;
use grace_core::model::updates::UpdateProgress;
use grace_core::state::AppState;

/// The app's window on a state that has a prompt for rc.6 (`prompt`) or none.
fn window(cx: &mut TestAppContext, prompt: bool) -> (Harness, VisualTestContext) {
    let mut state = AppState::new();
    state.loaded = true;
    state.updates = Some(update_view("1.0.0-rc.5", &["1.0.0-rc.6", "1.0.0-rc.5"]));
    state.update_prompt = prompt.then(|| release("1.0.0-rc.6"));
    let data_dir = std::env::temp_dir().join(format!("grace-modal-{}", std::process::id()));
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
    // the prompt a start brings: the window opens its modal as the state changes
    h.update(&mut vcx, |s| s.loaded = true);
    (h, vcx)
}

fn up(cx: &mut VisualTestContext) -> bool {
    cx.debug_bounds("update-modal").is_some()
}

fn click(cx: &mut VisualTestContext, id: &'static str) {
    let b = cx.debug_bounds(id).unwrap_or_else(|| panic!("{id} is drawn"));
    cx.simulate_click(b.center(), Modifiers::none());
    cx.run_until_parked();
}

fn window_view(window: &Window, cx: &gpui::App) -> Entity<GraceWindow> {
    let root = window.root::<Root>().flatten().expect("the root");
    root.read(cx)
        .view()
        .clone()
        .downcast::<GraceWindow>()
        .expect("Grace's window")
}

fn modal(cx: &mut VisualTestContext) -> Option<Entity<UpdateModal>> {
    cx.update(|window, cx| {
        let me = window_view(window, cx);
        me.read(cx).update_modal.as_ref().map(|(_, _, view)| view.clone())
    })
}

fn rc(n: u32) -> Release {
    release(&format!("1.0.0-rc.{n}"))
}

/// R4.2: "announces the version, the size and the backup"
#[gpui::test]
fn announces_the_version_the_size_and_the_backup(cx: &mut TestAppContext) {
    let (_h, mut cx) = window(cx, true);
    assert!(up(&mut cx));
    assert_eq!(title_text(&rc(6)), "Grace 1.0.0-rc.6 is available");
    // 218_557_130 bytes: Math.round(bytes / 1e6)
    assert_eq!(
        body_text("1.0.0-rc.5", &rc(6)),
        "You have 1.0.0-rc.5. Download: 219 MB. Your data is backed up before Grace restarts."
    );
    assert!(cx.debug_bounds("update-whats-new").is_some());
    assert_eq!(WHATS_NEW, "What's new");
    assert_eq!(AUTO, "Update automatically at startup from now on");
    let view = modal(&mut cx).unwrap();
    assert!(!view.read_with(&cx, |m, _| m.auto), "the box starts unticked");
}

/// R4.2: "focuses Update and restart"
#[gpui::test]
fn focuses_update_and_restart(cx: &mut TestAppContext) {
    let (_h, mut cx) = window(cx, true);
    let focus = modal(&mut cx).unwrap().read_with(&cx, |m, _| m.update_focus().clone());
    assert!(cx.update(|window, _| focus.is_focused(window)));
}

/// "is closed while there is no prompt, and opens when one arrives"
#[gpui::test]
fn is_closed_while_there_is_no_prompt_and_opens_when_one_arrives(cx: &mut TestAppContext) {
    let (h, mut cx) = window(cx, false);
    assert!(!up(&mut cx));
    h.update(&mut cx, |s| s.update_prompt = Some(rc(6)));
    assert!(up(&mut cx));
}

/// "Skip this version saves it and closes"
#[gpui::test]
fn skip_this_version_saves_it_and_closes(cx: &mut TestAppContext) {
    let (h, mut cx) = window(cx, true);
    click(&mut cx, "update-skip");
    assert_eq!(h.backend.calls(), ["skip_update 1.0.0-rc.6"]);
    assert!(!up(&mut cx));
    assert!(h.grace.read_with(&cx, |g, _| g.state.update_prompt.is_none()));
}

/// R4.4: "Skip this version ignores the checkbox"
#[gpui::test]
fn skip_this_version_ignores_the_checkbox(cx: &mut TestAppContext) {
    let (h, mut cx) = window(cx, true);
    click(&mut cx, "update-auto");
    assert!(modal(&mut cx).unwrap().read_with(&cx, |m, _| m.auto));
    click(&mut cx, "update-skip");
    assert_eq!(h.backend.calls(), ["skip_update 1.0.0-rc.6"], "no auto-update saved");
}

/// "Update and restart installs the latest with the current data, and the modal gives way"
#[gpui::test]
fn update_and_restart_installs_the_latest_and_the_modal_gives_way(cx: &mut TestAppContext) {
    let (h, mut cx) = window(cx, true);
    click(&mut cx, "update-install");
    assert_eq!(h.backend.calls(), ["install_update 1.0.0-rc.6 false"]);
    assert!(!up(&mut cx));
    assert!(h.grace.read_with(&cx, |g, _| g.state.update_prompt.is_none()));
}

/// R4.4: "Update and restart saves auto-update first when the box is ticked"
#[gpui::test(iterations = 20)]
fn update_and_restart_saves_auto_update_first_when_the_box_is_ticked(cx: &mut TestAppContext) {
    let (h, mut cx) = window(cx, true);
    click(&mut cx, "update-auto");
    click(&mut cx, "update-install");
    assert_eq!(
        h.backend.calls(),
        [
            "set_update_settings SettingsPatch { channel: None, check_at_startup: None, auto_update: Some(true) }",
            "install_update 1.0.0-rc.6 false"
        ]
    );
}

/// R4.5: "Escape closes it and saves nothing"
#[gpui::test]
fn escape_closes_it_and_saves_nothing(cx: &mut TestAppContext) {
    let (h, mut cx) = window(cx, true);
    click(&mut cx, "update-auto");
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    assert!(!up(&mut cx));
    assert!(h.grace.read_with(&cx, |g, _| g.state.update_prompt.is_none()));
    assert_eq!(h.backend.calls(), Vec::<String>::new());
}

/// "What's new opens the release page and keeps the modal"
#[gpui::test]
fn whats_new_opens_the_release_page_and_keeps_the_modal(cx: &mut TestAppContext) {
    let (h, mut cx) = window(cx, true);
    click(&mut cx, "update-whats-new");
    assert_eq!(h.backend.calls(), ["whats_new 1.0.0-rc.6"]);
    assert!(up(&mut cx));
    assert!(h.grace.read_with(&cx, |g, _| g.state.update_prompt.is_some()));
}

/// "gives way to the progress dialog"
#[gpui::test]
fn gives_way_to_the_progress_dialog(cx: &mut TestAppContext) {
    let (h, mut cx) = window(cx, true);
    assert!(up(&mut cx));
    h.update(&mut cx, |s| {
        s.update_progress = Some(UpdateProgress::Step {
            version: "1.0.0-rc.6".into(),
            rollback: false,
            step: grace_core::model::updates::UpdateStep::Download,
            received: 0,
            total: 1,
        })
    });
    assert!(!up(&mut cx));
}

/// R4.6: "gives focus back to where it was when it closes"
#[gpui::test]
fn gives_focus_back_to_where_it_was_when_it_closes(cx: &mut TestAppContext) {
    let (h, mut cx) = window(cx, false);
    // the window's own focus, where it rests after a click on nothing
    let before = cx.update(|window, cx| {
        let focus = window_view(window, cx).read(cx).focus.clone();
        window.focus(&focus, cx);
        focus
    });
    h.update(&mut cx, |s| s.update_prompt = Some(rc(6)));
    assert!(up(&mut cx));
    click(&mut cx, "update-skip");
    assert!(cx.update(|window, _| before.is_focused(window)));
}

/// "is a dialog-style box: Update and restart first, Skip this version last"
#[gpui::test]
fn is_a_dialog_style_box_with_update_first_and_skip_last(cx: &mut TestAppContext) {
    let (_h, mut cx) = window(cx, true);
    let update = cx.debug_bounds("update-install").unwrap();
    let skip = cx.debug_bounds("update-skip").unwrap();
    assert!(update.right() <= skip.left(), "the action first, the other choice last");
    assert_eq!(update.size.height, px(crate::theme::METRICS.control_height));
    assert!(cx.debug_bounds("update-modal").unwrap().size.width <= px(WIDTH));
}

/// R5.2: "starts afresh with the next prompt", the box unticked
#[gpui::test]
fn starts_afresh_with_the_next_prompt(cx: &mut TestAppContext) {
    let (h, mut cx) = window(cx, true);
    click(&mut cx, "update-auto");
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    assert!(!up(&mut cx));
    h.update(&mut cx, |s| s.update_prompt = Some(rc(7)));
    assert!(up(&mut cx));
    let view = modal(&mut cx).unwrap();
    assert_eq!(
        view.read_with(&cx, |m, _| (m.release.version.to_string(), m.auto)),
        ("1.0.0-rc.7".into(), false)
    );
}
