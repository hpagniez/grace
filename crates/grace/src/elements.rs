//! The small pieces every view shares (premium UI spec): icons, status marks and buttons. Each one is built
//! here once, as `Icon`, `StatusMark` and `buttons.ts` are in Electron Grace (R9.1).

use gpui::accesskit::Role;
use gpui::{
    App, ElementId, Hsla, InteractiveElement as _, IntoElement, ParentElement, SharedString,
    StatefulInteractiveElement as _, Styled, div, prelude::FluentBuilder as _, px, svg,
};
use gpui_component::button::{Button, ButtonVariants as _};

use crate::assets::Icon;
use crate::theme::Theme;

/// A Lucide icon at one of Grace's sizes (12, 14, 16 or 24 px), in the given colour. Decorative: a control that
/// holds only an icon names itself.
pub fn icon(icon: Icon, size: f32, color: Hsla) -> gpui::Svg {
    svg().path(icon.path()).size(px(size)).flex_none().text_color(color)
}

/// A Lucide icon inside a GPUI Kit button, at the size asked, in the button's own colour (its text's, so it follows
/// the hover and the press). Put it in with `.child(..)`: GPUI Kit's `Button::icon` sizes an icon by the button's
/// own scale, 16 px whatever size is asked, where `Icon.tsx` draws 14 px in a row, a small button and the status bar.
pub fn glyph(icon: Icon, size: f32) -> gpui_component::Icon {
    gpui_component::Icon::new(icon).size(px(size)).flex_none()
}

/// What a test is, plus the two outcomes that are not a test's status, and the test a debug run is paused in
/// (`MarkStatus` of `StatusMark.tsx`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MarkStatus {
    NotRun,
    Pending,
    Running,
    Passed,
    Failed,
    Interrupted,
    Cancelled,
    Skipped,
    Paused,
}

impl MarkStatus {
    pub const ALL: [MarkStatus; 9] = [
        Self::NotRun,
        Self::Pending,
        Self::Running,
        Self::Passed,
        Self::Failed,
        Self::Interrupted,
        Self::Cancelled,
        Self::Skipped,
        Self::Paused,
    ];

    /// Its shape (spec R7.1: never colour alone).
    pub fn icon(self) -> Icon {
        match self {
            Self::NotRun => Icon::Circle,
            Self::Pending => Icon::CircleDashed,
            Self::Running => Icon::LoaderCircle,
            Self::Passed => Icon::CircleCheck,
            Self::Failed => Icon::CircleX,
            Self::Interrupted | Self::Cancelled => Icon::CircleSlash,
            Self::Skipped => Icon::CircleMinus,
            Self::Paused => Icon::Pause,
        }
    }

    /// Its colour token.
    pub fn color(self, theme: &Theme) -> u32 {
        let t = theme.tokens;
        match self {
            Self::NotRun | Self::Pending | Self::Skipped => t.skipped,
            Self::Running | Self::Paused => t.running,
            Self::Passed => t.passed,
            Self::Failed => t.failed,
            Self::Interrupted | Self::Cancelled => t.cancelled,
        }
    }

    /// Its accessible name, the words of `STATUS_LABEL` in `nodes.ts`.
    pub fn label(self) -> &'static str {
        match self {
            Self::NotRun => "Not run",
            Self::Pending => "Pending",
            Self::Running => "Running",
            Self::Passed => "Passed",
            Self::Failed => "Failed",
            Self::Interrupted => "Interrupted",
            Self::Cancelled => "Cancelled",
            Self::Skipped => "Skipped",
            Self::Paused => "Paused",
        }
    }
}

/// Whether a mark turns: only a running one, and never with reduced motion (ADR 0030).
fn turns(status: MarkStatus, reduce_motion: bool) -> bool {
    status == MarkStatus::Running && !reduce_motion
}

