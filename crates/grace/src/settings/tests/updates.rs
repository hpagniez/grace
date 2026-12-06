//! `Settings.test.tsx`'s tests of phase P5: the Updates section, its version table and the dialog it opens, on the
//! app's own window with GPUI Kit's `Root` around it. The numbers are those of the file's tests in order (P2 plan's
//! tables); 4, 33 and 34 were ticked by P2. What a screen reader reads, and Escape through the real keys, are
//! `grace-e2e/tests/updates.rs`'s and `appearance.rs`'s.
use gpui::{
    AppContext as _, Bounds, IntoElement as _, Modifiers, Pixels, SharedString, TestAppContext, VisualTestContext,
};
use gpui_component::Root;
use grace_core::model::updates::{Backup, Channel, UpdateView};
use grace_core::state::AppState;

use super::super::updates::*;
use crate::testing::{self, Harness, release, update_view};
use crate::window::GraceWindow;

const LISTED: [&str; 3] = ["1.0.0-rc.6", "1.0.0-rc.5", "1.0.0-rc.4"];

fn rc5() -> UpdateView {
    update_view("1.0.0-rc.5", &LISTED)
}

fn copy_of(version: &str) -> Backup {
    Backup {
        version: version.into(),
        saved_at: "2026-10-29T10:00:00Z".into(),
    }
}

/// The app's window on `view`, with the page open on its first section.
fn page(
    cx: &mut TestAppContext,
    view: Option<UpdateView>,
    more: impl FnOnce(&mut AppState),
) -> (Harness, VisualTestContext) {
    let mut state = AppState::new();
    state.loaded = true;
    state.updates = view;
    more(&mut state);
    let data_dir = std::env::temp_dir().join(format!("grace-settings-updates-{}", std::process::id()));
    let (h, _) = testing::open_in(cx, data_dir, 1200., state, |_, _, _| {
        Box::new(|_, _, _| gpui::div().into_any_element())
    });
    let grace = h.grace.clone();
    let window = cx.add_window(move |window, cx| {
        let view = cx.new(|cx| GraceWindow::with_grace(grace, window, cx));
        Root::new(view, window, cx)
    });
    let mut vcx = VisualTestContext::from_window(window.into(), cx);
    vcx.simulate_resize(gpui::size(gpui::px(1200.), gpui::px(700.)));
    let me = window_of(&mut vcx);
    vcx.update(|_, cx| me.update(cx, |w, cx| w.open_settings(cx)));
    vcx.update(|window, cx| me.read(cx).focus.clone().focus(window, cx));
    vcx.run_until_parked();
    (h, vcx)
}

fn window_of(cx: &mut VisualTestContext) -> gpui::Entity<GraceWindow> {
    cx.update(|window, cx| {
        let root = window.root::<Root>().flatten().expect("the root");
        root.read(cx)
            .view()
            .clone()
            .downcast::<GraceWindow>()
            .expect("Grace's window")
    })
}

fn at(cx: &mut VisualTestContext, id: &str) -> Bounds<Pixels> {
    cx.debug_bounds(Box::leak(id.to_string().into_boxed_str()))
        .unwrap_or_else(|| panic!("{id} is drawn"))
}

fn drawn(cx: &mut VisualTestContext, id: &str) -> bool {
    cx.debug_bounds(Box::leak(id.to_string().into_boxed_str())).is_some()
}

fn click(cx: &mut VisualTestContext, id: &str) {
    let b = at(cx, id);
    cx.simulate_click(b.center(), Modifiers::none());
    cx.run_until_parked();
}

fn calls(h: &Harness) -> Vec<String> {
    h.backend.calls()
}

fn tip(cx: &mut VisualTestContext) -> Option<SharedString> {
    let me = window_of(cx);
    cx.update(|_, cx| me.read(cx).tips.as_ref()?.read(cx).text())
}

