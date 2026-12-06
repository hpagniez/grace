//! `UpdateModal.tsx`: the startup modal (app updates R4). It is shown once when the updater sets a prompt, unless an
//! install is already under way, whose progress dialog wins. A GPUI Kit dialog, as the Properties dialog: Kit gives it
//! the focus trap, Escape and the return of the focus to where it was (R4.6). Update and restart takes the focus
//! (R4.2). Closing it any other way than a button saves nothing (R4.5): Escape only dismisses the prompt, so the next
//! start asks again.
//!
//! The window opens and closes it as the state says ([`crate::window::GraceWindow`]'s `sync_update_modal`): a button
//! only clears the prompt, and the dialog goes with it.
use std::cell::Cell;
use std::rc::Rc;

use gpui::accesskit::Role;
use gpui::{
    App, AppContext as _, Context, Entity, FocusHandle, FontWeight, InteractiveElement as _, IntoElement,
    ParentElement as _, Render, SharedString, StatefulInteractiveElement as _, Styled as _, Window, div, px,
};
use gpui_component::WindowExt as _;
use grace_core::model::updates::Release;

use crate::app::Grace;
use crate::elements::{ButtonKind, ButtonSize, button, link, on};
use crate::theme::METRICS;

/// The dialog's width: Tailwind's `w-[28rem]`.
pub const WIDTH: f32 = 448.;
pub const WHATS_NEW: &str = "What's new";
pub const AUTO: &str = "Update automatically at startup from now on";
pub const INSTALL: &str = "Update and restart";
pub const SKIP: &str = "Skip this version";

pub fn title_text(release: &Release) -> String {
    format!("Grace {} is available", release.version)
}

/// R4.2: the version running, the size to download in megabytes as `Math.round(bytes / 1e6)` rounds it, and the backup.
pub fn body_text(running: &str, release: &Release) -> String {
    format!(
        "You have {running}. Download: {} MB. Your data is backed up before Grace restarts.",
        (release.size as f64 / 1e6).round()
    )
}

/// Opens the dialog for `release`. The flag it gives is true while the dialog is open: Escape closes the dialog by
/// itself and clears it, so the window never closes the dialog of someone else.
pub fn open(
    grace: &Entity<Grace>,
    release: Release,
    window: &mut Window,
    cx: &mut App,
) -> (Rc<Cell<bool>>, Entity<UpdateModal>) {
    let running = grace
        .read(cx)
        .state
        .updates
        .as_ref()
        .map(|u| u.running.clone())
        .unwrap_or_default();
    let open = Rc::new(Cell::new(true));
    let title = title_text(&release);
    let view = cx.new(|cx| UpdateModal::new(grace.clone(), release, running, cx));
    let shown = view.clone();
    let (flag, grace) = (Rc::clone(&open), grace.clone());
    window.open_dialog(cx, move |dialog, _, _| {
        let (flag, grace) = (Rc::clone(&flag), grace.clone());
        dialog
            .title(
                div()
                    .id("update-modal-title")
                    .role(Role::Heading)
                    .aria_label(SharedString::from(title.clone()))
                    .text_size(px(METRICS.text_lg.size))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(title.clone()),
            )
            .w(px(WIDTH))
            .close_button(false)
            .overlay_closable(false)
            // Enter on a button is the button's own; the dialog never confirms by itself
            .on_ok(|_, _, _| false)
            // Escape (R4.5): the dialog closes itself; the prompt goes, and nothing is saved
            .on_close(move |_, _, cx| {
                flag.set(false);
                grace.update(cx, |g, cx| g.dismiss_prompt(cx));
            })
            .child(shown.clone())
    });
    (open, view)
}

pub struct UpdateModal {
    grace: Entity<Grace>,
    release: Release,
    running: String,
    /// The box: only Update and restart saves it, never Skip (R4.4).
    auto: bool,
    update_focus: FocusHandle,
    /// Update and restart takes the focus at the first frame, once it is in the dialog (R4.2).
    focus_pending: bool,
}

impl UpdateModal {
    pub fn new(grace: Entity<Grace>, release: Release, running: String, cx: &mut Context<Self>) -> Self {
        Self {
            grace,
            release,
            running,
            auto: false,
            update_focus: cx.focus_handle(),
            focus_pending: true,
        }
    }

    pub fn update_focus(&self) -> &FocusHandle {
        &self.update_focus
    }
}

impl Render for UpdateModal {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if std::mem::take(&mut self.focus_pending) {
            // Kit gives the dialog its own focus once it is open, after this frame: the button takes it from there
            let focus = self.update_focus.clone();
            window.defer(cx, move |window, cx| window.focus(&focus, cx));
        }
        let version = self.release.version;
        let text = SharedString::from(body_text(&self.running, &self.release));
        let whats_new = {
            let grace = self.grace.clone();
            div().debug_selector(|| "update-whats-new".into()).child(
                link("update-whats-new", WHATS_NEW, WHATS_NEW)
                    .on_click(move |_, _, cx| grace.update(cx, |g, cx| g.whats_new(version, cx))),
            )
        };
        let auto = {
            let me = cx.entity();
            div().debug_selector(|| "update-auto".into()).mt_4().child(
                crate::elements::checkbox("update-auto", AUTO, self.auto, false, window, cx).on_change(
                    move |state, _, _, cx| {
                        me.update(cx, |this, cx| {
                            this.auto = on(state);
                            cx.notify();
                        })
                    },
                ),
            )
        };
        let install = {
            let (me, grace) = (cx.entity(), self.grace.clone());
            div().debug_selector(|| "update-install".into()).child(
                button("update-install", INSTALL, ButtonKind::Primary, ButtonSize::Dialog)
                    .track_focus(&self.update_focus)
                    .on_click(move |_, _, cx| {
                        let auto = me.read(cx).auto;
                        // R4.4: the box is saved only here; the progress dialog takes over
                        grace.update(cx, |g, cx| {
                            g.dismiss_prompt(cx);
                            g.install_update(version, auto, cx);
                        });
                    }),
            )
        };
        let skip = {
            let grace = self.grace.clone();
            div().debug_selector(|| "update-skip".into()).child(
                button("update-skip", SKIP, ButtonKind::Plain, ButtonSize::Dialog).on_click(move |_, _, cx| {
                    grace.update(cx, |g, cx| {
                        g.skip_update(version, cx);
                        g.dismiss_prompt(cx);
                    })
                }),
            )
        };
        div()
            .id("update-modal")
            .debug_selector(|| "update-modal".into())
            .flex()
            .flex_col()
            .text_size(px(METRICS.text_sm.size))
            .child(
                div()
                    .mt_2()
                    .flex()
                    .flex_wrap()
                    .gap_x_1()
                    .child(
                        div()
                            .id("update-modal-text")
                            .role(Role::Label)
                            .aria_value(text.clone())
                            .child(text),
                    )
                    .child(whats_new),
            )
            .child(auto)
            // the action first, the other choice last (spec R19.1)
            .child(div().mt_5().flex().justify_end().gap_2().child(install).child(skip))
    }
}

#[cfg(test)]
mod tests;
