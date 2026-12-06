//! `SwitchDialog.tsx`: asks before switching to a version of the Versions table (app updates R7). A rollback says what
//! happens to the data and warns; an install of a newer version that has a saved copy asks which data to use. A GPUI
//! Kit dialog, as the startup modal: Kit gives it the focus trap, Escape and the return of the focus to the row's
//! button. A rollback focuses Cancel (R7.5); an install focuses its action, the current data being selected.
use gpui::AppContext as _;
use gpui::accesskit::Role;
use gpui::{
    App, Context, Entity, FocusHandle, FontWeight, InteractiveElement as _, IntoElement, ParentElement as _, Render,
    SharedString, StatefulInteractiveElement as _, Styled as _, Window, div, px,
};
use gpui_component::WindowExt as _;
use grace_core::last_checked::local_date;
use grace_core::model::updates::{Backup, Release};

use crate::app::Grace;
use crate::elements::{ButtonKind, ButtonSize, button, radio};
use crate::theme::METRICS;
use crate::ui::{NoticeKind, notice};

/// The dialog's width: Tailwind's `w-[28rem]`.
pub const WIDTH: f32 = 448.;
pub const CANCEL: &str = "Cancel";
pub const KEEP: &str = "Keep your current data";

pub fn title_text(rollback: bool, version: impl std::fmt::Display) -> String {
    if rollback {
        format!("Roll back to {version}?")
    } else {
        format!("Install {version}?")
    }
}

pub fn confirm_text(rollback: bool) -> &'static str {
    if rollback {
        "Roll back and restart"
    } else {
        "Install and restart"
    }
}

/// What a rollback does to the data, with and without a saved copy (R7.2, R7.3).
pub fn rollback_text(version: impl std::fmt::Display, backup: Option<&Backup>) -> String {
    match backup {
        Some(b) => format!(
            "Grace backs up your current data, then restores the data saved when you last used {version} ({}).",
            local_date(&b.saved_at)
        ),
        None => format!(
            "Grace backs up your current data. {version} has no saved data on this computer, so it starts from your \
             current data, which it may not read correctly."
        ),
    }
}

/// The amber warning of a rollback: its second sentence only when a copy is restored (R7.4).
pub fn warning_text(running: &str, backup: Option<&Backup>) -> String {
    let mut text = String::from("Going back to an older version may break your data.");
    if backup.is_some() {
        text.push_str(&format!(
            " Runs, settings and secrets added since then are not in the restored copy; they stay in the backup of \
             {running}, and come back if you install {running} again and use its saved data."
        ));
    }
    text
}

pub fn saved_text(version: impl std::fmt::Display, backup: &Backup) -> String {
    format!("Use the data you had in {version} ({})", local_date(&backup.saved_at))
}

/// Opens the dialog for `target`, a version of the table, while `running` runs.
pub fn open(
    grace: &Entity<Grace>,
    target: Release,
    running: String,
    backup: Option<Backup>,
    window: &mut Window,
    cx: &mut App,
) -> Entity<SwitchDialog> {
    let rollback = running.parse().is_ok_and(|r| target.version < r);
    let title = SharedString::from(title_text(rollback, target.version));
    let view = cx.new(|cx| SwitchDialog::new(grace.clone(), target, running, backup, rollback, cx));
    let shown = view.clone();
    window.open_dialog(cx, move |dialog, _, _| {
        dialog
            .title(
                div()
                    .id("switch-dialog-title")
                    .role(Role::Heading)
                    .aria_label(title.clone())
                    .text_size(px(METRICS.text_lg.size))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(title.clone()),
            )
            .w(px(WIDTH))
            .close_button(false)
            .overlay_closable(false)
            // Enter on a button is the button's own; the dialog never confirms by itself
            .on_ok(|_, _, _| false)
            .child(shown.clone())
    });
    view
}

pub struct SwitchDialog {
    grace: Entity<Grace>,
    target: Release,
    running: String,
    backup: Option<Backup>,
    rollback: bool,
    /// The install's choice of data; a rollback has none (it restores the copy there is).
    pub use_saved: bool,
    confirm_focus: FocusHandle,
    cancel_focus: FocusHandle,
    focus_pending: bool,
}