fn hover(cx: &mut VisualTestContext, id: &str) -> Option<SharedString> {
    let b = at(cx, id);
    cx.simulate_mouse_move(b.center(), None, Modifiers::none());
    cx.executor()
        .advance_clock(crate::tooltip::DELAY + std::time::Duration::from_millis(1));
    cx.run_until_parked();
    let text = tip(cx);
    cx.simulate_mouse_move(gpui::point(gpui::px(1.), gpui::px(690.)), None, Modifiers::none());
    cx.run_until_parked();
    text
}

fn settings_open(cx: &mut VisualTestContext) -> bool {
    let me = window_of(cx);
    cx.update(|_, cx| me.read(cx).settings.is_some())
}

fn dialog(cx: &mut VisualTestContext) -> bool {
    drawn(cx, "switch-dialog")
}

fn rows(cx: &mut VisualTestContext, view: &UpdateView) -> Vec<String> {
    let mut found: Vec<(Pixels, String)> = rows_of(view)
        .iter()
        .filter_map(|r| {
            cx.debug_bounds(Box::leak(format!("version-row-{}", r.version).into_boxed_str()))
                .map(|b| (b.top(), r.version.to_string()))
        })
        .collect();
    found.sort_by_key(|(top, _)| *top);
    found.into_iter().map(|(_, v)| v).collect()
}

fn versions(view: &UpdateView) -> Vec<String> {
    rows_of(view).iter().map(|r| r.version.to_string()).collect()
}

fn patch(channel: Option<&str>, check: Option<bool>, auto: Option<bool>) -> String {
    format!(
        "set_update_settings SettingsPatch {{ channel: {}, check_at_startup: {check:?}, auto_update: {auto:?} }}",
        channel.map_or("None".to_string(), |c| format!("Some({c})"))
    )
}

mod the_section {
    use super::*;

    /// 1: "shows the running version, the marker and Update to the latest while out of date"
    #[gpui::test]
    fn shows_the_running_version_the_marker_and_update_to_the_latest_while_out_of_date(cx: &mut TestAppContext) {
        let (_h, mut cx) = page(cx, Some(rc5()), |_| {});
        for id in [
            "settings-running",
            "settings-marker",
            "settings-update",
            "settings-updates",
        ] {
            at(&mut cx, id);
        }
        assert_eq!(rc5().latest_available().unwrap().to_string(), "1.0.0-rc.6");
    }

    /// 2: "shows neither the marker nor Update when up to date"
    #[gpui::test]
    fn shows_neither_the_marker_nor_update_when_up_to_date(cx: &mut TestAppContext) {
        let (_h, mut cx) = page(
            cx,
            Some(update_view("1.0.0-rc.5", &["1.0.0-rc.5", "1.0.0-rc.4"])),
            |_| {},
        );
        assert!(!drawn(&mut cx, "settings-marker") && !drawn(&mut cx, "settings-update"));
    }

    /// 3: "Update to <latest> installs it with the current data, without asking"
    #[gpui::test]
    fn update_to_latest_installs_it_with_the_current_data_without_asking(cx: &mut TestAppContext) {
        let mut view = rc5();
        view.backups = vec![copy_of("1.0.0-rc.6")];
        let (h, mut cx) = page(cx, Some(view), |_| {});
        click(&mut cx, "settings-update");
        assert_eq!(calls(&h), ["install_update 1.0.0-rc.6 false"]);
        assert!(!dialog(&mut cx));
    }

    /// 5: "leaves Escape to an open dialog"
    #[gpui::test]
    fn leaves_escape_to_an_open_dialog(cx: &mut TestAppContext) {
        let (_h, mut cx) = page(cx, Some(rc5()), |_| {});
        click(&mut cx, "version-action-1.0.0-rc.4");
        assert!(dialog(&mut cx));
        cx.simulate_keystrokes("escape");
        assert!(!dialog(&mut cx));
        assert!(settings_open(&mut cx), "the page stays");
    }

