//! Grace's window (`main.ts`'s `createWindow` and `App.tsx`'s frame): the ground, in the theme, from the first frame
//! (#90); the accessibility root and the live region that announces a run's start and end (guide R8.1); its bounds
//! saved and placed on the screens there are (window bounds spec); and the home screen or the project view.
use std::cell::Cell;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::Duration;

use gpui::accesskit::{Live, Role};
use gpui::{
    App, AppContext as _, Bounds, Context, Entity, InteractiveElement as _, IntoElement, ParentElement, Render,
    SharedString, StatefulInteractiveElement as _, Styled, Task, TitlebarOptions, Window, WindowBounds, WindowHandle,
    WindowOptions, div, point, prelude::FluentBuilder as _, px, size,
};
use gpui_component::Root;
use grace_core::settings::{WindowState, load_window_state, save_window_state};
use grace_core::window::{Rectangle, place_window};

use crate::a11y;
use crate::app::Grace;
use crate::elements::{ButtonKind, ButtonSize, Off as _, button};
use crate::probe;
use crate::theme::Theme;
use crate::ui::{NoticeKind, notice};

pub const BUILD: &str = "Build";

/// The window's smallest size: the toolbar fits down to 760 px wide, and 480 px leaves room for the bars,
/// 120 px of tests and 96 px of bottom panel (`src/main.ts`).
pub const MIN_SIZE: (f32, f32) = (760., 480.);
/// Its first size, before `settings.json` remembers one (window bounds spec).
pub const FIRST_SIZE: (f32, f32) = (1200., 800.);
/// A move or a resize is saved once the window has kept its bounds this long: Electron's `moved` and `resized` came at
/// the end of one, which GPUI does not tell.
const SAVE_AFTER: Duration = Duration::from_millis(500);

/// Grace's window: the home screen or the project view, on the `Grace` entity's state.
pub struct GraceWindow {
    pub grace: Option<Entity<Grace>>,
    /// What the live region says; a new text is announced.
    pub announcement: SharedString,
    pub(crate) tips: Option<Entity<crate::tooltip::Tips>>,
    /// Held by the window's root when nothing inside has the focus, so Tab reaches it (`a11y::tab_order`).
    pub focus: gpui::FocusHandle,
    /// Open folder…'s: removing a recent folder moves the focus there.
    pub open_focus: gpui::FocusHandle,
    /// The first frame was asked for: the probe's `first_frame` follows it (`crate::probe`).
    painted: bool,
    /// The bench's `a11y_active` is marked: once a start.
    a11y_probed: bool,
    /// The pending save of the window's bounds; a newer move replaces it.
    save: Option<Task<()>>,
    /// Where the window's bounds are saved from (`window_state`), shared with the save on close.
    pub frame: Rc<Frame>,
    /// The progress section, which keeps the run's clock.
    progress: Option<Entity<crate::progress::Progress>>,
    /// The tree, which keeps the rows a person opened and closed.
    pub tree: Option<Entity<crate::tree::Tree>>,
    pub filter_bar: Option<Entity<crate::filter_bar::FilterBar>>,
    pub env: Option<Entity<crate::env_picker::EnvPicker>>,
    pub threads: Option<Entity<crate::threads_box::ThreadsBox>>,
    /// The bottom panel, which keeps the console's search, its height and its tabs' order.
    pub panel: Option<Entity<crate::bottom_panel::BottomPanel>>,
    /// The selected test's or group's details, right of the tree.
    pub details: Option<Entity<crate::details::Details>>,
    /// The Settings page while it covers the view; made afresh each time it opens, as Electron Grace's was.
    pub settings: Option<Entity<crate::settings::SettingsPage>>,
    /// The startup modal's version while it is up, and whether its dialog is still open: Escape closes the dialog by
    /// itself (`update_modal::open`).
    pub(crate) update_modal: Option<(
        grace_core::model::version::Version,
        Rc<Cell<bool>>,
        Entity<crate::update_modal::UpdateModal>,
    )>,
    /// The progress dialog while an install shows one, and whether its dialog is still open (`update_progress::open`).
    pub(crate) update_progress: Option<(Rc<Cell<bool>>, Entity<crate::update_progress::UpdateProgressView>)>,
    _motion: Option<gpui::Subscription>,
    _debug_keys: Option<gpui::Subscription>,
}

impl GraceWindow {
    pub fn new(cx: &mut App) -> Self {
        Self {
            grace: None,
            announcement: SharedString::default(),
            tips: None,
            focus: cx.focus_handle(),
            open_focus: cx.focus_handle(),
            painted: false,
            a11y_probed: false,
            save: None,
            frame: Rc::default(),
            progress: None,
            tree: None,
            filter_bar: None,
            env: None,
            threads: None,
            panel: None,
            details: None,
            settings: None,
            update_modal: None,
            update_progress: None,
            _motion: None,
            _debug_keys: None,
        }
    }

    /// The window on `grace`, redrawn when its state changes, its bounds saved in `data_dir`.
    pub fn with_grace(grace: Entity<Grace>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        cx.observe_in(&grace, window, |this, _, window, cx| {
            // the dialog that goes closes first: closing takes the top one, and the one that comes opens last
            if this
                .grace
                .as_ref()
                .is_some_and(|g| g.read(cx).state.update_progress.is_some())
            {
                this.sync_update_modal(window, cx);
                this.sync_update_progress(window, cx);
            } else {
                this.sync_update_progress(window, cx);
                this.sync_update_modal(window, cx);
            }
            cx.notify();
        })
        .detach();
        let data_dir = grace.read(cx).data_dir().to_path_buf();
        let frame = Rc::new(Frame::default());
        // learnt at once: a window snapped before it first moves is saved in the right frame too
        window_state(window, &frame, cx);
        cx.observe_window_bounds(window, move |this: &mut Self, window, cx| {
            let state = window_state(window, &this.frame, cx);
            let dir = data_dir.clone();
            this.save = Some(cx.spawn(async move |_, cx| {
                cx.background_executor().timer(SAVE_AFTER).await;
                save_bounds(&dir, &state);
            }));
        })
        .detach();
        let mut me = Self::new(cx);
        me.frame = frame;
        me.progress = Some(cx.new(|cx| crate::progress::Progress::new(grace.clone(), cx)));
        me.tree = Some(cx.new(|cx| crate::tree::Tree::new(grace.clone(), cx)));
        me.filter_bar = Some(cx.new(|cx| crate::filter_bar::FilterBar::new(grace.clone(), cx)));
        me.env = Some(cx.new(|cx| crate::env_picker::EnvPicker::new(grace.clone(), window, cx)));
        me.threads = Some(cx.new(|cx| crate::threads_box::ThreadsBox::new(grace.clone(), window, cx)));
        me.panel = Some(cx.new(|cx| crate::bottom_panel::BottomPanel::new(grace.clone(), window, cx)));
        me.details = Some(cx.new(|cx| crate::details::Details::new(grace.clone(), cx)));
        me._motion = Some(a11y::follow_reduced_motion(window, cx));
        me._debug_keys = Some(debug_keys(grace.clone(), window, cx));
        me.grace = Some(grace);
        me
    }

    /// Covers the view with the Settings page (app-updates R6.1); the view's entities stay, so Back finds them as
    /// they were.
    pub fn open_settings(&mut self, cx: &mut Context<Self>) {
        let Some(grace) = self.grace.clone() else {
            return;
        };
        if self.settings.is_none() {
            let me = cx.entity().downgrade();
            self.settings = Some(cx.new(|cx| {
                crate::settings::SettingsPage::new(
                    grace,
                    move |window, cx| {
                        let _ = me.update(cx, |w, cx| w.close_settings(window, cx));
                    },
                    cx,
                )
            }));
            cx.notify();
        }
    }

    /// The progress dialog is up while the updater has a progress, a step or a failure (R8); opened and closed as the
    /// state changes, never on a frame. Escape closes a failure's message by itself, which clears the flag.
    fn sync_update_progress(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(grace) = self.grace.clone() else {
            return;
        };
        let want = grace.read(cx).state.update_progress.is_some();
        let up = self.update_progress.as_ref().is_some_and(|(open, _)| open.get());
        if want == up {
            return;
        }
        if let Some((open, _)) = self.update_progress.take()
            && open.replace(false)
        {
            gpui_component::WindowExt::close_dialog(window, cx);
        }
        if want {
            self.update_progress = Some(crate::update_progress::open(&grace, window, cx));
        }
    }