/// A status by shape, colour and accessible name. `decorative` (beside the word that names the status) leaves
/// it out of the accessibility tree. A running mark turns, which only happens during a run (ADR 0030), and not
/// when reduced motion is on.
pub fn status_mark(
    id: impl Into<ElementId>,
    status: MarkStatus,
    size: f32,
    decorative: bool,
    reduce_motion: bool,
    cx: &App,
) -> impl IntoElement {
    let color = Theme::color(status.color(Theme::global(cx)));
    let mark = icon(status.icon(), size, color);
    let mark = if turns(status, reduce_motion) {
        crate::spin::turning(mark, cx).into_any_element()
    } else {
        mark.into_any_element()
    };
    div()
        .id(id)
        .flex()
        .flex_none()
        .when(!decorative, |d| {
            d.role(Role::Image).aria_label(SharedString::from(status.label()))
        })
        .child(mark)
}

/// A button's look (`buttons.ts`): bordered, filled green, filled red, or borderless.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ButtonKind {
    Plain,
    Primary,
    Danger,
    Ghost,
}

/// A button's size (`buttons.ts`, R2.2, R3.1): 28 px with 13 px text, 24 px with 12 px text, a dialog's 28 px with
/// 14 px text, or the status bar's 24 px item (`StatusBar.tsx`'s `item`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ButtonSize {
    Medium,
    Small,
    Dialog,
    Bar,
}

/// What a size draws, in px: the height, the padding at each side, the text, the icon, the room between them and the
/// corners' radius.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ButtonLook {
    pub height: f32,
    pub pad: f32,
    pub text: f32,
    pub glyph: f32,
    pub gap: f32,
    pub radius: f32,
}

impl ButtonSize {
    pub fn look(self) -> ButtonLook {
        let m = crate::theme::METRICS;
        let (height, pad, text, glyph, gap, radius) = match self {
            // `base` and `md`: `gap-1.5`, `rounded-md`, `h-7 px-3 text-sm`, a 16 px icon
            Self::Medium => (m.control_height, 12., m.text_sm.size, 16., 6., m.radius),
            // `sm`: `h-6 px-2 text-xs`, a 14 px icon (the log's chevron)
            Self::Small => (m.control_height_small, 8., m.text_xs.size, 14., 6., m.radius),
            // `mdDialog`: `h-7 px-3 text-base`
            Self::Dialog => (m.control_height, 12., m.text_base.size, 16., 6., m.radius),
            // `item`: `h-6 gap-1 rounded-sm px-1.5`, in the bar's `text-xs`, a 14 px icon
            Self::Bar => (m.control_height_small, 6., m.text_xs.size, 14., 4., 4.),
        };
        ButtonLook {
            height,
            pad,
            text,
            glyph,
            gap,
            radius,
        }
    }
}

/// A text button. GPUI Kit's `Button` gives it focus, the focus ring, the keyboard and its accessible name.
pub fn button(id: impl Into<ElementId>, label: impl Into<SharedString>, kind: ButtonKind, size: ButtonSize) -> Button {
    labelled(id, None, label.into(), kind, size)
}

/// A text button with an icon before its text, the icon at the size's own size (`<Icon />` then the text).
pub fn icon_text_button(
    id: impl Into<ElementId>,
    icon: Icon,
    label: impl Into<SharedString>,
    kind: ButtonKind,
    size: ButtonSize,
) -> Button {
    labelled(id, Some(icon), label.into(), kind, size)
}

/// The text and the icon go in as Grace's own child, not through GPUI Kit's `label` and `icon`: GPUI Kit sets them
/// in its own text size (14 px at the 16 px rem, over the size given to the button) and icon size (16 px), with
/// 8 px between. `buttons.ts` draws 13, 12 or 14 px text and a 16 or 14 px icon, 6 px apart.
fn labelled(
    id: impl Into<ElementId>,
    icon: Option<Icon>,
    label: SharedString,
    kind: ButtonKind,
    size: ButtonSize,
) -> Button {
    let l = size.look();
    let b = Button::new(id)
        .cursor_pointer()
        .accessibility_label(label.clone())
        .h(px(l.height))
        .px(px(l.pad))
        .text_size(px(l.text))
        .rounded(px(l.radius))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(l.gap))
                .text_size(px(l.text))
                .whitespace_nowrap()
                .when_some(icon, |d, i| d.child(glyph(i, l.glyph)))
                .child(label),
        );
    match kind {
        ButtonKind::Plain => b.outline(),
        ButtonKind::Primary => b.primary(),
        ButtonKind::Danger => b.danger(),
        ButtonKind::Ghost => b.ghost(),
    }
}