    /// 6: "leaves Escape to a tooltip, which closes alone (R9.4)"
    #[gpui::test]
    fn leaves_escape_to_a_tooltip_which_closes_alone(cx: &mut TestAppContext) {
        let mut view = rc5();
        view.packaged = false;
        let (_h, mut cx) = page(cx, Some(view), |_| {});
        let b = at(&mut cx, "settings-update");
        cx.simulate_mouse_move(b.center(), None, Modifiers::none());
        cx.executor()
            .advance_clock(crate::tooltip::DELAY + std::time::Duration::from_millis(1));
        cx.run_until_parked();
        assert!(tip(&mut cx).is_some());
        cx.simulate_keystrokes("escape");
        assert!(tip(&mut cx).is_none());
        assert!(settings_open(&mut cx), "the tooltip took the key");
        cx.simulate_keystrokes("escape");
        assert!(!settings_open(&mut cx));
    }
}

mod the_version_table {
    use super::*;

    /// 7: "lists the releases on the channel and the running version, newest first"
    #[gpui::test]
    fn lists_the_releases_on_the_channel_and_the_running_version_newest_first(cx: &mut TestAppContext) {
        let (_h, mut cx) = page(cx, Some(rc5()), |_| {});
        assert_eq!(rows(&mut cx, &rc5()), ["1.0.0-rc.6", "1.0.0-rc.5", "1.0.0-rc.4"]);
        assert_eq!(date_of(&release("1.0.0-rc.6")), "2026-10-29");
        assert!(drawn(&mut cx, "tag-prerelease-1.0.0-rc.6"));
    }

    /// 8: "adds the running version when the channel does not list it"
    #[gpui::test]
    fn adds_the_running_version_when_the_channel_does_not_list_it(cx: &mut TestAppContext) {
        let view = update_view("1.0.0-rc.3", &LISTED);
        let (_h, mut cx) = page(cx, Some(view.clone()), |_| {});
        assert_eq!(
            rows(&mut cx, &view),
            ["1.0.0-rc.6", "1.0.0-rc.5", "1.0.0-rc.4", "1.0.0-rc.3"]
        );
        assert!(drawn(&mut cx, "tag-installed-1.0.0-rc.3"));
        assert!(
            drawn(&mut cx, "tag-prerelease-1.0.0-rc.3"),
            "a running pre-release is one"
        );
        assert!(!drawn(&mut cx, "version-action-1.0.0-rc.3"));
        assert!(drawn(&mut cx, "version-action-1.0.0-rc.5"));
    }

    /// 9: "hides pre-releases on the stable channel but keeps the running row"
    #[gpui::test]
    fn hides_pre_releases_on_the_stable_channel_but_keeps_the_running_row(cx: &mut TestAppContext) {
        let mut view = update_view("1.0.0-rc.5", &["1.0.0", "1.0.0-rc.5", "1.0.0-rc.4"]);
        view.settings.channel = Some(Channel::Stable);
        view.releases.as_mut().unwrap()[0].prerelease = false;
        let (_h, mut cx) = page(cx, Some(view.clone()), |_| {});
        assert_eq!(rows(&mut cx, &view), ["1.0.0", "1.0.0-rc.5"]);
        assert!(!drawn(&mut cx, "tag-prerelease-1.0.0"));
        assert!(drawn(&mut cx, "tag-installed-1.0.0-rc.5"));
    }

    /// 10: "tags the running row installed, with no button, and a row with a saved copy data saved"
    #[gpui::test]
    fn tags_the_running_row_installed_with_no_button_and_a_saved_copy_data_saved(cx: &mut TestAppContext) {
        let mut view = rc5();
        view.backups = vec![copy_of("1.0.0-rc.4")];
        let (_h, mut cx) = page(cx, Some(view), |_| {});
        assert!(drawn(&mut cx, "tag-installed-1.0.0-rc.5"));
        assert!(!drawn(&mut cx, "version-action-1.0.0-rc.5"));
        assert!(drawn(&mut cx, "tag-saved-1.0.0-rc.4"));
        assert!(!drawn(&mut cx, "tag-saved-1.0.0-rc.6") && !drawn(&mut cx, "tag-installed-1.0.0-rc.6"));
    }