    /// The startup modal is up while the updater has a prompt and no install is under way, whose progress dialog wins
    /// (R4.1); a new prompt draws afresh. Called on a change of the state, never on a frame.
    fn sync_update_modal(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(grace) = self.grace.clone() else {
            return;
        };
        let state = grace.read(cx).state.clone();
        let want = state.update_prompt.clone().filter(|_| state.update_progress.is_none());
        let up = self
            .update_modal
            .as_ref()
            .filter(|(_, open, _)| open.get())
            .map(|(v, _, _)| *v);
        if want.as_ref().map(|r| r.version) == up {
            return;
        }
        if let Some((_, open, _)) = self.update_modal.take()
            && open.replace(false)
        {
            gpui_component::WindowExt::close_dialog(window, cx);
        }
        if let Some(release) = want {
            let version = release.version;
            let (open, view) = crate::update_modal::open(&grace, release, window, cx);
            self.update_modal = Some((version, open, view));
        }
    }

    pub fn close_settings(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.settings.take().is_some() {
            window.focus(&self.focus, cx);
            cx.notify();
        }
    }
}

/// How far where GPUI says the window is now (`Window::bounds`) sits from the frame of its normal bounds
/// (`Window::window_bounds`), the frame it reopens in: on Windows the second puts the client area a fixed height
/// below the window's top edge, half its frame, so it sits 12 px above the first with a title bar. Learnt while the
/// window is neither snapped, maximized nor minimized, when both hold the same rectangle (#318).
#[derive(Default)]
pub struct Frame(Cell<Option<gpui::Point<gpui::Pixels>>>);

/// The window's bounds and whether it is maximized, as `main.ts` saved them: the bounds it has now, so a snapped
/// window (Win+Left) opens where it was snapped (WB-18); its normal bounds while it is maximized or minimized, so it
/// opens normal (WB-05). Windows keeps a snapped window's normal bounds as the ones from before the snap.
pub fn window_state(window: &Window, frame: &Frame, cx: &App) -> WindowState {
    let maximized = window.is_maximized();
    let normal = window.window_bounds().get_bounds();
    let screens: Vec<Bounds<gpui::Pixels>> = cx.displays().iter().map(|d| d.bounds()).collect();
    let mut offset = frame.0.get();
    let b = saved_bounds(maximized, normal, window.bounds(), &screens, &mut offset);
    frame.0.set(offset);
    WindowState {
        x: f64::from(f32::from(b.origin.x)),
        y: f64::from(f32::from(b.origin.y)),
        width: f64::from(f32::from(b.size.width)),
        height: f64::from(f32::from(b.size.height)),
        maximized,
    }
}

/// `getBounds()` or `getNormalBounds()`, as `main.ts` chose, in the frame of `normal`: the normal bounds while the
/// window is maximized, minimized (Windows moves it off every screen) or as big as they are, so not snapped; else
/// where it is now, moved into that frame by `offset`, which a window not snapped sets.
fn saved_bounds(
    maximized: bool,
    normal: Bounds<gpui::Pixels>,
    now: Bounds<gpui::Pixels>,
    screens: &[Bounds<gpui::Pixels>],
    offset: &mut Option<gpui::Point<gpui::Pixels>>,
) -> Bounds<gpui::Pixels> {
    let shown = screens.iter().any(|s| s.intersects(&now));
    if maximized || !shown {
        return normal;
    }
    let close = |a: gpui::Pixels, b: gpui::Pixels| (f32::from(a) - f32::from(b)).abs() < 1.;
    if close(now.size.width, normal.size.width) && close(now.size.height, normal.size.height) {
        *offset = Some(now.origin - normal.origin);
        return normal;
    }
    Bounds::new(now.origin - offset.unwrap_or_default(), now.size)
}

/// Saves the bounds; a failed save is logged and never stops anything, as `main.ts` did (WB-06).
pub fn save_bounds(data_dir: &Path, state: &WindowState) {
    if let Err(e) = save_window_state(data_dir, state) {
        eprintln!("the window's bounds could not be saved: {e}");
    }
}

/// F5, F10 and F11 while a debug run waits (step debugger R6.3): anywhere in the window, so an interceptor, ahead of
/// whatever has the focus. Only the plain keys, so Shift+F10 stays the tree's row menu, and only while paused: a
/// press otherwise goes on as it was. It runs on a keystroke alone.
fn debug_keys(grace: Entity<Grace>, window: &Window, cx: &mut App) -> gpui::Subscription {
    let id = window.window_handle().window_id();
    cx.intercept_keystrokes(move |e, window, cx| {
        let k = &e.keystroke;
        let Some(step) = crate::toolbar::DEBUG_STEPS.iter().find(|s| s.key == k.key) else {
            return;
        };
        if k.modifiers.modified() || window.window_handle().window_id() != id || grace.read(cx).state.paused.is_none() {
            return;
        }
        cx.stop_propagation();
        grace.update(cx, |g, cx| g.debug_command(step.command, cx));
    })
}

/// The rem, in px: Tailwind's root size, which Electron Grace keeps.
pub const REM: f32 = 16.;

impl Render for GraceWindow {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // A rem is 16 px, as in Electron Grace (`index.css` sets the text on body, not html, for this): GPUI Kit's
        // root sets it to its text size, 13 px, which shrank every rem size (`gap_2`, `text_xs`, ...) by a fifth
        // (#321). Kit's root sets it before this view renders, and the frame lays out after both.
        window.set_rem_size(px(REM));
        // GPUI redraws the whole window when an accessibility client connects: from then on views draw without their
        // cache (`cached_as`), so the bench fails a measured round that prints this
        if probe::on() && !self.a11y_probed && window.is_a11y_active() {
            self.a11y_probed = true;
            probe::mark("a11y_active");
        }
        // every draw renders this view, which nothing caches: the mark runs at the end of the update that draws and
        // presents the frame, so it asks for no frame of its own, as `on_next_frame` would
        if probe::on() {
            probe::mark_split("draw");
            cx.defer(|_| probe::mark("frame"));
        }
        if !self.painted {
            self.painted = true;
            if probe::on() {
                window.on_next_frame(|_, _| probe::mark("first_frame"));
            }
            // R10.6: the switch script keeps this version only once its window has shown
            if let Some(crate::updates::MarkStarted(dir)) = cx.try_global::<crate::updates::MarkStarted>() {
                let dir = dir.clone();
                window.on_next_frame(move |_, _| {
                    grace_core::updates::startup::mark_started(&dir, crate::updates::VERSION)
                });
            }
        }
        let tips = self
            .tips
            .get_or_insert_with(|| crate::tooltip::install(window, cx))
            .clone();
        let t = Theme::global(cx).tokens;
        // Ctrl+F and F8 work anywhere in the project view, the window's root included: the focus rests there after a
        // click on nothing, and a dialog keeps its own (console search R1, R3.1)
        let settings = self.settings.clone();
        let console = self
            .grace
            .as_ref()
            .filter(|g| settings.is_none() && g.read(cx).state.loaded && !g.read(cx).state.home())
            .and(self.panel.as_ref())
            .map(|p| p.read(cx).console.clone());
        let also = if settings.is_some() {
            Some(crate::settings::CONTEXT)
        } else {
            console.as_ref().map(|_| crate::console::CONTEXT)
        };
        let me = cx.entity().downgrade();
        let open_settings = std::rc::Rc::new(move |_: &gpui::ClickEvent, _: &mut Window, cx: &mut App| {
            let _ = me.update(cx, |w, cx| w.open_settings(cx));
        });
        let view = self.grace.clone().map(|grace| {
            let state = grace.read(cx).state.clone();
            if !state.loaded {
                // the ground alone until the runner says what is open, so home never flashes (HS-05)
                return div().into_any_element();
            }
            let shown = state.shown_notice().map(|n| {
                let build = n
                    .build
                    .then(|| build_button(grace.clone(), state.busy || state.run.active));
                notice(
                    "notice",
                    if n.success {
                        NoticeKind::Success
                    } else {
                        NoticeKind::Warning
                    },
                    n.text,
                    build.into_iter().collect(),
                    cx,
                )
                .into_any_element()
            });
            let view = if let Some(page) = settings.clone() {
                page.into_any_element()
            } else if state.home() {
                crate::home::render(&grace, &state, shown, &self.open_focus, window, cx).into_any_element()
            } else {
                let boxes = [
                    self.env.clone().map(gpui::AnyView::from),
                    self.threads.clone().map(gpui::AnyView::from),
                ]
                .into_iter()
                .flatten()
                .map(|b| b.into_any_element())
                .collect();
                let toolbar = crate::toolbar::render(&grace, &state, boxes, window, cx).into_any_element();
                project_view(
                    self,
                    toolbar,
                    shown,
                    crate::failures::banner(&grace, &state, cx),
                    window,
                    cx,
                )
                .into_any_element()
            };
            // the view cuts off at the status bar, so a short window never hides the bar
            div()
                .flex()
                .flex_col()
                .flex_1()
                .min_h_0()
                .child(div().flex().flex_col().flex_1().min_h_0().overflow_hidden().child(view))
                .child(crate::status_bar::render(&grace, &state, open_settings, cx))
                .into_any_element()
        });
        a11y::tab_order(div().id("grace"), &self.focus, also)
            .role(Role::Application)
            .aria_label("Grace")
            .size_full()
            .flex()
            .flex_col()
            .bg(Theme::color(t.ground))
            .text_color(Theme::color(t.ink))
            .text_size(px(crate::theme::METRICS.text_sm.size))
            .when_some(settings, |d, page| {
                d.on_action(move |_: &crate::settings::GoBack, window, cx| {
                    let back = page.read(cx).back();
                    back(window, cx)
                })
            })
            .when_some(console, |d, c| {
                let (find, next, prev) = (c.clone(), c.clone(), c);
                d.on_action(move |_: &crate::console::FindInConsole, w, cx| find.update(cx, |c, cx| c.open_bar(w, cx)))
                    .on_action(move |_: &crate::console::NextError, _, cx| {
                        next.update(cx, |c, cx| c.step_error(true, cx))
                    })
                    .on_action(move |_: &crate::console::PreviousError, _, cx| {
                        prev.update(cx, |c, cx| c.step_error(false, cx))
                    })
            })
            .child(a11y::live(
                div()
                    .id("announcer")
                    .role(Role::Status)
                    .size_0()
                    .when(!self.announcement.is_empty(), |d| {
                        d.aria_label(self.announcement.clone())
                    }),
                Live::Polite,
            ))
            .children(view)
            .child(tips)
            // the last thing painted: from `draw` to here Grace builds the frame, from here to `frame` it presents it
            .when(probe::split(), |d| {
                let painted = gpui::canvas(|_, _, _| {}, |_, _, _, _| probe::mark_split("painted"));
                let mark = div().debug_selector(|| "split-mark".into()).absolute().size_0();
                d.child(mark.child(painted))
            })
    }
}