/// A status bar item (`StatusBar.tsx`'s `item`): a ghost button as tall as the bar, as `ButtonSize::Bar` draws it, whose
/// accessible name `name` is its own, not its content's, and whose content the caller gives.
pub fn bar_item(id: impl Into<ElementId>, name: impl Into<SharedString>) -> Button {
    let l = ButtonSize::Bar.look();
    Button::new(id)
        .ghost()
        .cursor_pointer()
        .accessibility_label(name.into())
        .h(px(l.height))
        .px(px(l.pad))
        .text_size(px(l.text))
        .rounded(px(l.radius))
}

/// A button that reads as a link, as `link` of `ui.ts`: the text underlined, with no box of its own. Its text starts at
/// the left, wrapped lines included: a button centres its text, and a long place centred line by line read as a
/// broken paragraph (#220). `name` is its accessible name; `text` is what shows.
pub fn link(id: impl Into<ElementId>, text: impl Into<SharedString>, name: impl Into<SharedString>) -> Button {
    Button::new(id)
        .ghost()
        .cursor_pointer()
        .accessibility_label(name.into())
        .h_auto()
        .min_w_0()
        .flex_shrink(1.)
        .px(px(0.))
        .py(px(0.))
        .justify_start()
        .text_left()
        // GPUI Kit's content is one centred line that never wraps: this child takes the width and wraps from the left
        .child(link_text(text))
}

/// The link's text: the width of its button, wrapped and aligned from the left.
pub(crate) fn link_text(text: impl Into<SharedString>) -> gpui::Div {
    div()
        .w_full()
        .min_w_0()
        .whitespace_normal()
        .text_left()
        .underline()
        .font_weight(gpui::FontWeight::MEDIUM)
        .child(text.into())
}

/// An icon-only, borderless button, 28 px square or 24 px when `small` (R10.3), its icon `glyph_size` px (16 in
/// `btnIcon` and the list rows' remove and delete, 14 in the console's and the panel's small buttons). `label` is its
/// accessible name; give it the same tooltip with `tooltip::tooltip(..).focusable(|f| icon_button(..).track_focus(f))`.
pub fn icon_button(
    id: impl Into<ElementId>,
    icon: Icon,
    glyph_size: f32,
    label: impl Into<SharedString>,
    small: bool,
) -> Button {
    let label = label.into();
    let side = if small {
        crate::theme::METRICS.control_height_small
    } else {
        crate::theme::METRICS.control_height
    };
    // sized by hand: GPUI Kit's own square size would draw the icon at three quarters of it
    Button::new(id)
        .cursor_pointer()
        .child(glyph(icon, glyph_size))
        .ghost()
        .w(px(side))
        .h(px(side))
        .px_0()
        .accessibility_label(label)
}

/// A step's breakpoint toggle (step debugger R4.4): a 16 px button with a `failed` dot while the breakpoint is set,
/// and the dot's outline under the pointer or with the keyboard's focus. `label` is its accessible name; give it the
/// same tooltip with `tooltip::tooltip(..).focusable(|f| breakpoint_button(..).track_focus(f))`, whose handle is
/// `focus`. `index` tells the buttons of a list apart; the debug selectors are `breakpoint-{index}` and, while set,
/// `breakpoint-dot-{index}`.
pub fn breakpoint_button(index: usize, label: impl Into<SharedString>, on: bool, focus: &gpui::FocusHandle) -> Button {
    let group = SharedString::from(format!("breakpoint-{index}"));
    Button::new(("breakpoint", index))
        .ghost()
        .cursor_pointer()
        .group(group.clone())
        .w(px(BREAKPOINT))
        .h(px(BREAKPOINT))
        .flex_none()
        .px_0()
        .rounded_full()
        .accessibility_label(label.into())
        .debug_selector(move || format!("breakpoint-{index}"))
        .child(BreakpointDot {
            index,
            on,
            group,
            focus: focus.clone(),
        })
}

/// The side of a breakpoint toggle (`size-4`).
pub const BREAKPOINT: f32 = 16.;