    /// 11: "offers Install above the running version and Roll back below it"
    #[gpui::test]
    fn offers_install_above_the_running_version_and_roll_back_below_it(cx: &mut TestAppContext) {
        let (_h, mut cx) = page(cx, Some(rc5()), |_| {});
        assert_eq!((action_text(true), action_text(false)), ("Install", "Roll back"));
        assert!(drawn(&mut cx, "version-action-1.0.0-rc.6") && drawn(&mut cx, "version-action-1.0.0-rc.4"));
    }

    /// 12: "shows an empty date for a release without one"
    #[gpui::test]
    fn shows_an_empty_date_for_a_release_without_one(cx: &mut TestAppContext) {
        let mut view = rc5();
        view.releases.as_mut().unwrap()[0].published_at = String::new();
        let (_h, mut cx) = page(cx, Some(view.clone()), |_| {});
        assert_eq!(date_of(&view.releases.as_ref().unwrap()[0]), "");
        assert!(drawn(&mut cx, "version-date-1.0.0-rc.6"));
    }

    /// 13: "holds the running version only before a check"
    #[gpui::test]
    fn holds_the_running_version_only_before_a_check(cx: &mut TestAppContext) {
        let mut view = rc5();
        view.releases = None;
        let (_h, mut cx) = page(cx, Some(view.clone()), |_| {});
        assert_eq!(versions(&view), ["1.0.0-rc.5"]);
        assert_eq!(rows(&mut cx, &view), ["1.0.0-rc.5"]);
        assert!(drawn(&mut cx, "versions-hint"));
        assert_eq!(SEE_OTHERS, "Check for updates to see other versions");
        assert!(!drawn(&mut cx, "settings-update"));
    }

    /// 14: "does not ask for a check after one"
    #[gpui::test]
    fn does_not_ask_for_a_check_after_one(cx: &mut TestAppContext) {
        let (_h, mut cx) = page(cx, Some(rc5()), |_| {});
        assert!(!drawn(&mut cx, "versions-hint"));
    }
}

mod switching {
    use super::*;

    /// 15: "Install on a newer version without a saved copy installs it at once"
    #[gpui::test]
    fn install_on_a_newer_version_without_a_saved_copy_installs_it_at_once(cx: &mut TestAppContext) {
        let (h, mut cx) = page(cx, Some(rc5()), |_| {});
        click(&mut cx, "version-action-1.0.0-rc.6");
        assert_eq!(calls(&h), ["install_update 1.0.0-rc.6 false"]);
        assert!(!dialog(&mut cx));
    }

    /// 16: "Install on a newer version with a saved copy asks which data first"
    #[gpui::test]
    fn install_on_a_newer_version_with_a_saved_copy_asks_which_data_first(cx: &mut TestAppContext) {
        let mut view = rc5();
        view.backups = vec![copy_of("1.0.0-rc.6")];
        let (h, mut cx) = page(cx, Some(view), |_| {});
        click(&mut cx, "version-action-1.0.0-rc.6");
        assert!(calls(&h).is_empty() && dialog(&mut cx));
        click(&mut cx, "switch-saved");
        click(&mut cx, "switch-confirm");
        assert_eq!(calls(&h), ["install_update 1.0.0-rc.6 true"]);
        assert!(!dialog(&mut cx));
    }