impl SwitchDialog {
    fn new(
        grace: Entity<Grace>,
        target: Release,
        running: String,
        backup: Option<Backup>,
        rollback: bool,
        cx: &mut Context<Self>,
    ) -> Self {
        Self {
            grace,
            target,
            running,
            backup,
            rollback,
            use_saved: false,
            confirm_focus: cx.focus_handle(),
            cancel_focus: cx.focus_handle(),
            focus_pending: true,
        }
    }

    /// The button the focus starts on.
    pub fn first_focus(&self) -> &FocusHandle {
        if self.rollback {
            &self.cancel_focus
        } else {
            &self.confirm_focus
        }
    }
}

impl Render for SwitchDialog {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if std::mem::take(&mut self.focus_pending) {
            // Kit gives the dialog its own focus once it is open, after this frame: the button takes it from there
            let focus = self.first_focus().clone();
            window.defer(cx, move |window, cx| window.focus(&focus, cx));
        }
        let version = self.target.version;
        let body = if self.rollback {
            let text = SharedString::from(rollback_text(version, self.backup.as_ref()));
            div()
                .mt_2()
                .child(
                    div()
                        .id("switch-dialog-text")
                        .role(Role::Label)
                        .aria_value(text.clone())
                        .child(text),
                )
                .child(div().debug_selector(|| "switch-warning".into()).mt_3().child(notice(
                    "switch-warning",
                    NoticeKind::Warning,
                    warning_text(&self.running, self.backup.as_ref()),
                    vec![],
                    cx,
                )))
        } else {
            let me = cx.entity();
            let choices = self.backup.as_ref().map(|b| {
                let label = saved_text(version, b);
                let (saved, keep) = (me.clone(), me.clone());
                gpui_base::RadioGroup::new("switch-data")
                    .flex()
                    .flex_col()
                    .child(
                        radio("switch-saved", label, self.use_saved, window, cx)
                            .set_position(1, 2)
                            .on_change(move |_, _, _, cx| {
                                saved.update(cx, |d, cx| {
                                    d.use_saved = true;
                                    cx.notify()
                                })
                            }),
                    )
                    .child(
                        radio("switch-keep", KEEP, !self.use_saved, window, cx)
                            .set_position(2, 2)
                            .on_change(move |_, _, _, cx| {
                                keep.update(cx, |d, cx| {
                                    d.use_saved = false;
                                    cx.notify()
                                })
                            }),
                    )
            });
            div().mt_3().flex().flex_col().children(choices)
        };
        let confirm = {
            let me = cx.entity();
            div().debug_selector(|| "switch-confirm".into()).child(
                button(
                    "switch-confirm",
                    confirm_text(self.rollback),
                    if self.rollback {
                        ButtonKind::Danger
                    } else {
                        ButtonKind::Primary
                    },
                    ButtonSize::Dialog,
                )
                .track_focus(&self.confirm_focus)
                .on_click(move |_, window, cx| {
                    let (grace, version, saved) = me.read_with(cx, |d, _| {
                        let saved = if d.rollback { d.backup.is_some() } else { d.use_saved };
                        (d.grace.clone(), d.target.version, saved)
                    });
                    window.close_dialog(cx);
                    grace.update(cx, |g, cx| g.install_version(version, saved, cx));
                }),
            )
        };
        let cancel = div().debug_selector(|| "switch-cancel".into()).child(
            button("switch-cancel", CANCEL, ButtonKind::Plain, ButtonSize::Dialog)
                .track_focus(&self.cancel_focus)
                .on_click(|_, window, cx| window.close_dialog(cx)),
        );
        div()
            .id("switch-dialog")
            .debug_selector(|| "switch-dialog".into())
            .flex()
            .flex_col()
            .text_size(px(METRICS.text_sm.size))
            .child(body)
            // the action first, Cancel last (spec R19.1)
            .child(div().mt_5().flex().justify_end().gap_2().child(confirm).child(cancel))
    }
}

#[cfg(test)]
mod tests;