/// The toggle's dot, an element of its own as only a drawing has the window to ask where the focus is.
#[derive(IntoElement)]
struct BreakpointDot {
    index: usize,
    on: bool,
    group: SharedString,
    focus: gpui::FocusHandle,
}

impl gpui::RenderOnce for BreakpointDot {
    fn render(self, window: &mut gpui::Window, cx: &mut App) -> impl IntoElement {
        let failed = Theme::color(Theme::global(cx).tokens.failed);
        let index = self.index;
        let dot = div().size(px(10.)).rounded_full().border_1().border_color(failed);
        if self.on {
            dot.bg(failed).debug_selector(move || format!("breakpoint-dot-{index}"))
        } else if ring_shown(&self.focus, window) {
            dot
        } else {
            dot.opacity(0.).group_hover(self.group, |s| s.opacity(1.))
        }
    }
}

/// A checkbox's box, as a browser draws `<input type="checkbox">`.
pub const CHECKBOX: f32 = 13.;
/// The check mark in a checked box: the Lucide check over the box inside its 1 px edge.
pub const CHECK: f32 = 11.;

/// A checkbox with its label, as a browser draws `<input type="checkbox" class="accent-accent">` in a `<label>`:
/// a 13 px box with 2 px corners, 6 px from its text (`gap-1.5`), and the hand over all of it. Off, the box has a
/// 1 px edge in the control colour on the surface; on, it is filled with the accent colour, near black in the light
/// theme, with a check mark in the colour on it. The keyboard's ring goes round the box (`:focus-visible`). A
/// checkbox turned off (`off`) draws its box at half strength, takes no focus or click and shows the not-allowed
/// sign; its label keeps its colour, as Electron Grace's labels do. GPUI Kit's own checkbox fills its box in the
/// primary colour, green in both themes, so the role, the state, the focus and the click come from gpui-base's
/// unstyled checkbox, which leaves the drawing to the app (plan, Redesigns). `id` names the debug selectors
/// `{id}-box`, `{id}-mark` and `{id}-label`; the caller names the whole.
pub fn checkbox(
    id: impl Into<SharedString>,
    label: impl Into<SharedString>,
    checked: bool,
    off: bool,
    window: &mut gpui::Window,
    cx: &mut App,
) -> gpui_base::Checkbox {
    let t = Theme::global(cx).tokens;
    let id: SharedString = id.into();
    let label: SharedString = label.into();
    let focus = window
        .use_keyed_state(ElementId::from(id.clone()), cx, |_, cx| cx.focus_handle())
        .read(cx)
        .clone();
    let box_id = id.clone();
    let square = div()
        .debug_selector(move || format!("{box_id}-box"))
        .size(px(CHECKBOX))
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(2.))
        .border_1()
        .border_color(Theme::color(if checked { t.accent } else { t.control }))
        .bg(Theme::color(if checked { t.accent } else { t.surface }))
        .when(off, |b| b.opacity(0.5))
        .when(checked, |b| {
            let mark_id = id.clone();
            b.child(
                div()
                    .debug_selector(move || format!("{mark_id}-mark"))
                    .flex()
                    .child(icon(Icon::Check, CHECK, Theme::color(t.on_accent))),
            )
        });
    let square = ring(square, !off && ring_shown(&focus, window), window, cx);
    let label_id = id.clone();
    gpui_base::Checkbox::new(ElementId::from(id))
        .checked(checked)
        .disabled(off)
        .track_focus(&focus)
        .accessibility_label(label.clone())
        .flex()
        .items_center()
        .gap(px(6.))
        .cursor(if off {
            gpui::CursorStyle::OperationNotAllowed
        } else {
            gpui::CursorStyle::PointingHand
        })
        .child(square)
        .child(div().debug_selector(move || format!("{label_id}-label")).child(label))
}

/// Whether a checkbox's change turned it on.
pub fn on(state: gpui_base::CheckboxState) -> bool {
    state == gpui_base::CheckboxState::Checked
}