    /// 17: "Roll back opens the confirmation, and Roll back and restart switches"
    #[gpui::test]
    fn roll_back_opens_the_confirmation_and_roll_back_and_restart_switches(cx: &mut TestAppContext) {
        let mut view = rc5();
        view.backups = vec![copy_of("1.0.0-rc.4")];
        let (h, mut cx) = page(cx, Some(view), |_| {});
        click(&mut cx, "version-action-1.0.0-rc.4");
        assert!(calls(&h).is_empty() && dialog(&mut cx));
        click(&mut cx, "switch-confirm");
        assert_eq!(calls(&h), ["install_update 1.0.0-rc.4 true"]);
        assert!(!dialog(&mut cx));
    }

    /// 18: "Roll back without a saved copy asks main to keep the data"
    #[gpui::test]
    fn roll_back_without_a_saved_copy_asks_the_updater_to_keep_the_data(cx: &mut TestAppContext) {
        let (h, mut cx) = page(cx, Some(rc5()), |_| {});
        click(&mut cx, "version-action-1.0.0-rc.4");
        click(&mut cx, "switch-confirm");
        assert_eq!(calls(&h), ["install_update 1.0.0-rc.4 false"]);
    }

    /// 19: "Cancel closes the confirmation and installs nothing"
    #[gpui::test]
    fn cancel_closes_the_confirmation_and_installs_nothing(cx: &mut TestAppContext) {
        let (h, mut cx) = page(cx, Some(rc5()), |_| {});
        click(&mut cx, "version-action-1.0.0-rc.4");
        click(&mut cx, "switch-cancel");
        assert!(!dialog(&mut cx) && calls(&h).is_empty());
    }

    /// 20: "gives focus back to the row's button when the dialog closes"
    #[gpui::test]
    fn gives_focus_back_to_the_rows_button_when_the_dialog_closes(cx: &mut TestAppContext) {
        let (_h, mut cx) = page(cx, Some(rc5()), |_| {});
        // the keyboard stands on the row's button and presses it
        let me = window_of(&mut cx);
        let before = cx.update(|window, cx| {
            let page = me.read(cx).settings.clone().expect("the page");
            let focus = page.read(cx).row_focus.borrow()[&"1.0.0-rc.4".parse().unwrap()].clone();
            window.focus(&focus, cx);
            focus
        });
        cx.run_until_parked();
        click(&mut cx, "version-action-1.0.0-rc.4");
        assert!(dialog(&mut cx));
        assert_ne!(
            cx.update(|window, cx| window.focused(cx)),
            Some(before.clone()),
            "the dialog has it"
        );
        click(&mut cx, "switch-cancel");
        assert_eq!(cx.update(|window, cx| window.focused(cx)), Some(before));
    }

    fn states(cx: &mut VisualTestContext, h: &Harness) -> Vec<(Option<SharedString>, bool)> {
        [
            "settings-update",
            "version-action-1.0.0-rc.6",
            "version-action-1.0.0-rc.4",
        ]
        .iter()
        .map(|id| {
            let tip = hover(cx, id);
            let before = calls(h).len();
            click(cx, id);
            (tip, calls(h).len() == before && !dialog(cx))
        })
        .collect()
    }

    /// 21: "disables every switch button while a run or a discovery is active"
    #[gpui::test]
    fn disables_every_switch_button_while_a_run_or_a_discovery_is_active(cx: &mut TestAppContext) {
        let why = Some(SharedString::from("Finish or cancel the run first"));
        let (h, mut cx) = page(cx, Some(rc5()), |s| s.busy = true);
        assert_eq!(states(&mut cx, &h), vec![(why.clone(), true); 3]);
        h.update(&mut cx, |s| {
            s.busy = false;
            s.run.active = true;
        });
        assert_eq!(states(&mut cx, &h), vec![(why, true); 3]);
    }

