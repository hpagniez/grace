//! `Settings.tsx`'s Updates section (app updates R6.2, R6.3): the running version and Update to the latest, the check
//! and when it last ran, the channel, the two startup checkboxes and the table of versions to install or roll back to.
//!
//! "Last checked 5 minutes ago" is worked out when the section is drawn for another reason, as Electron Grace's was,
//! never by a timer (ADR 0030): the words can be a few minutes old until the next change of the state.
use gpui::accesskit::Role;
use gpui::{
    Context, FontWeight, InteractiveElement as _, IntoElement, ParentElement as _, SharedString,
    StatefulInteractiveElement as _, Styled as _, Window, div, prelude::FluentBuilder as _, px,
};
use grace_core::last_checked::last_checked_text;
use grace_core::model::updates::{Backup, Channel, Release, UpdateView, channel_of, on_channel};
use grace_core::model::version::Version;
use grace_core::updates::SettingsPatch;

use super::{Section, SettingsPage};
use crate::assets::Icon;
use crate::elements::{ButtonKind, ButtonSize, Off as _, button, checkbox, icon_text_button, link, on, radio};
use crate::http::Tint;
use crate::theme::{METRICS, MONO, Theme};
use crate::tooltip::tooltip;
use crate::ui::{FieldKind, field_message};

pub const CHANNEL: &str = "Channel";
pub const STABLE: &str = "Stable releases only";
pub const PRERELEASE: &str = "Stable and pre-releases";
pub const AT_STARTUP: &str = "At startup";
pub const CHECK_AT_STARTUP: &str = "Check for updates";
pub const AUTO_UPDATE: &str = "Update automatically, without asking";
pub const VERSIONS: &str = "Versions";
pub const CHECK: &str = "Check for updates";
pub const CHECKING: &str = "Checking…";
pub const SEE_OTHERS: &str = "Check for updates to see other versions";

/// What the table lists (R6.3): the channel's releases plus the running version, newest first.
/// A row's date: the day of its release, "" for the running version of a build never listed.
pub fn date_of(r: &Release) -> String {
    r.published_at.chars().take(10).collect()
}

/// The check's words: it says so while it runs (R2.4).
pub fn check_text(checking: bool) -> &'static str {
    if checking { CHECKING } else { CHECK }
}

/// The table button of a version above the running one installs it, below, rolls back to it.
pub fn action_text(newer: bool) -> &'static str {
    if newer { "Install" } else { "Roll back" }
}

pub fn rows_of(u: &UpdateView) -> Vec<Release> {
    let Ok(running) = u.running.parse::<Version>() else {
        return Vec::new();
    };
    let all = u.releases.as_deref().unwrap_or_default();
    let mut rows: Vec<Release> = on_channel(all, channel_of(&u.settings, &running)).cloned().collect();
    if !rows.iter().any(|r| r.version == running) {
        rows.push(all.iter().find(|r| r.version == running).cloned().unwrap_or(Release {
            // never installed, so the fields an install needs stay empty
            version: running,
            prerelease: running.is_prerelease(),
            published_at: String::new(),
            url: String::new(),
            size: 0,
            sha256: String::new(),
        }));
    }
    rows.sort_by_key(|r| std::cmp::Reverse(r.version));
    rows
}

fn now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_millis() as i64)
}

/// A tinted tag (`badge` and `TINT`), with an icon when it has one.
fn tag(
    id: SharedString,
    text: impl Into<SharedString>,
    tint: Tint,
    mark: Option<Icon>,
    cx: &gpui::App,
) -> impl IntoElement {
    let t = Theme::global(cx).tokens;
    let text: SharedString = text.into();
    let (fill, ink) = tint.colours(t);
    div()
        .id(id.clone())
        .debug_selector(move || id.to_string())
        .role(Role::Label)
        .aria_value(text.clone())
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
        .when_some(mark, |d, m| d.child(crate::elements::icon(m, 12., Theme::color(ink))))
        .child(text)
}

fn patch() -> SettingsPatch {
    SettingsPatch::default()
}

