//! `UpdateProgress.tsx`: the install's progress dialog (app updates R8): the step under way and Cancel (none at the
//! hand-over), or, once a step failed, its message with the release page and Close. A GPUI Kit dialog, as the startup
//! modal; the window opens and closes it as `AppState::update_progress` changes ([`crate::window::GraceWindow`]), and
//! the install itself runs on a background thread (`Grace::install_version`). Escape does nothing while a step runs and
//! closes a failure's message.
//!
//! What moves, and when (ADR 0030): the bar fills on the updater's progress events (at most one every 100 ms), never on
//! a timer; the waiting stripe of the other steps moves in the marks' steps and only while it shows, and stands still
//! with reduced motion. Nothing runs once the dialog is closed.
use std::cell::Cell;
use std::rc::Rc;

use gpui::AppContext as _;
use gpui::accesskit::Role;
use gpui::{
    App, Context, Entity, FocusHandle, FontWeight, InteractiveElement as _, IntoElement, ParentElement as _, Render,
    SharedString, StatefulInteractiveElement as _, Styled as _, Window, div, px, relative,
};
use gpui_component::WindowExt as _;
use grace_core::model::updates::{UpdateProgress, UpdateStep};

use crate::app::Grace;
use crate::elements::{ButtonKind, ButtonSize, button, link};
use crate::theme::{METRICS, Theme};
use crate::ui::{NoticeKind, notice};

/// The dialog's width: Tailwind's `w-[28rem]`.
pub const WIDTH: f32 = 448.;

pub fn title_text(p: &UpdateProgress) -> String {
    let (version, rollback) = match p {
        UpdateProgress::Step { version, rollback, .. } | UpdateProgress::Error { version, rollback, .. } => {
            (version, *rollback)
        }
    };
    format!("{} {version}", if rollback { "Rolling back to" } else { "Updating to" })
}

/// `Math.round(bytes / 1e6)`.
fn mb(bytes: u64) -> u64 {
    (bytes as f64 / 1e6).round() as u64
}

/// The step's words; a failure has the notice's instead.
pub fn step_text(p: &UpdateProgress) -> String {
    match p {
        UpdateProgress::Step {
            step: UpdateStep::Download,
            received,
            total,
            ..
        } => format!("Downloading… {} of {} MB", mb(*received), mb(*total)),
        UpdateProgress::Step {
            step: UpdateStep::Check,
            ..
        } => "Checking…".into(),
        UpdateProgress::Step {
            step: UpdateStep::Unpack,
            ..
        } => "Unpacking…".into(),
        UpdateProgress::Step {
            step: UpdateStep::Restart,
            ..
        } => "Restarting Grace…".into(),
        UpdateProgress::Error { error, .. } => error.clone(),
    }
}

/// The bar's value in percent: only the download has one; the other steps wait.
pub fn bar_value(p: &UpdateProgress) -> Option<u8> {
    match p {
        UpdateProgress::Step {
            step: UpdateStep::Download,
            received,
            total,
            ..
        } => Some(if *total > 0 {
            (*received as f64 / *total as f64 * 100.).round().min(100.) as u8
        } else {
            0
        }),
        _ => None,
    }
}

/// Cancel while a step runs, Close once one failed.
pub fn button_text(p: Option<&UpdateProgress>) -> &'static str {
    if matches!(p, Some(UpdateProgress::Step { .. })) {
        "Cancel"
    } else {
        "Close"
    }
}

fn running(p: Option<&UpdateProgress>) -> bool {
    matches!(p, Some(UpdateProgress::Step { .. }))
}

fn handing_over(p: Option<&UpdateProgress>) -> bool {
    matches!(
        p,
        Some(UpdateProgress::Step {
            step: UpdateStep::Restart,
            ..
        })
    )
}

/// Opens the dialog. The flag it gives is true while the dialog is open: Escape closes a failure's message by itself
/// and clears it, so the window never closes the dialog of someone else.
pub fn open(grace: &Entity<Grace>, window: &mut Window, cx: &mut App) -> (Rc<Cell<bool>>, Entity<UpdateProgressView>) {
    let open = Rc::new(Cell::new(true));
    let view = cx.new(|cx| UpdateProgressView::new(grace.clone(), cx));
    let shown = view.clone();
    let (flag, state) = (Rc::clone(&open), grace.clone());
    window.open_dialog(cx, move |dialog, _, cx| {
        let (flag, grace) = (Rc::clone(&flag), state.clone());
        let p = state
            .read(cx)
            .state
            .update_progress
            .clone()
            .or_else(|| shown.read(cx).last.clone());
        let title = SharedString::from(p.as_ref().map(title_text).unwrap_or_default());
        dialog
            .title(
                div()
                    .id("update-progress-title")
                    .role(Role::Heading)
                    .aria_label(title.clone())
                    .text_size(px(METRICS.text_lg.size))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(title),
            )
            .w(px(WIDTH))
            .close_button(false)
            .overlay_closable(false)
            // Escape does nothing while a step runs (R8.5)
            .keyboard(!running(p.as_ref()))
            // Enter on a button is the button's own; the dialog never confirms by itself
            .on_ok(|_, _, _| false)
            // Escape closes a failure's message: the updater clears it
            .on_close(move |_, _, cx| {
                if flag.replace(false) {
                    grace.update(cx, |g, cx| {
                        // gone at once: a change of the state before the updater's answer must not open it again
                        g.state_mut().update_progress = None;
                        g.cancel_update(cx);
                        cx.notify();
                    });
                }
            })
            .child(shown.clone())
    });
    (open, view)
}