/// The notice's Build button (build from the notice R1): Grace builds the project's Java code only on this click. Off
/// while Grace is busy.
fn build_button(grace: Entity<Grace>, busy: bool) -> gpui::AnyElement {
    let build = button("notice-build", BUILD, ButtonKind::Plain, ButtonSize::Small)
        .off(busy)
        .on_click(move |_, _, cx| grace.update(cx, |g, cx| g.build(cx)));
    div()
        .debug_selector(|| "build-button".into())
        .flex_none()
        .child(build)
        .into_any_element()
}

/// The project view: the toolbar, then the sheet (spec R3.3) with the progress section, the notice, the filter bar,
/// then the tree and the details side by side above the bottom panel (P2
/// plan).
fn project_view(
    window: &GraceWindow,
    toolbar: gpui::AnyElement,
    shown: Option<gpui::AnyElement>,
    config_failed: Option<gpui::AnyElement>,
    gpui_window: &Window,
    cx: &App,
) -> impl IntoElement {
    let (progress, filter_bar, tree, panel, details) = (
        window.progress.clone(),
        window.filter_bar.clone(),
        window.tree.clone(),
        window.panel.clone(),
        window.details.clone(),
    );
    let t = Theme::global(cx).tokens;
    let m = crate::theme::METRICS;
    let room = panel.as_ref().map(|p| p.read(cx).room.clone());
    div()
        .id("project-view")
        .debug_selector(|| "project-view".into())
        .flex()
        .flex_col()
        .flex_1()
        .min_h_0()
        .child(toolbar)
        .child(
            div()
                .id("sheet")
                .debug_selector(|| "sheet".into())
                .flex()
                .flex_col()
                .flex_1()
                .min_h_0()
                .mx(px(m.sheet_inset))
                .mb(px(m.sheet_inset))
                .overflow_hidden()
                .rounded(px(m.sheet_radius))
                // `sheet`: `border-t` and, `--sheet-side` wide, `border-x` and `border-b`
                .border_t_1()
                .border_l(px(m.sheet_side))
                .border_r(px(m.sheet_side))
                .border_b(px(m.sheet_side))
                .border_color(Theme::color(t.line))
                .bg(Theme::color(t.surface))
                .children(progress)
                .children(shown.map(|n| div().px_3().py_2().child(n)))
                // #229 R6: under the notice
                .children(config_failed.map(|n| div().px_3().py_2().child(n)))
                // its chips change only with the tree, the filter or a run's start and end (#320); the bar is one
                // line high, or nothing without tags
                .children(filter_bar.map(|v| {
                    let h = if v.read(cx).shows() {
                        crate::filter_bar::BAR_HEIGHT
                    } else {
                        0.
                    };
                    cached_as(v, gpui::StyleRefinement::default().flex_none().h(px(h)), gpui_window)
                }))
                .child(
                    // the main area and the bottom panel share what is left; the panel's limits are read from it
                    div()
                        .relative()
                        .flex()
                        .flex_col()
                        .flex_1()
                        .min_h_0()
                        .children(room.map(|room| {
                            gpui::canvas(move |b, _, _| room.set(f32::from(b.size.height)), |_, _, _, _| {})
                                .absolute()
                                .size_full()
                        }))
                        .child(
                            div()
                                .id("main")
                                // `<main>`: the main landmark
                                .role(Role::Main)
                                .debug_selector(|| "main".into())
                                .flex()
                                .flex_1()
                                .min_h(px(grace_core::panel_height::MAIN_MIN))
                                .child(
                                    div()
                                        .flex()
                                        .flex_col()
                                        .w_1_2()
                                        .min_h_0()
                                        .children(tree.map(|v| cached(v, gpui_window))),
                                )
                                .child(
                                    div()
                                        .flex()
                                        .flex_col()
                                        .w_1_2()
                                        .min_h_0()
                                        .children(details.map(|v| cached(v, gpui_window))),
                                ),
                        )
                        .children(panel),
                ),
        )
}

/// A pane's view, drawn again only when it is notified: a running test's mark and the console's cursor ask for
/// frames during a run, and an uncached pane would build itself on every one of them (#320). The pane fills the
/// room its parent gives it.
///
/// While an assistive technology is connected the pane is not cached: the pinned GPUI builds the accessibility tree
/// anew on every frame and leaves a reused view's nodes out, so a cached pane would vanish from a screen reader.
/// GPUI draws every view again when one connects or leaves, so the switch takes effect at once.
pub fn cached<V: Render>(view: Entity<V>, window: &Window) -> gpui::AnyElement {
    cached_as(
        view,
        gpui::StyleRefinement::default()
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .min_w_0(),
        window,
    )
}

/// As [`cached`], laid out at `style`, which must give the view its size: GPUI lays a cached view out from it, not
/// from what it draws.
pub fn cached_as<V: Render>(view: Entity<V>, style: gpui::StyleRefinement, window: &Window) -> gpui::AnyElement {
    if window.is_a11y_active() {
        return view.into_any_element();
    }
    view.cached(style).into_any_element()
}

/// Where the window opens: the saved bounds placed on the screens there are now, maximized when saved so; else
/// 1200 by 800 in the middle of the main screen, as on a first start (WB-09, WB-12, WB-13).
pub fn bounds(saved: Option<WindowState>, cx: &App) -> WindowBounds {
    let areas: Vec<Rectangle> = cx
        .displays()
        .iter()
        .map(|d| {
            let b = d.visible_bounds();
            Rectangle::new(
                f64::from(f32::from(b.origin.x)),
                f64::from(f32::from(b.origin.y)),
                f64::from(f32::from(b.size.width)),
                f64::from(f32::from(b.size.height)),
            )
        })
        .collect();
    let placed = saved.and_then(|s| {
        place_window(Rectangle::new(s.x, s.y, s.width, s.height), &areas).map(|r| {
            Bounds::new(
                point(px(r.x as f32), px(r.y as f32)),
                size(
                    px((r.width as f32).max(MIN_SIZE.0)),
                    px((r.height as f32).max(MIN_SIZE.1)),
                ),
            )
        })
    });
    let first = || first_bounds(cx);
    match (placed, saved.is_some_and(|s| s.maximized)) {
        (Some(b), true) => WindowBounds::Maximized(b),
        (Some(b), false) => WindowBounds::Windowed(b),
        // a maximized window whose screen is gone opens maximized on the main screen (WB-13)
        (None, true) => WindowBounds::Maximized(first()),
        (None, false) => WindowBounds::Windowed(first()),
    }
}