impl SettingsPage {
    pub(super) fn updates(&self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (blocked, view) = {
            let state = &self.grace.read(cx).state;
            (state.update_blocked(), state.updates.clone())
        };
        let body = view.as_ref().map(|u| self.updates_body(u, blocked, window, cx));
        div()
            .id("settings-updates")
            .debug_selector(|| "settings-updates".into())
            .role(Role::Region)
            .aria_label(Section::Updates.label())
            .flex()
            .flex_col()
            .flex_1()
            .min_w_0()
            .min_h_0()
            .overflow_y_scroll()
            .px_6()
            .py_5()
            .child(
                div()
                    .id("updates-heading")
                    .debug_selector(|| "updates-heading".into())
                    .role(Role::Heading)
                    .aria_level(2)
                    .aria_label(Section::Updates.label())
                    .text_size(px(METRICS.text_lg.size))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(Section::Updates.label()),
            )
            .children(body)
    }

    fn updates_body(
        &self,
        u: &UpdateView,
        blocked: Option<&'static str>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let t = Theme::global(cx).tokens;
        let grace = self.grace.clone();
        let running: Option<Version> = u.running.parse().ok();
        let latest = u.latest_available();
        let checking = u.checking;
        let legend = |text: &'static str| {
            div()
                .text_size(px(METRICS.text_sm.size))
                .font_weight(FontWeight::MEDIUM)
                .child(text)
        };