pub struct UpdateProgressView {
    grace: Entity<Grace>,
    /// The last progress shown: its words stay while the dialog closes (R5.2).
    last: Option<UpdateProgress>,
    pub(crate) cancel_focus: FocusHandle,
    focus_pending: bool,
}

impl UpdateProgressView {
    pub fn new(grace: Entity<Grace>, cx: &mut Context<Self>) -> Self {
        Self {
            last: grace.read(cx).state.update_progress.clone(),
            grace,
            cancel_focus: cx.focus_handle(),
            focus_pending: true,
        }
    }

    pub fn shown(&self) -> Option<&UpdateProgress> {
        self.last.as_ref()
    }
}

impl Render for UpdateProgressView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let now = self.grace.read(cx).state.update_progress.clone();
        // a failed hand-over brings the button back as Close, after the restart step had none (R4.6)
        let refocus = handing_over(self.last.as_ref()) && matches!(now, Some(UpdateProgress::Error { .. }));
        if now.is_some() {
            self.last = now;
        }
        if std::mem::take(&mut self.focus_pending) || refocus {
            // Kit gives the dialog its own focus once it is open, after this frame: Cancel takes it from there
            let focus = self.cancel_focus.clone();
            window.defer(cx, move |window, cx| window.focus(&focus, cx));
        }
        let t = Theme::global(cx).tokens;
        let Some(p) = self.last.clone() else {
            return div().id("update-progress");
        };
        let body = match &p {
            UpdateProgress::Step { .. } => {
                let track = div()
                    .id("update-bar")
                    .debug_selector(|| "update-bar".into())
                    .role(Role::ProgressIndicator)
                    .aria_label(SharedString::from(title_text(&p)))
                    .relative()
                    .mt_4()
                    .h(px(6.))
                    .overflow_hidden()
                    .rounded_full()
                    .bg(Theme::color(t.line));
                let fill = div()
                    .absolute()
                    .top_0()
                    .bottom_0()
                    .rounded_full()
                    .bg(Theme::color(t.running));
                let (track, ask) = match bar_value(&p) {
                    Some(v) => (
                        track
                            .aria_min_numeric_value(0.)
                            .aria_max_numeric_value(100.)
                            .aria_numeric_value(f64::from(v))
                            .child(
                                fill.debug_selector(|| "update-fill".into())
                                    .left_0()
                                    .w(relative(f32::from(v) / 100.)),
                            ),
                        None,
                    ),
                    None => {
                        // the stripe crosses the bar; it stands still with reduced motion
                        let stripe = fill.debug_selector(|| "update-stripe".into());
                        if cx.reduce_motion() {
                            (track.child(stripe.left_0().w(relative(0.3))), None)
                        } else {
                            let (phase, ask) =
                                crate::spin::stepped(crate::progress::SLIDE_STEPS, crate::progress::SLIDE, cx);
                            let (left, width) = crate::progress::stripe_span(phase);
                            (track.child(stripe.left(relative(left)).w(relative(width))), Some(ask))
                        }
                    }
                };
                let text = SharedString::from(step_text(&p));
                div()
                    .child(track.children(ask))
                    .child(
                        div()
                            .id("update-step")
                            .debug_selector(|| "update-step".into())
                            .role(Role::Label)
                            .aria_value(text.clone())
                            .mt_2()
                            .text_color(Theme::color(t.muted))
                            .child(text),
                    )
                    .into_any_element()
            }
            UpdateProgress::Error { version, error, .. } => {
                let grace = self.grace.clone();
                let version = version.parse();
                div()
                    .child(div().debug_selector(|| "update-error".into()).mt_3().child(notice(
                        "update-error",
                        NoticeKind::Error,
                        error.clone(),
                        vec![],
                        cx,
                    )))
                    .child(
                        div()
                            .mt_3()
                            .flex()
                            .gap_x_1()
                            .child(
                                div()
                                    .id("update-see")
                                    .role(Role::Label)
                                    .aria_value(SharedString::from("See the"))
                                    .child("See the"),
                            )
                            .child(
                                div()
                                    .flex()
                                    .child(div().debug_selector(|| "update-release-page".into()).child(
                                        link("update-release-page", "release page", "release page").on_click(
                                            move |_, _, cx| {
                                                if let Ok(version) = version {
                                                    grace.update(cx, |g, cx| g.whats_new(version, cx));
                                                }
                                            },
                                        ),
                                    ))
                                    .child("."),
                            ),
                    )
                    .into_any_element()
            }
        };
        // none while Grace hands over to the switch script: that cannot be cancelled (R8.5)
        let action = (!handing_over(Some(&p))).then(|| {
            let grace = self.grace.clone();
            div().mt_5().flex().justify_end().child(
                div().debug_selector(|| "update-cancel".into()).child(
                    button(
                        "update-cancel",
                        button_text(Some(&p)),
                        ButtonKind::Plain,
                        ButtonSize::Dialog,
                    )
                    .track_focus(&self.cancel_focus)
                    .on_click(move |_, _, cx| grace.update(cx, |g, cx| g.cancel_update(cx))),
                ),
            )
        });
        div()
            .id("update-progress")
            .debug_selector(|| "update-progress".into())
            .flex()
            .flex_col()
            .text_size(px(METRICS.text_sm.size))
            .child(body)
            .children(action)
    }
}

#[cfg(test)]
mod tests;