    /// 22: "disables them in a build that is not packaged, a run coming first"
    #[gpui::test]
    fn disables_them_in_a_build_that_is_not_packaged_a_run_coming_first(cx: &mut TestAppContext) {
        let mut view = rc5();
        view.packaged = false;
        let (h, mut cx) = page(cx, Some(view), |_| {});
        let why = Some(SharedString::from("Updates install only in the packaged app"));
        assert_eq!(states(&mut cx, &h), vec![(why, true); 3]);
        h.update(&mut cx, |s| s.busy = true);
        let run = Some(SharedString::from("Finish or cancel the run first"));
        assert_eq!(states(&mut cx, &h), vec![(run, true); 3]);
    }

    /// 23: "enables them when packaged and idle"
    #[gpui::test]
    fn enables_them_when_packaged_and_idle(cx: &mut TestAppContext) {
        let (h, mut cx) = page(cx, Some(rc5()), |_| {});
        for id in [
            "settings-update",
            "version-action-1.0.0-rc.6",
            "version-action-1.0.0-rc.4",
        ] {
            assert_eq!(hover(&mut cx, id), None, "{id}");
        }
        click(&mut cx, "version-action-1.0.0-rc.6");
        assert_eq!(calls(&h), ["install_update 1.0.0-rc.6 false"]);
    }
}

mod the_settings {
    use super::*;

    /// 24: "selects the channel the settings hold"
    #[gpui::test]
    fn selects_the_channel_the_settings_hold(cx: &mut TestAppContext) {
        let (_h, mut cx) = page(cx, Some(rc5()), |_| {});
        assert!(drawn(&mut cx, "channel-prerelease-dot") && !drawn(&mut cx, "channel-stable-dot"));
        assert_eq!(
            (STABLE, PRERELEASE),
            ("Stable releases only", "Stable and pre-releases")
        );
    }

    /// 25: "changing the channel saves it"
    #[gpui::test]
    fn changing_the_channel_saves_it(cx: &mut TestAppContext) {
        let (h, mut cx) = page(cx, Some(rc5()), |_| {});
        click(&mut cx, "channel-stable");
        assert_eq!(calls(&h), [patch(Some("Stable"), None, None)]);
        // the updater sends the view it now holds
        h.update(&mut cx, |s| {
            s.updates.as_mut().unwrap().settings.channel = Some(Channel::Stable)
        });
        assert!(drawn(&mut cx, "channel-stable-dot"));
        click(&mut cx, "channel-prerelease");
        assert_eq!(calls(&h)[1], patch(Some("Prerelease"), None, None));
    }

    /// 26: "saves the startup check and auto-update, one key at a time"
    #[gpui::test]
    fn saves_the_startup_check_and_auto_update_one_key_at_a_time(cx: &mut TestAppContext) {
        let (h, mut cx) = page(cx, Some(rc5()), |_| {});
        assert!(drawn(&mut cx, "check-at-startup-mark") && !drawn(&mut cx, "auto-update-mark"));
        click(&mut cx, "auto-update");
        assert_eq!(calls(&h), [patch(None, None, Some(true))]);
        click(&mut cx, "check-at-startup");
        assert_eq!(calls(&h)[1], patch(None, Some(false), None));
    }

    /// 27: "disables auto-update while the startup check is off, keeping its value"
    #[gpui::test]
    fn disables_auto_update_while_the_startup_check_is_off_keeping_its_value(cx: &mut TestAppContext) {
        let mut view = rc5();
        view.settings.check_at_startup = false;
        view.settings.auto_update = true;
        let (h, mut cx) = page(cx, Some(view), |_| {});
        assert!(drawn(&mut cx, "auto-update-mark"), "still ticked");
        click(&mut cx, "auto-update");
        assert!(calls(&h).is_empty(), "off takes no click");
    }