        // the version, its marker, the reason a check failed and the check
        let last = last_checked_text(u.settings.last_checked.as_deref(), now_ms());
        let check = {
            let grace = grace.clone();
            div().debug_selector(|| "settings-check".into()).child(
                link("settings-check", check_text(checking), check_text(checking))
                    .off(checking)
                    .on_click(move |_, _, cx| grace.update(cx, |g, cx| g.check_updates(cx))),
            )
        };
        let head = div()
            .flex()
            .items_start()
            .justify_between()
            .gap_4()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .min_w_0()
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .gap_2()
                            .child(
                                div()
                                    .id("settings-running")
                                    .debug_selector(|| "settings-running".into())
                                    .role(Role::Label)
                                    .aria_value(SharedString::from(format!("Grace {}", u.running)))
                                    .text_size(px(METRICS.text_base.size))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child(format!("Grace {}", u.running)),
                            )
                            .when_some(latest, |d, v| {
                                d.child(div().debug_selector(|| "settings-marker".into()).child(tag(
                                    "settings-marker-badge".into(),
                                    format!("{v} available"),
                                    Tint::Running,
                                    Some(Icon::CircleArrowUp),
                                    cx,
                                )))
                            }),
                    )
                    .when_some(u.error.clone(), |d, e| {
                        d.child(
                            div()
                                .mt_1()
                                .child(field_message("settings-error", FieldKind::Error, e, cx)),
                        )
                    })
                    .child(
                        div()
                            .mt_1()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .gap_x_1()
                            .text_size(px(METRICS.text_sm.size))
                            .text_color(Theme::color(t.muted))
                            .when(!last.is_empty(), |d| {
                                let text = SharedString::from(last.clone());
                                d.child(
                                    div()
                                        .id("settings-last-checked")
                                        .debug_selector(|| "settings-last-checked".into())
                                        .role(Role::Label)
                                        .aria_value(text.clone())
                                        .child(text),
                                )
                                .child("·")
                            })
                            .child(check),
                    ),
            )
            .when_some(latest, |d, v| {
                let grace = grace.clone();
                d.child(div().flex_none().debug_selector(|| "settings-update".into()).child(
                    tooltip("tip-settings-update", blocked.map(SharedString::from)).focusable(move |f| {
                        icon_text_button(
                            "settings-update",
                            Icon::Download,
                            format!("Update to {v}"),
                            ButtonKind::Primary,
                            ButtonSize::Medium,
                        )
                        .track_focus(f)
                        .off(blocked.is_some())
                        .on_click(move |_, _, cx| grace.update(cx, |g, cx| g.install_version(v, false, cx)))
                    }),
                ))
            });

        // the channel
        let picked = running.map_or(Channel::Stable, |r| channel_of(&u.settings, &r));
        let channel_radio = |id: &'static str,
                             label: &'static str,
                             channel: Channel,
                             at: usize,
                             window: &mut Window,
                             cx: &mut Context<Self>| {
            let grace = grace.clone();
            radio(id, label, picked == channel, window, cx)
                .set_position(at, 2)
                .on_change(move |_, _, _, cx| {
                    grace.update(cx, |g, cx| {
                        g.set_update_settings(
                            SettingsPatch {
                                channel: Some(channel),
                                ..patch()
                            },
                            cx,
                        )
                    })
                })
        };
        let channels = div()
            .id("settings-channel")
            .role(Role::Group)
            .aria_label(CHANNEL)
            .mt_6()
            .child(legend(CHANNEL))
            .child(
                gpui_base::RadioGroup::new("channel")
                    .mt_1()
                    .flex()
                    .flex_col()
                    .child(channel_radio("channel-stable", STABLE, Channel::Stable, 1, window, cx))
                    .child(channel_radio(
                        "channel-prerelease",
                        PRERELEASE,
                        Channel::Prerelease,
                        2,
                        window,
                        cx,
                    )),
            );

        // the two startup checkboxes: auto-update waits for the check, keeping its value
        let startup = {
            let (g1, g2) = (grace.clone(), grace.clone());
            div()
                .id("settings-startup")
                .role(Role::Group)
                .aria_label(AT_STARTUP)
                .mt_6()
                .child(legend(AT_STARTUP))
                .child(
                    div()
                        .debug_selector(|| "check-at-startup".into())
                        .mt_1()
                        .h(px(24.))
                        .child(
                            checkbox(
                                "check-at-startup",
                                CHECK_AT_STARTUP,
                                u.settings.check_at_startup,
                                false,
                                window,
                                cx,
                            )
                            .on_change(move |state, _, _, cx| {
                                g1.update(cx, |g, cx| {
                                    g.set_update_settings(
                                        SettingsPatch {
                                            check_at_startup: Some(on(state)),
                                            ..patch()
                                        },
                                        cx,
                                    )
                                })
                            }),
                        ),
                )
                .child(
                    div().debug_selector(|| "auto-update".into()).ml_6().h(px(24.)).child(
                        checkbox(
                            "auto-update",
                            AUTO_UPDATE,
                            u.settings.auto_update,
                            !u.settings.check_at_startup,
                            window,
                            cx,
                        )
                        .on_change(move |state, _, _, cx| {
                            g2.update(cx, |g, cx| {
                                g.set_update_settings(
                                    SettingsPatch {
                                        auto_update: Some(on(state)),
                                        ..patch()
                                    },
                                    cx,
                                )
                            })
                        }),
                    ),
                )
        };

        div()
            .mt_4()
            .max_w(px(768.))
            .flex()
            .flex_col()
            .child(head)
            .child(channels)
            .child(startup)
            .child(
                div()
                    .mt_6()
                    .id("versions-heading")
                    .role(Role::Heading)
                    .aria_level(3)
                    .aria_label(VERSIONS)
                    .text_size(px(METRICS.text_sm.size))
                    .font_weight(FontWeight::MEDIUM)
                    .child(VERSIONS),
            )
            .child(self.table(u, blocked, window, cx))
            .when(u.releases.is_none(), |d| {
                d.child(
                    div()
                        .id("versions-hint")
                        .debug_selector(|| "versions-hint".into())
                        .role(Role::Label)
                        .aria_value(SEE_OTHERS)
                        .mt_2()
                        .text_size(px(METRICS.text_sm.size))
                        .text_color(Theme::color(t.muted))
                        .child(SEE_OTHERS),
                )
            })
    }

    /// R6.3's table: the version, its date, its tags and the button that switches to it. Install on a newer version
    /// with no saved copy installs at once (R6.5); any other switch asks first (R7).
    fn table(
        &self,
        u: &UpdateView,
        blocked: Option<&'static str>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let t = Theme::global(cx).tokens;
        let running: Option<Version> = u.running.parse().ok();
        let rows = rows_of(u).into_iter().map(|r| {
            let v = r.version;
            let order = running.map_or(std::cmp::Ordering::Equal, |run| v.cmp(&run));
            let saved: Option<Backup> = u.backups.iter().find(|b| b.version == v.to_string()).cloned();
            let tags = div()
                .id(SharedString::from(format!("version-tags-{v}")))
                .role(Role::Cell)
                .flex()
                .flex_wrap()
                .gap_1()
                .flex_1()
                .min_w_0()
                .when(r.prerelease, |d| {
                    d.child(tag(
                        format!("tag-prerelease-{v}").into(),
                        "pre-release",
                        Tint::Skipped,
                        None,
                        cx,
                    ))
                })
                .when(order.is_eq(), |d| {
                    d.child(tag(
                        format!("tag-installed-{v}").into(),
                        "installed",
                        Tint::Passed,
                        Some(Icon::Check),
                        cx,
                    ))
                })
                .when(saved.is_some(), |d| {
                    d.child(tag(
                        format!("tag-saved-{v}").into(),
                        "data saved",
                        Tint::Running,
                        None,
                        cx,
                    ))
                });
            let action = (!order.is_eq()).then(|| {
                let grace = self.grace.clone();
                let (target, run, backup) = (r.clone(), u.running.clone(), saved.clone());
                let newer = order.is_gt();
                let label = action_text(newer);
                let focus = self
                    .row_focus
                    .borrow_mut()
                    .entry(v)
                    .or_insert_with(|| cx.focus_handle().tab_stop(true))
                    .clone();
                // unlike the Update button, a row button keeps its own focus handle so the dialog can return focus to it
                let shown = focus.contains_focused(window, cx) && window.last_input_was_keyboard();
                div().debug_selector(move || format!("version-action-{v}")).child(
                    tooltip(format!("tip-version-{v}"), blocked.map(SharedString::from))
                        .side(crate::tooltip::Side::Left)
                        .keyboard(shown)
                        .child(
                            button(
                                format!("version-action-{v}"),
                                label,
                                ButtonKind::Plain,
                                ButtonSize::Small,
                            )
                            .track_focus(&focus)
                            .off(blocked.is_some())
                            .on_click(move |_, window, cx| {
                                if newer && backup.is_none() {
                                    grace.update(cx, |g, cx| g.install_version(target.version, false, cx));
                                } else {
                                    crate::switch_dialog::open(
                                        &grace,
                                        target.clone(),
                                        run.clone(),
                                        backup.clone(),
                                        window,
                                        cx,
                                    );
                                }
                            }),
                        ),
                )
            });
            let date = SharedString::from(date_of(&r));
            div()
                .id(SharedString::from(format!("version-row-{v}")))
                .debug_selector(move || format!("version-row-{v}"))
                .role(Role::Row)
                .flex()
                .items_center()
                .gap_4()
                .min_h(px(32.))
                .py_1()
                .border_t_1()
                .border_color(Theme::color(t.line))
                .child(
                    div()
                        .id(SharedString::from(format!("version-name-{v}")))
                        .role(Role::RowHeader)
                        .aria_label(SharedString::from(v.to_string()))
                        .w(px(120.))
                        .flex_none()
                        .font_family(MONO)
                        .font_weight(FontWeight::MEDIUM)
                        .child(v.to_string()),
                )
                .child(
                    div()
                        .id(SharedString::from(format!("version-date-{v}")))
                        .debug_selector(move || format!("version-date-{v}"))
                        .role(Role::Cell)
                        .aria_label(date.clone())
                        .w(px(84.))
                        .flex_none()
                        .text_color(Theme::color(t.muted))
                        .child(date),
                )
                .child(tags)
                .child(
                    div()
                        .id(SharedString::from(format!("version-cell-{v}")))
                        .role(Role::Cell)
                        .w(px(84.))
                        .flex_none()
                        .flex()
                        .justify_end()
                        .children(action),
                )
        });
        div()
            .id("versions")
            .debug_selector(|| "versions".into())
            .role(Role::Table)
            .aria_label(VERSIONS)
            .mt_2()
            .border_b_1()
            .border_color(Theme::color(t.line))
            .text_size(px(METRICS.text_sm.size))
            .children(rows)
    }
}