/// A first start's bounds: `FIRST_SIZE`, centred on the main screen (or the e2e screen), smaller where the whole
/// window would not fit the work area. GPUI takes them as the client area and puts the frame half above and half below
/// it, so the frame comes off the room first; else a screen under about 840 px high, CI's 1024×768 or a 1366×768
/// laptop, has the title bar above its top edge (#346). Electron's `BrowserWindow` fits its window the same way.
fn first_bounds(cx: &App) -> Bounds<gpui::Pixels> {
    let id = e2e_display(cx);
    let first = size(px(FIRST_SIZE.0), px(FIRST_SIZE.1));
    let room = id
        .and_then(|id| cx.find_display(id))
        .or_else(|| cx.primary_display())
        .map(|d| d.visible_bounds().size - frame_size());
    Bounds::centered(id, room.map_or(first, |room| first.min(&room)), cx)
}

/// What the system's frame adds to a window's client area, in logical pixels: the title bar and the borders, as Windows
/// works them out for GPUI's window styles at 100 %.
#[cfg(windows)]
fn frame_size() -> gpui::Size<gpui::Pixels> {
    use windows::Win32::Foundation::RECT;
    use windows::Win32::UI::HiDpi::AdjustWindowRectExForDpi;
    use windows::Win32::UI::WindowsAndMessaging::{WS_EX_APPWINDOW, WS_OVERLAPPEDWINDOW};
    let mut rect = RECT::default();
    // SAFETY: the call writes to the one RECT it is given, which lives across it
    match unsafe { AdjustWindowRectExForDpi(&mut rect, WS_OVERLAPPEDWINDOW, false, WS_EX_APPWINDOW, 96) } {
        Ok(()) => size(px((rect.right - rect.left) as f32), px((rect.bottom - rect.top) as f32)),
        Err(_) => size(px(0.), px(0.)),
    }
}

/// Elsewhere the window manager's frame lies outside GPUI's bounds.
#[cfg(not(windows))]
fn frame_size() -> gpui::Size<gpui::Pixels> {
    size(px(0.), px(0.))
}

/// The screen a window with these bounds opens on: the one that holds their middle, or else the main one (or the
/// e2e screen). Windows' GPUI opens a window with no screen named on the main one and moves bounds that lie on
/// another there, so a window saved on a second screen came back on the main one (WB-15).
pub fn display_for(bounds: &WindowBounds, cx: &App) -> Option<gpui::DisplayId> {
    let middle = bounds.get_bounds().center();
    cx.displays()
        .into_iter()
        .find(|d| d.bounds().contains(&middle))
        .map(|d| d.id())
        .or_else(|| e2e_display(cx))
}

pub fn options(saved: Option<WindowState>, cx: &App) -> WindowOptions {
    let window_bounds = bounds(saved, cx);
    WindowOptions {
        display_id: display_for(&window_bounds, cx),
        titlebar: Some(TitlebarOptions {
            title: Some("Grace".into()),
            ..Default::default()
        }),
        window_bounds: Some(window_bounds),
        window_min_size: Some(size(px(MIN_SIZE.0), px(MIN_SIZE.1))),
        app_id: Some("Grace".into()),
        ..Default::default()
    }
}

/// The screen an end-to-end test's window opens on: with `GRACE_E2E_SCREEN=other`, the first screen that is not
/// the main one, out of the way of the person working, as `e2e/helpers.ts` `launch()` does. Only in a build with
/// the `e2e` feature; the release build always opens on the main screen.
#[cfg(feature = "e2e")]
fn e2e_display(cx: &App) -> Option<gpui::DisplayId> {
    if std::env::var("GRACE_E2E_SCREEN").as_deref() != Ok("other") {
        return None;
    }
    let main = cx.primary_display().map(|d| d.id());
    cx.displays().into_iter().map(|d| d.id()).find(|id| Some(*id) != main)
}

#[cfg(not(feature = "e2e"))]
fn e2e_display(_cx: &App) -> Option<gpui::DisplayId> {
    None
}

/// The window's close path (WS-09, WB-03): its bounds saved, a run cancelled and Java ended, then the app quits. Ask
/// nothing: the updater refused an install while a run went on.
fn close(dir: &Path, frame: &Frame, grace: &Entity<Grace>, window: &mut Window, cx: &mut App) {
    save_bounds(dir, &window_state(window, frame, cx));
    let dispose = grace.read(cx).dispose(cx);
    cx.spawn(async move |cx| {
        dispose.await;
        cx.update(|cx| cx.quit());
    })
    .detach();
}

/// Answers the updater's hand-over (R8, `Deps::quit`), which asks from its own thread, with the close path on the UI
/// thread. Waits on the channel, never polls (ADR 0030); it ends with the window.
pub fn watch_quit(
    requests: async_channel::Receiver<()>,
    dir: PathBuf,
    frame: Rc<Frame>,
    grace: Entity<Grace>,
    window: &mut Window,
    cx: &mut App,
) {
    window
        .spawn(cx, async move |cx| {
            if requests.recv().await.is_ok() {
                let _ = cx.update(|window, cx| close(&dir, &frame, &grace, window, cx));
            }
        })
        .detach();
}