    /// 28: "checks for updates on request and shows Checking… meanwhile"
    #[gpui::test]
    fn checks_for_updates_on_request_and_shows_checking_meanwhile(cx: &mut TestAppContext) {
        let (h, mut cx) = page(cx, Some(rc5()), |_| {});
        click(&mut cx, "settings-check");
        assert_eq!(calls(&h), ["check_updates"]);
        h.update(&mut cx, |s| s.updates.as_mut().unwrap().checking = true);
        assert_eq!(
            (check_text(false), check_text(true)),
            ("Check for updates", "Checking…")
        );
        click(&mut cx, "settings-check");
        assert_eq!(calls(&h).len(), 1, "a check under way is not asked again");
    }

    /// 29: "says when it last checked, if it ever did"
    #[gpui::test]
    fn says_when_it_last_checked_if_it_ever_did(cx: &mut TestAppContext) {
        let ago = chrono::Utc::now() - chrono::Duration::minutes(2);
        let mut view = rc5();
        view.settings.last_checked = Some(ago.to_rfc3339_opts(chrono::SecondsFormat::Millis, true));
        let (h, mut cx) = page(cx, Some(view), |_| {});
        assert!(drawn(&mut cx, "settings-last-checked"));
        h.update(&mut cx, |s| s.updates.as_mut().unwrap().settings.last_checked = None);
        assert!(!drawn(&mut cx, "settings-last-checked"));
    }

    /// 30: "shows a failed check's reason with the last good check"
    #[gpui::test]
    fn shows_a_failed_checks_reason_with_the_last_good_check(cx: &mut TestAppContext) {
        let mut view = rc5();
        view.error = Some("Couldn't check for updates: offline".into());
        view.settings.last_checked = Some(chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Millis, true));
        let (_h, mut cx) = page(cx, Some(view), |_| {});
        assert!(drawn(&mut cx, "settings-error") && drawn(&mut cx, "settings-last-checked"));
    }

    /// 31: "shows no error after a good check"
    #[gpui::test]
    fn shows_no_error_after_a_good_check(cx: &mut TestAppContext) {
        let (_h, mut cx) = page(cx, Some(rc5()), |_| {});
        assert!(!drawn(&mut cx, "settings-error"));
    }

    /// 32: "shows only the header and the section's title before main sends the update view"
    #[gpui::test]
    fn shows_only_the_header_and_the_sections_title_before_the_updater_sends_its_view(cx: &mut TestAppContext) {
        let (_h, mut cx) = page(cx, None, |_| {});
        assert!(drawn(&mut cx, "settings-back") && drawn(&mut cx, "updates-heading"));
        assert!(!drawn(&mut cx, "versions") && !drawn(&mut cx, "settings-running"));
    }
}

mod the_look {
    use super::*;

    /// 35: "titles the section in text-lg"
    #[gpui::test]
    fn titles_the_section_in_text_lg(cx: &mut TestAppContext) {
        let (_h, mut cx) = page(cx, Some(rc5()), |_| {});
        let title = at(&mut cx, "updates-heading");
        assert!(title.size.height >= gpui::px(crate::theme::METRICS.text_lg.size));
        // the region holds it, under the page's own title
        assert!(at(&mut cx, "settings-updates").contains(&title.center()));
    }

    /// 36: "tags the versions with tinted badges": 20 px tall pills, as the status bar's marker
    #[gpui::test]
    fn tags_the_versions_with_tinted_badges(cx: &mut TestAppContext) {
        let mut view = rc5();
        view.backups = vec![copy_of("1.0.0-rc.4")];
        let (_h, mut cx) = page(cx, Some(view), |_| {});
        for id in [
            "tag-prerelease-1.0.0-rc.6",
            "tag-installed-1.0.0-rc.5",
            "tag-saved-1.0.0-rc.4",
            "settings-marker-badge",
        ] {
            assert_eq!(at(&mut cx, id).size.height, gpui::px(20.), "{id}");
        }
    }

    /// 37: "shows a failed check's reason as an error message"
    #[gpui::test]
    fn shows_a_failed_checks_reason_as_an_error_message(cx: &mut TestAppContext) {
        let mut view = rc5();
        view.error = Some("Couldn't check for updates: offline".into());
        let (_h, mut cx) = page(cx, Some(view), |_| {});
        assert!(at(&mut cx, "settings-error").top() > at(&mut cx, "settings-running").top());
    }

