//! `StatusBar.tsx`: the 24 px bar along the bottom of every view, on the ground in muted 12 px text (spec R21). It
//! starts with the project's path while its view shows (toolbar spec R2), cut so its last folder stays in sight, and
//! ends with, left to right, the update marker and Update while a newer version is out, the running version and
//! Settings (app updates R3).
use std::rc::Rc;

use gpui::accesskit::Role;
use gpui::{
    App, ClickEvent, Entity, FontWeight, InteractiveElement as _, IntoElement, ParentElement, SharedString,
    StatefulInteractiveElement as _, Styled, Window, div, prelude::FluentBuilder as _, px,
};
use grace_core::model::updates::UpdateView;
use grace_core::state::AppState;

use crate::app::Grace;
use crate::assets::Icon;
use crate::elements::{ButtonKind, ButtonSize, Off as _, bar_item, icon_text_button};
use crate::http::Tint;
use crate::theme::{METRICS, MONO, Theme};
use crate::tooltip::{cut_middle, tooltip};

pub const HEIGHT: f32 = 24.;
pub const SETTINGS: &str = "Settings";
pub const UPDATE: &str = "Update";

/// What the marker, the version and Settings do when clicked: open the Settings page.
pub type Opener = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// The running version's text (`Grace {running}`).
pub fn version_text(view: &UpdateView) -> String {
    format!("Grace {}", view.running)
}

/// The marker's text: the latest version out.
pub fn marker_text(latest: impl std::fmt::Display) -> String {
    format!("{latest} available")
}

/// The marker's accessible name (R3.4): the running version too, as its text alone would not say what is out of date.
pub fn marker_name(view: &UpdateView, latest: impl std::fmt::Display) -> String {
    format!("Grace {}, {}", view.running, marker_text(latest))
}

/// A path in two parts: the folders before the project's, which give way when it is cut, and the project's folder
/// with the separator after it if it has one, which stays (`splitPath`).
pub fn split_path(path: &str) -> (&str, &str) {
    let trimmed = path.strip_suffix(['\\', '/']).unwrap_or(path);
    let at = trimmed.rfind(['\\', '/']).map_or(0, |i| i + 1);
    path.split_at(at)
}

/// The path the bar shows: the open project's, or the folder opening; none on the home screen.
pub fn shown_path(state: &AppState) -> Option<&str> {
    state
        .project
        .as_ref()
        .map(|p| p.root.as_str())
        .or(state.opening.as_deref())
}