/// A radio button's circle, as a browser draws `<input type="radio">`.
pub const RADIO: f32 = 13.;
/// The dot in a checked radio button: the circle inside its 1 px edge, less a fifth of it each side, to a whole
/// pixel so that it sits in the middle.
pub const RADIO_DOT: f32 = 7.;

/// A radio button with its label, as `Settings.tsx`'s `choice` draws `<input type="radio" class="accent-accent">`:
/// a 24 px row, the circle 8 px from its text and the hand over all of it. Off, the circle has a 1 px edge in the
/// control colour; on, the edge and a dot in the middle are in the accent colour, and the keyboard's ring is round
/// the circle (`:focus-visible`). GPUI Kit's own radio fills its circle in the primary colour and puts a check mark
/// in it, so the role, the state, the focus and the click come from gpui-base's unstyled radio, which leaves the
/// drawing to the app (plan, Redesigns). `id` names the debug selectors too: `{id}`, `{id}-circle`, `{id}-dot` and
/// `{id}-label`.
pub fn radio(
    id: impl Into<SharedString>,
    label: impl Into<SharedString>,
    checked: bool,
    window: &mut gpui::Window,
    cx: &mut App,
) -> gpui_base::Radio {
    let t = Theme::global(cx).tokens;
    let id: SharedString = id.into();
    let label: SharedString = label.into();
    let focus = window
        .use_keyed_state(ElementId::from(id.clone()), cx, |_, cx| cx.focus_handle())
        .read(cx)
        .clone();
    let circle_id = id.clone();
    let circle = div()
        .debug_selector(move || format!("{circle_id}-circle"))
        .size(px(RADIO))
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .rounded_full()
        .border_1()
        .border_color(Theme::color(if checked { t.accent } else { t.control }))
        .bg(Theme::color(t.surface))
        .when(checked, |c| {
            let dot_id = id.clone();
            c.child(
                div()
                    .debug_selector(move || format!("{dot_id}-dot"))
                    .size(px(RADIO_DOT))
                    .rounded_full()
                    .bg(Theme::color(t.accent)),
            )
        });
    let circle = ring(circle, ring_shown(&focus, window), window, cx);
    let row_id = id.clone();
    let label_id = id.clone();
    gpui_base::Radio::new(ElementId::from(id))
        .debug_selector(move || row_id.to_string())
        .checked(checked)
        .track_focus(&focus)
        .accessibility_label(label.clone())
        .h(px(24.))
        .flex()
        .items_center()
        .gap(px(8.))
        .text_size(px(crate::theme::METRICS.text_sm.size))
        .cursor_pointer()
        .child(circle)
        .child(div().debug_selector(move || format!("{label_id}-label")).child(label))
}

/// A button's state, with the cursor that says it (`buttons.ts`): the hand while it can be pressed, the
/// not-allowed sign while it cannot. GPUI Kit's own `disabled` leaves the arrow.
pub trait Off: gpui_component::Disableable + Styled + Sized {
    fn off(self, off: bool) -> Self {
        let b = self.disabled(off);
        if off {
            b.cursor(gpui::CursorStyle::OperationNotAllowed)
        } else {
            b
        }
    }
}

impl Off for Button {}

/// Whether one of Grace's own focusable elements shows the focus ring now: it has the focus and the last input was a
/// key, as a browser's `:focus-visible` (PU-23). GPUI Kit's controls show theirs after a click too.
pub fn ring_shown(focus: &gpui::FocusHandle, window: &gpui::Window) -> bool {
    focus.is_focused(window) && window.last_input_was_keyboard()
}

/// GPUI Kit's focus ring, the one its buttons and boxes draw, on one of Grace's own elements while `shown`: the
/// panel's tabs and its splitter. Its colour is the theme's focus colour at half strength, 3 px outside the element
/// (plan, Redesigns).
pub fn ring<E: Styled + ParentElement>(el: E, shown: bool, window: &gpui::Window, cx: &App) -> E {
    use gpui_component::ThemeStyled as _;
    if shown { el.focus_ring_style(window, cx) } else { el }
}