    /// 38: "keeps the dialog's words while it fades out, and asks afresh the next time": the dialog has no exit fade
    /// here (Redesigns, `updates` (settings)), so only the second half holds.
    #[gpui::test]
    fn asks_afresh_the_next_time(cx: &mut TestAppContext) {
        let mut view = rc5();
        view.backups = vec![copy_of("1.0.0-rc.6")];
        let (_h, mut cx) = page(cx, Some(view), |_| {});
        click(&mut cx, "version-action-1.0.0-rc.6");
        click(&mut cx, "switch-saved");
        click(&mut cx, "switch-cancel");
        assert!(!dialog(&mut cx));
        click(&mut cx, "version-action-1.0.0-rc.6");
        assert!(drawn(&mut cx, "switch-keep-dot") && !drawn(&mut cx, "switch-saved-dot"));
    }
}

mod appearance {
    use super::*;

    /// 39: "opens on Updates, and the list switches to Appearance and back"
    #[gpui::test]
    fn opens_on_updates_and_the_list_switches_to_appearance_and_back(cx: &mut TestAppContext) {
        let (_h, mut cx) = page(cx, Some(rc5()), |_| {});
        assert!(drawn(&mut cx, "settings-updates") && !drawn(&mut cx, "settings-appearance"));
        click(&mut cx, "settings-section-appearance");
        assert!(drawn(&mut cx, "settings-appearance") && !drawn(&mut cx, "settings-updates"));
        click(&mut cx, "settings-section-updates");
        assert!(drawn(&mut cx, "settings-updates") && !drawn(&mut cx, "settings-appearance"));
    }
}

mod at_the_least_width {
    use super::*;

    /// At 760 px nothing is cut or overlaps: the row with all three tags wraps its tags and grows, and every control
    /// stays inside its row.
    #[gpui::test]
    fn a_row_with_every_tag_grows_and_overlaps_nothing(cx: &mut TestAppContext) {
        let mut view = rc5();
        view.backups = vec![copy_of("1.0.0-rc.5"), copy_of("1.0.0-rc.4")];
        let (_h, mut cx) = page(cx, Some(view.clone()), |_| {});
        cx.simulate_resize(gpui::size(gpui::px(760.), gpui::px(700.)));
        cx.run_until_parked();
        let order = rows(&mut cx, &view);
        assert_eq!(order, ["1.0.0-rc.6", "1.0.0-rc.5", "1.0.0-rc.4"]);
        let bounds: Vec<_> = order.iter().map(|v| at(&mut cx, &format!("version-row-{v}"))).collect();
        assert!(bounds.windows(2).all(|w| w[0].bottom() <= w[1].top()), "{bounds:?}");
        let page = at(&mut cx, "settings-sheet");
        for (v, row) in order.iter().zip(&bounds) {
            for id in [format!("version-action-{v}"), format!("version-date-{v}")] {
                if let Some(b) = cx.debug_bounds(Box::leak(id.clone().into_boxed_str())) {
                    assert!(
                        row.contains(&b.center()) && b.right() <= page.right(),
                        "{id}: {b:?} in {row:?}"
                    );
                }
            }
            assert!(row.right() <= page.right(), "{v}");
        }
        let marker = at(&mut cx, "settings-marker");
        let update = at(&mut cx, "settings-update");
        assert!(
            marker.right() <= update.left() || marker.bottom() <= update.top(),
            "{marker:?} {update:?}"
        );
        // the running version's three tags are all drawn and inside it
        for tag in ["prerelease", "installed", "saved"] {
            let t = at(&mut cx, &format!("tag-{tag}-1.0.0-rc.5"));
            assert!(bounds[1].contains(&t.center()), "{tag}");
        }
    }
}