/// The bar; `settings` opens the Settings page, and Update installs the latest version through `grace`.
pub fn render(grace: &Entity<Grace>, state: &AppState, settings: Opener, cx: &App) -> impl IntoElement {
    let t = Theme::global(cx).tokens;
    let open = |settings: &Opener| {
        let settings = Rc::clone(settings);
        move |e: &ClickEvent, window: &mut Window, cx: &mut App| settings(e, window, cx)
    };
    let updates = state.updates.as_ref().map(|view| {
        let latest = view.latest_available();
        let blocked = state.update_blocked();
        let marker = latest.map(|v| {
            let (fill, ink) = Tint::Running.colours(t);
            let badge = div()
                .debug_selector(|| "update-marker-badge".into())
                .flex()
                .items_center()
                .gap_1()
                .h(px(20.))
                .px_2()
                .rounded_full()
                .bg(Theme::color(fill))
                .text_color(Theme::color(ink))
                .text_size(px(METRICS.text_2xs.size))
                .font_weight(FontWeight::MEDIUM)
                .child(crate::elements::icon(Icon::CircleArrowUp, 12., Theme::color(ink)))
                .child(marker_text(v));
            let on_click = grace.clone();
            let install = tooltip("tip-update-link", blocked.map(SharedString::from)).focusable(move |f| {
                icon_text_button(
                    "update-link",
                    Icon::Download,
                    UPDATE,
                    ButtonKind::Ghost,
                    ButtonSize::Bar,
                )
                .text_color(Theme::color(t.ink))
                .font_weight(FontWeight::MEDIUM)
                .track_focus(f)
                .off(blocked.is_some())
                .on_click(move |_, _, cx| on_click.update(cx, |g, cx| g.install_update(v, false, cx)))
            });
            [
                div()
                    .debug_selector(|| "update-marker".into())
                    .child(
                        bar_item("update-marker", marker_name(view, v))
                            .child(badge)
                            .on_click(open(&settings)),
                    )
                    .into_any_element(),
                div()
                    .debug_selector(|| "update-link".into())
                    .child(install)
                    .into_any_element(),
            ]
        });
        let version = div().debug_selector(|| "status-version".into()).child(
            bar_item("status-version", version_text(view))
                .text_color(Theme::color(t.muted))
                .child(version_text(view))
                .on_click(open(&settings)),
        );
        (marker, version)
    });
    div()
        .id("status-bar")
        .debug_selector(|| "status-bar".into())
        // `<footer>`: the page's content-info landmark
        .role(Role::ContentInfo)
        .flex()
        .flex_none()
        .items_center()
        .justify_end()
        .gap_1()
        .h(px(HEIGHT))
        .px_2()
        .bg(Theme::color(t.ground))
        .text_size(px(METRICS.text_xs.size))
        .text_color(Theme::color(t.muted))
        .when_some(shown_path(state), |d, path| {
            let (head, tail) = split_path(path);
            d.child(
                div()
                    .debug_selector(|| "project-path".into())
                    .flex()
                    .flex_1()
                    .min_w_0()
                    .px(px(6.))
                    .font_family(MONO)
                    .child(cut_middle("project-path", head.to_string(), tail.to_string())),
            )
        })
        .when_some(updates, |d, (marker, version)| {
            d.children(marker.into_iter().flatten()).child(version)
        })
        .child(
            div().debug_selector(|| "settings-button".into()).child(
                icon_text_button(
                    "settings-button",
                    Icon::Settings,
                    SETTINGS,
                    ButtonKind::Ghost,
                    // R10.3: no target under 24 px, the bar's own height
                    ButtonSize::Bar,
                )
                .text_color(Theme::color(t.muted))
                .on_click(open(&settings)),
            ),
        )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{open, project};
    use gpui::{Modifiers, TestAppContext, VisualTestContext};
    use grace_core::model::node::Layout;
    use std::time::Duration;

    fn bar(cx: &mut TestAppContext, width: f32, state: AppState) -> (crate::testing::Harness, VisualTestContext) {
        open(cx, width, state, |grace, _, cx| {
            let state = grace.read(cx).state.clone();
            render(grace, &state, Rc::new(|_, _, _| {}), cx).into_any_element()
        })
    }

    /// TB-06: the path while a project is open or opening, none on the home screen; a 24 px bar.
    #[gpui::test]
    fn shows_the_path_while_a_project_is_open_and_none_on_the_home_screen(cx: &mut TestAppContext) {
        let (h, mut cx) = bar(cx, 1200., project("D:\\work\\api", Layout::Maven, 1));
        assert_eq!(cx.debug_bounds("status-bar").unwrap().size.height, px(HEIGHT));
        assert!(cx.debug_bounds("project-path").is_some());
        // `StatusBar.test.tsx` "Settings is a 24 px target" (R10.3)
        assert_eq!(cx.debug_bounds("settings-button").unwrap().size.height, px(24.));
        // the open project stays shown while another opens
        h.update(&mut cx, |s| s.opening = Some("E:\\next".into()));
        assert_eq!(
            shown_path(&h.grace.read_with(&cx, |g, _| g.state.clone())),
            Some("D:\\work\\api")
        );
        h.update(&mut cx, |s| {
            s.project = None;
            s.opening = Some("E:\\next".into());
        });
        assert_eq!(
            shown_path(&h.grace.read_with(&cx, |g, _| g.state.clone())),
            Some("E:\\next")
        );
        h.update(&mut cx, |s| s.opening = None);
        assert!(cx.debug_bounds("project-path").is_none());
    }

    /// TB-07: a cut path says itself whole in a tooltip; one that fits says nothing.
    #[gpui::test]
    fn explains_a_cut_path_in_a_tooltip_and_says_nothing_while_it_fits(cx: &mut TestAppContext) {
        let long = format!("D:\\{}\\api", "deep\\".repeat(60));
        let (h, mut cx) = bar(cx, 760., project(&long, Layout::Maven, 1));
        let hover = |cx: &mut VisualTestContext| {
            let b = cx.debug_bounds("project-path").unwrap();
            cx.simulate_mouse_move(b.center(), None, Modifiers::none());
            cx.executor()
                .advance_clock(crate::tooltip::DELAY + Duration::from_millis(1));
            cx.run_until_parked();
            let tip = h.tip(cx);
            cx.simulate_mouse_move(gpui::point(px(1.), px(600.)), None, Modifiers::none());
            cx.run_until_parked();
            tip
        };
        assert_eq!(hover(&mut cx).as_deref(), Some(long.as_str()));
        h.set(&mut cx, project("D:\\api", Layout::Maven, 1));
        assert_eq!(hover(&mut cx), None);
    }

    #[test]
    fn splits_a_path_at_the_project_folder() {
        assert_eq!(split_path("D:\\work\\api"), ("D:\\work\\", "api"));
        assert_eq!(split_path("/home/me/api"), ("/home/me/", "api"));
        assert_eq!(split_path("/home/me/api/"), ("/home/me/", "api/"));
        assert_eq!(split_path("D:\\work\\api\\"), ("D:\\work\\", "api\\"));
        assert_eq!(split_path("api"), ("", "api"));
    }

    /// `StatusBar.test.tsx`'s tests of phase P5: the update marker, Update and the running version (app updates R3).
    mod updates {
        use super::*;
        use crate::testing::update_view;
        use gpui::{Bounds, Pixels, SharedString};
        use std::cell::Cell;

        /// A bar on the state of `view`, counting the clicks that open Settings.
        fn with(
            cx: &mut TestAppContext,
            view: Option<UpdateView>,
            more: impl FnOnce(&mut AppState),
        ) -> (crate::testing::Harness, VisualTestContext, Rc<Cell<u32>>) {
            let opened = Rc::new(Cell::new(0));
            let count = Rc::clone(&opened);
            let mut state = project("D:\\work\\api", Layout::Maven, 1);
            state.updates = view;
            more(&mut state);
            let (h, cx) = open(cx, 1200., state, move |grace, _, cx| {
                let state = grace.read(cx).state.clone();
                let count = Rc::clone(&count);
                render(grace, &state, Rc::new(move |_, _, _| count.set(count.get() + 1)), cx).into_any_element()
            });
            (h, cx, opened)
        }

        fn rc5(listed: &[&str]) -> Option<UpdateView> {
            Some(update_view("1.0.0-rc.5", listed))
        }

        fn at(cx: &mut VisualTestContext, id: &'static str) -> Bounds<Pixels> {
            cx.debug_bounds(id).unwrap_or_else(|| panic!("{id} is drawn"))
        }

        fn click(cx: &mut VisualTestContext, id: &'static str) {
            let b = at(cx, id);
            cx.simulate_click(b.center(), Modifiers::none());
            cx.run_until_parked();
        }

        fn hover(h: &crate::testing::Harness, cx: &mut VisualTestContext, id: &'static str) -> Option<SharedString> {
            let b = at(cx, id);
            cx.simulate_mouse_move(b.center(), None, Modifiers::none());
            cx.executor()
                .advance_clock(crate::tooltip::DELAY + Duration::from_millis(1));
            cx.run_until_parked();
            let tip = h.tip(cx);
            cx.simulate_mouse_move(gpui::point(px(1.), px(600.)), None, Modifiers::none());
            cx.run_until_parked();
            tip
        }

        fn calls(h: &crate::testing::Harness) -> Vec<String> {
            h.backend.calls()
        }

        /// 1: "shows the running version and Settings"
        #[gpui::test]
        fn shows_the_running_version_and_settings(cx: &mut TestAppContext) {
            let mut view = update_view("1.0.0-rc.5", &[]);
            view.releases = None;
            let (_h, mut cx, _) = with(cx, Some(view.clone()), |_| {});
            assert_eq!(version_text(&view), "Grace 1.0.0-rc.5");
            at(&mut cx, "status-version");
            at(&mut cx, "settings-button");
            assert_eq!(SETTINGS, "Settings");
            assert!(cx.debug_bounds("update-marker").is_none());
        }

        /// 2: "shows the marker and Update while out of date on the channel"
        #[gpui::test]
        fn shows_the_marker_and_update_while_out_of_date_on_the_channel(cx: &mut TestAppContext) {
            let (_h, mut cx, _) = with(cx, rc5(&["1.0.0-rc.6", "1.0.0-rc.5", "1.0.0-rc.4"]), |_| {});
            at(&mut cx, "update-marker");
            at(&mut cx, "update-link");
            assert_eq!(
                marker_text("1.0.0-rc.6".parse::<grace_core::model::version::Version>().unwrap()),
                "1.0.0-rc.6 available"
            );
            assert_eq!(UPDATE, "Update");
        }

        /// 3: "keeps the marker for a skipped version"
        #[gpui::test]
        fn keeps_the_marker_for_a_skipped_version(cx: &mut TestAppContext) {
            let mut view = update_view("1.0.0-rc.5", &["1.0.0-rc.6", "1.0.0-rc.5"]);
            view.settings.skipped = Some("1.0.0-rc.6".parse().unwrap());
            let (_h, mut cx, _) = with(cx, Some(view), |_| {});
            at(&mut cx, "update-marker");
        }

        /// 4: "shows no marker when the channel has nothing newer"
        #[gpui::test]
        fn shows_no_marker_when_the_channel_has_nothing_newer(cx: &mut TestAppContext) {
            let mut stable = update_view("1.0.0-rc.5", &["1.0.0-rc.6", "1.0.0-rc.5"]);
            stable.settings.channel = Some(grace_core::model::updates::Channel::Stable);
            let (h, mut cx, _) = with(cx, Some(stable), |_| {});
            assert!(cx.debug_bounds("update-marker").is_none() && cx.debug_bounds("update-link").is_none());
            h.update(&mut cx, |s| s.updates = rc5(&["1.0.0-rc.5", "1.0.0-rc.4"]));
            assert!(cx.debug_bounds("update-marker").is_none() && cx.debug_bounds("update-link").is_none());
        }

        /// 5: "names the marker with the running and the latest version" (R3.4)
        #[gpui::test]
        fn names_the_marker_with_the_running_and_the_latest_version(cx: &mut TestAppContext) {
            let view = update_view("1.0.0-rc.5", &["1.0.0-rc.6", "1.0.0-rc.5"]);
            assert_eq!(
                marker_name(&view, view.latest_available().unwrap()),
                "Grace 1.0.0-rc.5, 1.0.0-rc.6 available"
            );
            let _ = cx;
        }

        /// 6: "Update installs latest with the current data"
        #[gpui::test]
        fn update_installs_the_latest_with_the_current_data(cx: &mut TestAppContext) {
            let (h, mut cx, _) = with(cx, rc5(&["1.0.0-rc.6", "1.0.0-rc.5"]), |_| {});
            click(&mut cx, "update-link");
            assert_eq!(calls(&h), ["install_update 1.0.0-rc.6 false"]);
        }

        /// 7: "Update is disabled while a run or a discovery is active" (R6.4)
        #[gpui::test]
        fn update_is_off_while_a_run_or_a_discovery_is_active(cx: &mut TestAppContext) {
            let busy = Some(SharedString::from("Finish or cancel the run first"));
            let listed = ["1.0.0-rc.6", "1.0.0-rc.5"];
            let (h, mut cx, _) = with(cx, rc5(&listed), |s| s.busy = true);
            assert_eq!(hover(&h, &mut cx, "update-link"), busy);
            click(&mut cx, "update-link");
            h.update(&mut cx, |s| {
                s.busy = false;
                s.run.active = true;
            });
            assert_eq!(hover(&h, &mut cx, "update-link"), busy);
            click(&mut cx, "update-link");
            // the run comes first
            h.update(&mut cx, |s| {
                s.run.active = false;
                s.busy = true;
                s.updates.as_mut().unwrap().packaged = false;
            });
            assert_eq!(hover(&h, &mut cx, "update-link"), busy);
            click(&mut cx, "update-link");
            assert_eq!(calls(&h), Vec::<String>::new(), "a button that is off installs nothing");
        }

        /// 8: "Update is disabled in a build that is not packaged" (R13.1)
        #[gpui::test]
        fn update_is_off_in_a_build_that_is_not_packaged(cx: &mut TestAppContext) {
            let (h, mut cx, _) = with(cx, rc5(&["1.0.0-rc.6", "1.0.0-rc.5"]), |s| {
                s.updates.as_mut().unwrap().packaged = false
            });
            assert_eq!(
                hover(&h, &mut cx, "update-link").as_deref(),
                Some("Updates install only in the packaged app")
            );
            click(&mut cx, "update-link");
            assert_eq!(calls(&h), Vec::<String>::new());
        }

        /// 9: "Update is enabled when packaged and idle"
        #[gpui::test]
        fn update_is_on_when_packaged_and_idle(cx: &mut TestAppContext) {
            let (h, mut cx, _) = with(cx, rc5(&["1.0.0-rc.6", "1.0.0-rc.5"]), |_| {});
            assert_eq!(hover(&h, &mut cx, "update-link"), None);
            click(&mut cx, "update-link");
            assert_eq!(calls(&h), ["install_update 1.0.0-rc.6 false"]);
        }

        /// 10: "the marker, the version and Settings open the settings"
        #[gpui::test]
        fn the_marker_the_version_and_settings_open_the_settings(cx: &mut TestAppContext) {
            let (_h, mut cx, opened) = with(cx, rc5(&["1.0.0-rc.6", "1.0.0-rc.5"]), |_| {});
            for id in ["update-marker", "status-version", "settings-button"] {
                click(&mut cx, id);
            }
            assert_eq!(opened.get(), 3);
        }

        /// 12: "shows the update marker as a running tinted badge" (spec R21): 20 px tall, with its icon and text.
        #[gpui::test]
        fn shows_the_update_marker_as_a_running_tinted_badge(cx: &mut TestAppContext) {
            let (_h, mut cx, _) = with(cx, rc5(&["1.0.0-rc.6", "1.0.0-rc.5"]), |_| {});
            let badge = at(&mut cx, "update-marker-badge");
            assert_eq!(badge.size.height, px(20.));
            assert!(at(&mut cx, "update-marker").contains(&badge.center()));
        }

        /// 13: "shows nothing before main sends the update view"
        #[gpui::test]
        fn shows_nothing_before_the_updater_sends_its_view(cx: &mut TestAppContext) {
            let (_h, mut cx, _) = with(cx, None, |_| {});
            assert!(cx.debug_bounds("status-version").is_none());
            at(&mut cx, "status-bar");
        }
    }
}