/// Opens Grace's window on `grace`: GPUI Kit's `Root` (dialogs, tooltips, text selection) around it, the theme
/// following the saved Appearance and the system's. Closing it saves its bounds, cancels a run and waits for Java to
/// end, then quits (WS-09, WB-03).
pub fn open(grace: Entity<Grace>, data_dir: PathBuf, cx: &mut App) -> WindowHandle<Root> {
    let saved = load_window_state(&data_dir);
    #[cfg(feature = "e2e")]
    crate::e2e::record_screen(&data_dir, cx);
    cx.open_window(options(saved, cx), move |window, cx| {
        crate::theme::follow_system(window, cx);
        #[cfg(feature = "e2e")]
        if crate::e2e::wants_gallery() {
            let gallery = cx.new(|cx| crate::e2e::Gallery::new(cx));
            gallery.read(cx).focus.clone().focus(window, cx);
            return cx.new(|cx| Root::new(gallery, window, cx));
        }
        let (closing, dir) = (grace.clone(), data_dir.clone());
        let view = cx.new(|cx| GraceWindow::with_grace(grace, window, cx));
        let frame = view.read(cx).frame.clone();
        if let Some(requests) = cx.try_global::<crate::updates::QuitRequests>().map(|q| q.0.clone()) {
            watch_quit(requests, dir.clone(), Rc::clone(&frame), closing.clone(), window, cx);
        }
        window.on_window_should_close(cx, move |window, cx| {
            close(&dir, &frame, &closing, window, cx);
            false
        });
        #[cfg(feature = "e2e")]
        if let Some(progress) = crate::e2e::progress_demo() {
            let grace = view.read(cx).grace.clone();
            // after the window has its Root, which the dialog opens in
            window.defer(cx, move |_, cx| {
                if let Some(grace) = grace {
                    grace.update(cx, |g, cx| {
                        g.state_mut().update_progress = Some(progress);
                        cx.notify();
                    });
                }
            });
        }
        #[cfg(feature = "e2e")]
        if let Some(rollback) = crate::e2e::switch_dialog_demo() {
            let grace = view.read(cx).grace.clone();
            // after the window has its Root, which the dialog opens in
            window.defer(cx, move |window, cx| {
                if let Some(grace) = grace {
                    crate::e2e::open_switch_demo(&grace, rollback, window, cx);
                }
            });
        }
        view.read(cx).focus.clone().focus(window, cx);
        cx.new(|cx| Root::new(view, window, cx))
    })
    .expect("the window opens")
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::TestAppContext;

    /// WB-18 (#318): a snapped window is saved where it is snapped, as `main.ts`'s `getBounds()` did, in the frame
    /// it reopens in; a maximized or minimized one keeps its normal bounds (WB-05).
    #[test]
    fn a_snapped_window_saves_where_it_is_and_a_maximized_or_minimized_one_its_normal_bounds() {
        let r = |x: f32, y: f32, w: f32, h: f32| Bounds::new(point(px(x), px(y)), size(px(w), px(h)));
        let screens = [r(0., 0., 1920., 1040.), r(1920., 0., 1920., 1040.)];
        let mut offset = None;
        // not snapped: GPUI says the window is 12 px lower than its normal bounds' frame, as on Windows
        let normal = r(200., 150., 1200., 800.);
        assert_eq!(
            saved_bounds(false, normal, r(200., 162., 1200., 800.), &screens, &mut offset),
            normal
        );
        assert_eq!(offset, Some(point(px(0.), px(12.))));
        // snapped to the left half of the second screen: Windows keeps the normal bounds from before the snap
        let snapped = r(1920., 12., 960., 1028.);
        assert_eq!(
            saved_bounds(false, normal, snapped, &screens, &mut offset),
            r(1920., 0., 960., 1028.)
        );
        assert_eq!(
            saved_bounds(true, normal, r(0., 0., 1920., 1040.), &screens, &mut offset),
            normal
        );
        // Windows moves a minimized window to (-32000, -32000), off every screen
        assert_eq!(
            saved_bounds(false, normal, r(-32000., -32000., 160., 28.), &screens, &mut offset),
            normal
        );
        // partly off a screen still counts as shown (WB-17)
        let partly = r(1700., 900., 1200., 800.);
        assert_eq!(
            saved_bounds(false, partly, r(1700., 912., 1200., 800.), &screens, &mut offset),
            partly
        );
        // snapped before the offset is known: where GPUI says
        assert_eq!(saved_bounds(false, normal, snapped, &screens, &mut None), snapped);
    }

    #[gpui::test]
    fn opens_an_empty_grace_window_in_the_theme(cx: &mut TestAppContext) {
        cx.update(|cx| {
            crate::init(cx);
            crate::theme::apply(true, None, cx);
        });
        let window = cx.add_window(|_, cx| GraceWindow::new(cx));
        cx.run_until_parked();
        window
            .update(cx, |grace, _, cx| {
                assert!(grace.announcement.is_empty());
                assert!(Theme::global(cx).dark);
                assert_eq!(
                    gpui_component::Theme::global(cx).colors.background,
                    Theme::color(Theme::global(cx).tokens.surface)
                );
            })
            .unwrap();
    }

    /// The bench's `smooth.*.paint` (P6 plan, slice 3): `frame` once per frame drawn, and only with the probe on.
    #[gpui::test]
    fn the_probe_marks_each_frame_drawn_and_asks_for_none(cx: &mut TestAppContext) {
        use crate::probe::testing::{marks, set_on, set_split};
        cx.update(crate::init);
        let window = cx.add_window(|_, cx| GraceWindow::new(cx));
        cx.run_until_parked();
        let frame = |cx: &mut TestAppContext| {
            window
                .update(cx, |_, window, cx| {
                    window.simulate_next_frame(cx);
                    cx.notify();
                })
                .unwrap();
            cx.run_until_parked();
            window
                .update(cx, |_, window, cx| window.simulate_next_frame(cx))
                .unwrap()
        };
        // the element that marks `painted`
        let split_mark = |cx: &mut TestAppContext| {
            gpui::VisualTestContext::from_window(window.into(), cx).debug_bounds("split-mark")
        };
        set_on(false);
        let asked = frame(cx);
        assert!(marks().is_empty());
        set_on(true);
        assert_eq!(frame(cx), asked, "the probe asks for no next frame");
        assert_eq!(marks(), ["frame"]);
        frame(cx);
        assert_eq!(marks(), ["frame", "frame"]);
        // nothing changed: nothing drawn, nothing marked
        window.update(cx, |_, _, _| ()).unwrap();
        cx.run_until_parked();
        assert_eq!(marks(), ["frame", "frame"]);
        assert!(split_mark(cx).is_none(), "a judged round lays out nothing for a split");
        // `bench.mjs --split`: `draw` as the frame starts, `painted` once it is built
        set_split();
        assert_eq!(frame(cx), asked, "nor does a split's");
        assert_eq!(marks(), ["draw", "painted", "frame"]);
        assert!(split_mark(cx).is_some());
        set_on(false);
    }

    fn state(x: f64, y: f64, width: f64, height: f64, maximized: bool) -> WindowState {
        WindowState {
            x,
            y,
            width,
            height,
            maximized,
        }
    }

    /// `Home.test.tsx`: the project view sits on the sheet under the toolbar, the status bar below; home has no
    /// sheet. The progress section is the sheet's first part.
    #[gpui::test]
    fn the_project_view_sits_on_the_sheet_under_the_toolbar(cx: &mut TestAppContext) {
        use grace_core::model::node::Layout;
        let (h, _) = crate::testing::open(
            cx,
            1200.,
            crate::testing::project("D:\\api", Layout::Maven, 2),
            |_, _, _| div().into_any_element(),
        );
        let grace = h.grace.clone();
        let window = cx.add_window(move |window, cx| GraceWindow::with_grace(grace, window, cx));
        let mut vcx = gpui::VisualTestContext::from_window(window.into(), cx);
        vcx.simulate_resize(size(px(1200.), px(700.)));
        vcx.run_until_parked();
        let toolbar = vcx.debug_bounds("toolbar").unwrap();
        let sheet = vcx.debug_bounds("sheet").unwrap();
        let progress = vcx.debug_bounds("progress").unwrap();
        let status = vcx.debug_bounds("status-bar").unwrap();
        assert!(toolbar.bottom() <= sheet.top());
        assert_eq!(progress.top(), sheet.top() + px(1.)); // under the sheet's top border
        assert!(sheet.bottom() <= status.top());
        assert_eq!(status.bottom(), px(700.));
        assert!(vcx.debug_bounds("home").is_none());
    }

    /// The whole window drawn on `state`, 1200 × 700.
    fn whole_window(cx: &mut TestAppContext, state: grace_core::state::AppState) -> gpui::VisualTestContext {
        window_on(cx, state).1
    }

    /// As [`whole_window`], with the harness that holds the runner's calls.
    fn window_on(
        cx: &mut TestAppContext,
        state: grace_core::state::AppState,
    ) -> (crate::testing::Harness, gpui::VisualTestContext) {
        // a data folder outside the checkout: a test that lets the clock run saves the window's bounds there
        let data_dir = std::env::temp_dir().join(format!("grace-window-{}", std::process::id()));
        let (h, _) = crate::testing::open_in(cx, data_dir, 1200., state, |_, _, _| {
            Box::new(|_, _, _| div().into_any_element())
        });
        let grace = h.grace.clone();
        let window = cx.add_window(move |window, cx| GraceWindow::with_grace(grace, window, cx));
        let vcx = gpui::VisualTestContext::from_window(window.into(), cx);
        vcx.simulate_resize(size(px(1200.), px(700.)));
        vcx.run_until_parked();
        (h, vcx)
    }

    /// PU-12, E-look-05: with reduced motion nothing in the window moves during a run. The running marks, the
    /// progress line's turning icon, the details' spinner and the console's cursor ask for no next step, and GPUI
    /// draws the stripe and the bar's springs at rest (its `AnimationExt` reads the same setting). Turned off, the same
    /// window turns its marks again at once.
    #[gpui::test]
    fn reduced_motion_stops_every_animation_during_a_run(cx: &mut TestAppContext) {
        use grace_core::model::node::{Layout, Status};
        let mut state = crate::testing::project("D:\\api", Layout::Maven, 2);
        // finding tests: the stripe, the turning icon and the console's cursor; a test running, open and selected
        state.busy = true;
        state.statuses.insert("f:a.feature".into(), Status::Running);
        state.statuses.insert("s:a.feature#0".into(), Status::Running);
        state.selected = Some("s:a.feature#0".into());
        let mut vcx = whole_window(cx, state);
        assert!(vcx.debug_bounds("progress-stripe").is_some(), "the run is on");
        // the window follows the system's setting, which is on where Windows shows no animations (CI's runners)
        vcx.update(|_, cx| crate::a11y::set_reduce_motion(false, cx));
        vcx.run_until_parked();
        assert!(vcx.update(|_, cx| crate::spin::asked(cx)) > 0, "the marks turn");

        // the window drawn again with reduced motion asks for nothing; the clock stays, so the window's place is not
        // saved
        vcx.update(|_, cx| {
            crate::spin::forget_asked(cx);
            crate::a11y::set_reduce_motion(true, cx);
        });
        vcx.run_until_parked();
        assert_eq!(vcx.update(|_, cx| crate::spin::asked(cx)), 0);

        vcx.update(|_, cx| crate::a11y::set_reduce_motion(false, cx));
        vcx.run_until_parked();
        assert!(vcx.update(|_, cx| crate::spin::asked(cx)) > 0, "the marks turn again");
    }

    /// `Home.test.tsx` "home sits on the ground, with no sheet" and "the app root is ground and ink": with no project,
    /// the window draws home alone, with no toolbar and no sheet.
    #[gpui::test]
    fn home_is_drawn_alone_with_no_toolbar_and_no_sheet(cx: &mut TestAppContext) {
        let mut state = grace_core::state::AppState::new();
        state.loaded = true;
        state.recent = Some(vec![]);
        let mut vcx = whole_window(cx, state);
        assert!(vcx.debug_bounds("home").is_some());
        assert!(vcx.debug_bounds("sheet").is_none());
        assert!(vcx.debug_bounds("toolbar").is_none());
        assert!(
            vcx.debug_bounds("status-bar").is_some(),
            "the status bar is on every view"
        );
    }

    /// `Home.test.tsx` "the project view sits on the sheet under the toolbar": the notice, the main area and the
    /// bottom panel are on the sheet; the toolbar is not.
    #[gpui::test]
    fn the_notice_the_main_area_and_the_panel_are_on_the_sheet(cx: &mut TestAppContext) {
        use grace_core::model::node::Layout;
        let mut state = crate::testing::project("D:\\api", Layout::Maven, 2);
        state.notice = Some(grace_core::state::NoticeView {
            text: "Nothing to run".into(),
            success: false,
            build: false,
        });
        let mut vcx = whole_window(cx, state);
        let sheet = vcx.debug_bounds("sheet").unwrap();
        for part in ["notice", "main", "bottom-panel"] {
            let b = vcx.debug_bounds(part).unwrap_or_else(|| panic!("{part}"));
            assert!(
                sheet.contains(&b.origin) && b.bottom() <= sheet.bottom(),
                "{part} {b:?} on the sheet {sheet:?}"
            );
        }
        assert!(vcx.debug_bounds("toolbar").unwrap().bottom() <= sheet.top());
    }

    /// `Tree.test.tsx` "offers Build in a notice that asks for it, disabled while busy" (BN-01, BN-09): the button
    /// follows the text, builds on a click, does nothing while Grace is busy and goes with its notice.
    #[gpui::test]
    fn offers_build_in_a_notice_that_asks_for_it_off_while_busy(cx: &mut TestAppContext) {
        use grace_core::model::node::Layout;
        let mut state = crate::testing::project("D:\\api", Layout::Maven, 2);
        state.notice = Some(grace_core::state::NoticeView {
            text: "Not built.".into(),
            success: false,
            build: true,
        });
        let (h, mut vcx) = window_on(cx, state);
        let (notice, button) = (
            vcx.debug_bounds("notice").unwrap(),
            vcx.debug_bounds("build-button").expect("the Build button"),
        );
        assert!(notice.contains(&button.origin), "{notice:?} {button:?}");
        assert!(
            button.right() < notice.center().x,
            "after the short text: {button:?} in {notice:?}"
        );
        let click = |vcx: &mut gpui::VisualTestContext| {
            vcx.simulate_click(button.center(), gpui::Modifiers::none());
            vcx.run_until_parked();
        };
        let builds = || h.backend.calls().iter().filter(|c| *c == "build").count();
        click(&mut vcx);
        assert_eq!(builds(), 1);

        // a discovery, a listing or a build, then a run
        for (busy, run) in [(true, false), (false, true)] {
            h.grace.update(&mut vcx, |g, cx| {
                g.state_mut().busy = busy;
                g.state_mut().run.active = run;
                cx.notify();
            });
            vcx.run_until_parked();
            click(&mut vcx);
            assert_eq!(builds(), 1, "busy {busy}, run {run}");
        }

        h.grace.update(&mut vcx, |g, cx| {
            g.state_mut()
                .reduce(&grace_core::model::events::AppEvent::notice("Other"));
            cx.notify();
        });
        vcx.run_until_parked();
        assert!(vcx.debug_bounds("notice").is_some());
        assert!(vcx.debug_bounds("build-button").is_none());
    }

    /// `ConfigBanner.test.tsx` "sits under the notice" (#229 R6.1): the banner is on the sheet, under the notice.
    #[gpui::test]
    fn the_config_banner_sits_on_the_sheet_under_the_notice(cx: &mut TestAppContext) {
        use grace_core::model::node::{Layout, Status};
        let mut state = crate::testing::project("D:\\api", Layout::Maven, 2);
        state.notice = Some(grace_core::state::NoticeView {
            text: "Something to say".into(),
            success: false,
            build: false,
        });
        let key = "s:a.feature#1";
        let key = state
            .tree
            .as_ref()
            .and_then(|t| grace_core::rows::leaves(t).first().map(|l| l.key.clone()))
            .unwrap_or_else(|| key.into());
        state.statuses.insert(key.clone(), Status::Failed);
        state.results.insert(
            key.clone(),
            grace_core::state::TestResult {
                duration_millis: None,
                error: Some("Config evaluation failed: karate-config.js - boom".into()),
                reason_at: Some(0),
            },
        );
        state.run.failed_keys.push(key);
        let mut vcx = whole_window(cx, state);
        let (notice, banner, sheet) = (
            vcx.debug_bounds("notice").unwrap(),
            vcx.debug_bounds("config-failure").expect("the banner"),
            vcx.debug_bounds("sheet").unwrap(),
        );
        assert!(notice.bottom() <= banner.top(), "{notice:?} then {banner:?}");
        assert!(sheet.contains(&banner.origin) && banner.bottom() <= sheet.bottom());
    }

    /// #320: the tree, the details and the console are cached views, laid out from their own root, as a window with
    /// no screen reader draws them (`cached`): each fills its room, and the tree draws its rows.
    #[gpui::test]
    fn the_cached_panes_fill_their_room(cx: &mut TestAppContext) {
        use grace_core::model::node::Layout;
        let mut vcx = whole_window(cx, crate::testing::project("D:\\api", Layout::Maven, 2));
        let main = vcx.debug_bounds("main").unwrap();
        for pane in ["tree", "details"] {
            let b = vcx.debug_bounds(pane).unwrap_or_else(|| panic!("{pane}"));
            assert_eq!(
                b.size.height, main.size.height,
                "{pane} {b:?} fills the main area {main:?}"
            );
        }
        assert!(
            vcx.debug_bounds("tree-row:f:a.feature").is_some(),
            "the tree draws its rows"
        );
        let panel = vcx.debug_bounds("bottom-panel").unwrap();
        let console = vcx.debug_bounds("console").unwrap();
        assert!(
            console.bottom() >= panel.bottom() - px(1.) && console.size.height > px(48.),
            "the console {console:?} fills the panel {panel:?}"
        );
    }

    /// #320: the filter bar is a cached view, one line high, and drawn again when the filter changes; without tags
    /// it takes no room.
    #[gpui::test]
    fn the_cached_filter_bar_is_one_line_high_and_follows_the_filter(cx: &mut TestAppContext) {
        use grace_core::model::node::Layout;
        let (h, _) = crate::testing::open(
            cx,
            1200.,
            crate::testing::project("D:\\api", Layout::Maven, 2),
            |_, _, _| div().into_any_element(),
        );
        let grace = h.grace.clone();
        let window = cx.add_window(move |window, cx| GraceWindow::with_grace(grace, window, cx));
        let mut vcx = gpui::VisualTestContext::from_window(window.into(), cx);
        vcx.simulate_resize(size(px(1200.), px(700.)));
        vcx.run_until_parked();
        let bar = vcx.debug_bounds("filter-bar").unwrap();
        assert_eq!(bar.size.height, px(crate::filter_bar::BAR_HEIGHT));
        assert!(vcx.debug_bounds("tag-chip-smoke").is_some());
        assert!(vcx.debug_bounds("tag-clear").is_none());
        h.grace.update(&mut vcx, |g, cx| {
            g.state_mut().filter.include = vec!["smoke".into()];
            cx.notify();
        });
        vcx.run_until_parked();
        assert!(vcx.debug_bounds("tag-clear").is_some(), "the bar drew the new filter");
        h.grace.update(&mut vcx, |g, cx| {
            let state = g.state_mut();
            state.filter.include.clear();
            state.tree = Some(crate::testing::tree(0));
            state.trees += 1;
            cx.notify();
        });
        vcx.run_until_parked();
        assert!(vcx.debug_bounds("filter-bar").is_none());
        let progress = vcx.debug_bounds("progress-bar").unwrap();
        let main = vcx.debug_bounds("main").unwrap();
        assert!(
            main.top() - progress.bottom() < px(40.),
            "no room kept for a bar without tags: {progress:?} {main:?}"
        );
    }

    /// `Toolbar.test.tsx` "keeps its items in order" and "the Env and Threads boxes are the controls' height": Home,
    /// the project, Env, Threads, Properties…, Refresh, Open…, Report, Re-run failed, Cancel, Run all, left to right.
    #[gpui::test]
    fn the_toolbar_keeps_its_items_in_order_and_its_boxes_at_the_controls_height(cx: &mut TestAppContext) {
        use grace_core::model::node::Layout;
        let mut vcx = whole_window(cx, crate::testing::project("D:\\api", Layout::Maven, 2));
        let order = [
            "home-button",
            "project",
            "env-input",
            "threads-input",
            "properties-button",
            "refresh-button",
            "open-button",
            "report-button",
            "rerun-failed-button",
            "cancel-button",
            "run-all-button",
        ];
        let xs: Vec<_> = order
            .iter()
            .map(|id| vcx.debug_bounds(id).unwrap_or_else(|| panic!("{id}")).left())
            .collect();
        for (pair, x) in order.windows(2).zip(xs.windows(2)) {
            assert!(x[0] < x[1], "{} before {}: {:?}", pair[0], pair[1], x);
        }
        for id in ["env-input", "threads-input"] {
            let h = vcx.debug_bounds(id).unwrap().size.height;
            assert_eq!(h, px(crate::theme::METRICS.control_height), "{id}");
        }
    }

    /// The whole window on a project whose folder sits deep, more than 150 characters in (`open.spec.ts`).
    fn long_path_window(cx: &mut TestAppContext, width: f32) -> gpui::VisualTestContext {
        use grace_core::model::node::Layout;
        let path = "C:\\Users\\someone\\OneDrive - Acme Corporation\\Documents\\source\\repos\\platform\\services\\\
                    payments-gateway\\integration-tests\\payments-gateway-contract-tests";
        assert!(path.len() > 150);
        let (h, _) = crate::testing::open(
            cx,
            width,
            crate::testing::project(path, Layout::Standalone, 3),
            |_, _, _| div().into_any_element(),
        );
        let grace = h.grace.clone();
        let window = cx.add_window(move |window, cx| GraceWindow::with_grace(grace, window, cx));
        let vcx = gpui::VisualTestContext::from_window(window.into(), cx);
        vcx.simulate_resize(size(px(width), px(700.)));
        vcx.run_until_parked();
        vcx
    }

    /// TB-04: at the default 1200 px the chip stays on the name's line, so neither is cut (the chip goes to the
    /// hidden second line before the name is cut, R1.2), and both end before the Env box.
    #[gpui::test]
    fn the_name_shows_whole_at_the_default_size(cx: &mut TestAppContext) {
        let mut vcx = long_path_window(cx, FIRST_SIZE.0);
        let project = vcx.debug_bounds("project").unwrap();
        let name = vcx.debug_bounds("project-name").unwrap();
        let chip = vcx.debug_bounds("project-layout").unwrap();
        let env = vcx.debug_bounds("env-input").unwrap();
        assert!(
            chip.top() < project.bottom(),
            "the chip on the name's line: {chip:?} {project:?}"
        );
        assert!(name.right() <= chip.left());
        assert!(chip.right() <= env.left());
    }

    /// TB-05: at the 760 px minimum every toolbar button is inside the window, the name's end shows before the Env
    /// box, the chip is whole or out of sight, and the status bar's path ends before its button.
    #[gpui::test]
    fn a_long_path_at_the_minimum_width(cx: &mut TestAppContext) {
        let mut vcx = long_path_window(cx, MIN_SIZE.0);
        for id in [
            "home-button",
            "refresh-button",
            "open-button",
            "report-button",
            "rerun-failed-button",
            "cancel-button",
            "run-all-button",
        ] {
            let b = vcx.debug_bounds(id).unwrap_or_else(|| panic!("{id}"));
            assert!(b.left() >= px(0.) && b.right() <= px(MIN_SIZE.0), "{id} at {b:?}");
        }
        let project = vcx.debug_bounds("project").unwrap();
        let name = vcx.debug_bounds("project-name").unwrap();
        let env = vcx.debug_bounds("env-input").unwrap();
        assert!(name.size.width > px(40.), "the name's last 12 characters: {name:?}");
        assert!(name.right() <= env.left());
        let chip = vcx.debug_bounds("project-layout").unwrap();
        assert!(
            chip.top() >= project.bottom() || chip.right() <= env.left(),
            "the chip whole or out of sight: {chip:?}"
        );
        let path = vcx.debug_bounds("project-path").unwrap();
        let settings = vcx.debug_bounds("settings-button").unwrap();
        assert!(
            path.left() >= px(0.) && path.right() <= settings.left(),
            "{path:?} {settings:?}"
        );
    }

    #[gpui::test]
    fn a_broken_or_missing_state_opens_as_on_a_first_start(cx: &mut TestAppContext) {
        cx.update(|cx| {
            let first = bounds(None, cx);
            assert!(matches!(first, WindowBounds::Windowed(_)));
            assert_eq!(first.get_bounds().size, size(px(FIRST_SIZE.0), px(FIRST_SIZE.1)));
        });
    }

    #[gpui::test]
    fn the_window_comes_back_where_it_was_and_maximized_when_it_was(cx: &mut TestAppContext) {
        cx.update(|cx| {
            let area = cx.displays()[0].visible_bounds();
            let x = f64::from(f32::from(area.origin.x)) + 50.;
            let y = f64::from(f32::from(area.origin.y)) + 40.;
            let normal = bounds(Some(state(x, y, 900., 600., false)), cx);
            assert!(matches!(normal, WindowBounds::Windowed(_)));
            assert_eq!(
                normal.get_bounds(),
                Bounds::new(point(px(x as f32), px(y as f32)), size(px(900.), px(600.)))
            );
            let max = bounds(Some(state(x, y, 900., 600., true)), cx);
            assert!(matches!(max, WindowBounds::Maximized(_)));
            assert_eq!(max.get_bounds().size, size(px(900.), px(600.)));
        });
    }

    #[gpui::test]
    fn the_window_opens_on_the_screen_that_holds_its_saved_bounds(cx: &mut TestAppContext) {
        cx.update(|cx| {
            let screen = &cx.displays()[0];
            let area = screen.visible_bounds();
            let (x, y) = (
                f64::from(f32::from(area.origin.x)) + 50.,
                f64::from(f32::from(area.origin.y)) + 40.,
            );
            let opts = options(Some(state(x, y, 900., 600., false)), cx);
            assert_eq!(
                opts.display_id,
                Some(screen.id()),
                "the saved screen is named, not left to the platform"
            );
            assert_eq!(
                options(None, cx).display_id,
                Some(screen.id()),
                "a first start on the main screen"
            );
        });
    }

    #[gpui::test]
    fn a_short_saved_window_is_held_at_the_minimum_height(cx: &mut TestAppContext) {
        cx.update(|cx| {
            let area = cx.displays()[0].visible_bounds();
            let (x, y) = (f64::from(f32::from(area.origin.x)), f64::from(f32::from(area.origin.y)));
            let b = bounds(Some(state(x, y, 900., 200., false)), cx).get_bounds();
            assert_eq!(b.size.height, px(MIN_SIZE.1));
        });
    }

    #[gpui::test]
    fn a_window_on_a_screen_that_is_gone_opens_on_the_main_screen(cx: &mut TestAppContext) {
        cx.update(|cx| {
            let gone = bounds(Some(state(-50_000., -50_000., 900., 600., false)), cx);
            assert!(matches!(gone, WindowBounds::Windowed(_)));
            assert_eq!(gone.get_bounds().size, size(px(FIRST_SIZE.0), px(FIRST_SIZE.1)));
            let gone_max = bounds(Some(state(-50_000., -50_000., 900., 600., true)), cx);
            assert!(matches!(gone_max, WindowBounds::Maximized(_)));
        });
    }

    /// A project whose debug run waits, with a feature the tree's menu can open.
    fn paused_state() -> grace_core::state::AppState {
        use grace_core::model::node::Layout;
        let mut state = crate::testing::project(r"D:\api", Layout::Maven, 2);
        if let Some(tree) = &mut state.tree {
            tree.children[0].file = "a.feature".into();
        }
        state.run.active = true;
        state.run.debug = true;
        state.paused = Some(crate::testing::paused("s:a.feature#0"));
        state
    }

    fn commands(h: &crate::testing::Harness) -> Vec<String> {
        h.backend
            .calls()
            .into_iter()
            .filter(|c| c.starts_with("debug_command "))
            .collect()
    }

    fn press(vcx: &mut gpui::VisualTestContext, keys: &str) {
        vcx.simulate_keystrokes(keys);
        vcx.run_until_parked();
    }

    const THREE: [&str; 3] = ["debug_command Continue", "debug_command Over", "debug_command Into"];

    /// `Toolbar.test.tsx` 32's keys (step debugger R6.3): while paused F5, F10 and F11 work anywhere in the window,
    /// the Console's search box and the Settings page included; once the run goes on they do nothing.
    #[gpui::test]
    fn f5_f10_and_f11_command_a_paused_run_from_anywhere_in_the_window(cx: &mut TestAppContext) {
        let (h, mut vcx) = window_on(cx, paused_state());
        press(&mut vcx, "f5 f10 f11");
        assert_eq!(commands(&h), THREE, "with nothing focused");
        // Ctrl+F is an action of the window's: the focus rests on its root, as after a click on nothing
        vcx.update(|window, cx| {
            let me = window.root::<GraceWindow>().flatten().expect("Grace's window");
            let focus = me.read(cx).focus.clone();
            window.focus(&focus, cx);
        });
        vcx.run_until_parked();
        press(&mut vcx, "ctrl-f");
        assert!(vcx.debug_bounds("find-bar").is_some(), "the search box has the focus");
        press(&mut vcx, "f5 f10 f11");
        assert_eq!(commands(&h)[3..], THREE, "from a text box");
        h.grace.update(&mut vcx, |g, cx| {
            g.state_mut().reduce(&grace_core::model::events::AppEvent::DebugResumed);
            cx.notify();
        });
        vcx.run_until_parked();
        press(&mut vcx, "f5 f10 f11");
        assert_eq!(commands(&h).len(), 6, "nothing while the run goes on");
    }

    #[gpui::test]
    fn the_debug_keys_work_on_the_settings_page_too(cx: &mut TestAppContext) {
        let (h, mut vcx) = window_on(cx, paused_state());
        let window = vcx.update(|window, _| window.window_handle());
        let window = window.downcast::<GraceWindow>().expect("Grace's window");
        window.update(&mut vcx, |w, _, cx| w.open_settings(cx)).unwrap();
        vcx.run_until_parked();
        assert!(vcx.debug_bounds("toolbar").is_none(), "the page covers the view");
        press(&mut vcx, "f10");
        assert_eq!(commands(&h), ["debug_command Over"]);
    }

    /// The keys are the plain ones: Shift+F10 stays the tree's row menu, and no other modifier steps the run.
    #[gpui::test]
    fn a_modified_debug_key_steps_nothing_and_shift_f10_opens_the_rows_menu(cx: &mut TestAppContext) {
        let (h, mut vcx) = window_on(cx, paused_state());
        let tree = vcx.update(|window, cx| {
            let me = window.root::<GraceWindow>().flatten().expect("Grace's window");
            me.read(cx).tree.clone().expect("the tree")
        });
        vcx.update(|window, cx| {
            let focus = tree.read(cx).focus.clone();
            window.focus(&focus, cx);
        });
        vcx.run_until_parked();
        press(&mut vcx, "shift-f10");
        assert!(vcx.debug_bounds("row-menu").is_some(), "the row's menu");
        press(&mut vcx, "escape ctrl-f5 alt-f11 shift-f5");
        assert!(commands(&h).is_empty(), "{:?}", commands(&h));
    }

    #[gpui::test]
    fn the_debug_keys_do_nothing_with_no_pause(cx: &mut TestAppContext) {
        let mut state = paused_state();
        state.paused = None;
        let (h, mut vcx) = window_on(cx, state);
        press(&mut vcx, "f5 f10 f11");
        assert!(commands(&h).is_empty());
    }

    /// SD-19 (step debugger R7.2, ADR 0030): once a debug run waits, the whole window asks for no next step and draws
    /// nothing again by itself: the running marks of the rows above the paused test, the pane's spinner and the
    /// Console's cursor stand still. The next command turns them again.
    #[gpui::test]
    fn a_paused_debug_run_leaves_the_window_idle(cx: &mut TestAppContext) {
        use grace_core::model::events::AppEvent;
        use grace_core::model::node::Status;
        let mut state = paused_state();
        state.paused = None;
        state.statuses.insert("f:a.feature".into(), Status::Running);
        state.statuses.insert("s:a.feature#0".into(), Status::Running);
        state.statuses.insert("s:a.feature#1".into(), Status::Running);
        state.selected = Some("s:a.feature#0".into());
        let (h, mut vcx) = window_on(cx, state);
        vcx.update(|_, cx| crate::a11y::set_reduce_motion(false, cx));
        vcx.run_until_parked();
        assert!(vcx.debug_bounds("steps-spinner").is_some(), "the pane's spinner shows");
        assert!(
            vcx.debug_bounds("console-banner").is_some(),
            "the cursor's banner shows"
        );
        assert!(vcx.update(|_, cx| crate::spin::asked(cx)) > 0, "the marks turn");
        let send = |vcx: &mut gpui::VisualTestContext, e: AppEvent| {
            h.grace.update(vcx, |g, cx| {
                g.state_mut().reduce(&e);
                cx.notify();
            });
            vcx.run_until_parked();
        };
        let mut pause = crate::testing::paused("s:a.feature#0");
        pause.file = "a.feature".into();
        send(&mut vcx, AppEvent::DebugPaused { paused: pause });
        // the Console, whose cursor blinks, back in front of the Variables tab the first pause shows
        h.grace
            .update(&mut vcx, |g, cx| g.show_panel(grace_core::state::Panel::Console, cx));
        // a step asked for before the pause may still come
        vcx.executor().advance_clock(std::time::Duration::from_secs(1));
        vcx.run_until_parked();
        let drawn = Rc::new(Cell::new(0));
        let window = vcx.update(|window, _| window.window_handle().downcast::<GraceWindow>());
        let window = window.expect("Grace's window");
        fn watch<V: 'static>(view: &gpui::Entity<V>, drawn: &Rc<Cell<u32>>, cx: &mut gpui::App) -> gpui::Subscription {
            let drawn = drawn.clone();
            cx.observe(view, move |_, _| drawn.set(drawn.get() + 1))
        }
        let watched = window
            .update(&mut vcx, |w, _, cx| {
                let console = w.panel.clone().unwrap().read(cx).console.clone();
                [
                    watch(w.tree.as_ref().unwrap(), &drawn, cx),
                    watch(w.details.as_ref().unwrap(), &drawn, cx),
                    watch(w.progress.as_ref().unwrap(), &drawn, cx),
                    watch(&console, &drawn, cx),
                ]
            })
            .unwrap();
        vcx.update(|_, cx| crate::spin::forget_asked(cx));
        for _ in 0..20 {
            vcx.executor().advance_clock(std::time::Duration::from_millis(250));
            vcx.run_until_parked();
        }
        assert_eq!(vcx.update(|_, cx| crate::spin::asked(cx)), 0, "no next step");
        assert_eq!(drawn.get(), 0, "no view told to draw again");
        drop(watched);
        send(&mut vcx, AppEvent::DebugResumed);
        assert!(vcx.update(|_, cx| crate::spin::asked(cx)) > 0, "the marks turn again");
    }

    /// R8 (AU-09): the updater's hand-over asks Grace to quit, from its own thread, and the window answers on the UI
    /// thread with its close path: the bounds saved, the runner disposed, then the app quits. Nothing asks "a run is
    /// going, quit?". Quitting the process itself (Java gone, the install folder free) is the by-hand check.
    #[gpui::test]
    fn a_quit_request_takes_the_window_close_path(cx: &mut TestAppContext) {
        let dir = tempfile::TempDir::new().unwrap();
        let (h, mut vcx) = crate::testing::open_in(
            cx,
            dir.path().to_path_buf(),
            1200.,
            grace_core::state::AppState::new(),
            |_, _, _| Box::new(|_, _, _| gpui::div().into_any_element()),
        );
        let (quit, requests) = async_channel::unbounded::<()>();
        let (grace, path) = (h.grace.clone(), dir.path().to_path_buf());
        vcx.update(|window, cx| watch_quit(requests, path, Rc::default(), grace, window, cx));
        vcx.run_until_parked();
        assert_eq!(h.backend.calls(), Vec::<String>::new(), "nothing before the request");
        // as `Deps::quit` sends; the answer runs on the UI thread, where the receiver's task is
        quit.try_send(()).unwrap();
        vcx.run_until_parked();
        assert_eq!(h.backend.calls(), ["dispose"]);
        assert!(dir.path().join("settings.json").exists(), "the bounds are saved");
    }
}