/// A text box, with the text cursor over it, as a browser's `<input>` has. GPUI Kit gives it only inside an
/// `InputGroup`.
/// A one-line text box `height` px high (`ui.ts`'s `input`, 28 px; 24 px in the console's find bar). GPUI Kit's
/// `Input::h` sizes only a box of many lines, so the height goes through `Styled`, over the small size's 24 px frame.
pub fn input(state: &gpui::Entity<gpui_component::input::InputState>, height: f32) -> gpui_component::input::Input {
    use gpui_component::Sizable as _;
    gpui::Styled::h(
        gpui_component::input::Input::new(state)
            .cursor_text()
            .with_size(gpui_component::Size::Small),
        px(height),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    /// UP-13, E-cursor-01: the hand over a button that can be pressed, the not-allowed sign over one that cannot.
    #[test]
    fn a_button_shows_the_hand_and_a_disabled_one_the_not_allowed_sign() {
        use gpui::CursorStyle;
        let cursor = |mut b: Button| b.style().mouse_cursor;
        let plain = || button("b", "Run all", ButtonKind::Primary, ButtonSize::Medium);
        assert_eq!(cursor(plain()), Some(CursorStyle::PointingHand));
        assert_eq!(cursor(plain().off(false)), Some(CursorStyle::PointingHand));
        assert_eq!(cursor(plain().off(true)), Some(CursorStyle::OperationNotAllowed));
        let icon = || icon_button("i", Icon::Play, 14., "Run", true);
        assert_eq!(cursor(icon()), Some(CursorStyle::PointingHand));
        assert_eq!(cursor(icon().off(true)), Some(CursorStyle::OperationNotAllowed));
    }

    /// `StatusMark.tsx`'s `MARK` table, row by row: icon, colour and label.
    #[test]
    fn marks_each_status_as_electron_grace_does() {
        let theme = Theme::new(false);
        let t = theme.tokens;
        let expected = [
            (MarkStatus::NotRun, Icon::Circle, t.skipped, "Not run"),
            (MarkStatus::Pending, Icon::CircleDashed, t.skipped, "Pending"),
            (MarkStatus::Running, Icon::LoaderCircle, t.running, "Running"),
            (MarkStatus::Passed, Icon::CircleCheck, t.passed, "Passed"),
            (MarkStatus::Failed, Icon::CircleX, t.failed, "Failed"),
            (MarkStatus::Interrupted, Icon::CircleSlash, t.cancelled, "Interrupted"),
            (MarkStatus::Cancelled, Icon::CircleSlash, t.cancelled, "Cancelled"),
            (MarkStatus::Skipped, Icon::CircleMinus, t.skipped, "Skipped"),
            (MarkStatus::Paused, Icon::Pause, t.running, "Paused"),
        ];
        for (status, icon, color, label) in expected {
            assert_eq!(
                (status.icon(), status.color(&theme), status.label()),
                (icon, color, label),
                "{status:?}"
            );
        }
        assert_eq!(MarkStatus::ALL.len(), expected.len());
    }

    /// `StatusMark.test.tsx`'s "turns only while running".
    #[test]
    fn turns_only_while_running_and_never_with_reduced_motion() {
        for status in MarkStatus::ALL {
            assert_eq!(turns(status, false), status == MarkStatus::Running, "{status:?}");
            assert!(!turns(status, true), "{status:?}");
        }
    }

    /// Never by colour alone: two statuses that share a colour differ in shape or name.
    #[test]
    fn tells_statuses_apart_by_shape_or_name() {
        for a in MarkStatus::ALL {
            for b in MarkStatus::ALL {
                if a != b {
                    assert!(a.icon() != b.icon() || a.label() != b.label(), "{a:?} {b:?}");
                }
            }
        }
    }

    /// `buttons.test.ts`, `Icon.test.tsx` and `StatusMark.test.tsx`'s sizes: a dialog button is 28 px high with
    /// 14 px text, a small icon button 24 × 24, an icon 16 px unless asked, a status mark the size asked.
    #[gpui::test]
    fn draws_buttons_icons_and_marks_at_their_sizes(cx: &mut gpui::TestAppContext) {
        use gpui::VisualTestContext;
        struct View;
        impl gpui::Render for View {
            fn render(&mut self, _: &mut gpui::Window, cx: &mut gpui::Context<Self>) -> impl IntoElement {
                let at = |name: &'static str| div().flex().debug_selector(move || name.into());
                div()
                    .flex()
                    .flex_col()
                    .items_start()
                    .child(at("dialog").child(button("d", "Save", ButtonKind::Primary, ButtonSize::Dialog)))
                    .child(at("small").child(icon_button("s", Icon::Play, 14., "Run", true)))
                    .child(at("icon").child(icon(Icon::Play, 16., Theme::color(Theme::global(cx).tokens.ink))))
                    .child(at("mark-14").child(status_mark("m14", MarkStatus::Passed, 14., false, true, cx)))
                    .child(at("mark-16").child(status_mark("m16", MarkStatus::Passed, 16., false, true, cx)))
            }
        }
        cx.update(crate::init);
        let window = cx.add_window(|_, _| View);
        let mut cx = VisualTestContext::from_window(window.into(), cx);
        cx.run_until_parked();
        let size = |cx: &mut VisualTestContext, name: &'static str| {
            let b = cx.debug_bounds(name).unwrap();
            (f32::from(b.size.width), f32::from(b.size.height))
        };
        assert_eq!(size(&mut cx, "dialog").1, crate::theme::METRICS.control_height);
        assert_eq!(size(&mut cx, "small"), (24., 24.));
        assert_eq!(size(&mut cx, "icon"), (16., 16.));
        assert_eq!(size(&mut cx, "mark-14"), (14., 14.));
        assert_eq!(size(&mut cx, "mark-16"), (16., 16.));
        assert_eq!(crate::theme::METRICS.text_base.size, 14., "a dialog button's text");
    }

    /// #321: a checkbox is the browser's `accent-accent` box, not GPUI Kit's green one: a 13 px box on the middle of
    /// its label and 6 px from it, a check mark only while checked, a click that asks for the other state, and one
    /// turned off that asks for nothing.
    #[gpui::test]
    fn a_checkbox_is_the_browsers_box_with_its_mark_only_when_checked(cx: &mut gpui::TestAppContext) {
        use gpui::{Modifiers, VisualTestContext};
        use std::{cell::RefCell, rc::Rc};
        struct View {
            asked: Rc<RefCell<Vec<(&'static str, bool)>>>,
        }
        impl gpui::Render for View {
            fn render(&mut self, window: &mut gpui::Window, cx: &mut gpui::Context<Self>) -> impl IntoElement {
                let boxes = [
                    ("plain", false, false),
                    ("ticked", true, false),
                    ("locked", false, true),
                ];
                div()
                    .flex()
                    .flex_col()
                    .items_start()
                    .gap_4()
                    .children(boxes.map(|(name, checked, off)| {
                        let asked = self.asked.clone();
                        div().debug_selector(move || name.into()).child(
                            checkbox(name, "Hide non-matching", checked, off, window, cx)
                                .text_size(px(crate::theme::METRICS.text_xs.size))
                                .on_change(move |state, _, _, _| asked.borrow_mut().push((name, on(state)))),
                        )
                    }))
            }
        }
        let asked = Rc::new(RefCell::new(Vec::new()));
        cx.update(crate::init);
        let window = cx.add_window({
            let asked = asked.clone();
            move |_, _| View { asked }
        });
        let mut cx = VisualTestContext::from_window(window.into(), cx);
        cx.run_until_parked();
        let at = |cx: &mut VisualTestContext, name: &str| {
            cx.debug_bounds(Box::leak(name.to_owned().into_boxed_str()))
                .unwrap_or_else(|| panic!("{name}"))
        };
        for name in ["plain", "ticked", "locked"] {
            let square = at(&mut cx, &format!("{name}-box"));
            assert_eq!(square.size, gpui::size(px(CHECKBOX), px(CHECKBOX)), "{name}");
            let label = at(&mut cx, &format!("{name}-label"));
            assert_eq!(label.left() - square.right(), px(6.), "{name}: 6 px from its text");
            assert!(
                (square.center().y - label.center().y).abs() < px(0.5),
                "{name}: on the middle of its label"
            );
        }
        assert!(cx.debug_bounds("plain-mark").is_none());
        assert!(cx.debug_bounds("locked-mark").is_none());
        assert_eq!(at(&mut cx, "ticked-mark").center(), at(&mut cx, "ticked-box").center());
        for name in ["plain", "ticked", "locked"] {
            let c = at(&mut cx, &format!("{name}-label")).center();
            cx.simulate_click(c, Modifiers::default());
            cx.run_until_parked();
        }
        assert_eq!(*asked.borrow(), [("plain", true), ("ticked", false)]);
    }

    /// `buttons.ts` and `StatusBar.tsx`: a button is its padding, its icon, the room after it and its text, each at
    /// the size's own size, as wide as Electron Grace's. GPUI Kit's `label` and `icon` drew 14 px text, a 16 px icon
    /// and 8 px between in every one of them.
    #[gpui::test]
    fn a_buttons_text_and_icon_are_at_its_sizes(cx: &mut gpui::TestAppContext) {
        use gpui::{FontWeight, VisualTestContext};
        const CASES: [(&str, Option<Icon>, &str, ButtonSize); 4] = [
            ("medium", Some(Icon::Play), "Run all", ButtonSize::Medium),
            ("small", Some(Icon::ChevronRight), "Log", ButtonSize::Small),
            ("bar", Some(Icon::Settings), "Settings", ButtonSize::Bar),
            ("dialog", None, "Save", ButtonSize::Dialog),
        ];
        struct View;
        impl gpui::Render for View {
            fn render(&mut self, _: &mut gpui::Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div()
                    .flex()
                    .flex_col()
                    .items_start()
                    .children(CASES.map(|(name, icon, label, size)| {
                        let b = match icon {
                            Some(i) => icon_text_button(name, i, label, ButtonKind::Ghost, size),
                            None => button(name, label, ButtonKind::Ghost, size),
                        };
                        div().flex().debug_selector(move || name.into()).child(b)
                    }))
            }
        }
        cx.update(crate::init);
        let window = cx.add_window(|_, _| View);
        let mut cx = VisualTestContext::from_window(window.into(), cx);
        cx.run_until_parked();
        for (name, icon, label, size) in CASES {
            let l = size.look();
            let text = cx.update(|window, _| crate::testing::text_width(window, label, l.text, FontWeight::NORMAL));
            let glyph = icon.map_or(0., |_| l.glyph + l.gap);
            let b = cx.debug_bounds(name).unwrap();
            let (w, h) = (f32::from(b.size.width), f32::from(b.size.height));
            assert!(
                (w - (2. * l.pad + glyph + text)).abs() < 1.,
                "{name}: {w} wide, {text} of text"
            );
            assert_eq!(h, l.height, "{name}");
        }
        let m = crate::theme::METRICS;
        assert_eq!(
            [
                ButtonSize::Medium,
                ButtonSize::Small,
                ButtonSize::Dialog,
                ButtonSize::Bar
            ]
            .map(|s| s.look().text),
            [m.text_sm.size, m.text_xs.size, m.text_base.size, m.text_xs.size]
        );
        assert_eq!((ButtonSize::Bar.look().glyph, ButtonSize::Bar.look().gap), (14., 4.));
    }

    /// No icon goes in a button through GPUI Kit's `Button::icon`, which draws it at 16 px whatever size is asked:
    /// through `icon_text_button`, `icon_button` or `glyph`, at the size `Icon.tsx` draws it.
    #[test]
    fn no_button_icon_goes_through_gpui_kits_icon() {
        let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let mut found = vec![];
        let mut dirs = vec![src];
        while let Some(dir) = dirs.pop() {
            for entry in std::fs::read_dir(dir).unwrap() {
                let path = entry.unwrap().path();
                if path.is_dir() {
                    dirs.push(path);
                } else if path.extension().is_some_and(|e| e == "rs") {
                    let text = std::fs::read_to_string(&path).unwrap();
                    let code = text.split("#[cfg(test)]").next().unwrap_or_default();
                    for (i, line) in code.lines().enumerate() {
                        if line.contains(".icon(") && !line.contains(".icon()") {
                            found.push(format!("{}:{}", path.display(), i + 1));
                        }
                    }
                }
            }
        }
        assert!(found.is_empty(), "{found:#?}");
    }
}
