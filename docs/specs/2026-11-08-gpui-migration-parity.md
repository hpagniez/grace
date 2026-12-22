---
status: approved
issue: 278
summary: "The checklist of every spec scenario, e2e test and unit test that the GPUI port must prove before it replaces the Electron app"
---

# GPUI migration: parity checklist

Date 2026-11-08. Part of the [GPUI migration guide](2026-11-08-gpui-migration.md). Porting, phase P5 ([plan](../plans/2026-12-04-gpui-p5-updates-release.md)).

This is the list the cut-over is checked against ([guide R3](2026-11-08-gpui-migration.md#r3-what-ported-means)): 594 spec scenarios, 194 end-to-end tests and 1,773 unit and component tests, taken from `develop` at `32a5ef6`, the commit of the go decision. A row is ported when the behaviour it names works in GPUI Grace and a test proves it: fill **Proof** with the test (`crates/…::test_name`, `e2e-uia/…`, a bench measure, or a dated check record for a by-hand check) and tick the box in the PR that ports it. A row that does not apply any more says why, in words, in **Proof**, with `n/a` in the last column; only the owner can accept an `n/a` on a user-facing row.

A spec or e2e test added on `develop` after this date is added here in the same PR, until the cut-over ([guide R9](2026-11-08-gpui-migration.md#r9-while-both-apps-live)).

Phases: P0 foundation ([#279](https://github.com/hpagniez/grace/issues/279)), P1 core ([#280](https://github.com/hpagniez/grace/issues/280)), P2 main screen ([#281](https://github.com/hpagniez/grace/issues/281)), P3 panels ([#282](https://github.com/hpagniez/grace/issues/282)), P4 project setup, watch and debugger ([#283](https://github.com/hpagniez/grace/issues/283)), P5 updates and release ([#284](https://github.com/hpagniez/grace/issues/284)), P6 cut-over ([#285](https://github.com/hpagniez/grace/issues/285)) ([guide](2026-11-08-gpui-migration.md#phases)).

| Phase | Spec scenarios |
|---|---|
| P0 | 80 |
| P1 | 10 |
| P2 | 241 |
| P3 | 130 |
| P4 | 103 |
| P5 | 26 |
| P6 | 4 |

## Spec scenarios

Every `Scenario` of every spec in `docs/specs/` on `develop` at the go decision, in the spec's order. Where two specs disagree, the later spec, and then the current e2e test, describes Grace as it ships ([guide R3](2026-11-08-gpui-migration.md#r3-what-ported-means)).

### WS · Walking skeleton: open, discover, run, watch

[Spec](../specs/2026-10-24-walking-skeleton.md) · [#52](https://github.com/hpagniez/grace/issues/52) [#53](https://github.com/hpagniez/grace/issues/53) [#54](https://github.com/hpagniez/grace/issues/54) [#56](https://github.com/hpagniez/grace/issues/56) [#57](https://github.com/hpagniez/grace/issues/57) [#58](https://github.com/hpagniez/grace/issues/58) [#60](https://github.com/hpagniez/grace/issues/60) [#83](https://github.com/hpagniez/grace/issues/83) · phase P2 · 12 scenarios

| ID | Scenario | Proof in GPUI Grace | Ported |
|---|---|---|---|
| WS-01 | Open a project and see its tests | `grace-e2e/tests/open.rs::open_a_project_and_see_its_tests` | ☑ |
| WS-02 | Maven layout with classpath resources | `grace-e2e/tests/open.rs::maven_layout_with_classpath_resources` | ☑ |
| WS-03 | Syntax error is reported, not hidden | `grace-e2e/tests/open.rs::syntax_error_is_reported_not_hidden` | ☑ |
| WS-04 | Run all with live progress | `grace-e2e/tests/run.rs::run_all_with_live_progress` (the rows turning running, passed and failed) | ☑ |
| WS-05 | Run one outline row | `grace-e2e/tests/run.rs::run_one_outline_row` | ☑ |
| WS-06 | Failure details | `grace-e2e/tests/details.rs::failure_details` (the place, the error with Karate's comment, the 5 steps and a step's log after a run) | ☑ |
| WS-07 | A feature edited outside the app | `grace-e2e/tests/run.rs::a_feature_edited_outside_the_app` | ☑ |
| WS-08 | Cancel leaves nothing behind | `grace-e2e/tests/run.rs::cancel_leaves_nothing_behind` ("slow loop" interrupted) | ☑ |
| WS-09 | Closing the app during a run | `grace-e2e/tests/run.rs::closing_the_app_during_a_run` | ☑ |
| WS-10 | Nothing to run | `grace-e2e/tests/run.rs::nothing_to_run` (the toolbar and the tree's "No feature files found"), `grace::toolbar::tests::the_actions::run_all_is_disabled_with_nothing_to_run` | ☑ |
| WS-11 | Open the HTML report | `grace-e2e/tests/run.rs::report_opens_the_runs_html_report` | ☑ |
| WS-12 | The project is not modified | `grace-e2e/tests/run.rs::the_project_is_not_modified` | ☑ |

### TF · Tag filter: run by tag

[Spec](../specs/2026-10-24-tag-filter.md) · [#55](https://github.com/hpagniez/grace/issues/55) · phase P2 · 11 scenarios

| ID | Scenario | Proof in GPUI Grace | Ported |
|---|---|---|---|
| TF-01 | Chips list the project's tags | `grace-e2e/tests/tags.rs::chips_list_the_projects_tags` | ☑ |
| TF-02 | Include and exclude dim the tree | `grace-e2e/tests/tags.rs::include_and_exclude_dim_the_tree` | ☑ |
| TF-03 | Third click turns a chip off | `grace-e2e/tests/tags.rs::a_third_click_turns_a_chip_off` | ☑ |
| TF-04 | Hide non-matching | `grace-e2e/tests/tags.rs::hide_non_matching_hides_the_other_rows` | ☑ |
| TF-05 | Run all runs only matching tests | `grace-e2e/tests/tags.rs::run_all_runs_only_matching_tests` | ☑ |
| TF-06 | A feature run is filtered | `grace-e2e/tests/tags.rs::a_feature_run_is_filtered` | ☑ |
| TF-07 | A tag removed before a run does not widen it | `grace-e2e/tests/tags.rs::a_tag_removed_before_a_run_does_not_widen_it` | ☑ |
| TF-08 | Part of an outline matches | `grace-e2e/tests/tags.rs::part_of_an_outline_matches` | ☑ |
| TF-09 | Nothing matches | `grace-e2e/tests/tags.rs::nothing_matches` (the counter); Run all disabled: `grace::toolbar::tests` (WS-10) | ☑ |
| TF-10 | The filter survives a restart | `grace-e2e/tests/tags.rs::the_filter_survives_a_restart` | ☑ |
| TF-11 | A tag removed from the project leaves the filter | `grace-e2e/tests/tags.rs::a_tag_removed_from_the_project_leaves_the_filter` | ☑ |

### EV · Environment switcher and run properties

[Spec](../specs/2026-10-25-environment-switcher.md) · [#59](https://github.com/hpagniez/grace/issues/59) · phase P2 · 12 scenarios

| ID | Scenario | Proof in GPUI Grace | Ported |
|---|---|---|---|
| EV-01 | Suggestions come from overlay files and env tags | `grace-e2e/tests/env.rs::suggestions_come_from_overlay_files_and_env_tags`; `grace::env_picker::tests::words::suggests_none_then_the_environments_that_hold_the_text` | ☑ |
| EV-02 | Changing the environment updates the tree | `grace-e2e/tests/env.rs::changing_the_environment_updates_the_tree` | ☑ |
| EV-03 | Changing the environment clears results | `grace-e2e/tests/env.rs::changing_the_environment_clears_results` | ☑ |
| EV-04 | A run uses the environment | `grace-e2e/tests/env.rs::a_run_uses_the_environment` | ☑ |
| EV-05 | An environment without an overlay file | `grace-e2e/tests/env.rs::an_environment_without_an_overlay_file`; `grace::env_picker::tests::says_when_the_environment_has_no_overlay_file` | ☑ |
| EV-06 | Shared and environment properties, environment wins | `grace-e2e/tests/properties.rs::shared_and_environment_properties_environment_wins`; `grace-core::runner::tests::properties::shared_and_env_properties_env_wins` | ☑ |
| EV-07 | A secret is used but never shown | `grace-e2e/tests/properties.rs::a_secret_is_used_but_never_shown` (Windows); `grace-core::runner::tests::properties::a_secret_reaches_the_run_and_is_masked` | ☑ |
| EV-08 | A secret stays off the command line and out of the settings file | `grace-e2e/tests/properties.rs::a_secret_stays_off_the_command_line_and_out_of_the_settings_file` (Windows); `grace-core::runner::tests::properties::the_secret_is_not_on_the_command_line`, `grace-core::runner::tests::properties::settings_never_hold_the_plain_secret` | ☑ |
| EV-09 | Reserved names are refused | `grace-e2e/tests/properties.rs::reserved_names_are_refused`; `grace-core::properties_draft::tests::a_reserved_name_is_an_error_in_any_letter_case` | ☑ |
| EV-10 | An unreadable secret blocks runs | `grace-e2e/tests/properties.rs::an_unreadable_secret_blocks_runs`; `grace-core::runner::tests::properties::an_unreadable_secret_blocks_the_run` | ☑ |
| EV-11 | Settings survive a restart | `grace-e2e/tests/env.rs::the_environment_survives_a_restart`; `grace-e2e/tests/properties.rs::the_properties_survive_a_restart` (Windows) | ☑ |
| EV-12 | The machine's KARATE_ENV is ignored | `grace-e2e/tests/env.rs::the_machines_karate_env_is_ignored` | ☑ |

### HI · HTTP inspector

[Spec](../specs/2026-10-25-http-inspector.md) · [#62](https://github.com/hpagniez/grace/issues/62) · phase P3 · 11 scenarios

| ID | Scenario | Proof in GPUI Grace | Ported |
|---|---|---|---|
| HI-01 | Every call of a run is listed and grouped | `grace-e2e/tests/http.rs::reading_the_calls_of_one_run_all` ("HTTP (13)", the seven chips and their counts); `grace::http::tests::shows_every_group_chip_with_its_count`, `grace_core::http_list::tests::group_counts_counts_every_group_zeros_included` | ☑ |
| HI-02 | Showing only the calls that went wrong | `grace-e2e/tests/http.rs::reading_the_calls_of_one_run_all` (4xx, 5xx and No response: 6 calls, none 2xx or 3xx; All turns them off); `grace::http::tests::filters_by_the_chosen_groups` | ☑ |
| HI-03 | The tree selection narrows the list | `grace-e2e/tests/http.rs::reading_the_calls_of_one_run_all` ("retry": three 404s reading "attempt 1 of 3" to "attempt 3 of 3", "HTTP (3)"); `grace::http::tests::narrows_to_the_tree_selection` | ☑ |
| HI-04 | A call's request and response | `grace-e2e/tests/http.rs::reading_the_calls_of_one_run_all` (the xml call: its heading "POST …/echo", "200 · 2xx Success", the indented body); `grace::http::call_details::tests::shows_the_selected_call`, `indents_an_xml_body_and_leaves_out_what_the_call_lacks`; `grace_core::http_list::tests::call_text::shows_headers_and_an_indented_body_under_request_and_response` | ☑ |
| HI-05 | A call made in a called feature | `grace-e2e/tests/http.rs::a_call_made_in_a_called_feature` (one POST, 201, "via tests/common/create-user.feature:8") | ☑ |
| HI-06 | A shared setup call shows under the scenario Karate ran it in | `grace-e2e/tests/http.rs::reading_the_calls_of_one_run_all` ("first": one POST, 201, via the helper; "second": "No HTTP calls in second") | ☑ |
| HI-07 | A call that got no response | `grace-e2e/tests/http.rs::reading_the_calls_of_one_run_all` ("refused": "no status", its error, "No response", Copy as cURL off); `grace::http::call_details::tests::shows_a_call_with_no_response`, `has_no_heading_with_nothing_under_it`; `grace_core::http_list::tests::call_text::a_call_with_no_response_shows_its_request_and_its_error` | ☑ |
| HI-08 | Copy as cURL | `grace-e2e/tests/http.rs::copy_a_call_as_curl` ("ok": the clipboard seam got `curl -X GET 'http://localhost:…'` with `User-Agent` and none of `Host`, `Content-Length`, `Connection`; the call with no request first: its button is off and copies nothing); `grace::http::call_details::tests::copies_the_call_as_curl` (the button reads "Copied" for two seconds), `does_not_carry_copied_over_to_another_call`; `grace_core::http_list::tests::call_text::copies_the_call_as_curl_none_without_a_url` | ☑ |
| HI-09 | A secret never shows in a call | `grace-e2e/tests/http.rs::a_secret_never_shows_in_a_call` (a secret property sent in `X-Token`: the call reads `X-Token: ****`, the clipboard seam got `-H 'X-Token: ****'`, the window's tree never holds the secret; Windows only, Linux has no secret storage, guide R5.3); `grace::http::call_details::tests::added::shows_and_copies_a_masked_secret_never_the_secret` | ☑ |
| HI-10 | Clicking a test gives the details pane back | `grace-e2e/tests/http.rs::reading_the_calls_of_one_run_all` ("ok" clicked in the tree: Copy as cURL gone, "tests/http.feature:6", its four steps); `grace::http::call_details::tests::gives_the_pane_back_to_the_node`, `gives_the_pane_back_to_the_node_when_a_new_run_empties_its_calls` | ☑ |
| HI-11 | A run of one test replaces only its calls | `grace-e2e/tests/http.rs::a_run_of_one_test_replaces_only_its_calls` (the tab open through the run, "HTTP (13)" after it); `grace::http::tests::shows_the_new_calls_in_place_when_a_tests_calls_are_replaced` | ☑ |

### RH · Run history

[Spec](../specs/2026-10-25-run-history.md) · [#61](https://github.com/hpagniez/grace/issues/61) · phase P3 · 13 scenarios

| ID | Scenario | Proof in GPUI Grace | Ported |
|---|---|---|---|
| RH-01 | A run appears in the history | `grace-e2e/tests/history.rs::a_run_appears_in_the_history` (Run all of the clean project: "Today …", "All", "8 passed, 1 failed of 9", a duration, Report, Re-run and Re-run failed on); `grace_core::history_list::tests::row_text::lists_runs_with_labels`; `grace::history::tests::lists_a_row_per_run_with_its_labels` | ☑ |
| RH-02 | History survives a restart | `grace-e2e/tests/history.rs::history_survives_a_restart` (two seeded runs after a restart, newest first: the top row's Report opens the newest run's `karate-summary.html`); `grace_core::history::tests::list_history` | ☑ |
| RH-03 | A cancelled run is listed without a report | `grace-e2e/tests/history.rs::a_cancelled_run_is_listed_without_a_report` ("Cancelled, 0 passed, 0 failed of 1", Report off, Re-run on; the checks of a button's state on Windows); `grace_core::runner::tests::history::a_cancelled_run_is_recorded_as_cancelled_with_not_run_for_tests_that_never_started` | ☑ |
| RH-04 | Re-run failed runs only the failed tests | `grace-e2e/tests/history.rs::re_run_failed_runs_only_the_failed_tests` (the toolbar's Re-run failed after `flag.json` is fixed: "Failed tests of Today …", "1 passed, 1 failed of 2", so two tests were selected, and "fixable" passes); `grace_core::runner::tests::rerun::rerun_failed_runs_only_the_failed_tests_that_can_run` (which tests go pending) | ☑ |
| RH-05 | A failed dynamic row is skipped | `grace-e2e/tests/history.rs::a_failed_dynamic_row_is_skipped` (the notice "1 failed row of a dynamic Examples table can't be run alone. Run its outline.", "0 passed, 2 failed of 2"); `grace_core::runner::tests::rerun::rerun_failed_runs_only_the_failed_tests_that_can_run` | ☑ |
| RH-06 | Re-run switches back to the run's environment and filter | `grace-e2e/tests/history.rs::re_run_switches_back_to_the_runs_environment_and_filter` (Env "qa" and "@smoke" back after "(none)" and a cleared filter, one test run); `grace_core::runner::tests::rerun::rerun_switches_environment_and_filter_back`. The plan's "confirmation" is the switch itself: no dialog asks (plan, slice 5) | ☑ |
| RH-07 | Cancelling the environment switch of a re-run runs nothing | `grace-e2e/tests/history.rs::cancelling_the_environment_switch_of_a_re_run_runs_nothing` (Env still empty, no Java, one run folder); `grace_core::runner::tests::rerun::cancel_during_a_re_runs_environment_switch_runs_nothing` | ☑ |
| RH-08 | A re-run of a test that no longer exists | `grace-e2e/tests/history.rs::a_re_run_of_a_test_that_no_longer_exists` ("The tests of this run no longer exist", nothing runs); `grace_core::runner::tests::rerun::rerun_of_a_deleted_test_says_the_tests_of_this_run_no_longer_exist` | ☑ |
| RH-09 | Only the 20 newest runs are kept | `grace-e2e/tests/history.rs::only_the_20_newest_runs_are_kept` (20 seeded, one more run: 20 rows, the oldest folder gone); `grace_core::runner::tests::history::retention_keeps_20`, `grace_core::history::tests::prune_history::keeps_the_20_newest_names_invalid_ones_included` | ☑ |
| RH-10 | Clear history | `grace-e2e/tests/history.rs::clear_history` (the dialog's words with the count, Delete: "No runs yet…", "History (0)", no run folder, the toolbar Report and Re-run failed off); `grace::history::tests::clear::*`; `grace_core::runner::tests::history::clear_history_deletes_the_runs_and_emits_an_empty_history` | ☑ |
| RH-11 | A damaged run file does not hide the others | `grace-e2e/tests/history.rs::a_damaged_run_file_does_not_hide_the_others` ("History (2)" after a restart, 2 rows); `grace_core::history::tests::list_history::skips_invalid_and_unknown_version_files` | ☑ |
| RH-12 | A secret never reaches the history files | `grace-e2e/tests/history.rs::a_secret_never_reaches_the_history_files` (Windows only, which has the secret storage, guide R5.3: `run.json` holds `"env":"qa"` and not the secret); `grace_core::runner::tests::history::run_json_holds_no_secret` | ☑ |
| RH-13 | History actions wait for the runner | `grace-e2e/tests/history.rs::history_actions_wait_for_the_runner` (every row button, Clear history and the toolbar's Re-run failed off during a run on the History tab, on again after it; Windows for the state); `grace::history::tests::every_action_is_off_while_the_runner_is_busy_or_a_run_is_active`, `grace_core::history_list::tests::actions` | ☑ |

### FL · Flaky tests

[Spec](../specs/2026-10-26-flaky-tests.md) · [#66](https://github.com/hpagniez/grace/issues/66) · phase P3 · 9 scenarios

| ID | Scenario | Proof in GPUI Grace | Ported |
|---|---|---|---|
| FL-01 | A test that flips with no change is marked flaky | `grace-e2e/tests/flaky.rs::a_test_that_flips_with_no_change_is_marked_flaky` | ☑ |
| FL-02 | A fix in the project is not flaky | `grace-e2e/tests/flaky.rs::a_fix_in_the_project_is_not_flaky` | ☑ |
| FL-03 | Different environments are not compared | `grace-e2e/tests/flaky.rs::different_environments_are_not_compared`; `grace::flaky_proof::tests::puts_a_box_per_environment_the_one_in_force_first` | ☑ |
| FL-04 | The proof opens a run's report | `grace-e2e/tests/flaky.rs::the_proof_opens_a_runs_report`; `grace::flaky_proof::tests::opens_a_runs_report_only_when_it_has_one_and_the_runner_is_idle` | ☑ |
| FL-05 | The mark stays on its test when the tree changes | `grace-e2e/tests/flaky.rs::the_mark_stays_on_its_test_when_the_tree_changes` | ☑ |
| FL-06 | Marks survive a restart | `grace-e2e/tests/flaky.rs::marks_survive_a_restart` | ☑ |
| FL-07 | Clear history removes the marks | `grace-e2e/tests/flaky.rs::clear_history_removes_the_marks` | ☑ |
| FL-08 | A file saved during a run does not count (unit) | `grace-core::runner::tests::fingerprint::a_file_saved_during_a_run_stores_no_fingerprint`, `different_walks_store_no_fingerprint` | ☑ |
| FL-09 | Runs without a fingerprint prove nothing (unit) | `grace-core::flaky::tests::find_flaky::a_null_fingerprint_proves_nothing` | ☑ |

### TC · Thread count

[Spec](../specs/2026-10-26-thread-count.md) · [#63](https://github.com/hpagniez/grace/issues/63) · phase P2 · 17 scenarios

| ID | Scenario | Proof in GPUI Grace | Ported |
|---|---|---|---|
| TC-01 | A project with no saved count runs with 1 thread | `grace-e2e/tests/threads.rs::a_project_with_no_saved_count_runs_with_1_thread` | ☑ |
| TC-02 | Run all uses the count in the box | `grace-e2e/tests/threads.rs::run_all_uses_the_count_in_the_box` | ☑ |
| TC-03 | A single test's run uses the count | `grace-e2e/tests/threads.rs::a_single_tests_run_uses_the_count` | ☑ |
| TC-04 | Re-run failed uses the current count, not the run's | `grace-e2e/tests/threads.rs::rerun_failed_uses_the_current_count`; `grace-core::runner::tests::threads::re_run_uses_the_current_count_not_the_runs` | ☑ |
| TC-05 | The box overrides the thread count of a karate-pom.json | `grace-e2e/tests/threads.rs::the_box_starts_from_karate_pom_json_and_the_persons_count_wins` | ☑ |
| TC-06 | The box is disabled while a run is going | `grace-e2e/tests/threads.rs::the_box_is_disabled_while_a_run_is_going`; `grace::threads_box::tests::disabled_while_busy_and_sends_nothing` | ☑ |
| TC-07 | Typing a number sends it once (unit) | `grace::threads_box::tests::sends_a_committed_value_once` | ☑ |
| TC-08 | Discovery passes one thread (unit) | `grace-core::runner::tests::threads::a_run_passes_the_count_and_discovery_passes_1` | ☑ |
| TC-09 | The count is saved per project | `grace-e2e/tests/threads.rs::the_count_is_saved_per_project`; `grace-core::runner::tests::threads::restores_the_count_on_open_per_project` | ☑ |
| TC-10 | A value out of range is refused | `grace-e2e/tests/threads.rs::a_value_out_of_range_is_refused`; `grace::threads_box::tests::a_refused_value_stays_until_the_runner_resends_its_count` | ☑ |
| TC-11 | Main refuses a count that is not a whole number from 1 to 32 (unit) | `grace-core::runner::tests::threads::refuses_a_count_that_is_not_a_whole_number_from_1_to_32` | ☑ |
| TC-12 | The count is refused while busy (unit) | `grace-core::runner::tests::threads::rejects_a_change_while_busy` | ☑ |
| TC-13 | Saving the count keeps the other settings (unit) | `grace-core::settings::tests::thread_count::saving_the_count_keeps_the_other_settings` | ☑ |
| TC-14 | A malformed saved count loads as 1 (unit) | `grace-core::settings::tests::thread_count::a_malformed_saved_count_*_loads_as_1` (5 values), `an_unreadable_file_loads_as_1` | ☑ |
| TC-15 | A reloaded window shows the count (unit) | `grace::threads_box::tests::a_new_box_shows_the_count_in_force` (no reload in GPUI Grace: a new box reads the state the runner left) | ☑ |
| TC-16 | A run stored before F12 has no thread count (unit) | `grace-core::model::history::tests::parse_run_record::reads_a_record_stored_before_f12_as_no_thread_count` | ☑ |
| TC-17 | A run.json with a malformed thread count is dropped (unit) | `grace-core::model::history::tests::parse_run_record::rejects_bad_shapes` (`threads` 0, "2", 1.5) | ☑ |

### UP · UI polish

[Spec](../specs/2026-10-26-ui-polish.md) · [#82](https://github.com/hpagniez/grace/issues/82) [#87](https://github.com/hpagniez/grace/issues/87) [#88](https://github.com/hpagniez/grace/issues/88) [#89](https://github.com/hpagniez/grace/issues/89) [#90](https://github.com/hpagniez/grace/issues/90) [#91](https://github.com/hpagniez/grace/issues/91) · phase P2 · 20 scenarios

| ID | Scenario | Proof in GPUI Grace | Ported |
|---|---|---|---|
| UP-01 | The bottom panel starts at its default height | `grace-e2e/tests/panel.rs::the_bottom_panel_starts_at_its_default_height`; `bottom_panel::tests::splitter::starts_at_the_default_height` | ☑ |
| UP-02 | Dragging the splitter resizes the bottom panel | `bottom_panel::tests::splitter::dragging_resizes_within_the_limits_and_saves_on_release` (GPUI's simulated pointer; a real drag by hand, PR 6) | ☑ |
| UP-03 | The splitter works from the keyboard | `grace-e2e/tests/panel.rs::the_splitter_works_from_the_keyboard`; `bottom_panel::tests::splitter::the_keys_step_and_jump_and_save` | ☑ |
| UP-04 | The panel stays within its limits | `panel_height::tests`; `bottom_panel::tests::splitter::dragging_resizes_within_the_limits_and_saves_on_release`; `grace-e2e/tests/panel.rs::a_saved_height_taller_than_the_window_is_clamped_at_start` | ☑ |
| UP-05 | The window cannot get too short for the layout | `grace::window::MIN_SIZE` (760 × 480) and the main area's `min_h(MAIN_MIN)`; `bottom_panel::tests::splitter::a_smaller_window_shrinks_the_panel_without_forgetting_its_height` | ☑ |
| UP-06 | The height survives a restart | `grace-e2e/tests/panel.rs::the_height_survives_a_restart`; `settings::tests::panel_height` | ☑ |
| UP-07 | A smaller window shrinks the panel without forgetting its height | `bottom_panel::tests::splitter::a_smaller_window_shrinks_the_panel_without_forgetting_its_height` | ☑ |
| UP-08 | A bad saved height falls back to the default | `grace-e2e/tests/panel.rs::a_bad_saved_height_falls_back_to_the_default`; `settings::tests::panel_height` | ☑ |
| UP-09 | Open… starts in the last project's parent folder | `grace-e2e/tests/open.rs::open_starts_in_the_last_projects_parent_folder` | ☑ |
| UP-10 | Open… with no last project | `grace-e2e/tests/open.rs::open_with_no_last_project` | ☑ |
| UP-11 | The last project folder was deleted | `grace-e2e/tests/open.rs::the_last_project_folder_was_deleted` | ☑ |
| UP-12 | The Windows folder dialog shows the siblings (by hand) | [the P2 exit check](../checks/2026-11-10-gpui-p2-exit.md): opens in the parent folder with the siblings listed, modal | ☑ |
| UP-13 | Cursors match what a control does | `grace::elements::tests::a_button_shows_the_hand_and_a_disabled_one_the_not_allowed_sign`, `grace::tree::tests::a_rows_run_button_shows_the_hand`; by hand in the P2 exit check and [the P2 recheck](../checks/2026-11-10-gpui-p2-recheck.md): the hand on buttons, labels and a row's Run button, not-allowed on a control turned off, the text cursor in the boxes | ☑ |
| UP-14 | The busy cursor while running | No busy cursor in GPUI Grace: GPUI has none, and adding one to the Windows patch is more stack to carry; the progress bar, the status bar and the running marks show the run ([P2 plan, Redesigns](../plans/2026-11-09-gpui-p2-main-screen.md#redesigns)). Accepted by the owner, 2026-11-12 | n/a |
| UP-15 | Scroll areas get thin themed scrollbars | `grace::theme::tests::scrollbars_are_thin_themed_and_always_shown` (the tree, details, console and lists; History and HTTP with phase P3) | ☑ |
| UP-16 | Scrollbars look right and are easy to use (by hand) | [the P2 exit check](../checks/2026-11-10-gpui-p2-exit.md): the tree in dark, thin thumb, hover and drag | ☑ |
| UP-17 | The window opens painted in the app's theme | `grace-e2e/tests/appearance.rs::follow_windows_is_the_default`, `grace-e2e/tests/appearance.rs::a_saved_dark_is_in_force_at_start` (the ground in each theme); the window shows once its first frame is drawn (#90) | ☑ |
| UP-18 | No white flash (by hand) | [the P2 exit check](../checks/2026-11-10-gpui-p2-exit.md): 10 starts, 5 dark and 5 light, no white or wrong-theme frame (Windows' own theme switch is for a person) | ☑ |
| UP-19 | The window appears even if the page fails (by hand) | n/a: GPUI Grace draws its window itself and has no page that could fail ([the P2 exit check](../checks/2026-11-10-gpui-p2-exit.md)) | ☑ |
| UP-20 | A second launch brings the window up (by hand) | [the P2 exit check](../checks/2026-11-10-gpui-p2-exit.md): while the first window starts and while it is minimised | ☑ |

### WB · Window bounds

[Spec](../specs/2026-10-26-window-bounds.md) · [#92](https://github.com/hpagniez/grace/issues/92) · phase P2 · 18 scenarios

| ID | Scenario | Proof in GPUI Grace | Ported |
|---|---|---|---|
| WB-01 | The window comes back where it was | `grace-e2e/tests/window.rs::the_window_comes_back_where_it_was` | ☑ |
| WB-02 | A maximized window comes back maximized | `grace-e2e/tests/window.rs::a_maximized_window_comes_back_maximized` (Windows only: Xvfb has no window manager to maximize) | ☑ |
| WB-03 | A move by the person is saved before the app closes | `grace-e2e/tests/window.rs::a_move_by_the_person_is_saved_before_the_app_closes` | ☑ |
| WB-04 | The saved state keeps the other settings (unit) | `grace-core::settings::tests::window_state::saving_the_window_keeps_the_other_settings` | ☑ |
| WB-05 | A window closed while minimized opens normal | `grace-e2e/tests/window.rs::a_window_closed_while_minimized_opens_normal` (Windows only: Xvfb has no window manager to maximize) | ☑ |
| WB-06 | A failed save does not stop the app from closing | `grace-e2e/tests/window.rs::a_failed_save_does_not_stop_the_app_from_closing` | ☑ |
| WB-07 | A cut-off save leaves the old settings whole (unit) | `grace-core::settings::tests::window_state::a_failed_rename_leaves_the_file_as_it_was` | ☑ |
| WB-08 | A short saved window is held at the minimum height | `grace::window::tests::a_short_saved_window_is_held_at_the_minimum_height` | ☑ |
| WB-09 | A broken saved state opens the window as on a first start | `grace-core::settings::tests::window_state::load_window_state_reads_a_broken_state_as_nothing_saved`, `grace::window::tests::a_broken_or_missing_state_opens_as_on_a_first_start` | ☑ |
| WB-10 | A window partly off the screen is pulled onto it | `grace-e2e/tests/window.rs::a_window_partly_off_the_screen_is_pulled_onto_it` | ☑ |
| WB-11 | A window bigger than the screen is shrunk to fit | `grace-e2e/tests/window.rs::a_window_bigger_than_the_screen_is_shrunk_to_fit` | ☑ |
| WB-12 | A window on a screen that is gone opens on the main screen | `grace::window::tests::a_window_on_a_screen_that_is_gone_opens_on_the_main_screen` | ☑ |
| WB-13 | A maximized window on a screen that is gone opens maximized on the main screen | `grace::window::tests::a_window_on_a_screen_that_is_gone_opens_on_the_main_screen` (the maximized case) | ☑ |
| WB-14 | Placement on two screens (unit) | `grace-core::window::tests` (13 tests: two screens, edges, flush, shrink) | ☑ |
| WB-15 | Two screens (by hand) | #317; [the P2 exit check](../checks/2026-11-10-gpui-p2-exit.md): bounds and maximized on screen 2 | ☑ |
| WB-16 | The second screen is gone (by hand) | #317; [the P2 exit check](../checks/2026-11-10-gpui-p2-exit.md): passes with saved bounds where no screen is. By hand on the owner's PC on 2026-11-11, the release build of `develop` at 029a401: with the screen Grace was on unplugged, Grace came back on another screen | ☑ |
| WB-17 | Partly off the screen (by hand) | #317; [the P2 exit check](../checks/2026-11-10-gpui-p2-exit.md) | ☑ |
| WB-18 | A snapped window (by hand) | `grace::window::tests::a_snapped_window_saves_where_it_is_and_a_maximized_or_minimized_one_its_normal_bounds` (#318); [the P2 recheck](../checks/2026-11-10-gpui-p2-recheck.md): a Win+Left snap on the main screen and a Win+Right snap on the second reopen exactly where they were over 3 restarts, and a normal window does not drift | ☑ |
| WB-19 | A first window on a small screen fits it whole, title bar included, as Electron's `BrowserWindow` fits its window to the work area (#346) | `grace-e2e/tests/window.rs::a_first_window_keeps_its_title_bar_on_the_screen` (Windows: CI's screen is 1024×768) | ☑ |

### BD · Bundled dependency updates

[Spec](../specs/2026-10-27-bundled-dependency-updates.md) · [#84](https://github.com/hpagniez/grace/issues/84) · phase P0 · 14 scenarios

The vendor pipeline is tooling and stays in Node ([guide](2026-11-08-gpui-migration.md#goals-non-goals-anti-goals), non-goal). It serves both apps: GPUI Grace's tests, e2e and package take the same pins from `scripts/vendor.json`.

| ID | Scenario | Proof in GPUI Grace | Ported |
|---|---|---|---|
| BD-01 | Nothing new, nothing opened | `scripts/bump-vendor.test.ts` pickKarate "keeps 2.1.4 when v2.1.4 is the newest", pickJre "keeps the pin when Adoptium's latest is the pinned build", bump "leaves an up-to-date JRE alone" | ☑ |
| BD-02 | A new Karate release opens a draft PR | `scripts/bump-vendor.test.ts` bump "bumps Karate and its LICENSE, and nothing else"; `scripts/bump-pr.test.ts` openBumpPr "commits, pushes, opens the draft and supersedes the older bot-only draft", titleFor, runCommandStatus, prBody "lists what a Karate reviewer must check" | ☑ |
| BD-03 | A new JRE opens its own PR | `scripts/bump-vendor.test.ts` pickJre "picks a newer build with Adoptium's link and checksum"; `scripts/bump-pr.test.ts` prBody "links the Adoptium release for a JRE bump" | ☑ |
| BD-04 | Marking the PR ready runs full CI | `test.yml`'s `rust` job keys its `vendor` cache on `scripts/vendor.json` and fetches the new pins with `scripts/fetch-vendor.mjs`, so a bump PR runs `grace-core`'s real-Java tests and GPUI Grace's Linux e2e on them; Windows e2e on a run by hand. Electron Grace's e2e on a bump PR follows ADR 0017 (by hand or into `main`) | ☑ |
| BD-05 | A handled version is not opened again | `scripts/bump-pr.test.ts` openBumpPr "stops when the version's branch already has a PR" (`--state all`: open or closed) | ☑ |
| BD-06 | A pushed branch without a PR gets its PR | `scripts/bump-pr.test.ts` openBumpPr "opens the missing PR of a branch already pushed, without committing" | ☑ |
| BD-07 | A newer version supersedes a bot-only draft | `scripts/bump-pr.test.ts` supersedePlan "closes only older bot-only drafts of the same dependency", openBumpPr "commits, pushes, opens the draft and supersedes the older bot-only draft" | ☑ |
| BD-08 | An older bump PR with a person's work stays open | `scripts/bump-pr.test.ts` supersedePlan "closes only older bot-only drafts of the same dependency", prBody "says unknown, check by hand, and names kept PRs" | ☑ |
| BD-09 | Versions that are never picked (unit) | `scripts/bump-vendor.test.ts` pickKarate "keeps 2.1.4 when …" (the newest, an older one, a new major, a pre-release, a draft, a release candidate tag) | ☑ |
| BD-10 | Numbers compare as numbers (unit) | `scripts/bump-vendor.test.ts` compareVersions "compares part by part as numbers", pickKarate "picks the highest by number, not by text" | ☑ |
| BD-11 | Missing data fails and changes nothing (unit) | `scripts/bump-vendor.test.ts` pickKarate "fails when the jar asset is missing", "fails when the jar has no sha256 digest", pickJre "fails without a checksum", bump "fails and changes nothing when the releases API answers 500" | ☑ |
| BD-12 | npm run vendor follows a changed pin (by hand) | [Check record](../checks/2026-10-27-bundled-dependency-updates.md), by hand 1; `scripts/fetch-vendor.test.ts` verifySha256. GPUI Grace's package takes the same `vendor/`: `cargo xtask package-gpui`'s `package_gpui::tests::refuses_without_the_vendored_files_and_says_how_to_get_them` | ☑ |
| BD-13 | The bump script reproduces today's pins (by hand) | [Check record](../checks/2026-10-27-bundled-dependency-updates.md), by hand 2 | ☑ |
| BD-14 | First real run after merge (by hand) | [Check record](../checks/2026-10-27-bundled-dependency-updates.md), Still needs a person 2: passed on 2026-10-28 (PR #35). The workflow has not changed since; its bump PRs now also run the `rust` job (BD-04) | ☑ |

### CB · Console banner

[Spec](../specs/2026-10-27-console-banner.md) · [#75](https://github.com/hpagniez/grace/issues/75) · phase P2 · 13 scenarios

| ID | Scenario | Proof in GPUI Grace | Ported |
|---|---|---|---|
| CB-01 | No project open | `banner::tests::asks_for_a_project_with_none_open`; `console::tests::banner::says_what_the_app_is_doing` | ☑ |
| CB-02 | A project is open and nothing has run | `banner::tests::is_ready_with_a_project_and_nothing_running`; `grace-e2e/tests/console.rs::open_run_and_run_again` ("Ready.") | ☑ |
| CB-03 | One scenario in one feature | `banner::tests::uses_the_singular_for_one_of_each` | ☑ |
| CB-04 | A project with no tests | `banner::tests::says_when_there_are_no_tests` | ☑ |
| CB-05 | Finding tests for the first time | `banner::tests::says_it_is_finding_tests_while_busy_with_no_tree`, `is_finding_while_busy_and_no_run_is_active` | ☑ |
| CB-06 | Discovery failed | `banner::tests::points_at_the_tree_after_a_discovery_error` | ☑ |
| CB-07 | Nothing to run | `banner::tests::has_no_state_line_when_run_all_has_nothing_to_run` | ☑ |
| CB-08 | The cursor stays still with reduced motion | `console::tests::banner::the_cursor_blinks_only_while_grace_works_and_never_with_reduced_motion` | ☑ |
| CB-09 | A run starts and Karate has not printed yet | `banner::tests::is_starting_once_a_run_is_active_and_karate_has_not_printed` | ☑ |
| CB-10 | The banner survives the line cap | `console::tests::lines::keeps_the_banner_above_the_lines_past_the_line_cap` | ☑ |
| CB-11 | Open, run and run again (e2e) | `grace-e2e/tests/console.rs::open_run_and_run_again` | ☑ |
| CB-12 | The console is darker than the window in dark mode (e2e) | [the P2 exit check](../checks/2026-11-10-gpui-p2-exit.md): console `#0b0d11` on `#101217` in dark, as in Electron Grace | ☑ |
| CB-13 | The banner names the pinned versions | `console::tests::banner::names_the_pinned_versions`; `grace-e2e/tests/console.rs::open_run_and_run_again` | ☑ |

### HS · Home screen

[Spec](../specs/2026-10-27-home-screen.md) · [#78](https://github.com/hpagniez/grace/issues/78) · phase P2 · 24 scenarios

| ID | Scenario | Proof in GPUI Grace | Ported |
|---|---|---|---|
| HS-01 | A first start shows the home screen | `grace-e2e/tests/home.rs::a_first_start_shows_the_home_screen`, `grace::home::tests::a_first_start_shows_the_home_screen_without_a_list` | ☑ |
| HS-02 | Opening a folder from the home screen | `grace-e2e/tests/home.rs::opening_a_folder_from_the_home_screen` | ☑ |
| HS-03 | The last project opens at start without the home screen | `grace-e2e/tests/home.rs::the_last_project_opens_at_start_without_the_home_screen` | ☑ |
| HS-04 | Opening with no project open shows the project view, not home (unit) | `grace-core::state::tests::reduce::home_screen::an_opening_event_sets_opening_and_loaded_and_null_clears_opening`, `grace-core::runner::tests::home::open_emits_opening_around_the_discovery` | ☑ |
| HS-05 | No home screen flash at start (by hand) | `grace-e2e/tests/home.rs::the_last_project_opens_at_start_without_the_home_screen` (no frame of the home screen on the way; the window draws the ground alone until the runner says what is open) | ☑ |
| HS-06 | A slow network folder does not hold up the home screen (unit) | `grace-core::recent::tests::check_recent::a_folder_that_does_not_answer_within_the_time_bound_counts_as_existing` | ☑ |
| HS-07 | Removing the missing last project forgets it (unit) | `grace-core::settings::tests::recent_projects::remove_recent_project_drops_the_row_and_a_matching_last_project` | ☑ |
| HS-08 | A missing last project shows the home screen | `grace-e2e/tests/home.rs::a_missing_last_project_shows_the_home_screen` | ☑ |
| HS-09 | A failed open from the home screen goes back to it (unit) | `grace-core::runner::tests::home::a_failed_open_from_the_home_screen_changes_nothing` | ☑ |
| HS-10 | A dry-run error still opens the project | `grace-e2e/tests/home.rs::a_dry_run_error_still_opens_the_project` | ☑ |
| HS-11 | Reopening a folder from the list | `grace-e2e/tests/home.rs::reopening_a_folder_from_the_list` | ☑ |
| HS-12 | The folder dialog starts next to the newest existing folder | `grace-e2e/tests/home.rs::the_folder_dialog_starts_next_to_the_newest_existing_folder`; on Windows the Shell dialog's `SetFolder` (`grace::seams`), checked by hand in PR 6 | ☑ |
| HS-13 | Removing a row | `grace-e2e/tests/home.rs::removing_a_row` | ☑ |
| HS-14 | The list works from the keyboard | `grace-e2e/tests/home.rs::the_list_works_from_the_keyboard` | ☑ |
| HS-15 | The home screen follows the dark theme (by hand) | [the P2 exit check](../checks/2026-11-10-gpui-p2-exit.md) | ☑ |
| HS-16 | Home closes the project and survives a restart | `grace-e2e/tests/home.rs::home_closes_the_project_and_survives_a_restart` | ☑ |
| HS-17 | Home is disabled during a run | `grace-e2e/tests/home.rs::home_is_disabled_during_a_run`, `grace::console::tests::lines::a_closed_project_clears_the_lines_with_none_dropped` | ☑ |
| HS-18 | Main refuses to close a busy project (unit) | `grace-core::runner::tests::home::close_is_refused_while_busy` | ☑ |
| HS-19 | A reload after Home stays home | GPUI Grace has no page to reload: the window is drawn from the state, so Home stays until the state changes. Home surviving a restart: `grace-e2e/tests/home.rs::home_closes_the_project_and_survives_a_restart` | n/a |
| HS-20 | The list keeps the 10 newest folders (unit) | `grace-core::settings::tests::recent_projects::keeps_the_10_newest_folders` | ☑ |
| HS-21 | The same folder in another case is one entry (unit) | `grace-core::settings::tests::recent_projects::same_folder_with_a_trailing_separator_or_another_case_is_one_entry` | ☑ |
| HS-22 | A broken list reads as what can be kept (unit) | `grace-core::settings::tests::recent_projects::a_broken_list_reads_as_what_can_be_kept` | ☑ |
| HS-23 | A failed list save keeps the project open (unit) | `grace-core::runner::tests::home::a_failed_list_save_keeps_the_project_open` | ☑ |
| HS-24 | A path not in the list is refused | No renderer and no IPC: the view calls the project code itself, and only the home list's own rows open a recent project | n/a |

### AU · App updates

[Spec](../specs/2026-10-28-app-updates.md) · [#77](https://github.com/hpagniez/grace/issues/77) · phase P5 · 26 scenarios

| ID | Scenario | Proof in GPUI Grace | Ported |
|---|---|---|---|
| AU-01 | The version is always visible | `grace-e2e/tests/updates.rs::the_status_bar_shows_the_version_on_every_view`; `status_bar::tests::updates` | ☑ |
| AU-02 | Out of date on the pre-release channel | `grace-e2e/tests/updates.rs::out_of_date_on_the_pre_release_channel_shows_the_marker`; `status_bar::tests::updates` | ☑ |
| AU-03 | Nothing newer on the stable channel | `status_bar::tests::updates` (no marker without a newer version); `grace-e2e/tests/updates.rs::the_status_bar_shows_the_version_on_every_view` (none on the project) | ☑ |
| AU-04 | Default channel follows the running version | `grace::settings::tests::updates::the_settings::selects_the_channel_the_settings_hold`; `grace-e2e/tests/updates.rs::the_default_channel_follows_the_running_version` | ☑ |
| AU-05 | Startup modal | `update_modal::tests`; `grace-e2e/tests/updates.rs::skipping_a_version_keeps_the_marker_but_not_the_modal` (text, focus) | ☑ |
| AU-06 | Skipping a version | `update_modal::tests::skip_this_version_saves_it_and_closes`; `grace-e2e/tests/updates.rs::skipping_a_version_keeps_the_marker_but_not_the_modal` | ☑ |
| AU-07 | A newer version after a skip | `grace-e2e/tests/updates.rs::a_newer_version_after_a_skip_shows_the_modal_again` | ☑ |
| AU-08 | Closing the modal without a choice | `update_modal::tests::escape_closes_it_and_saves_nothing`; `grace-e2e/tests/updates.rs::closing_the_modal_without_a_choice_asks_again` | ☑ |
| AU-09 | Auto-update skips the modal | `updates::updater::tests::auto_update_installs_instead_of_prompting_r5_2`; `update_modal::tests::gives_way_to_the_progress_dialog`; `update_progress::tests::is_closed_until_an_install_is_under_way` | ☑ |
| AU-10 | No network when the startup check is off | `grace-e2e/tests/updates.rs::no_network_when_the_startup_check_is_off` (Windows) | ☑ |
| AU-11 | A failed check is quiet | `grace-e2e/tests/updates.rs::a_failed_check_is_quiet` (slice 7); `grace-e2e/tests/updates.rs::a_failed_check_shows_its_reason_in_the_settings` (the reason in Settings, no modal); `grace::settings::tests::updates::the_settings::shows_a_failed_checks_reason_with_the_last_good_check` | ☑ |
| AU-12 | Invalid releases are ignored | `grace_core::model::updates::tests` (`parse_releases`: `ignores_other_assets_next_to_the_zip`, `ignores_anything_that_is_not_an_array_of_objects`), so the table lists only what it keeps: `grace::settings::tests::updates::the_version_table::lists_the_releases_on_the_channel_and_the_running_version_newest_first` | ☑ |
| AU-13 | Version list | `grace::settings::tests::updates::the_version_table`; `grace-e2e/tests/updates.rs::the_version_list_and_the_dev_builds_install_button` | ☑ |
| AU-14 | No install while a run is active | `grace::settings::tests::updates::switching::disables_every_switch_button_while_a_run_or_a_discovery_is_active`; the updater's own refusal, `updates::updater::tests` (slice 6) | ☑ |
| AU-15 | No install from a development build | `grace::settings::tests::updates::switching::disables_them_in_a_build_that_is_not_packaged_a_run_coming_first`; `grace-e2e/tests/updates.rs::the_version_list_and_the_dev_builds_install_button`; the updater's refusal, `updates::updater::tests` | ☑ |
| AU-16 | Rollback warning with a saved copy | `grace::switch_dialog::tests::says_what_the_saved_copy_restores_and_warns_about_the_backup_of_the_running_version`; `grace::settings::tests::updates::switching::roll_back_opens_the_confirmation_and_roll_back_and_restart_switches` | ☑ |
| AU-17 | Rollback warning without a saved copy | `grace::switch_dialog::tests::says_the_target_starts_from_the_current_data_when_no_copy_exists`; `grace::settings::tests::updates::switching::roll_back_without_a_saved_copy_asks_the_updater_to_keep_the_data` | ☑ |
| AU-18 | A damaged download changes nothing | `updates::updater::tests::a_damaged_download_changes_nothing_r8_3`, `a_verify_that_fails_counts_as_a_damaged_download`; `update_progress::tests::shows_a_failure_with_its_release_page_and_close` | ☑ |
| AU-19 | An unwritable install folder | `updates::preflight::tests::read_only_parent`; `updates::updater::tests::each_failing_step_ends_in_an_error_and_removes_the_staging_folder_r8_6`; `update_progress::tests::shows_a_failure_with_its_release_page_and_close` | ☑ |
| AU-20 | Update in one click | by hand, [P5 exit record](../checks/2026-12-07-gpui-p5-exit.md#by-hand-the-update-and-the-rollback): from an rc.9 built from its tag with the feed and download URL patched and a newer JRE, to a GPUI test build served on 127.0.0.1 | ☑ |
| AU-21 | Rollback restores the older version's data | by hand, [P5 exit record](../checks/2026-12-07-gpui-p5-exit.md#by-hand-the-update-and-the-rollback): from the GPUI test build to the released rc.9, downloaded from GitHub | ☑ |
| AU-22 | A failed swap keeps the old version | slice 5's `switch.rs`, slice 3's `startup::tests`; `grace-e2e/tests/updates.rs::the_last_switchs_result_shows_as_a_notice_once_the_window_is_ready` (went back, says so) | ☑ |
| AU-23 | A version that does not start is switched back | slice 5's `switch.rs`, slice 3's `startup::tests`; `grace-e2e/tests/updates.rs::the_last_switchs_result_shows_as_a_notice_once_the_window_is_ready` (failed version saved) | ☑ |
| AU-24 | Updating after a rollback offers the newer data | `grace::switch_dialog::tests::offers_the_saved_data_or_the_current_data_the_current_data_selected`, `install_and_restart_restores_the_saved_data_when_chosen`; `grace::settings::tests::updates::switching::install_on_a_newer_version_with_a_saved_copy_asks_which_data_first` | ☑ |
| AU-25 | A folder shared with other files is not updated | `updates::preflight::tests::refuses_a_folder_shared_with_other_files`; `updates::updater::tests::never_removes_a_staging_folder_or_file_grace_did_not_make_when_it_refuses_r8_1`; `update_progress::tests::shows_a_failure_with_its_release_page_and_close` | ☑ |
| AU-26 | Only three backups are kept | `grace-core/tests/switch.rs`, "keeps the copies of the 3 most recently backed-up versions (R9.5, AU-26)": the real `switch.ps1` on temp folders, on Windows ([P5 slice 5](../plans/2026-12-04-gpui-p5-updates-release.md)) | ☑ |

### FC · Faster CI

[Spec](../specs/2026-10-28-faster-ci.md) · [#95](https://github.com/hpagniez/grace/issues/95) · phase P0 · 8 scenarios

GPUI Grace's CI is `test.yml`'s `rust` job ([guide R6.5](2026-11-08-gpui-migration.md#r6-tests)): Cargo's `target/` and registry cached, Linux for every PR, Windows e2e for PRs into `main` and runs by hand. The Electron jobs stay until the cut-over.

| ID | Scenario | Proof in GPUI Grace | Ported |
|---|---|---|---|
| FC-01 | a ready PR runs four jobs | `test.yml`'s `rust` job, one VM per OS (`ubuntu-latest`, `windows-latest`), beside the four Electron jobs. Its step named `e2e` runs on Linux on every PR, and on Windows on a PR into `main` or a run by hand (guide R6.5, ADR 0017) | ☑ |
| FC-02 | a draft PR runs unit tests only | GPUI Grace's job has no e2e step to skip on a draft: the `rust` job runs clippy, `cargo test` and the Linux e2e on every PR, drafts included (guide R6.5) | n/a |
| FC-03 | every test runs exactly once | `cargo test --workspace --locked` runs every test of the workspace in one step per OS: nothing is split, so no test runs twice or not at all | ☑ |
| FC-04 | the e2e shards cover the suite | `sh scripts/e2e-gpui.sh` runs every `crates/grace-e2e` test in one step per OS: no shards | ☑ |
| FC-05 | npm test still runs everything locally | `cargo test --workspace` runs the same tests on a PC as in CI; nothing is left out by a variable | ☑ |
| FC-06 | no assertion changes | Was about one PR's split of `runner.test.ts`; `grace-core`'s runner tests port test for test (R3.4) under the P1 rows of `src/main/runner.*.test.ts` | n/a |
| FC-07 | merge-when-green and the e2e steps | `merge-when-green.yml` takes every step named `e2e` in the run, the `rust` job's on both OSes included: a back-merge waits for GPUI Grace's e2e too. The jq cases: [check record](../checks/2026-10-28-faster-ci.md) | ☑ |
| FC-08 | the time goal | The time goal of the faster-CI PR (#45), met in its [check record](../checks/2026-10-28-faster-ci.md). The `rust` job runs beside the Electron jobs, on its own VMs, with its `target/` cached | n/a |

### LV · Loading always visible

[Spec](../specs/2026-10-28-loading-always-visible.md) · [#80](https://github.com/hpagniez/grace/issues/80) · phase P2 · 9 scenarios

| ID | Scenario | Proof in GPUI Grace | Ported |
|---|---|---|---|
| LV-01 | Finding tests shows the stripe | `grace::progress::tests::the_bar_r14_1::finding_tests_shows_the_stripe_until_the_runner_is_no_longer_busy`, `grace::progress::tests::after_a_run_r14_2::shows_finding_tests_with_the_turning_icon_while_the_runner_discovers` | ☑ |
| LV-02 | Finding tests for the first time | `grace-e2e/tests/open.rs::finding_tests_for_the_first_time` | ☑ |
| LV-03 | Tests found | `grace::progress::tests::the_bar_r14_1::finding_tests_shows_the_stripe_until_the_runner_is_no_longer_busy` | ☑ |
| LV-04 | The stripe never covers a run's results | `grace::progress::tests::the_bar_r14_1::the_stripe_hides_the_last_runs_segments_and_they_show_again_after` | ☑ |
| LV-05 | The stripe stays until the first result | `grace::progress::tests::the_bar_r14_1::the_stripe_stays_until_the_first_result_and_a_cancel_stops_it` | ☑ |
| LV-06 | The bar fills smoothly | `grace::progress::tests::the_bar_r14_1::is_6_px_with_2_px_gaps_between_passed_failed_and_cancelled` (a spring, not a CSS transition: P2 plan, Redesigns) | ☑ |
| LV-07 | Cancel stops the stripe | `grace::progress::tests::the_bar_r14_1::the_stripe_stays_until_the_first_result_and_a_cancel_stops_it` | ☑ |
| LV-08 | Reduced motion | `grace::progress::tests::the_bar_r14_1::reduced_motion_keeps_the_stripe_still` | ☑ |
| LV-09 | Run and finish (e2e) | `grace-e2e/tests/run.rs::run_all_with_live_progress` | ☑ |

### PU · Premium look and feel with a defined graphic chart

[Spec](../specs/2026-10-29-premium-ui.md) · [#107](https://github.com/hpagniez/grace/issues/107) [#75](https://github.com/hpagniez/grace/issues/75) [#158](https://github.com/hpagniez/grace/issues/158) · phase P0 · 33 scenarios

| ID | Scenario | Proof in GPUI Grace | Ported |
|---|---|---|---|
| PU-01 | Every token pair meets WCAG 2.2 AA in both themes (unit) | `crates/grace::theme::tests::keeps_text_at_4_5_to_1_on_every_background`, `…keeps_each_status_readable_on_surface_its_tint_and_a_selected_row`, `…keeps_the_filled_buttons_text_readable`, `…keeps_control_borders_and_the_focus_ring_at_3_to_1`, `…paints_console_matches_readably_the_current_one_stronger` | ☑ |
| PU-02 | The dark theme changes colours only (unit) | By construction: `grace::theme::Theme` is one shared `Metrics` and one `Tokens` per theme, so no size can differ; `crates/grace::theme::tests::matches_the_dark_tokens_of_index_css`, `…matches_the_sizes_of_index_css` | ☑ |
| PU-03 | The structure and the primary button do not change with the theme | `grace::theme::tests::matches_the_sizes_of_index_css` (the sheet's 8 px inset, 16 px corners and 1 px side, one set of sizes for both themes, PU-02), `grace::window::tests::the_project_view_sits_on_the_sheet_under_the_toolbar`; Run all is the toolbar's one primary button (`grace::toolbar::tests::order_and_shape_r13_1::puts_the_controls_in_the_order_of_the_spec_run_all_last`), filled with the passed green and its text readable in each theme (`grace::theme::tests::fills_the_primary_button_with_the_passed_green`, `…keeps_the_filled_buttons_text_readable`, the tokens equal to `src/index.css`'s) | ☑ |
| PU-04 | No raw palette class or dark: variant is left (unit) | `crates/grace::theme::tests::colours_come_only_from_the_theme` (no colour literal outside `theme.rs`; GPUI has no `dark:` variant) | ☑ |
| PU-05 | Main and the startup screen use the CSS ground colours (unit) | `grace::theme::tests::matches_the_light_tokens_of_index_css`, `…matches_the_dark_tokens_of_index_css` (the ground in each theme); GPUI Grace has no main process and no startup screen of its own: its first frame is the window on the ground (`grace::window::tests::opens_an_empty_grace_window_in_the_theme`, E-startup-02) | ☑ |
| PU-06 | The window follows the Windows theme | Light: `grace-e2e/tests/appearance.rs::follow_windows_is_the_default` (the ground's pixels; Xvfb has no dark preference), `grace::theme::tests::picks_the_theme_from_the_system_unless_pinned`. Dark: [the P2 recheck](../checks/2026-11-10-gpui-p2-recheck.md), with Windows in dark mode and no Appearance saved: the ground is `#151821` and the title bar dark. Windows switched while Grace is open is UP-18's, for a person | ☑ |
| PU-07 | Grace draws its own typefaces offline | `grace::assets::tests::embeds_ibm_plex`, `…the_theme_asks_for_the_families_it_embeds` (the window in IBM Plex Sans, the console and the details' code in IBM Plex Mono), `grace::assets::tests::serves_every_icon` (the icons are in the exe); neither `grace` nor `grace-core` has an HTTP client until the updater (P5), so nothing leaves the app for a font or an icon | ☑ |
| PU-08 | Each status has its own icon and name | `crates/grace::elements::tests::marks_each_status_as_electron_grace_does`, `…tells_statuses_apart_by_shape_or_name`; through the tree, `crates/grace-e2e/tests/elements.rs::names_each_status_mark` | ☑ |
| PU-09 | A cancelled run marks its interrupted tests | `grace-e2e/tests/run.rs::cancel_leaves_nothing_behind` ("slow loop" named interrupted, the progress line's "Cancelled"), `grace::elements::tests::marks_each_status_as_electron_grace_does` (Interrupted: circle-slash), `grace::progress::tests::after_a_run_r14_2::names_the_outcome_with_its_icon` | ☑ |
| PU-10 | Tag chip states differ by shape, not only colour (unit) | `grace::filter_bar::tests::words::a_chips_state_shows_in_its_shape_and_its_name_not_only_its_colour` | ☑ |
| PU-11 | An HTTP status shows its code in a badge with its group in the tooltip (unit) | `grace::http::tests::the_badge_shows_the_code_tinted_by_its_group_with_the_group_in_a_tooltip`, `grace::http::tests::keeps_a_code_outside_100_599_neutral_named_in_the_tooltip`; `grace_core::http_list::tests::added::a_status_is_named_by_its_group` | ☑ |
| PU-12 | Reduced motion stops every animation | `grace::window::tests::reduced_motion_stops_every_animation_during_a_run` (the whole window during a run: nothing asks for a frame); each one: `grace::elements::tests::turns_only_while_running_and_never_with_reduced_motion`, `grace::progress::tests::the_bar_r14_1::reduced_motion_keeps_the_stripe_still`, `grace::console::tests::banner::the_cursor_blinks_only_while_grace_works_and_never_with_reduced_motion`, `grace::theme::tests::the_caret_stops_blinking_when_idle_and_never_blinks_with_reduced_motion`; GPUI's `with_animation` and springs draw at rest with it set | ☑ |
| PU-13 | The logo is the Home button | `grace::toolbar::tests::home_and_refresh_the_icon_only_buttons::home_holds_the_logo_and_shows_home_in_a_tooltip`, `…home_goes_home_and_is_off_while_busy`, `grace-e2e/tests/home.rs::home_closes_the_project_and_survives_a_restart` | ☑ |
| PU-14 | The startup screen shows the logo in the active theme (by hand) | GPUI Grace has no startup screen (E-startup-02): its first frame is the window in the theme (UP-17, UP-18). Its title bar takes the theme too, as Electron Grace's follows `nativeTheme.themeSource`: `grace::theme::apply` sets the window's `DWMWA_USE_IMMERSIVE_DARK_MODE` from Grace's theme, which GPUI sets only from Windows' (#337, found in [the P2 recheck](../checks/2026-11-10-gpui-p2-recheck.md)). On Windows, `grace-e2e/tests/appearance.rs::a_saved_dark_is_in_force_at_start` and `…choosing_a_theme_applies_at_once_with_a_project_open_and_survives_a_restart` read the attribute and the colour the screen shows in the title bar: dark with Dark, light with Light, at once and after a restart; `…a_switch_of_windows_theme_leaves_graces_on_the_title_bar` switches CI's Windows to the other theme under Grace and reads Grace's still, then Follow Windows takes Windows' new one. By hand on the owner's PC on 2026-11-11, the release build of `develop` at 420c6d8: with Grace on Light, switching Windows to dark left the title bar light, and with Windows dark, Follow Windows, Light and Dark each drew the title bar in their own theme | ☑ |
| PU-15 | Choosing Dark overrides a light Windows | `grace-e2e/tests/appearance.rs::choosing_a_theme_applies_at_once_with_a_project_open_and_survives_a_restart`, `…a_saved_dark_is_in_force_at_start` (under Xvfb's light preference the ground turns #151821 at once, and a saved Dark is in force at the next start) | ☑ |
| PU-16 | Follow Windows is the default | `grace-e2e/tests/appearance.rs::follow_windows_is_the_default` | ☑ |
| PU-17 | A malformed appearance setting reads as Follow Windows (unit) | `grace_core::settings` tests `appearance` | ☑ |
| PU-18 | Main rejects an unknown theme (unit) | Nothing to refuse: no IPC, and a theme is an enum (plan, Redesigns; E-appearance-06) | ☑ |
| PU-19 | A tooltip shows on keyboard focus and closes with Escape | `crates/grace::tooltip::tests::shows_at_once_on_keyboard_focus_and_once_per_focus`, `…closes_on_escape_and_on_a_press_of_its_target`, `…does_not_show_on_a_focus_from_the_mouse`; through the tree, `crates/grace-e2e/tests/tooltips.rs::shows_on_keyboard_focus_and_closes_with_escape` | ☑ |
| PU-20 | A tooltip shows after a pause on hover, also on a disabled button | `crates/grace::tooltip::tests::shows_after_the_pause_not_before`, `…does_not_show_when_the_pointer_leaves_first_and_hides_when_it_leaves_after`, `…shows_one_at_a_time`; through the tree, `crates/grace-e2e/tests/tooltips.rs::shows_on_hover_also_over_a_disabled_button` | ☑ |
| PU-21 | Escape in a dialog closes the tooltip first | `crates/grace-e2e/tests/tooltips.rs::escape_in_a_dialog_closes_the_tooltip_first` (the tooltip takes Escape before any other handler) | ☑ |
| PU-22 | No native title attribute is left (unit) | `grace::tooltip::tests::tooltips_come_only_from_this_module` (no tooltip of GPUI's or GPUI Kit's own anywhere else) | ☑ |
| PU-23 | Every control shows the focus ring | `grace-e2e/tests/look.rs::every_control_shows_the_focus_ring_in_light_mode`, `…_in_dark_mode` (Tab once round the window after a run, more than 17 stops, the tree one of them, each stop's ring read off the pixels on Linux; on Windows the stops only), `grace::theme::tests::kits_half_strength_focus_ring_keeps_3_to_1`. The ring is GPUI Kit's (plan, Redesigns "Kit's focus ring") | ☑ |
| PU-24 | Targets are at least 24 by 24 | `grace-e2e/tests/look.rs::targets_are_at_least_24_by_24` (the recent list's remove buttons, the tree's run buttons, the tabs and the tag chips, by their places); a chip's button covers its frame, border included (`filter_bar::Target`) | ☑ |
| PU-25 | Existing keyboard paths still work | The e2e suite, ported to the driver (the E-* rows), passes in `test.yml`: on Linux on every PR that changes code, on Windows on every PR into `main` and every run by hand | ☑ |
| PU-26 | First run shows the first-run home screen | `grace-e2e/tests/home.rs::a_first_start_shows_the_home_screen`, `grace::home::tests::a_first_start_shows_the_home_screen_without_a_list`, `…the_mascot_is_decorative`; Open folder… is the home screen's one primary button | ☑ |
| PU-27 | A missing recent folder says so in words | `grace::home::tests::says_not_found_in_a_cancelled_badge_with_the_warning_icon_and_the_row_is_disabled`, `…a_missing_folder_shows_its_reason_on_home` | ☑ |
| PU-28 | A project with no feature files shows an empty state | `grace-e2e/tests/run.rs::nothing_to_run` ("No feature files found" and where Grace looks, both in the tree) | ☑ |
| PU-29 | Before any run the progress line says so | `grace::progress::tests::before_any_run_r14_3::counts_the_projects_tests_and_says_not_run_yet_with_no_zero_counts`; through the tree, `grace-e2e/tests/details.rs::failure_details` ("9 tests · Not run yet") | ☑ |
| PU-30 | Details with nothing selected | `details::tests::nothing_selected`; the e2e test reads its words before a run | ☑ |
| PU-31 | Empty history and HTTP tabs | The HTTP half: `grace::http::tests::shows_the_three_empty_states`, `grace_core::http_list::tests::added::the_empty_text_says_why_the_list_is_empty`; the History half: `grace::history::tests::says_no_runs_yet_in_an_empty_state_with_the_history_icon`, `grace-e2e/tests/history.rs::before_any_run_the_history_and_http_tabs_say_so` | ☑ |
| PU-32 | Dialogs keep their order and keyboard behaviour | Clear history: `grace::history::tests::clear::puts_delete_first_then_cancel_which_has_the_focus`, `cancel_has_the_focus_when_the_dialog_opens`, `clear::escape_closes_it_and_deletes_nothing`; `grace-e2e/tests/history.rs::clear_history_keeps_its_button_order_and_closes_on_escape` (Delete before Cancel, Cancel focused, Escape closes it and deletes nothing). The Properties dialog's Escape: `grace-e2e/tests/properties.rs` | ☑ |
| PU-33 | Before and after screenshots exist (by hand) | P2's screens, GPUI beside Electron in light and dark, in [the P2 exit check](../checks/2026-11-10-gpui-p2-exit.md); the panels' in [the P3 exit check](../checks/2026-11-25-gpui-p3-exit.md), light and dark | ☑ |

### VL · Big projects: virtual lists and keyboard navigation

[Spec](../specs/2026-10-30-virtual-lists.md) · [#91](https://github.com/hpagniez/grace/issues/91) [#123](https://github.com/hpagniez/grace/issues/123) [#124](https://github.com/hpagniez/grace/issues/124) [#125](https://github.com/hpagniez/grace/issues/125) · phase P2 · 29 scenarios

| ID | Scenario | Proof in GPUI Grace | Ported |
|---|---|---|---|
| VL-01 | Only the rows in view are drawn (e2e) | `grace-e2e/tests/tree.rs::only_the_rows_in_view_are_drawn` | ☑ |
| VL-02 | A small list draws in jsdom | `grace-e2e/tests/open.rs::open_a_project_and_see_its_tests` (every row of a small project drawn); GPUI Grace has no jsdom | ☑ |
| VL-03 | The tree shows the same rows as before | `grace_core::rows::tests::lists_every_node_but_the_root_in_tree_order_with_its_level_and_place_among_its_siblings`, `grace::tree::tests::hide_non_matching_leaves_the_matching_rows` | ☑ |
| VL-04 | Closed folders survive a refresh | `grace::tree::tests::a_refresh_keeps_what_was_opened_and_closed_and_a_new_feature_starts_closed` | ☑ |
| VL-05 | Statuses do not move rows | `grace::tree::tests::statuses_do_not_build_the_rows_again` | ☑ |
| VL-06 | The tree is one tab stop | `grace-e2e/tests/tree.rs::the_keys_move_through_the_rows` (the tree is a tab stop, the focus a tree item) | ☑ |
| VL-07 | Arrow keys move and select | `grace-e2e/tests/tree.rs::the_keys_move_through_the_rows` | ☑ |
| VL-08 | Right and Left | `grace-e2e/tests/tree.rs::the_keys_move_through_the_rows` | ☑ |
| VL-09 | Home, End and pages | `grace::tree::tests::home_end_and_pages`, `grace-e2e/tests/tree.rs::the_keys_move_through_the_rows` (Home and End) | ☑ |
| VL-10 | Ctrl+Enter runs the focused row | `grace-e2e/tests/tree.rs::ctrl_enter_runs_the_focused_row` | ☑ |
| VL-11 | The row's buttons left the tab order but still click | `grace-e2e/tests/tree.rs::the_rows_buttons_are_out_of_the_tab_order_but_still_click` | ☑ |
| VL-12 | A click makes the row focused | `grace::tree::tests::a_click_makes_the_row_focused` | ☑ |
| VL-13 | The HTTP list is one tab stop and arrows open calls | `grace::http::tests::selects_a_call_with_the_arrow_keys_and_opens_it` (one focus handle on the first call; Down selects the second, which `selected_call` opens); `grace-e2e/tests/http.rs::reading_the_calls_of_one_run_all` (Down selects and focuses the next option). `grace::http::call_details::tests::shows_the_selected_call` (the details pane shows the call `selected_call` names), and the e2e test's Down opens the second call and the pane follows | ☑ |
| VL-14 | A moved-to row scrolls into view (e2e) | `grace-e2e/tests/tree.rs::only_the_rows_in_view_are_drawn` (End) | ☑ |
| VL-15 | Focus survives scrolling away (e2e) | `grace::tree::tests::focus_survives_scrolling_away` (headless: plan, Redesigns) | ☑ |
| VL-16 | Closing a folder takes focus to it | `grace::tree::tests::closing_a_feature_with_its_chevron_takes_the_focus_to_it` | ☑ |
| VL-17 | Hiding the focused row | `grace::tree::tests::closing_the_feature_of_the_focus_row_hands_the_focus_to_the_nearest_row_above` | ☑ |
| VL-18 | A new tree keeps the rows in view still (e2e) | `grace::tree::tests::a_feature_opening_above_the_view_does_not_move_it`, `grace-core::rows::tests::anchored_scroll_top` (headless: plan, Redesigns) | ☑ |
| VL-19 | Calls arriving above the view keep the rows in view still | `grace::http::tests::keeps_the_calls_in_view_still_when_an_earlier_call_arrives` (headless: P2 plan, Redesigns); `grace_core::rows::tests::anchored_scroll_top` | ☑ |
| VL-20 | A filter change scrolls to the selected row (e2e) | `grace-e2e/tests/tags.rs::a_filter_change_scrolls_to_the_selected_row` | ☑ |
| VL-21 | A cut label shows whole on keyboard focus | `grace::tree::tests::a_cut_label_shows_whole_on_keyboard_focus` | ☑ |
| VL-22 | The run shortcut can be found | `grace-e2e/tests/tree.rs::the_rows_buttons_are_out_of_the_tab_order_but_still_click` (the tooltip "Run passing hello (Ctrl+Enter)"); every row carries `tree::SHORTCUTS`, "Control+Enter Control+Shift+Enter" (`grace::tree::tests::step_debugger::a_row_names_the_run_and_the_debug_shortcut`), which AT-SPI does not pass on | ☑ |
| VL-23 | Tree rows carry their level and position | `grace_core::rows::tests::lists_every_node_but_the_root_in_tree_order_with_its_level_and_place_among_its_siblings` (each tree item takes its level, position and set size from its row); the tree named "Tests" in `grace-e2e/tests/tree.rs` | ☑ |
| VL-24 | A row's name says its status, flakiness and tags | `grace-e2e/tests/run.rs::run_all_with_live_progress` ("slow loop, running"); `grace_core::rows::tests::row_name_joins_the_label_the_status_word_in_lower_case_the_flaky_words_and_the_tags` | ☑ |
| VL-25 | Calls are options | `grace-e2e/tests/http.rs::reading_the_calls_of_one_run_all` (the list box "HTTP calls", 13 options, none selected, then one); each option's place and set size: `grace::http::HttpCalls::row`; its name: `grace_core::http_list::tests::added::a_call_is_named_by_status_method_url_and_test` | ☑ |
| VL-26 | Opening 10,000 tests (perf) | [the P2 exit check](../checks/2026-11-10-gpui-p2-exit.md): 4.4 s to the tree (Electron 4.8 s), longest stall 17 ms, 57 MB (Electron 278 MB) | ☑ |
| VL-27 | Folders, selection and the HTTP tab at 10,000 tests (perf) | [the P2 exit check](../checks/2026-11-10-gpui-p2-exit.md): folders 35 ms, selection 34 ms, Down 50 ms; the HTTP tab at 3,000 calls opens in 33 ms in [the P3 exit check](../checks/2026-11-25-gpui-p3-exit.md) (aim 100) | ☑ |
| VL-28 | Run all at 10,000 tests (perf) | [the P2 exit check](../checks/2026-11-10-gpui-p2-exit.md): longest stall 27 ms, Finished 0.4 s after Karate, peak 267 MB (Electron 698 MB) | ☑ |
| VL-29 | 2,000 tests are not slower (perf) | Passes in [the VL-29 check](../checks/2026-11-12-gpui-p2-vl29.md), after #351: with no UI Automation client, app CPU 1,156 ms against Electron's 4,922 ms during Run all (-77%); run time, Java's CPU and memory are as good or better (#320) | ☑ |

### LF · Light and fast: numbers on every PR, a benchmark before every release

[Spec](../specs/2026-10-31-light-and-fast.md) · [#147](https://github.com/hpagniez/grace/issues/147) [#148](https://github.com/hpagniez/grace/issues/148) · phase P0 · 25 scenarios

`bench/`, `perf` and `check-pr` are tooling and stay in Node ([guide](2026-11-08-gpui-migration.md#goals-non-goals-anti-goals), non-goal). The bench measures a GPUI build without Playwright ([R7](2026-11-08-gpui-migration.md#r7-performance)); what it cannot measure there yet is #334.

| ID | Scenario | Proof in GPUI Grace | Ported |
|---|---|---|---|
| LF-01 | The bench measures the packaged app | `npm run bench:gpui` packages GPUI Grace and writes the JSON and the table of its size, start, tree, idle, Run all and smooth measures: [`gpui-idle` run 51052603825](https://github.com/hpagniez/grace/actions/runs/51052603825) | ☑ |
| LF-02 | The bench compares two builds in turns | `bench/stats.test.ts` order "runs one warm-up per build, then the rounds in turns: a, b, b, a, a, b"; [P2 record](../checks/2026-11-10-gpui-p2-exit.md): Electron Grace against GPUI Grace in turns, the table with A, B and the change | ☑ |
| LF-03 | The bench measures a release zip it did not build | [P2 record](../checks/2026-11-10-gpui-p2-exit.md): `--b-zip` on GPUI Grace's release zip. GPUI Grace has no CDP: the bench reads its probes (`bench/gpui.test.ts` parseProbe) and its processes | ☑ |
| LF-04 | The bench waits for a quiet machine | `bench/system.test.ts` waitForQuiet; the same rounds for both apps (`bench/bench.mjs`) | ☑ |
| LF-05 | A worse number does not fail the bench | `bench/judge.test.ts` judge "calls a move beyond the noise worse or better, and one within it a pass"; the bench exits 0 on a worse number whatever the build | ☑ |
| LF-06 | A bench that cannot measure fails | `bench/gpui.test.ts` "a stand-in process": a window that never draws, a tree that never shows, an app that dies first, a control `locate` does not find, a click that changes nothing and a run that never finishes each fail the bench and say so | ☑ |
| LF-07 | Smoothness is measured idle and during a run | `smooth.<action>.idle` and `.run` and `smooth.run.frame`, as [ADR 0035](../decisions/0035-judge-a-gpui-build-on-what-it-can-measure.md) defines them: `bench/gpui.test.ts` "is the time from the input to the first frame drawn after it took effect", "takes the four actions idle" and "starts the sampler and the ping, clicks Run all, acts during the run"; [`gpui-idle` run 51052603825](https://github.com/hpagniez/grace/actions/runs/51052603825) | ☑ |
| LF-08 | Idle CPU is measured shown and minimised | `idle.cpu.shown` and `idle.cpu.minimised` of `npm run bench:gpui` ([P0 record](../checks/2026-11-09-gpui-p0-windows.md), [P2 record](../checks/2026-11-10-gpui-p2-exit.md)) | ☑ |
| LF-09 | Numbers on a PR | `perf` packages GPUI Grace of the PR's base and head and posts one comment with the table that compares them, updated by later pushes: [the comment](https://github.com/hpagniez/grace/pull/476#issuecomment-7954298967) of [run 51072331350](https://github.com/hpagniez/grace/actions/runs/51072331350) | ☑ |
| LF-10 | A merge waits for the numbers | Unchanged tooling (guide, non-goal): `merge-when-green.yml` waits for `perf` on the head, whichever build the bench measures | ☑ |
| LF-11 | A worse number never blocks the merge | Unchanged tooling: `merge-when-green.yml` reads `perf`'s conclusion, never its numbers | ☑ |
| LF-12 | A perf run that could not measure holds the merge | Unchanged tooling: `merge-when-green.yml` needs `perf` to finish with success | ☑ |
| LF-13 | A docs-only PR | Unchanged tooling: `perf.yml`'s `paths-ignore` (`docs/**`, `**/*.md`) | ☑ |
| LF-14 | A PR from a fork | Unchanged tooling: `perf.yml` writes the job summary and comments only from a branch of this repo | ☑ |
| LF-15 | Raising a limit without a decision record | `scripts/check-pr.test.ts` limitRaiseError "names a raised limit that adds no decision record"; check-pr CLI "fails a PR that raises a limit without a decision record" | ☑ |
| LF-16 | Lowering a limit | `scripts/check-pr.test.ts` limitRaiseError "accepts a lowered limit" | ☑ |
| LF-17 | A release with no performance section | `scripts/check-pr.test.ts` performanceError "rejects a record with no Performance section"; check-pr CLI "fails a release into main whose check record has no Performance section" | ☑ |
| LF-18 | A release with no bench JSON | `scripts/check-pr.test.ts` performanceError "rejects a record with no bench JSON beside it" | ☑ |
| LF-19 | A release result typed over a miss | `scripts/check-pr.test.ts` performanceError "rejects Result: pass over a JSON that misses, and names the measure" | ☑ |
| LF-20 | A measure the previous release cannot give | `bench/judge.test.ts` judge "judges on the limit alone when build a has no value"; `bench/report.test.ts` markdown "writes n/a for a measure with no number" | ☑ |
| LF-21 | A release miss with no decision | `scripts/check-pr.test.ts` performanceError "rejects Result: miss with no Decision: go" | ☑ |
| LF-22 | A release miss with a no-go | `scripts/check-pr.test.ts` performanceError "rejects Decision: no-go" | ☑ |
| LF-23 | A release miss, analysed and accepted | `scripts/check-pr.test.ts` performanceError "accepts Result: miss with an analysis and Decision: go" | ☑ |
| LF-24 | A release that passes | `scripts/check-pr.test.ts` performanceError "accepts Result: pass over a JSON that passes" | ☑ |
| LF-25 | Feature PRs skip the release gate | `scripts/check-pr.test.ts` performanceError "skips a feature PR into develop" | ☑ |

### JM · Java memory

[Spec](../specs/2026-11-01-java-memory.md) · [#149](https://github.com/hpagniez/grace/issues/149) · phase P1 · 6 scenarios

| ID | Scenario | Proof in GPUI Grace | Ported |
|---|---|---|---|
| JM-01 | Every Java Grace starts gets the memory flags | `karate::command::tests::build_args::builds_the_exact_command_line`, `…passes_the_count_on_runs_and_t_1_on_dry_runs`, `…adds_the_debug_listener_and_its_socket_to_a_debug_run_only`; real Java: `…build_args_through_java::java_stops_at_the_first_out_of_memory_error_with_the_line_out_of_memory_finds`. The build tool's Java ports with Maven in P4 | ☑ |
| JM-02 | A run that runs out of memory says so | `runner::tests::runs::says_so_when_java_runs_out_of_memory_and_the_next_run_does_not` (real Java); on screen: `grace_core::state::tests::notice_sets_the_notice_a_warning_unless_main_says_it_reports_a_success`, `grace::window::tests::the_notice_the_main_area_and_the_panel_are_on_the_sheet` | ☑ |
| JM-03 | A dry run that runs out of memory says so | `runner::tests::discovery::a_dry_run_that_ran_out_of_heap_says_so_one_that_only_names_the_error_does_not`; on screen: `grace_core::state::tests::notice_sets_the_notice_a_warning_unless_main_says_it_reports_a_success`, `grace::window::tests::the_notice_the_main_area_and_the_panel_are_on_the_sheet` | ☑ |
| JM-04 | Another out-of-memory error gets no notice | `karate::command::tests::out_of_memory::finds_javas_out_of_memory_line_among_the_others` (Metaspace and native-thread lines) | ☑ |
| JM-05 | A test's output that names the error is not Java running out of memory | `karate::command::tests::out_of_memory::finds_javas_out_of_memory_line_among_the_others` (a response body and a test name that name the error) | ☑ |
| JM-06 | The bench shows a run takes less memory | The same command line as JJ-04. GPUI Grace's run keeps Java's peak within the limits Electron Grace's flags set: 247 MB on 10,000 tests (Electron Grace 252, limit 281.3) and 238 on 2,000 (Electron Grace 189, limit 249.9; Java's peak varies by about 75 MB from round to round, [JIT record](../checks/2026-11-02-java-jit.md)) ([P2 record](../checks/2026-11-10-gpui-p2-exit.md), measured from outside). From the bench itself: #334 | ☑ |

### EN · Ship only the en-US locale

[Spec](../specs/2026-11-02-en-us-locale.md) · [#150](https://github.com/hpagniez/grace/issues/150) · phase P6 · 4 scenarios

| ID | Scenario | Proof in GPUI Grace | Ported |
|---|---|---|---|
| EN-01 | The package holds one locale | GPUI Grace has no locale files: `package_gpui::tests::the_zip_holds_no_locales_folder_and_no_pak_file` (Windows: no `locales` folder and no `.pak` file in the zip) | ☑ |
| EN-02 | The updater contract does not change | The [P5 contract table](../plans/2026-12-04-gpui-p5-updates-release.md#the-updaters-contract), proven in the [P5 exit record](../checks/2026-12-07-gpui-p5-exit.md#contract): the zip's name with the app at its root, `package_gpui::tests::{names_the_list_and_the_zip_as_the_updaters_do, the_zip_holds_the_empty_app_asar_and_the_folder_at_its_root}`; `resources\app-files.json`, `package_gpui::tests::lists_the_folders_top_level_names_in_app_files_json` and `updates::preflight::tests`. The names listed are GPUI Grace's own (`Grace.exe`, `resources`), and `1.0.0-rc.9` takes them: `test/rc9-updates-to-gpui.test.ts`, AU-20 | ☑ |
| EN-03 | Grace starts on a machine with another language | Grace's own words are constants and GPUI Kit's its `en`: neither follows the system's language. Not covered: the operating system's error text that a notice appends (a file that cannot be saved, say) comes in Windows' display language, where Electron Grace's was English. `grace-e2e/tests/home.rs::a_machine_with_another_language_gets_english` (Linux, French; Windows has no language a test can set for one process); the layout stays left to right on an Arabic or Hebrew system, `grace::tests::the_layout_reads_left_to_right_whatever_the_machines_language`. The scenario's `--lang`, page language and `Intl` date are Chromium's, with no counterpart | ☑ |
| EN-04 | A file dialog keeps the machine's language | No test: the dialogs are Windows' own (`IFileOpenDialog` and `IFileSaveDialog`, `crates/grace/src/seams.rs`), drawn in Windows' display language, and Grace sets no UI language on its process or on them. For the owner to accept with the other `n/a` rows ([P6 slice 6](../plans/2026-12-12-gpui-p6-cut-over.md#slice-6-the-gates)) | n/a |

### JJ · Java's JIT

[Spec](../specs/2026-11-02-java-jit.md) · [#179](https://github.com/hpagniez/grace/issues/179) · phase P1 · 4 scenarios

| ID | Scenario | Proof in GPUI Grace | Ported |
|---|---|---|---|
| JJ-01 | The dry run compiles with C1 only | `karate::command::tests::build_args::builds_the_exact_command_line` (the dry run's `-XX:TieredStopAtLevel=1`) | ☑ |
| JJ-02 | A run keeps C2 on fewer threads | `karate::command::tests::build_args::builds_the_exact_command_line` (the run's `-XX:CICompilerCount=2`) | ☑ |
| JJ-03 | Heavy JavaScript runs no slower | Java gets the same flags (JJ-01, JJ-02), and the [research](../research/2026-11-02-java-jit/README.md) ran the heavy JavaScript on Java itself, not through an app: it holds for GPUI Grace unchanged | ☑ |
| JJ-04 | The bench shows Java works less | The flags' gain was measured on Java, which GPUI Grace starts with the same command line. GPUI Grace's run gives Java the same CPU as Electron Grace's: 30,406 against 32,250 ms on 10,000 tests, 10,141 against 10,578 on 2,000 ([P2 record](../checks/2026-11-10-gpui-p2-exit.md), measured from outside). From the bench itself: #334 | ☑ |

### PL · Project libraries

[Spec](../specs/2026-11-02-project-libraries.md) · [#64](https://github.com/hpagniez/grace/issues/64) · phase P4 · 13 scenarios

| ID | Scenario | Proof in GPUI Grace | Ported |
|---|---|---|---|
| PL-01 | A jar in the project's .karate/ext is on the classpath | `grace-core::karate::command::tests::extension_jars::lists_the_home_folder_then_the_projects_as_wildcards`, `grace-core::runner::tests::setup::puts_the_jars_of_the_projects_karate_ext_on_the_classpath`, `grace-core::runner::tests::setup::puts_the_jars_of_the_home_karate_ext_on_the_classpath`, `grace-e2e/tests/project_setup.rs::jars_in_karate_ext_are_on_the_classpath` | ☑ |
| PL-02 | A Maven project's libraries are on the classpath | `grace-core::runner::tests::libraries::runs_mvnw_and_puts_the_listed_jar_on_the_classpath`, `grace-e2e/tests/project_setup.rs::a_maven_projects_libraries_come_from_its_build` | ☑ |
| PL-03 | A Gradle project's libraries are on the classpath | `grace-core::runner::tests::libraries::runs_gradlew_without_a_daemon` | ☑ |
| PL-04 | The order of the classpath | `grace-core::runner::tests::libraries::puts_the_classpath_in_its_order` | ☑ |
| PL-05 | The list is kept until a build file changes | `grace-core::runner::tests::libraries::keeps_the_list_until_a_build_file_changes` | ☑ |
| PL-06 | Switching the environment and running do not start the tool | `grace-core::runner::tests::libraries::never_lists_on_an_environment_switch_or_a_run` | ☑ |
| PL-07 | No tool | `grace-core::runner::tests::libraries::says_when_there_is_no_tool` | ☑ |
| PL-08 | A failed listing keeps the last list | `grace-core::runner::tests::libraries::keeps_the_last_list_when_the_tool_fails` | ☑ |
| PL-09 | Grace says what it is doing | `grace-core::runner::tests::libraries::says_it_is_listing_also_in_a_replay`, `grace::progress::tests::after_a_run_r14_2::says_which_build_tool_lists_the_libraries_then_finding_tests` (the tree says the same line, `progress::finding_text`) | ☑ |
| PL-10 | Cancel while listing | `grace-core::runner::tests::libraries::stops_the_tool_on_cancel` | ☑ |
| PL-11 | The project's Java code is not built | `grace-core::runner::tests::build::says_on_open_when_it_is_not_built`, `grace-core::runner::tests::build::says_nothing_once_built_and_says_on_refresh_when_it_changed_since` | ☑ |
| PL-12 | A JUnit runner needs no build | `grace-core::runner::tests::build::a_junit_runner_needs_no_build`, `grace-core::karate::compiled::tests::test_code_notice::still_checks_a_helper_beside_a_runner` and the three `leaves_out_*_junit_runner` | ☑ |
| PL-13 | Standalone projects run no tool | `grace-core::runner::tests::libraries::runs_no_tool_for_a_standalone_project` | ☑ |

### PS · Project setup

[Spec](../specs/2026-11-02-project-setup.md) · [#64](https://github.com/hpagniez/grace/issues/64) [#208](https://github.com/hpagniez/grace/issues/208) · phase P4 · 9 scenarios

| ID | Scenario | Proof in GPUI Grace | Ported |
|---|---|---|---|
| PS-01 | The pom's run settings do not change a run | `grace-core::runner::tests::setup::takes_paths_and_config_dir_from_karate_pom_json_and_names_the_rest`, `grace-core::karate::command::tests::build_args::builds_the_exact_command_line` (`env` now starts the Env box, the later [pom defaults](2026-11-04-pom-defaults.md) spec, PD-01: the test's pom holds `dryRun`) | ☑ |
| PS-02 | The pom's paths choose the tests | `grace-core::runner::tests::setup::takes_paths_and_config_dir_from_karate_pom_json_and_names_the_rest`, `grace-core::karate::command::tests::detect_layout::karate_pom_json::keeps_the_paths_inside_the_project_and_names_the_others` | ☑ |
| PS-03 | The pom's configDir gives the config and the environments | `grace-core::runner::tests::setup::takes_paths_and_config_dir_from_karate_pom_json_and_names_the_rest`, `grace-core::karate::command::tests::detect_layout::karate_pom_json::passes_config_dir_as_written_and_reads_environments_there_and_in_the_project`, `grace-e2e/tests/project_setup.rs::karate_pom_json_gives_the_tests_and_the_config_and_a_notice_names_the_rest` | ☑ |
| PS-04 | A pom Grace cannot read | `grace-core::runner::tests::setup::uses_the_default_folders_when_karate_pom_json_cannot_be_read`, `grace-core::karate::command::tests::detect_layout::karate_pom_json::uses_nothing_from_a_file_it_cannot_read` | ☑ |
| PS-05 | The notice shows only on open | `grace-core::runner::tests::setup::says_it_only_on_open` | ☑ |
| PS-06 | Maven's compiled output is on the classpath | `grace-core::karate::command::tests::detect_layout::compiled_output::maven_after_the_source_folders_never_a_feature_root_or_a_config_folder`, `grace-core::runner::tests::setup::puts_mavens_compiled_output_on_the_classpath`, `grace-e2e/tests/project_setup.rs::mavens_compiled_output_is_on_the_classpath` | ☑ |
| PS-07 | Compiled copies stay out of the tree and the environments | `grace-core::runner::tests::setup::compiled_copies_stay_out_of_the_tree_and_the_environments`, `grace-core::karate::command::tests::detect_layout::compiled_output::maven_after_the_source_folders_never_a_feature_root_or_a_config_folder` | ☑ |
| PS-08 | One row of a Maven outline runs | `grace-e2e/tests/open.rs::running_one_test_of_a_maven_project_shows_its_result`, `grace-core::runner::tests::setup::runs_one_row_of_a_maven_outline` | ☑ |
| PS-09 | Gradle's compiled output is on the classpath | `grace-core::karate::command::tests::detect_layout::compiled_output::gradle_in_its_order` | ☑ |

### SD · Step debugger: breakpoints on steps, pause, step, inspect variables

[Spec](../specs/2026-11-02-step-debugger.md) · [#65](https://github.com/hpagniez/grace/issues/65) · phase P4 · 23 scenarios

| ID | Scenario | Proof in GPUI Grace | Ported |
|---|---|---|---|
| SD-01 | variables | n/a: not a scenario of Grace but a `Scenario:` line of the fixture feature in the spec's Background, which the list's generator took as a row; nobody using Grace could notice it ([P4 plan, Rows to tick](../plans/2026-11-25-gpui-p4-setup-watch-debugger.md#rows-to-tick)) | n/a |
| SD-02 | second | n/a: not a scenario of Grace but a `Scenario:` line of the fixture feature in the spec's Background, which the list's generator took as a row; nobody using Grace could notice it ([P4 plan, Rows to tick](../plans/2026-11-25-gpui-p4-setup-watch-debugger.md#rows-to-tick)) | n/a |
| SD-03 | A breakpoint pauses before its step, with the variables | `grace_core::runner::tests::debug::a_breakpoint_pauses_before_its_step_with_the_variables` (the vendored `listener.jar` on Windows; on Linux the same source, compiled by `cargo xtask listener`) | ☑ |
| SD-04 | Step over stays at the same depth | `grace_core::runner::tests::debug::step_over_stays_at_the_same_depth_step_into_enters_the_called_feature` | ☑ |
| SD-05 | Step into enters a called feature | `grace_core::runner::tests::debug::step_over_stays_at_the_same_depth_step_into_enters_the_called_feature` (its second run) | ☑ |
| SD-06 | Pause stops before the next step | `grace_core::runner::tests::debug::a_pause_asked_as_the_run_starts_stops_before_the_first_step`; sent with the first line: `grace_core::karate::debug::tests::debug_session::sends_the_breakpoints_and_a_pause_asked_before_the_listener_connected` | ☑ |
| SD-07 | A debug run uses one thread and the listener; a normal run does not | `grace_core::runner::tests::debug::runs_on_one_thread_and_records_a_debug_run`, `grace_core::runner::tests::debug::a_command_without_a_debug_run_or_a_pause_does_nothing`; the arguments: `grace_core::karate::command::tests::build_args::adds_the_debug_listener_and_its_socket_to_a_debug_run_only` | ☑ |
| SD-08 | Only the token's connection is accepted | `grace_core::karate::debug::tests::debug_session::closes_a_connection_with_a_wrong_token_and_serves_the_right_one`, `serves_only_the_first_connection_that_sends_the_token`, `stops_listening_once_the_listener_is_connected`; a silent one: `grace_core::runner::tests::debug::a_silent_connection_does_not_keep_the_listener_out`; the token in no event: `grace_core::runner::tests::debug::the_token_reaches_no_event` | ☑ |
| SD-09 | Cancel while paused | `grace_core::runner::tests::debug::cancel_while_paused_ends_the_run_cancelled_and_leaves_no_java` | ☑ |
| SD-10 | A broken socket does not stop the run | `grace_core::runner::tests::debug::a_socket_that_closes_while_paused_lets_the_run_go_on`; `grace_core::karate::debug::tests::debug_session::survives_the_listener_resetting_the_connection_and_says_it_ended`, `drops_a_listener_that_sends_a_bad_line` | ☑ |
| SD-11 | Secrets are masked in variables | `grace_core::runner::tests::debug::masks_secrets_in_variables_and_cuts_a_long_value`; a secret cut at 64 KB: `grace_core::runner::tests::debug::masks_a_secret_cut_at_the_end_of_a_long_value` | ☑ |
| SD-12 | A long value is cut | `grace_core::runner::tests::debug::masks_secrets_in_variables_and_cuts_a_long_value`; `grace_core::karate::debug::tests::parse_pause::keeps_a_cut_value_and_the_type_of_another_kind` | ☑ |
| SD-13 | Debug runs do not prove a test flaky | `grace_core::runner::tests::debug::runs_on_one_thread_and_records_a_debug_run` (the record); left out of flaky detection: `grace_core::flaky::tests::find_flaky::a_debug_run_proves_nothing_a_long_pause_can_fail_a_test` | ☑ |
| SD-14 | Steps before a run, from the feature file | `grace_core::runner::tests::debug::lists_a_tests_steps_before_any_run`; `grace::details::tests::breakpoints::lists_the_steps_from_the_file_before_a_run_with_no_status_or_time`; a doc string's steps left out: `grace_core::karate::steps::tests::file_steps::skips_doc_strings_tables_and_comments_and_stops_an_outline_at_its_examples` | ☑ |
| SD-15 | Setting and removing a breakpoint | `grace::details::tests::breakpoints::toggles_a_breakpoint_on_a_step_and_shows_the_runners_set`; the rows' dots: `grace::tree::tests::marks_the_feature_and_the_scenario_holding_a_breakpoint`; set and removed: `grace_core::runner::tests::debug::gives_a_reloaded_window_the_breakpoints_and_refuses_a_line_of_no_feature`; in the app, with their names: `grace-e2e/tests/details.rs::a_breakpoint_set_before_a_run_shows_on_its_step_and_in_the_tree` | ☑ |
| SD-16 | A background breakpoint shows in every scenario | `grace::details::tests::breakpoints::a_background_breakpoint_shows_in_every_scenario` | ☑ |
| SD-17 | Debugging from the tree, paused, stepping, finished (e2e) | `grace-e2e/tests/debug.rs::debugging_from_the_tree_paused_stepping_and_finished` | ☑ |
| SD-18 | The keyboard starts a debug run or a normal run | `grace::tree::tests::step_debugger::ctrl_shift_enter_debugs_the_focus_row_and_ctrl_enter_alone_still_runs_it` | ☑ |
| SD-19 | Nothing spins while paused | The whole window asks for no next step and draws nothing again: `grace::window::tests::a_paused_debug_run_leaves_the_window_idle`; the pause mark: `grace::details::tests::step_debugger::the_paused_tests_mark_is_the_pause`, and in the app on the row, `grace-e2e/tests/debug.rs::debugging_from_the_tree_paused_stepping_and_finished`; the progress line and its stopped clock: `grace::progress::tests::a_paused_debug_run_says_paused_turns_nothing_and_stops_the_clock` | ☑ |
| SD-20 | Pause while running | `grace::toolbar::tests::step_debugger::a_normal_run_keeps_run_all_and_a_debug_run_shows_pause_until_it_pauses`; the pause before the next step: `grace_core::karate::debug::tests::debug_session::passes_a_pause_on_and_writes_commands_and_breakpoints`, `grace_core::runner::tests::debug::a_pause_asked_as_the_run_starts_stops_before_the_first_step` | ☑ |
| SD-21 | Paused in a called feature | `grace::details::tests::step_debugger::marks_the_step_the_run_is_paused_before_with_its_comments_or_names_the_called_feature` | ☑ |
| SD-22 | Between pauses the variables wait | `grace::variables::tests::dims_the_last_variables_while_the_run_goes_on` | ☑ |
| SD-23 | The debug controls at 760 px (e2e) | `grace-e2e/tests/debug.rs::the_debug_controls_at_760_px`; `grace::toolbar::tests::step_debugger::at_760_px_the_debug_controls_are_icons_inside_the_window_that_say_their_label` | ☑ |

### TB · A toolbar that stays readable with a long project path

[Spec](../specs/2026-11-02-toolbar.md) · [#81](https://github.com/hpagniez/grace/issues/81) · phase P2 · 8 scenarios

| ID | Scenario | Proof in GPUI Grace | Ported |
|---|---|---|---|
| TB-01 | The toolbar holds the name and the chip, not the path | `grace::toolbar::tests::the_project::shows_the_folder_name_and_the_layout_and_leaves_the_path_to_the_status_bar_r1_1`, `grace::toolbar::tests::the_project::draws_the_name_and_the_chip` | ☑ |
| TB-02 | The name is cut in the middle, keeping its end | `grace::toolbar::tests::the_project::cuts_a_long_name_in_the_middle_its_start_gives_way_its_last_12_characters_stay_r1_2`, `grace::toolbar::tests::the_project::lets_the_chip_go_whole_before_the_name_is_cut_r1_2` | ☑ |
| TB-03 | A cut name explains itself | `grace::toolbar::tests::the_project::explains_a_cut_name_in_a_tooltip_and_says_nothing_while_it_fits_r1_3` | ☑ |
| TB-04 | The name shows whole at the default size (e2e) | `grace::window::tests::the_name_shows_whole_at_the_default_size` (headless: plan, Redesigns) | ☑ |
| TB-05 | A long path at the minimum width (e2e) | `grace::window::tests::a_long_path_at_the_minimum_width` (headless: plan, Redesigns); the path's tooltip TB-07, the words TB-08 | ☑ |
| TB-06 | The status bar shows the path while a project is open | `grace::status_bar::tests::shows_the_path_while_a_project_is_open_and_none_on_the_home_screen` | ☑ |
| TB-07 | A cut path explains itself | `grace::status_bar::tests::explains_a_cut_path_in_a_tooltip_and_says_nothing_while_it_fits` | ☑ |
| TB-08 | Env and Threads below 1280 px | `grace::env_picker::tests::below_1280_px_the_word_env_goes_from_sight_and_says_itself_in_a_tooltip`, `grace::threads_box::tests::below_1280_px_the_word_threads_goes_from_sight_and_says_itself_in_a_tooltip` | ☑ |

### CF · A one-line filter bar

[Spec](../specs/2026-11-03-compact-filter-bar.md) · [#127](https://github.com/hpagniez/grace/issues/127) · phase P2 · 7 scenarios

| ID | Scenario | Proof in GPUI Grace | Ported |
|---|---|---|---|
| CF-01 | Chips that do not fit fold behind a count | `grace::filter_bar::tests::folding::folds_the_chips_past_the_line_and_keeps_the_bar_one_line`, `words::the_fold_chip_counts_the_folded_tags_and_those_that_are_on` | ☑ |
| CF-02 | A folded tag that is on is counted | `grace::filter_bar::tests::folding::counts_the_folded_tags_that_are_on`; `grace-e2e/tests/tags.rs::many_tags_keep_a_one_line_bar` (", 1 on") | ☑ |
| CF-03 | No fold chip when every chip fits | `grace::filter_bar::tests::folding::has_no_fold_chip_when_every_chip_fits` | ☑ |
| CF-04 | The panel holds every tag and cycles it | `grace::filter_bar::tests::folding::opens_a_panel_of_every_tag_that_cycles_them_and_stays_open` | ☑ |
| CF-05 | The panel closes when nothing is folded | `grace::filter_bar::tests::folding::the_panel_closes_when_nothing_is_folded` | ☑ |
| CF-06 | During a run the panel opens with its chips disabled | `grace::filter_bar::tests::folding::during_a_run_the_panel_opens_with_its_chips_disabled` | ☑ |
| CF-07 | The bench project keeps a one-line bar (e2e) | `grace-e2e/tests/tags.rs::many_tags_keep_a_one_line_bar` (54 generated tags) | ☑ |

### CS · Find in the console, and step through its errors

[Spec](../specs/2026-11-03-console-search.md) · [#73](https://github.com/hpagniez/grace/issues/73) · phase P2 · 17 scenarios

| ID | Scenario | Proof in GPUI Grace | Ported |
|---|---|---|---|
| CS-01 | ERROR lines and failed tests are errors, WARN lines are not | `console_find::tests` (`takes_error_lines_and_failed_tests_not_warn_lines`); `console::tests::lines::styles_error_and_warn_lines` | ☑ |
| CS-02 | The errors group shows the count and steps through the errors | `console::tests::errors::shows_the_count_and_steps_through_the_errors_wrapping`, `counts_one_error_in_the_singular`, `paints_the_current_errors_line` | ☑ |
| CS-03 | No errors, no group | `console::tests::errors::has_no_group_and_steps_nowhere_without_errors` | ☑ |
| CS-04 | The errors group belongs to the Console tab | `console::tests::errors::belongs_to_the_console_tab` | ☑ |
| CS-05 | A failing run's errors (e2e) | `grace-e2e/tests/console.rs::step_through_a_failing_runs_errors` | ☑ |
| CS-06 | Ctrl+F opens the find bar from another tab | `console::tests::find::opening_the_bar_shows_the_console_tab_and_focuses_its_field`; `grace-e2e/tests/console.rs::ctrl_f_opens_the_bar_from_another_tab` | ☑ |
| CS-07 | Matches are counted, case aside, without overlap | `console_find::tests::counts_every_occurrence_case_aside_without_overlap` | ☑ |
| CS-08 | Enter and Shift+Enter step through the matches and wrap | `console::tests::find::counts_matches_and_steps_with_enter_and_shift_enter_wrapping`; `grace-e2e/tests/console.rs::find_in_a_real_run` | ☑ |
| CS-09 | No results | `console::tests::find::shows_no_results_and_nothing_for_no_text` | ☑ |
| CS-10 | Matches are painted without redrawing the rows (highlight API stubbed) | `console::tests::find::paints_matches_and_the_current_one_brighter` (only the lines in view are drawn: plan, Redesigns) | ☑ |
| CS-11 | Escape closes the bar, keeps the text, and gives the focus back | `console::tests::find::escape_closes_the_bar_keeps_the_text_and_gives_the_focus_back`; `grace-e2e/tests/console.rs::ctrl_f_opens_the_bar_from_another_tab` | ☑ |
| CS-12 | The text survives a tab switch and a new run | `console::tests::find::keeps_the_text_across_a_tab_switch_and_a_new_run` | ☑ |
| CS-13 | Lines that arrive during a run do not move the view | `console::tests::find::a_step_stops_following_the_bottom`, `keeps_the_current_match_on_its_line_as_lines_arrive` | ☑ |
| CS-14 | Find in a real run (e2e) | `grace-e2e/tests/console.rs::find_in_a_real_run` | ☑ |
| CS-15 | The bar does not search while it is closed | `console::tests::find::does_not_search_while_another_tab_shows_or_the_bar_is_closed` | ☑ |
| CS-16 | A line keeps its place when older lines drop at the cap | `console::tests::find::keeps_the_current_matchs_line_when_older_lines_drop_at_the_cap` | ☑ |
| CS-17 | A full console (e2e) | `console::tests::lines::keeps_following_once_the_store_holds_the_line_cap`, `find::keeps_the_current_matchs_line_when_older_lines_drop_at_the_cap` (the driver cannot send events: plan, Redesigns) | ☑ |

### DD · Data-driven view: an outline's Examples as a table

[Spec](../specs/2026-11-03-data-driven-view.md) · [#71](https://github.com/hpagniez/grace/issues/71) · phase P3 · 7 scenarios

| ID | Scenario | Proof in GPUI Grace | Ported |
|---|---|---|---|
| DD-01 | An outline's Examples before a run | `grace-e2e/tests/examples.rs::an_outlines_examples_as_a_table`, `grace::examples::tests::draws_a_line_per_row_with_a_cell_per_column` | ☑ |
| DD-02 | Per-row results after a run | `grace-e2e/tests/examples.rs::an_outlines_examples_as_a_table`, `grace::examples::tests::takes_a_lines_result_from_the_state_without_making_the_table_again` | ☑ |
| DD-03 | A click opens a row | `grace-e2e/tests/examples.rs::an_outlines_examples_as_a_table`, `grace::examples::tests::a_click_opens_the_row` | ☑ |
| DD-04 | The keyboard moves without opening | `grace::examples::tests::the_arrow_keys_move_without_opening_and_enter_opens` (the driver cannot focus a list without opening a row: plan, Redesigns) | ☑ |
| DD-05 | A dynamic Examples table | `grace-e2e/tests/examples.rs::a_dynamic_examples_table` | ☑ |
| DD-06 | Examples tables with different columns | `grace::examples::tests::gives_the_other_rows_an_empty_cell_under_a_column_only_some_have`, `grace_core::examples::tests::gives_the_columns_of_all_rows_in_the_order_first_met` | ☑ |
| DD-07 | A big outline | `grace::examples::tests::draws_only_the_lines_in_view_of_a_big_outline` | ☑ |

### ER · Export a run's report

[Spec](../specs/2026-11-03-export-reports.md) · [#70](https://github.com/hpagniez/grace/issues/70) · phase P3 · 11 scenarios

| ID | Scenario | Proof in GPUI Grace | Ported |
|---|---|---|---|
| ER-01 | The project asks for JUnit XML | `grace-core::runner::tests::runs::a_project_that_asks_for_junit_xml_gets_it_in_runs_and_not_in_the_dry_run`; `grace-core::karate::command::tests::build_args::asks_for_junit_xml_when_told_to` | ☑ |
| ER-02 | The project does not ask for JUnit XML | `grace-core::runner::tests::runs::a_project_that_asks_for_junit_xml_gets_it_in_runs_and_not_in_the_dry_run` (its `false` case) | ☑ |
| ER-03 | A wrong value makes the file unreadable | `grace-core::karate::command::tests::detect_layout::karate_pom_json::a_wrong_junit_xml_makes_the_file_unreadable_and_says_so`; `grace-core::karate::pom::tests::read_pom::refuses_a_junit_xml_that_is_not_true_or_false` | ☑ |
| ER-04 | The other output keys are listed as unused | `grace-core::karate::command::tests::detect_layout::karate_pom_json::lists_the_other_output_keys_as_unused` | ☑ |
| ER-05 | Export follows Report | `grace_core::history_list::tests::actions::export_follows_report`; `grace::history::tests::export::follows_report_off_without_a_report_and_while_busy` (off with no report, while a run is active and while the runner is busy), `sits_between_report_and_re_run` | ☑ |
| ER-06 | Main refuses a malformed id | n/a by type: no IPC to send a malformed id through, and the row's id is a listed run's (plan P3, Redesigns, `app`). The runner's own refusal keeps its tests: `grace_core::model::history::tests::run_id::accepts_ids_and_rejects_traversal`, `grace_core::runner::tests::history::no_report_path_or_export_source_for_a_cancelled_run_or_an_unknown_id` | ☑ |
| ER-07 | Closing the dialog does nothing | `grace::history::tests::export::closing_the_dialog_does_nothing` (the dialog was asked, nothing written, no notice); `grace-e2e/tests/history.rs::export_a_runs_report` | ☑ |
| ER-08 | The zip holds the report | `grace_core::report_zip::tests::holds_the_report_and_leaves_out_run_json_and_karate_json`, `a_secret_in_the_files_left_out_never_reaches_the_zip`, `holds_a_big_report_whole`, `windows_own_tar_unpacks_it` | ☑ |
| ER-09 | Any characters in the chosen path | `grace_core::report_zip::tests::writes_to_the_chosen_path_whatever_its_characters` | ☑ |
| ER-10 | A zip that cannot be written leaves nothing | `grace_core::report_zip::tests::leaves_nothing_when_the_folder_is_gone`, `keeps_the_file_it_would_replace_when_it_fails`, `leaves_nothing_when_the_destination_cannot_be_written`; `grace::history::tests::export::says_why_when_the_zip_cannot_be_written_and_leaves_nothing` (the notice) | ☑ |
| ER-11 | Export a run's report (e2e) | `grace-e2e/tests/history.rs::export_a_runs_report` (the success notice, and the zip holds `karate-summary.html` and the run's JUnit files); `grace::history::tests::export::saves_the_zip_where_the_dialog_says_and_says_so` | ☑ |

### FB · Find Maven and Gradle when they are not on PATH

[Spec](../specs/2026-11-03-find-build-tools.md) · [#231](https://github.com/hpagniez/grace/issues/231) · phase P4 · 6 scenarios

| ID | Scenario | Proof in GPUI Grace | Ported |
|---|---|---|---|
| FB-01 | Maven in MAVEN_HOME | `grace-core::runner::tests::libraries::runs_the_maven_of_maven_home_when_the_project_has_no_wrapper` | ☑ |
| FB-02 | M2_HOME when MAVEN_HOME has no Maven | `grace-core::runner::tests::libraries::opening_lists_with_m2_homes_maven_when_maven_home_has_none` | ☑ |
| FB-03 | Gradle in GRADLE_HOME | `grace-core::runner::tests::libraries::opening_lists_with_gradle_homes_gradle` | ☑ |
| FB-04 | PATH comes first | `grace-core::runner::tests::libraries::opening_lists_with_the_maven_on_path_before_maven_homes` | ☑ |
| FB-05 | IntelliJ IDEA's Maven, the newest first | `grace-core::runner::tests::libraries::opening_lists_with_the_newest_intellij_ideas_maven`, `grace-core::karate::libraries::tests::find_tool::then_takes_intellij_ideas_maven_the_newest_build_first` (both Windows only: Grace looks for IntelliJ IDEA's Maven on Windows alone) | ☑ |
| FB-06 | No Maven anywhere | `grace-core::runner::tests::libraries::says_when_there_is_no_tool` | ☑ |

### OT · Open in VS Code from the test tree

[Spec](../specs/2026-11-03-open-in-editor-from-tree.md) · [#222](https://github.com/hpagniez/grace/issues/222) · phase P3 · 6 scenarios

| ID | Scenario | Proof in GPUI Grace | Ported |
|---|---|---|---|
| OT-01 | A right-click on a scenario asks for the menu | `grace::tree::tests::open_in_vs_code::a_right_click_shows_the_menu_at_the_pointer_for_a_test_at_its_line_and_keeps_the_selection`, `…a_right_click_on_a_rows_run_button_and_the_menu_key_on_the_focus_row_show_it_too` | ☑ |
| OT-02 | A folder has no menu | `grace::tree::tests::open_in_vs_code::a_feature_opens_at_its_top_and_a_folder_and_the_lists_padding_show_no_menu`; `grace_core::editor::tests::editor_place::opens_a_feature_at_its_top_and_a_folder_nowhere` | ☑ |
| OT-03 | A failed test opens at its failed step | `grace::tree::tests::open_in_vs_code::a_failed_test_opens_at_its_failed_step_even_in_a_called_feature`, `…a_failed_test_without_a_place_opens_at_its_own_line`; `grace_core::editor::tests::editor_place::opens_a_failed_test_where_karate_says_it_failed_even_in_a_called_feature` | ☑ |
| OT-04 | A feature opens at its top | `grace::tree::tests::open_in_vs_code::a_feature_opens_at_its_top_and_a_folder_and_the_lists_padding_show_no_menu`; `grace_core::editor::tests::editor_place::opens_a_feature_at_its_top_and_a_folder_nowhere` | ☑ |
| OT-05 | Main refuses a malformed menu request | Nothing to refuse: no IPC, and a path and a line are typed (plan P3, Redesigns, `app`) | ☑ |
| OT-06 | Open a scenario from the tree (e2e) | `grace-e2e/tests/editor.rs::open_a_scenario_from_the_tree` | ☑ |

### OE · Open a test in VS Code

[Spec](../specs/2026-11-03-open-in-editor.md) · [#68](https://github.com/hpagniez/grace/issues/68) · phase P3 · 11 scenarios

| ID | Scenario | Proof in GPUI Grace | Ported |
|---|---|---|---|
| OE-01 | The button opens the test at its line | `grace::details::tests::open_in_vs_code::opens_the_test_at_its_line_during_a_run_too`; `grace::app::tests::open_in_editor::hands_the_checked_file_to_the_system_as_a_vs_code_link` | ☑ |
| OE-02 | The button shows during a run | `grace::details::tests::open_in_vs_code::opens_the_test_at_its_line_during_a_run_too` | ☑ |
| OE-03 | The error's place is a link | `grace::details::tests::open_in_vs_code::makes_the_place_karate_names_on_the_errors_first_line_a_link`, `…takes_a_lowercase_drive_and_slash_separators`; `grace_core::editor::tests::failed_at` | ☑ |
| OE-04 | An error without a place has no link | `grace::details::tests::open_in_vs_code::shows_an_error_without_a_place_as_text_a_config_failure`, `…_a_place_inside_a_sentence`; `grace_core::editor::tests::failed_at::finds_none_in_an_error_without_a_place` | ☑ |
| OE-05 | A feature of the tree resolves under the classpath | `grace_core::runner::tests::editor::resolves_a_tree_path_through_the_classpath_and_keeps_an_absolute_path` (real Java and Karate) | ☑ |
| OE-06 | Main opens only files of the open project | `grace_core::runner::tests::editor::refuses_a_file_outside_the_open_project_and_one_that_was_deleted`, `opens_nothing_with_no_project_open`; `grace_core::editor::tests::project_file::refuses_a_file_outside_the_project_a_missing_file_and_the_project_folder`, `…refuses_a_path_outside_the_project_without_reading_it_a_share_or_a_device_is_never_reached`, `…refuses_a_file_reached_through_a_link_to_a_folder_outside_the_project`; the notice: `grace::app::tests::open_in_editor::says_so_and_opens_nothing_for_a_file_outside_the_open_project` | ☑ |
| OE-07 | Main refuses a malformed request (e2e) | Nothing to refuse: no IPC, and a path and a line are typed (plan P3, Redesigns, `app`) | ☑ |
| OE-08 | The link VS Code opens | `grace_core::editor::tests::vscode_url::uses_slash_separators_and_encodes_what_a_url_needs` | ☑ |
| OE-09 | The link to a file on a share | `grace_core::editor::tests::vscode_url::keeps_a_share_paths_two_leading_slashes_as_vs_code_reads_them` | ☑ |
| OE-10 | Open a scenario in VS Code (e2e) | `grace-e2e/tests/editor.rs::open_a_scenario_in_vs_code` | ☑ |
| OE-11 | VS Code is not installed (e2e) | `grace::app::tests::open_in_editor::says_so_and_opens_nothing_when_no_program_takes_the_link`; `grace-e2e/tests/editor.rs::it_says_so_when_vs_code_is_not_installed`; the Shell's own answer: `grace::seams::windows_url_tests::asks_the_shell_whether_a_program_takes_the_scheme` | ☑ |

### SC · Step comments in Details

[Spec](../specs/2026-11-03-step-comments.md) · [#243](https://github.com/hpagniez/grace/issues/243) · phase P3 · 8 scenarios

| ID | Scenario | Proof in GPUI Grace | Ported |
|---|---|---|---|
| SC-01 | A run's step keeps Karate's comments | `grace-core::karate::steps::tests::extract_steps::keeps_the_comments_karate_attached_to_a_step_backgrounds_too_step_comments_r1` | ☑ |
| SC-02 | The file reader attaches comments as Karate does | `grace-core::karate::steps::tests::file_steps::attaches_the_comments_above_a_step_as_karate_does_step_comments_r1` | ☑ |
| SC-03 | Background steps keep their comments | `grace-core::karate::steps::tests::file_steps::attaches_the_comments_above_a_step_as_karate_does_step_comments_r1` (the file); `grace-core::karate::steps::tests::extract_steps::keeps_the_comments_karate_attached_to_a_step_backgrounds_too_step_comments_r1` (a run) | ☑ |
| SC-04 | A comment attached to no step is not shown | `grace-core::karate::steps::tests::file_steps::attaches_the_comments_above_a_step_as_karate_does_step_comments_r1` (the six places of the table) | ☑ |
| SC-05 | Comments show above their step | `grace::details::tests::a_test::shows_a_steps_comments_above_it` | ☑ |
| SC-06 | The paused step shows its comments | `grace::details::tests::step_debugger::marks_the_step_the_run_is_paused_before_with_its_comments_or_names_the_called_feature` | ☑ |
| SC-07 | Comments are masked | `grace-core::mask::tests::mask_event::masks_the_run_text_of_every_event` (a secret in a step comment) | ☑ |
| SC-08 | Comments before and after a run (e2e) | `grace-e2e/tests/details.rs::failure_details` (before the run, the file's step with its comment; after it, the failed step's comment and the error box: place, comment, step) | ☑ |

### TO · Open the test tree with only its folders open

[Spec](../specs/2026-11-03-tree-folders-open.md) · [#224](https://github.com/hpagniez/grace/issues/224) · phase P2 · 18 scenarios

| ID | Scenario | Proof in GPUI Grace | Ported |
|---|---|---|---|
| TO-01 | A project opens with its features closed | `grace-e2e/tests/tree.rs::features_start_closed_and_a_click_opens_one`, `grace::tree::tests::a_project_opens_with_its_features_closed` | ☑ |
| TO-02 | A refresh keeps what I opened and closed | `grace::tree::tests::a_refresh_keeps_what_was_opened_and_closed_and_a_new_feature_starts_closed` | ☑ |
| TO-03 | A feature new in a refresh starts closed | `grace::tree::tests::a_refresh_keeps_what_was_opened_and_closed_and_a_new_feature_starts_closed` | ☑ |
| TO-04 | Another project starts closed again | `grace::tree::tests::another_project_starts_closed_again` | ☑ |
| TO-05 | A click on a closed feature's name opens and selects it | `grace-e2e/tests/tree.rs::features_start_closed_and_a_click_opens_one` | ☑ |
| TO-06 | A click on an open feature's name keeps it open | `grace-e2e/tests/tree.rs::features_start_closed_and_a_click_opens_one` (the second press) | ☑ |
| TO-07 | The chevron still closes a feature | `grace-e2e/tests/tree.rs::the_chevron_opens_and_closes_a_feature` | ☑ |
| TO-08 | Moving with the keys does not open features | `grace-e2e/tests/tree.rs::the_keys_move_through_the_rows` | ☑ |
| TO-09 | An outline opens with its feature | `grace::tree::tests::an_outline_opens_with_its_feature`, `grace-e2e/tests/open.rs::open_a_project_and_see_its_tests` (the outline and its rows) | ☑ |
| TO-10 | A run of one feature opens it as it starts | `grace-e2e/tests/tree.rs::ctrl_enter_runs_the_focused_row`, `grace::tree::tests::a_run_of_one_feature_opens_it_as_it_starts` | ☑ |
| TO-11 | Run all opens only the features with a failure | `grace::tree::tests::run_all_opens_only_the_features_with_a_failure_and_never_one_closed_during_it` | ☑ |
| TO-12 | A run never reopens a feature I closed during it | `grace::tree::tests::run_all_opens_only_the_features_with_a_failure_and_never_one_closed_during_it` | ☑ |
| TO-13 | A run opens a feature inside a closed folder, and leaves the folder closed | `grace::tree::tests::a_run_opens_a_feature_inside_a_closed_folder_and_leaves_the_folder_closed` | ☑ |
| TO-14 | A failure leaves a closed outline closed | `grace::tree::tests::a_failure_leaves_a_closed_outline_closed` | ☑ |
| TO-15 | What a run opened stays open | `grace::tree::tests::run_all_opens_only_the_features_with_a_failure_and_never_one_closed_during_it` | ☑ |
| TO-16 | A pause still opens the way to the paused test | `grace::tree::tests::step_debugger::a_pause_in_an_outlines_row_opens_its_feature_and_selects_it`, `a_pause_in_a_closed_feature_opens_it_and_scrolls_to_the_test_on_each_pause` | ☑ |
| TO-17 | Statuses do not move rows | `grace::tree::tests::statuses_do_not_build_the_rows_again` | ☑ |
| TO-18 | A feature opening above the view does not move it | `grace::tree::tests::a_feature_opening_above_the_view_does_not_move_it` | ☑ |

### WM · Watch mode: re-run on save

[Spec](../specs/2026-11-03-watch-mode.md) · [#67](https://github.com/hpagniez/grace/issues/67) · phase P4 · 17 scenarios

| ID | Scenario | Proof in GPUI Grace | Ported |
|---|---|---|---|
| WM-01 | The toggle turns watch mode on and is remembered | `grace_core::runner::tests::watch::turning_on_saves_it_sends_it_and_is_replayed`, `applies_a_choice_it_cannot_save_and_says_so`; the button: `grace::toolbar::tests::the_watch_toggle_watch_mode_r1`; pressed once the runner answers: `grace-e2e/tests/watch.rs::a_save_runs_the_saved_feature_while_watch_is_on` | ☑ |
| WM-02 | Main refuses a malformed request | Nothing to refuse: no IPC, and `set_watch` takes a `bool` (plan P4, as OE-07) | ☑ |
| WM-03 | The toggle works during a run | `grace::toolbar::tests::the_watch_toggle_watch_mode_r1::stays_on_during_a_run_and_is_off_during_an_open_and_with_no_project`; applied during a run: `grace_core::runner::tests::watch::turning_watch_mode_off_drops_the_saves_waiting`; refused during an open: `refuses_the_toggle_while_a_project_is_being_opened` | ☑ |
| WM-04 | A saved feature runs | `grace_core::runner::tests::watch::runs_a_saved_feature_as_its_selection_and_its_run_starts_no_other` | ☑ |
| WM-05 | Nothing runs while off | `grace_core::runner::tests::watch::runs_nothing_while_off` | ☑ |
| WM-06 | Only features count | `grace_core::watch::tests::watch_features::does_not_count_other_files` (`karate-config.js` and `data.json` written, then a feature: the batch holds the feature alone) and `counts::leaves_other_files_and_the_skipped_folders`; the runner runs only what a batch holds | ☑ |
| WM-07 | An event with no new modified time does not count | `grace_core::watch::tests::watch_features::does_not_count_an_event_with_no_new_modified_time` (an attribute event on a feature saved before the start, and on one already counted) | ☑ |
| WM-08 | A broken project is still watched | `grace_core::runner::tests::watch::watches_a_project_whose_dry_run_failed_and_runs_the_fix` | ☑ |
| WM-09 | Skipped folders do not count | `grace_core::watch::tests::watch_features::does_not_count_other_files` (`node_modules/x/c.feature` written) and `counts::leaves_other_files_and_the_skipped_folders` | ☑ |
| WM-10 | Save all is one run | `grace_core::runner::tests::watch::runs_two_features_saved_together_as_one_run_with_no_selection` | ☑ |
| WM-11 | The filter applies | `grace_core::runner::tests::watch::runs_only_the_tests_that_match_the_filter` | ☑ |
| WM-12 | A called feature is skipped quietly | `grace_core::runner::tests::watch::skips_a_feature_with_nothing_to_run_without_a_notice` | ☑ |
| WM-13 | A save during a run waits | `grace_core::runner::tests::watch::runs_a_save_made_during_a_run_once_the_run_ends` | ☑ |
| WM-14 | Cancel drops waiting saves | `grace_core::runner::tests::watch::cancel_drops_the_saves_waiting` | ☑ |
| WM-15 | A watcher error stops watch mode | `grace_core::runner::tests::watch::a_watcher_error_stops_watch_mode_in_memory_only`, `turned_on_again_after_an_error_it_watches` | ☑ |
| WM-16 | Closing the project stops watching | `grace_core::runner::tests::watch::closing_the_project_stops_watching`, `opening_another_project_stops_watching_the_first`, `dispose_stops_it_before_a_waiting_batch_runs` | ☑ |
| WM-17 | Re-run on save in the app (e2e) | `grace-e2e/tests/watch.rs::a_save_runs_the_saved_feature_while_watch_is_on` | ☑ |

### BN · Build the project's Java code from the not-built notice

[Spec](../specs/2026-11-04-build-from-notice.md) · [#233](https://github.com/hpagniez/grace/issues/233) · phase P4 · 10 scenarios

| ID | Scenario | Proof in GPUI Grace | Ported |
|---|---|---|---|
| BN-01 | The notice offers to build | `grace-core::runner::tests::build::offers_build_with_the_not_built_notice`, `grace::window::tests::offers_build_in_a_notice_that_asks_for_it_off_while_busy`, `grace-e2e/tests/project_setup.rs::the_not_built_notice_builds_the_projects_java_code` | ☑ |
| BN-02 | No tool, no button | `grace-core::runner::tests::build::offers_no_build_without_a_tool` | ☑ |
| BN-03 | Building, then refreshing | `grace-core::runner::tests::build::builds_with_test_compile_then_refreshes`, `grace-core::runner::tests::build::says_it_is_building_also_in_a_replay`, `grace::progress::tests::after_a_run_r14_2::says_when_the_build_tool_builds_the_projects_java_code`, `grace-e2e/tests/project_setup.rs::the_not_built_notice_builds_the_projects_java_code` | ☑ |
| BN-04 | A build that rewrites no class still counts | `grace-core::runner::tests::build::a_gradle_build_that_rewrites_no_class_still_counts` | ☑ |
| BN-05 | A Gradle project | `grace-core::runner::tests::build::builds_a_gradle_project_with_test_classes_without_a_daemon` | ☑ |
| BN-06 | The build fails | `grace-core::runner::tests::build::says_the_builds_first_error_and_keeps_build` | ☑ |
| BN-07 | No JDK | `grace-core::runner::tests::build::says_building_needs_a_jdk_after_the_compilers_question`, `grace-core::runner::tests::build::says_nothing_of_a_jdk_when_java_home_has_javac` | ☑ |
| BN-08 | Cancel while building | `grace-core::runner::tests::build::stops_the_build_on_cancel` | ☑ |
| BN-09 | Busy | `grace::window::tests::offers_build_in_a_notice_that_asks_for_it_off_while_busy`, `grace-core::runner::tests::build::refuses_a_second_build_while_one_runs` | ☑ |
| BN-10 | Grace builds only on a click | `grace-core::runner::tests::build::builds_only_on_a_click` | ☑ |

### EP · Run properties as environment variables, imported from a secrets file

[Spec](../specs/2026-11-04-env-var-properties.md) · [#230](https://github.com/hpagniez/grace/issues/230) · phase P2 · 26 scenarios

| ID | Scenario | Proof in GPUI Grace | Ported |
|---|---|---|---|
| EP-01 | The name rules follow the kind | `grace-core::model::env::tests::environment_variables::the_kind_picks_the_rule`; `grace-core::properties_draft::tests::env_variable_picks_the_name_rule_and_save_sends_it` | ☑ |
| EP-02 | Stripped variables cannot be set | `grace-core::model::env::tests::environment_variables::cannot_be_one_grace_strips_from_karates_environment_in_any_case`; `grace-core::import_plan::tests::skips_a_value_the_value_rules_refuse_and_a_reserved_variable` | ☑ |
| EP-03 | Two variables that differ only in case | `grace-core::properties_draft::tests::two_variables_that_differ_only_in_case_are_duplicates_a_property_beside_them_is_not` | ☑ |
| EP-04 | Switching the kind keeps a saved secret | `grace-core::properties_draft::tests::ticking_env_variable_on_a_saved_secret_keeps_it`; `grace-core::runner::tests::properties::the_kind_is_saved_and_switching_it_keeps_the_secret` | ☑ |
| EP-05 | An environment variable reaches the run and is masked | `grace-core::runner::tests::properties::an_environment_variable_reaches_the_run_masked_and_stays_out_of_run_args_txt` | ☑ |
| EP-06 | Both kinds in one run | `grace-core::runner::tests::properties::both_kinds_in_one_run` | ☑ |
| EP-07 | The variable replaces the machine's in any letter case | `grace-core::runner::tests::properties::the_machines_variable_is_replaced_in_any_case` | ☑ |
| EP-08 | The environment's variable wins over a shared one in another case | `grace-core::runner::tests::properties::the_environments_variable_wins_over_a_shared_one_in_another_case` | ☑ |
| EP-09 | Dry runs get no environment variables | `grace-core::runner::tests::properties::dry_runs_get_no_environment_variables` | ☑ |
| EP-10 | Old rows load as system properties | `grace-core::settings::tests::environment_and_run_properties::an_environment_variable_row_keeps_its_kind_a_row_without_one_is_a_system_property` | ☑ |
| EP-11 | A malformed kind is kept, not loaded | `grace-core::settings::tests::environment_and_run_properties::a_malformed_kind_or_a_name_its_kind_refuses_is_named_and_kept_not_loaded` | ☑ |
| EP-12 | Main parses a .properties file as Java does | `grace-core::properties_file::tests::parse_properties::reads_keys_the_way_java_util_properties_load_does` | ☑ |
| EP-13 | A byte order mark is dropped | `grace-core::properties_file::tests::read_properties_file::drops_a_utf_8_byte_order_mark_and_reads_the_rest_as_iso_8859_1` | ☑ |
| EP-14 | A malformed escape refuses the file | `grace-core::properties_file::tests::read_properties_file::refuses_a_malformed_escape_without_a_value_in_the_message` | ☑ |
| EP-15 | A file over 1 MB is refused | `grace-core::properties_file::tests::read_properties_file::refuses_a_file_over_1_mb` | ☑ |
| EP-16 | Closing the Open dialog does nothing | `grace::properties::tests::back_changes_nothing_and_no_file_picked_shows_no_step` | ☑ |
| EP-17 | The import step lists adds, replaces and skips | `grace::properties::tests::import_shows_what_it_adds_and_puts_secret_variables_in_the_draft`; `grace-core::import_plan::tests::adds_replaces_and_skips_as_variables_with_no_prefix` | ☑ |
| EP-18 | A file that is no .properties file shows no line of it | `grace::properties::tests::import_shows_what_it_adds_and_puts_secret_variables_in_the_draft` (the empty key counted, not listed) | ☑ |
| EP-19 | Two keys with one name | `grace-core::import_plan::tests::skips_a_key_that_maps_to_the_name_of_an_earlier_one` | ☑ |
| EP-20 | An invalid prefix blocks the import | `grace::properties::tests::an_invalid_prefix_blocks_the_import` | ☑ |
| EP-21 | An import past the list limit is blocked | `grace::properties::tests::an_import_past_the_list_limit_is_blocked` | ☑ |
| EP-22 | Import adds to the draft only | `grace::properties::tests::import_shows_what_it_adds_and_puts_secret_variables_in_the_draft`; `grace-core::properties_draft::tests::import_puts_secret_variables_in_the_draft_replacing_in_place` | ☑ |
| EP-23 | Back changes nothing | `grace::properties::tests::back_changes_nothing_and_no_file_picked_shows_no_step` | ☑ |
| EP-24 | Import into an environment with no list yet | `grace-core::properties_draft::tests::imports_into_the_chosen_environments_new_list` | ☑ |
| EP-25 | Import needs secret storage | `grace::properties::tests::without_secret_storage_nothing_can_become_a_secret`; `grace-e2e/tests/properties.rs::without_secret_storage_no_secret_can_be_saved` (Linux) | ☑ |
| EP-26 | Import a secrets file and run with it (e2e) | `grace-e2e/tests/properties.rs::import_a_secrets_file_and_run_with_it` (Windows) | ☑ |

### GF · Say once when the config fails, and group failures that share an error

[Spec](../specs/2026-11-04-group-failures.md) · [#229](https://github.com/hpagniez/grace/issues/229) · phase P3 · 22 scenarios

| ID | Scenario | Proof in GPUI Grace | Ported |
|---|---|---|---|
| GF-01 | A test whose config failed is failed | `grace-core::karate::run_state::tests::run_state_config_failures_and_karates_reason_229::fails_the_tests_whose_config_failed` | ☑ |
| GF-02 | A test with its own SCENARIO_EXIT keeps its status | `grace-core::karate::run_state::tests::run_state::marks_running_then_passed_or_failed`, `…::run_state_config_failures_and_karates_reason_229::does_not_fail_a_test_twice_across_batches` | ☑ |
| GF-03 | Karate's synthetic step shows without "undefined" | `grace-core::karate::steps::tests::extract_steps::shows_a_step_with_no_keyword_by_its_text_alone_229_r1_3` | ☑ |
| GF-04 | Karate's synthetic step has no breakpoint dot | `grace::details::tests::breakpoints::has_no_toggle_on_a_step_below_line_1` | ☑ |
| GF-05 | The reason is Karate's errorReason | `grace-core::karate::run_state::tests::run_state_config_failures_and_karates_reason_229::sends_where_karates_reason_starts`; `grace-core::state::tests::reduce_karates_reason_229_r2_1::keeps_where_the_reason_starts_until_the_test_runs_again` | ☑ |
| GF-06 | Two karate.fail calls at different lines share an error | `grace_core::failures::tests::failure_groups::groups_karate_fail_at_different_lines` | ☑ |
| GF-07 | A thrown string's position is left out | `grace_core::failures::tests::failure_groups::groups_a_thrown_string_at_different_positions` | ☑ |
| GF-08 | A config failure's reason is its whole error | `grace-core::karate::run_state::tests::run_state_config_failures_and_karates_reason_229::fails_the_tests_whose_config_failed` (its reason starts at 0, the whole error) | ☑ |
| GF-09 | Failures at different places with one message form a group | `grace_core::failures::tests::failure_groups::groups_failures_at_different_places_with_one_message` | ☑ |
| GF-10 | A test hidden by the tag filter is left out | `grace_core::failures::tests::shown_leaves::keeps_only_the_matching_tests_under_hide_non_matching`; `grace::details::tests::failure_groups::leaves_out_a_test_the_tag_filter_hides` | ☑ |
| GF-11 | No group while a run goes on | `grace::details::tests::failure_groups::shows_no_group_while_a_run_goes_on` (and the folder's list in `a_folder_lists_its_failures_by_error_largest_first`); the banner's in `grace::failures::tests::goes_while_a_run_goes_on` | ☑ |
| GF-12 | Step through a group | `grace::details::tests::failure_groups::steps_through_a_group_and_keeps_the_focus_on_the_button`, `keeps_the_focus_on_the_pressed_button`; `grace-e2e/tests/failures.rs` | ☑ |
| GF-13 | Stepping wraps round | `grace::details::tests::failure_groups::wraps_round_both_ways`; `grace_core::failures::tests::stepping::wraps_round_both_ways` | ☑ |
| GF-14 | A lone failure has no stepping | `grace::details::tests::failure_groups::a_lone_failure_has_no_stepping` | ☑ |
| GF-15 | A folder lists its failures by error, largest first | `grace::details::tests::failure_groups::a_folder_lists_its_failures_by_error_largest_first`; `grace_core::failures::tests::stepping::lists_the_largest_group_first_and_keeps_tree_order_among_equals` | ☑ |
| GF-16 | Go to first | `grace::details::tests::failure_groups::go_to_first_selects_the_first_test_of_a_group_in_tree_order` (the focus does not go on to the test's heading, see Redesigns) | ☑ |
| GF-17 | A folder without a group shows no list | `grace::details::tests::failure_groups::a_folder_without_a_group_shows_no_list` | ☑ |
| GF-18 | The banner names the config file and its line | `grace::failures::tests::names_the_config_file_and_opens_it_at_its_line` | ☑ |
| GF-19 | A config message with no line opens line 1 | `grace::failures::tests::opens_line_1_when_the_message_has_none`; `grace_core::failures::tests::config_failure::drops_classpath_and_opens_line_1_when_the_message_has_none` | ☑ |
| GF-20 | The banner goes when the next run starts | `grace::failures::tests::goes_while_a_run_goes_on`, `counts_only_the_last_runs_failures` (a run's start empties `failed_keys`: `grace_core::state::tests`) | ☑ |
| GF-21 | No banner for ordinary failures | `grace::failures::tests::shows_nothing_for_ordinary_failures` | ☑ |
| GF-22 | A broken karate-config.js, end to end (e2e) | `grace-e2e/tests/failures.rs::a_broken_karate_config_says_so_once_and_the_failures_step` | ☑ |

### PD · Start from the project's pom

[Spec](../specs/2026-11-04-pom-defaults.md) · [#228](https://github.com/hpagniez/grace/issues/228) · phase P4 · 17 scenarios

| ID | Scenario | Proof in GPUI Grace | Ported |
|---|---|---|---|
| PD-01 | karate-pom.json starts the controls (e2e) | `grace-core::runner::tests::pom::karate_pom_json_starts_the_controls_and_a_run_passes_them`; `grace-e2e/tests/project_setup.rs::karate_pom_json_starts_the_environment_filter_and_thread_count` | ☑ |
| PD-02 | What the person saved wins | `grace-core::runner::tests::pom::what_the_person_saved_wins` | ☑ |
| PD-03 | Each control on its own | `grace-core::runner::tests::pom::each_control_decides_on_its_own` | ☑ |
| PD-04 | Picking no environment is saved | `grace-core::runner::tests::pom::picking_no_environment_is_saved` | ☑ |
| PD-05 | Saving run properties does not save the pom's environment | `grace-core::runner::tests::pom::saving_run_properties_does_not_save_the_poms_environment` (the save the Properties dialog calls) | ☑ |
| PD-06 | A pom filter whose tags no test has is not saved | `grace-core::runner::tests::pom::a_pom_filter_whose_tags_no_test_has_is_not_saved` | ☑ |
| PD-07 | Refresh applies an edited pom to the controls with nothing saved | `grace-core::runner::tests::pom::refresh_applies_an_edited_pom_to_the_controls_with_nothing_saved` | ☑ |
| PD-08 | Refresh drops a value the pom no longer gives | `grace-core::runner::tests::pom::refresh_drops_a_value_the_pom_no_longer_gives` | ☑ |
| PD-09 | Tag entries the filter can show | `grace-core::runner::tests::setup::opening_shows_the_poms_tag_entries_in_the_filter_and_names_none`, `grace-core::karate::pom::tests::read_pom::takes_env_tags_and_threads` and the four `shows_the_tag_entries_*_as_chips` beside it | ☑ |
| PD-10 | Tag entries the filter cannot show are named | `grace-core::runner::tests::setup::opening_keeps_the_tag_entry_it_can_show_and_names_the_other`, `grace-core::karate::pom::tests::read_pom::names_the_tag_entries_of_any_of_it_cannot_show` and the four `names_the_tag_entries_of_*` beside it; the notice's sentence: `grace-core::karate::command::tests::detect_layout::karate_pom_json::says_both_settings_first` | ☑ |
| PD-11 | An env or thread count Grace cannot take is named | `grace-core::runner::tests::setup::opening_picks_no_env_and_1_thread_for_values_it_cannot_take_and_names_them`, `grace-core::karate::pom::tests::read_pom::names_an_env_or_a_thread_count_grace_cannot_take` | ☑ |
| PD-12 | The notice names only what Grace does not use | `grace-core::runner::tests::pom::the_notice_names_only_what_grace_does_not_use` | ☑ |
| PD-13 | Surefire passes the project's karate.env (e2e) | `grace-core::runner::tests::pom::surefire_passes_a_maven_projects_karate_env`; `grace-e2e/tests/project_setup.rs::mavens_karate_env_starts_the_environment` | ☑ |
| PD-14 | Maven's karate.env | `grace-core::karate::maven::tests`, one test per row (`takes_the_karate_env_property_alone`, `takes_surefires_entry_as_written`, `resolves_surefires_karate_env_from_the_properties`, `resolves_one_reference_inside_other_text`, `gives_none_when_surefires_property_is_missing_without_falling_back`, `takes_failsafes_entry`, `takes_surefires_entry_in_plugin_management`, `puts_surefire_before_failsafe`, `leaves_out_an_executions_configuration`, `leaves_out_a_profiles_properties`, `leaves_out_a_comment`, `gives_none_for_a_name_grace_does_not_take`, `gives_none_when_elements_are_not_well_nested`); opening: `grace-core::runner::tests::pom::surefire_passes_a_maven_projects_karate_env` | ☑ |
| PD-15 | karate-pom.json wins over pom.xml | `grace-core::runner::tests::pom::opening_takes_karate_pom_jsons_env_over_pom_xmls`, `grace-core::runner::setup::tests::pom_start::puts_karate_pom_jsons_env_first` | ☑ |
| PD-16 | An unused karate-pom.json env keeps pom.xml out | `grace-core::runner::tests::pom::opening_keeps_pom_xml_out_when_karate_pom_jsons_env_is_unused_and_names_it`, `grace-core::runner::setup::tests::pom_start::keeps_pom_xml_out_when_karate_pom_jsons_env_is_unused` | ☑ |
| PD-17 | A Gradle project gets nothing from its build file | `grace-core::runner::tests::pom::a_gradle_project_gets_nothing_from_its_build_file` | ☑ |

### RP · Reorder the bottom panel tabs

[Spec](../specs/2026-11-04-reorder-panel-tabs.md) · [#94](https://github.com/hpagniez/grace/issues/94) · phase P3 · 14 scenarios

| ID | Scenario | Proof in GPUI Grace | Ported |
|---|---|---|---|
| RP-01 | The tabs start in their usual order | `grace::bottom_panel::tests::tabs::start_with_console_history_http`; `grace-e2e/tests/panel.rs::the_tabs_move_with_alt_left_and_alt_right_and_their_order_survives_a_restart` (the names in the accessibility tree) | ☑ |
| RP-02 | Variables stays after the three | `grace-core::panel_tabs::tests::falls_back_to_the_default` (an order naming "variables" is unusable, and `TabId` holds only the three). The Variables tab stays last, cannot be dragged and takes no drop or Alt+arrow: `grace::bottom_panel::tests::tabs::variables_cannot_be_dragged`, `a_tab_dropped_on_variables_moves_nothing`, `alt_left_does_not_move_variables` | ☑ |
| RP-03 | Dragging a tab onto another takes its place | `grace::bottom_panel::tests::tabs::a_dragged_tab_takes_the_place_of_the_tab_it_is_dropped_on_and_is_saved` (HTTP onto Console); `grace-core::panel_tabs::tests::puts_the_tab_in_the_place_asked_and_shifts_the_ones_between` (the three examples) | ☑ |
| RP-04 | A drop marker shows where the tab will land | `grace::bottom_panel::tests::tabs::a_drop_bar_shows_on_the_side_the_tab_will_land_and_not_over_the_dragged_tab` | ☑ |
| RP-05 | Dragging "HTTP" over "History" marks the left side | `grace::bottom_panel::tests::tabs::dragging_a_tab_from_the_right_marks_the_left_side` | ☑ |
| RP-06 | A drag that goes nowhere changes nothing | `grace::bottom_panel::tests::tabs::a_drag_that_ends_on_itself_changes_and_saves_nothing`; `grace::bottom_panel::tests::tabs::a_drop_outside_the_tabs_changes_and_saves_nothing`; Escape, the pointer moved after it: `grace::bottom_panel::tests::tabs::escape_cancels_a_tab_drag_and_saves_nothing`, with `another_key_leaves_a_tab_drag_going` beside it ([#396](https://github.com/hpagniez/grace/issues/396)) | ☑ |
| RP-07 | A drag keeps the shown tab | `grace::bottom_panel::tests::tabs::a_dragged_tab_takes_the_place_of_the_tab_it_is_dropped_on_and_is_saved` (the shown tab stays Console) | ☑ |
| RP-08 | Something dragged in from outside is ignored | `grace::bottom_panel::tests::tabs::a_file_dragged_in_from_outside_shows_no_bar_and_moves_no_tab` | ☑ |
| RP-09 | Alt+Right moves a tab one place right | `grace::bottom_panel::tests::tabs::alt_right_and_alt_left_move_a_focused_tab_keep_its_focus_and_save`; `grace::bottom_panel::tests::tabs::alt_right_stops_at_the_last_place_and_the_shown_tab_stays`; `grace-e2e/tests/panel.rs::the_tabs_move_with_alt_left_and_alt_right_and_their_order_survives_a_restart` | ☑ |
| RP-10 | Alt+Left moves a tab one place left, and stops at the first place | `grace::bottom_panel::tests::tabs::alt_left_stops_at_the_first_place_without_saving`; `grace::bottom_panel::tests::tabs::alt_right_and_alt_left_move_a_focused_tab_keep_its_focus_and_save`; `grace-e2e/tests/panel.rs::the_tabs_move_with_alt_left_and_alt_right_and_their_order_survives_a_restart` | ☑ |
| RP-11 | Moving a tab does not change the shown tab | `grace::bottom_panel::tests::tabs::alt_right_stops_at_the_last_place_and_the_shown_tab_stays` | ☑ |
| RP-12 | The order is remembered | `grace::bottom_panel::tests::tabs::read_the_saved_order_before_the_first_paint`; `grace-core::settings::tests::panel_tabs::save_then_load_returns_the_order_as_a_json_list`; `grace-e2e/tests/panel.rs::the_tabs_move_with_alt_left_and_alt_right_and_their_order_survives_a_restart` (after a restart) | ☑ |
| RP-13 | An unusable saved order shows the default | `grace-core::panel_tabs::tests::falls_back_to_the_default` (each saved value of the table); `grace::bottom_panel::tests::tabs::an_unusable_saved_order_shows_the_default_and_stays_until_the_next_move` | ☑ |
| RP-14 | Storage that fails costs nothing | `grace::bottom_panel::tests::tabs::an_order_that_cannot_be_saved_is_only_forgotten`; `grace-core::settings::tests::panel_tabs::falls_back_to_the_default_when_the_file_cannot_be_read` | ☑ |

### SO · Offer the sub-folder that holds the Karate project

[Spec](../specs/2026-11-04-subfolder-offer.md) · [#232](https://github.com/hpagniez/grace/issues/232) · phase P4 · 8 scenarios

| ID | Scenario | Proof in GPUI Grace | Ported |
|---|---|---|---|
| SO-01 | The empty tree offers the Karate project below | `grace-core::runner::tests::subfolders::offers_the_karate_project_below_a_folder_with_no_test_without_listing_libraries`; `grace::tree::tests::offers_the_folders_below_an_empty_project`; `grace-e2e/tests/project_setup.rs::an_empty_folder_offers_the_karate_project_below_it` | ☑ |
| SO-02 | Picking the offer opens the sub-folder as a project | `grace-core::runner::tests::subfolders::opens_an_offered_folder_as_any_project`; `grace-e2e/tests/project_setup.rs::an_empty_folder_offers_the_karate_project_below_it` | ☑ |
| SO-03 | What looks like a Karate project | `grace-core::runner::tests::subfolders::offers_what_looks_like_a_karate_project` (every row of the table); `grace-core::karate::subfolders::tests` | ☑ |
| SO-04 | Grace does not look inside an offered folder | `grace-core::runner::tests::subfolders::offers_no_folder_inside_an_offered_one`; `grace-core::karate::subfolders::tests::never_offers_the_project_folder_and_does_not_look_inside_an_offered_one` | ☑ |
| SO-05 | A folder with tests gets no offer | `grace-core::runner::tests::subfolders::offers_nothing_when_the_tree_has_tests` | ☑ |
| SO-06 | A failed dry run gets no offer | `grace-core::runner::tests::subfolders::offers_nothing_after_a_failed_dry_run` | ☑ |
| SO-07 | Grace opens only a folder it offered | `grace-core::runner::tests::subfolders::refuses_a_folder_it_did_not_offer` | ☑ |
| SO-08 | A Maven project with nowhere to look for tests lists no libraries | `grace-core::runner::tests::subfolders::offers_the_karate_project_below_a_folder_with_no_test_without_listing_libraries` (on open), `skips_the_listing_on_refresh_too` | ☑ |

### TR · Trends

[Spec](../specs/2026-11-04-trends.md) · [#93](https://github.com/hpagniez/grace/issues/93) · phase P3 · 18 scenarios

| ID | Scenario | Proof in GPUI Grace | Ported |
|---|---|---|---|
| TR-01 | No runs, no strip | `grace::trends::tests::shows_no_strip_and_asks_nothing_with_no_run` (the tab says "No runs yet", no strip, nothing asked); `grace::trends::tests::leaves_with_the_history_and_asks_nothing_more` (the strip leaves with the last run) | ☑ |
| TR-02 | The strip covers every test with nothing selected | `grace::trends::tests::asks_for_the_whole_tree_and_draws_a_column_per_point` (caption "All tests", a column per point); `grace_core::trends::tests::find_trend::covers_the_whole_tree_oldest_first` | ☑ |
| TR-03 | The strip follows the tree selection | `grace::trends::tests::follows_the_tree_selection` (the runner is asked for the selected key, the caption is its tree label); `grace_core::trends::tests::labels::caption_names_a_node_as_the_tree_does`, `grace_core::trends::tests::labels::caption_says_all_tests_for_the_whole_tree`; `grace_core::trends::tests::find_trend::counts_only_the_tests_of_the_selection`; `grace-e2e/tests/trends.rs::the_strip_follows_the_tree_selection` | ☑ |
| TR-04 | A run that did not run the selection has no column | `grace_core::trends::tests::find_trend::gives_no_point_to_a_run_with_no_counted_test` | ☑ |
| TR-05 | A Re-run failed counts only the tests it ran | `grace_core::trends::tests::find_trend::covers_the_whole_tree_oldest_first` (a run that stored two of the tree's four tests is "2 of 4"); `grace_core::trends::tests::labels::tip_names_the_run_its_counts_and_its_time_per_test` ("15 of 412 tests") | ☑ |
| TR-06 | Only runs of the picked environment count | `grace_core::trends::tests::find_trend::counts_only_the_runs_of_the_environment`; `grace::trends::tests::asks_again_when_the_environment_changes` (the strip asks again for the picked environment); `grace-e2e/tests/trends.rs::a_run_on_another_environment_has_no_column` | ☑ |
| TR-07 | A debug run has no column | `grace_core::trends::tests::find_trend::leaves_out_a_debug_run` | ☑ |
| TR-08 | A selection no stored run ran | `grace::trends::tests::says_so_when_no_stored_run_ran_the_selection` (the words, the strip's height kept); `grace::trends::tests::drops_the_old_columns_when_main_gives_no_answer`; `grace_core::trends::tests::find_trend::gives_no_point_to_a_run_with_no_counted_test` | ☑ |
| TR-09 | Columns run oldest to newest | `grace::trends::tests::asks_for_the_whole_tree_and_draws_a_column_per_point` (oldest left, 12 px bars 16 px apart); `grace_core::trends::tests::find_trend::covers_the_whole_tree_oldest_first` | ☑ |
| TR-10 | Pass rate splits passed below and failed above | `grace_core::trends::tests::labels::the_pass_bar_splits_passed_below_and_failed_above_with_a_gap`; `grace::trends::tests::splits_the_pass_bar_and_scales_the_time_bar` (drawn: failed above, a 2 px gap, passed on the baseline) | ☑ |
| TR-11 | One selected test is all passed or all failed | `grace_core::trends::tests::labels::a_share_of_nothing_draws_nothing_and_one_test_fills_the_bar`, `grace_core::trends::tests::labels::pass_rate_words_one_test_as_passed_or_failed`; `grace::trends::tests::follows_the_tree_selection` ("Passed") | ☑ |
| TR-12 | The newest value is rounded down | `grace_core::trends::tests::labels::pass_rate_gives_a_percentage_rounded_down` (299 of 300 is 99%); `grace_core::trends::tests::labels::the_labels_are_the_newest_columns`; `grace::trends::tests::labels_the_newest_point` | ☑ |
| TR-13 | Time per test is the mean of the counted tests | `grace_core::trends::tests::labels::the_time_bars_scale_to_the_tallest_and_the_top_of_the_scale_is_said`; `grace_core::trends::tests::find_trend::gives_the_mean_time_of_the_counted_tests_that_have_one` (the mean of the counted tests); `grace::trends::tests::splits_the_pass_bar_and_scales_the_time_bar`; `grace-e2e/tests/trends.rs::the_strip_follows_the_tree_selection` ("Time per test 350 ms") | ☑ |
| TR-14 | A column's tooltip names the run | `grace::trends::tests::a_tooltip_names_the_run_a_column_stands_for` (a pointer at rest shows it below the column); `grace::trends::tests::names_each_column_by_its_run`; `grace_core::trends::tests::labels::tip_names_the_run_its_counts_and_its_time_per_test`, `grace_core::trends::tests::labels::tip_words_one_test_by_its_status_and_time`, `grace_core::trends::tests::labels::tip_leaves_out_a_time_it_does_not_have` | ☑ |
| TR-15 | A click on a column finds its run in the table | `grace::trends::tests::a_click_shows_the_runs_row` (a click, then Enter on the column that kept the focus, scroll the oldest run's row into view); `grace_core::trends::tests::scroll::*`; `grace-e2e/tests/trends.rs::a_column_finds_its_run_in_the_table` | ☑ |
| TR-16 | A finished run updates the strip | `grace::trends::tests::asks_again_when_the_history_changes` (the runner sends the list again as a run ends, and the strip asks again) | ☑ |
| TR-17 | Nothing is worked out while History is closed | `grace::trends::tests::asks_nothing_while_history_is_hidden` (the Console tab shows: nothing is asked; shown again, it asks again, and the strip is dropped with the tab) | ☑ |
| TR-18 | Selecting fast asks once at a time | `grace::trends::tests::asks_one_at_a_time_and_draws_only_the_newest_answer` (three selections before an answer: one question out, then one for the last; the answer to the first is not drawn) | ☑ |

## End-to-end tests

Every Playwright test in `e2e/*.spec.ts` at the go decision. Each one is ported to the UI Automation driver ([guide R6](2026-11-08-gpui-migration.md#r6-tests)) under the same name, or the row says why not.

### e2e/appearance.spec.ts

Phase P2 · 6 tests

| ID | Test | Ported as | Ported |
|---|---|---|---|
| E-appearance-01 | Follow Windows is the default | `grace-e2e/tests/appearance.rs::follow_windows_is_the_default` | ☑ |
| E-appearance-02 | A saved Dark is in force at start, whatever Windows is | `grace-e2e/tests/appearance.rs::a_saved_dark_is_in_force_at_start` (the ground's pixels on Linux) | ☑ |
| E-appearance-03 | Choosing a theme in Settings applies at once, with a project open, and is still there after a restart | `grace-e2e/tests/appearance.rs::choosing_a_theme_applies_at_once_with_a_project_open_and_survives_a_restart` | ☑ |
| E-appearance-04 | A theme change with a dialog up switches the window and the dialog and loses no state | `properties::tests::a_theme_change_keeps_the_draft_and_the_focus` (plan, Redesigns) | ☑ |
| E-appearance-05 | Escape closes a shown tooltip first, then the Settings page goes back | Going back: `grace-e2e/tests/appearance.rs::escape_goes_back_from_the_settings_page`; the tooltip half with the Update button, `grace-e2e/tests/appearance.rs::escape_closes_a_shown_tooltip_first_then_the_settings_page_goes_back` (P5 slice 8) | ☑ |
| E-appearance-06 | Main refuses a theme it does not know and keeps the saved one | Nothing to refuse: no IPC, and a theme is an enum (plan, Redesigns) | ☑ |

### e2e/cancel.spec.ts

Phase P2 · 2 tests

| ID | Test | Ported as | Ported |
|---|---|---|---|
| E-cancel-01 | Cancel leaves nothing behind | `grace-e2e/tests/run.rs::cancel_leaves_nothing_behind` (the slow feature's own run, "slow loop" interrupted) | ☑ |
| E-cancel-02 | Closing the app during a run | `grace-e2e/tests/run.rs::closing_the_app_during_a_run` (Run all in place of the slow feature's own button) | ☑ |

### e2e/console-find.spec.ts

Phase P2 · 3 tests

| ID | Test | Ported as | Ported |
|---|---|---|---|
| E-console-find-01 | find in a real run | `grace-e2e/tests/console.rs::find_in_a_real_run` | ☑ |
| E-console-find-02 | step through a failing run's errors | `grace-e2e/tests/console.rs::step_through_a_failing_runs_errors` | ☑ |
| E-console-find-03 | a full console | `console::tests::lines::keeps_following_once_the_store_holds_the_line_cap` (headless: plan, Redesigns) | ☑ |

### e2e/console.spec.ts

Phase P2 · 2 tests

| ID | Test | Ported as | Ported |
|---|---|---|---|
| E-console-01 | open, run and run again | `grace-e2e/tests/console.rs::open_run_and_run_again` | ☑ |
| E-console-02 | the console is on the sunken colour in both themes | `grace-e2e/tests/console.rs::the_console_is_on_the_sunken_colour_in_both_themes` (`#f8f6f1` light, `#0b0d11` dark, read off the window's pixels on Linux) | ☑ |

### e2e/cursor.spec.ts

Phase P2 · 3 tests

| ID | Test | Ported as | Ported |
|---|---|---|---|
| E-cursor-01 | cursors match what a control does | `grace::elements::tests::a_button_shows_the_hand_and_a_disabled_one_the_not_allowed_sign`, `grace::tree::tests::a_rows_run_button_shows_the_hand`; by hand in the P2 exit check and [the P2 recheck](../checks/2026-11-10-gpui-p2-recheck.md): the hand on buttons, labels and a row's Run button, not-allowed on a control turned off, the text cursor in the boxes | ☑ |
| E-cursor-02 | the busy cursor while running | No busy cursor in GPUI Grace: GPUI has none, and adding one to the Windows patch is more stack to carry; the progress bar, the status bar and the running marks show the run ([P2 plan, Redesigns](../plans/2026-11-09-gpui-p2-main-screen.md#redesigns)). Accepted by the owner, 2026-11-12 | n/a |
| E-cursor-03 | the drag cursor wins over the busy cursor | No busy cursor to win over (UP-14); the splitter keeps its own resize cursor, `bottom_panel`'s `CursorStyle::ResizeUpDown`. Accepted by the owner, 2026-11-12 | n/a |

### e2e/debug.spec.ts

Phase P4 · 2 tests

| ID | Test | Ported as | Ported |
|---|---|---|---|
| E-debug-01 | Debugging from the tree: paused, stepping, finished | `grace-e2e/tests/debug.rs::debugging_from_the_tree_paused_stepping_and_finished` | ☑ |
| E-debug-02 | The debug controls at 760 px | `grace-e2e/tests/debug.rs::the_debug_controls_at_760_px` | ☑ |

### e2e/details.spec.ts

Phase P2 · 1 tests

| ID | Test | Ported as | Ported |
|---|---|---|---|
| E-details-01 | Failure details | `grace-e2e/tests/details.rs::failure_details` | ☑ |

### e2e/editor.spec.ts

Phase P3 · 3 tests

| ID | Test | Ported as | Ported |
|---|---|---|---|
| E-editor-01 | Open a scenario in VS Code | `grace-e2e/tests/editor.rs::open_a_scenario_in_vs_code` | ☑ |
| E-editor-02 | Open a scenario from the tree | `grace-e2e/tests/editor.rs::open_a_scenario_from_the_tree` | ☑ |
| E-editor-03 | main refuses what it must not open | VS Code missing: `grace-e2e/tests/editor.rs::it_says_so_when_vs_code_is_not_installed`. A path outside the project: `grace_core::runner::tests::editor` (e2e has no way to name one). The malformed requests: nothing to refuse, no IPC (plan P3, Redesigns, `app`) | ☑ |

### e2e/env.spec.ts

Phase P2 · 13 tests

| ID | Test | Ported as | Ported |
|---|---|---|---|
| E-env-01 | Suggestions come from overlay files and env tags | `grace-e2e/tests/env.rs::suggestions_come_from_overlay_files_and_env_tags` | ☑ |
| E-env-02 | Changing the environment updates the tree | `grace-e2e/tests/env.rs::changing_the_environment_updates_the_tree` | ☑ |
| E-env-03 | Changing the environment clears results | `grace-e2e/tests/env.rs::changing_the_environment_clears_results` | ☑ |
| E-env-04 | A run uses the environment | `grace-e2e/tests/env.rs::a_run_uses_the_environment` | ☑ |
| E-env-05 | An environment without an overlay file | `grace-e2e/tests/env.rs::an_environment_without_an_overlay_file` | ☑ |
| E-env-06 | Shared and environment properties, environment wins | `grace-e2e/tests/properties.rs::shared_and_environment_properties_environment_wins`; `grace-core::runner::tests::properties::shared_and_env_properties_env_wins` | ☑ |
| E-env-07 | A secret is used but never shown | `grace-e2e/tests/properties.rs::a_secret_is_used_but_never_shown` (Windows); `grace-core::runner::tests::properties::a_secret_reaches_the_run_and_is_masked` | ☑ |
| E-env-08 | Import a secrets file and run with it | `grace-e2e/tests/properties.rs::import_a_secrets_file_and_run_with_it` (Windows) | ☑ |
| E-env-09 | A secret stays off the command line and out of the settings file | `grace-e2e/tests/properties.rs::a_secret_stays_off_the_command_line_and_out_of_the_settings_file` (Windows); `grace-core::runner::tests::properties::the_secret_is_not_on_the_command_line`, `grace-core::runner::tests::properties::settings_never_hold_the_plain_secret` | ☑ |
| E-env-10 | Reserved names are refused | `grace-e2e/tests/properties.rs::reserved_names_are_refused`; `grace-core::properties_draft::tests::a_reserved_name_is_an_error_in_any_letter_case` | ☑ |
| E-env-11 | An unreadable secret blocks runs | `grace-e2e/tests/properties.rs::an_unreadable_secret_blocks_runs`; `grace-core::runner::tests::properties::an_unreadable_secret_blocks_the_run` | ☑ |
| E-env-12 | Settings survive a restart | `grace-e2e/tests/env.rs::the_environment_survives_a_restart`; `grace-e2e/tests/properties.rs::the_properties_survive_a_restart` (Windows) | ☑ |
| E-env-13 | The machine's KARATE_ENV is ignored | `grace-e2e/tests/env.rs::the_machines_karate_env_is_ignored` | ☑ |

### e2e/examples.spec.ts

Phase P3 · 1 tests

| ID | Test | Ported as | Ported |
|---|---|---|---|
| E-examples-01 | An outline's Examples as a table | `grace-e2e/tests/examples.rs::an_outlines_examples_as_a_table` | ☑ |

### e2e/failures.spec.ts

Phase P3 · 1 tests

| ID | Test | Ported as | Ported |
|---|---|---|---|
| E-failures-01 | A broken karate-config.js, end to end (#229) | `grace-e2e/tests/failures.rs::a_broken_karate_config_says_so_once_and_the_failures_step` | ☑ |

### e2e/flaky.spec.ts

Phase P3 · 7 tests

| ID | Test | Ported as | Ported |
|---|---|---|---|
| E-flaky-01 | A test that flips with no change is marked flaky | `grace-e2e/tests/flaky.rs::a_test_that_flips_with_no_change_is_marked_flaky` | ☑ |
| E-flaky-02 | A fix in the project is not flaky | `grace-e2e/tests/flaky.rs::a_fix_in_the_project_is_not_flaky` | ☑ |
| E-flaky-03 | Different environments are not compared | `grace-e2e/tests/flaky.rs::different_environments_are_not_compared` | ☑ |
| E-flaky-04 | The proof opens a run's report | `grace-e2e/tests/flaky.rs::the_proof_opens_a_runs_report` | ☑ |
| E-flaky-05 | The mark stays on its test when the tree changes | `grace-e2e/tests/flaky.rs::the_mark_stays_on_its_test_when_the_tree_changes` | ☑ |
| E-flaky-06 | Marks survive a restart | `grace-e2e/tests/flaky.rs::marks_survive_a_restart` | ☑ |
| E-flaky-07 | Clear history removes the marks | `grace-e2e/tests/flaky.rs::clear_history_removes_the_marks` | ☑ |

### e2e/history.spec.ts

Phase P3 · 14 tests

| ID | Test | Ported as | Ported |
|---|---|---|---|
| E-history-01 | A run appears in the history | `grace-e2e/tests/history.rs::a_run_appears_in_the_history` | ☑ |
| E-history-02 | History survives a restart | `grace-e2e/tests/history.rs::history_survives_a_restart` | ☑ |
| E-history-03 | A cancelled run is listed without a report | `grace-e2e/tests/history.rs::a_cancelled_run_is_listed_without_a_report` | ☑ |
| E-history-04 | Re-run failed runs only the failed tests | `grace-e2e/tests/history.rs::re_run_failed_runs_only_the_failed_tests` (which tests were selected is read from the new run's total, "of 2", not from pending marks: plan, Redesigns, `grace-e2e` (history)) | ☑ |
| E-history-05 | A failed dynamic row is skipped | `grace-e2e/tests/history.rs::a_failed_dynamic_row_is_skipped` (as E-history-04) | ☑ |
| E-history-06 | Re-run switches back to the run's environment and filter | `grace-e2e/tests/history.rs::re_run_switches_back_to_the_runs_environment_and_filter` | ☑ |
| E-history-07 | Cancelling the environment switch of a re-run runs nothing | `grace-e2e/tests/history.rs::cancelling_the_environment_switch_of_a_re_run_runs_nothing` | ☑ |
| E-history-08 | A re-run of a test that no longer exists | `grace-e2e/tests/history.rs::a_re_run_of_a_test_that_no_longer_exists` | ☑ |
| E-history-09 | Only the 20 newest runs are kept | `grace-e2e/tests/history.rs::only_the_20_newest_runs_are_kept` | ☑ |
| E-history-10 | Clear history | `grace-e2e/tests/history.rs::clear_history` | ☑ |
| E-history-11 | A damaged run file does not hide the others | `grace-e2e/tests/history.rs::a_damaged_run_file_does_not_hide_the_others` | ☑ |
| E-history-12 | A secret never reaches the history files | `grace-e2e/tests/history.rs::a_secret_never_reaches_the_history_files` (Windows only, as `properties.rs`'s secret tests) | ☑ |
| E-history-13 | History actions wait for the runner | `grace-e2e/tests/history.rs::history_actions_wait_for_the_runner` | ☑ |
| E-history-14 | Export a run's report | `grace-e2e/tests/history.rs::export_a_runs_report` | ☑ |

### e2e/home.spec.ts

Phase P2 · 14 tests

| ID | Test | Ported as | Ported |
|---|---|---|---|
| E-home-01 | A first start shows the home screen | `grace-e2e/tests/home.rs::a_first_start_shows_the_home_screen` | ☑ |
| E-home-02 | Opening a folder from the home screen | `grace-e2e/tests/home.rs::opening_a_folder_from_the_home_screen` | ☑ |
| E-home-03 | The last project opens at start without the home screen | `grace-e2e/tests/home.rs::the_last_project_opens_at_start_without_the_home_screen` | ☑ |
| E-home-04 | A missing last project shows the home screen | `grace-e2e/tests/home.rs::a_missing_last_project_shows_the_home_screen` | ☑ |
| E-home-05 | A dry-run error still opens the project | `grace-e2e/tests/home.rs::a_dry_run_error_still_opens_the_project` | ☑ |
| E-home-06 | The home screen is on the ground in light and in dark | `grace-e2e/tests/appearance.rs::follow_windows_is_the_default`, `grace-e2e/tests/appearance.rs::a_saved_dark_is_in_force_at_start` (the home screen's ground, light and dark) | ☑ |
| E-home-07 | Reopening a folder from the list | `grace-e2e/tests/home.rs::reopening_a_folder_from_the_list` | ☑ |
| E-home-08 | The folder dialog starts next to the newest existing folder | `grace-e2e/tests/home.rs::the_folder_dialog_starts_next_to_the_newest_existing_folder` | ☑ |
| E-home-09 | Removing a row | `grace-e2e/tests/home.rs::removing_a_row` | ☑ |
| E-home-10 | The list works from the keyboard | `grace-e2e/tests/home.rs::the_list_works_from_the_keyboard` | ☑ |
| E-home-11 | Home closes the project and survives a restart | `grace-e2e/tests/home.rs::home_closes_the_project_and_survives_a_restart` | ☑ |
| E-home-12 | Home is disabled during a run | `grace-e2e/tests/home.rs::home_is_disabled_during_a_run` | ☑ |
| E-home-13 | A reload after Home stays home | GPUI Grace has no page to reload: the window is drawn from the state, so Home stays until the state changes. Home surviving a restart: `grace-e2e/tests/home.rs::home_closes_the_project_and_survives_a_restart` | n/a |
| E-home-14 | A path not in the list is refused | No renderer and no IPC: the view calls the project code itself, and only the home list's own rows open a recent project | n/a |

### e2e/http.spec.ts

Phase P3 · 4 tests

| ID | Test | Ported as | Ported |
|---|---|---|---|
| E-http-01 | Reading the calls of one Run all | `grace-e2e/tests/http.rs::reading_the_calls_of_one_run_all` (every step of `http.spec.ts`: the chips, the groups, the tree selection, a call's request and response, no response, Copy as cURL, a shared setup call, the pane given back; a click and the arrow keys open a call and the pane follows) and `copy_a_call_as_curl` (Copy as cURL, in a short panel). The Enter and Space step is `grace::http::tests::selects_a_call_with_the_arrow_keys_and_opens_it`: a key press that needs the list focused with no call open, which the driver cannot reach without a click | ☑ |
| E-http-02 | A call made in a called feature | `grace-e2e/tests/http.rs::a_call_made_in_a_called_feature` | ☑ |
| E-http-03 | A secret never shows in a call | `grace-e2e/tests/http.rs::a_secret_never_shows_in_a_call` (Windows only, as `properties.rs`'s secret tests) | ☑ |
| E-http-04 | A run of one test replaces only its calls | `grace-e2e/tests/http.rs::a_run_of_one_test_replaces_only_its_calls` | ☑ |

### e2e/look.spec.ts

Phase P0 · 17 tests

| ID | Test | Ported as | Ported |
|---|---|---|---|
| E-look-01 | The window follows Windows in ${scheme} mode | As PU-06: light by `grace-e2e/tests/appearance.rs::follow_windows_is_the_default`; dark: [the P2 recheck](../checks/2026-11-10-gpui-p2-recheck.md), with Windows in dark mode and no Appearance saved: the ground is `#151821` and the title bar dark. Windows switched while Grace is open is UP-18's, for a person | ☑ |
| E-look-02 | Grace draws its own typefaces without any network request | As PU-07: `grace::assets::tests::the_theme_asks_for_the_families_it_embeds`, `…embeds_ibm_plex`, `…serves_every_icon` | ☑ |
| E-look-03 | Each status has its own mark and name | `grace-e2e/tests/elements.rs::names_each_status_mark`, `grace::elements::tests::marks_each_status_as_electron_grace_does` (PU-08) | ☑ |
| E-look-04 | A cancelled run marks its interrupted test | `grace-e2e/tests/run.rs::cancel_leaves_nothing_behind` (PU-09) | ☑ |
| E-look-05 | Reduced motion stops every animation | `grace::window::tests::reduced_motion_stops_every_animation_during_a_run` (PU-12) | ☑ |
| E-look-06 | The logo is the Home button | `grace::toolbar::tests::home_and_refresh_the_icon_only_buttons::home_holds_the_logo_and_shows_home_in_a_tooltip`, `grace-e2e/tests/home.rs::home_closes_the_project_and_survives_a_restart` (PU-13) | ☑ |
| E-look-07 | A tooltip shows on keyboard focus and closes with Escape | `grace-e2e/tests/tooltips.rs::shows_on_keyboard_focus_and_closes_with_escape` (PU-19) | ☑ |
| E-look-08 | A tooltip shows after a pause on hover, also on a disabled button | `grace-e2e/tests/tooltips.rs::shows_on_hover_also_over_a_disabled_button` (PU-20) | ☑ |
| E-look-09 | A row's tooltip leaves the next row's run button to the pointer | `grace::tree::tests::a_rows_tooltips_stay_on_its_row` (the run button's tooltip to its left, the mark's to its right, the label's over it: none covers the next row) | ☑ |
| E-look-10 | Escape in a dialog closes a shown tooltip first, then the dialog | `grace-e2e/tests/tooltips.rs::escape_in_a_dialog_closes_the_tooltip_first` (PU-21) | ☑ |
| E-look-11 | Every control shows the focus ring in ${scheme} mode | `grace-e2e/tests/look.rs::every_control_shows_the_focus_ring_in_light_mode`, `…_in_dark_mode` (PU-23) | ☑ |
| E-look-12 | Targets are at least 24 by 24 | `grace-e2e/tests/look.rs::targets_are_at_least_24_by_24` (PU-24) | ☑ |
| E-look-13 | A first start shows the first-run home screen | `grace-e2e/tests/home.rs::a_first_start_shows_the_home_screen` (PU-26) | ☑ |
| E-look-14 | A missing recent folder says so in words | `grace::home::tests::says_not_found_in_a_cancelled_badge_with_the_warning_icon_and_the_row_is_disabled` (PU-27) | ☑ |
| E-look-15 | A folder with no feature files shows an empty state | `grace-e2e/tests/run.rs::nothing_to_run` (PU-28) | ☑ |
| E-look-16 | Before any run the progress line, the details and the tabs say so | The progress line and the details: `grace::progress::tests::before_any_run_r14_3::counts_the_projects_tests_and_says_not_run_yet_with_no_zero_counts`, `grace-e2e/tests/details.rs::failure_details` (PU-29, PU-30); the History and HTTP tabs: `grace-e2e/tests/history.rs::before_any_run_the_history_and_http_tabs_say_so` | ☑ |
| E-look-17 | Clear history keeps its button order and closes on Escape | `grace-e2e/tests/history.rs::clear_history_keeps_its_button_order_and_closes_on_escape` | ☑ |

### e2e/open.spec.ts

Phase P2 · 11 tests

| ID | Test | Ported as | Ported |
|---|---|---|---|
| E-open-01 | Open a project and see its tests | `grace-e2e/tests/open.rs::open_a_project_and_see_its_tests` | ☑ |
| E-open-02 | A feature opens on a click on its name, and as a run in it starts (#224) | `grace-e2e/tests/tree.rs::features_start_closed_and_a_click_opens_one`, `grace-e2e/tests/tree.rs::ctrl_enter_runs_the_focused_row` (a run opens its feature) | ☑ |
| E-open-03 | A narrow window keeps every toolbar button on screen, with its name | `grace-e2e/tests/open.rs::a_narrow_window_keeps_every_toolbar_button_on_screen_with_its_name` (the floor on Windows only: Xvfb has no window manager to hold the minimum) | ☑ |
| E-open-04 | A long project path stays readable at the minimum width | `grace::window::tests::a_long_path_at_the_minimum_width`, `grace::window::tests::the_name_shows_whole_at_the_default_size` (headless: plan, Redesigns); the words and tooltips: TB-07, TB-08 | ☑ |
| E-open-05 | The Env and Threads boxes show their longest likely values whole | `grace::env_picker::tests::the_env_and_threads_boxes_show_their_longest_likely_values_whole` (headless: plan, Redesigns) | ☑ |
| E-open-06 | Maven layout with classpath resources | `grace-e2e/tests/open.rs::maven_layout_with_classpath_resources` | ☑ |
| E-open-07 | Syntax error is reported, not hidden | `grace-e2e/tests/open.rs::syntax_error_is_reported_not_hidden` | ☑ |
| E-open-08 | Nothing to run | `grace-e2e/tests/run.rs::nothing_to_run` | ☑ |
| E-open-09 | Open… starts in the last project's parent folder | `grace-e2e/tests/open.rs::open_starts_in_the_last_projects_parent_folder` | ☑ |
| E-open-10 | Open… with no last project | `grace-e2e/tests/open.rs::open_with_no_last_project` | ☑ |
| E-open-11 | the last project folder was deleted | `grace-e2e/tests/open.rs::the_last_project_folder_was_deleted` | ☑ |

### e2e/panel.spec.ts

Phase P2 · 13 tests

| ID | Test | Ported as | Ported |
|---|---|---|---|
| E-panel-01 | the bottom panel starts at its default height | `grace-e2e/tests/panel.rs::the_bottom_panel_starts_at_its_default_height` | ☑ |
| E-panel-02 | dragging the splitter resizes the bottom panel | `bottom_panel::tests::splitter::dragging_resizes_within_the_limits_and_saves_on_release` (headless: plan, Redesigns) | ☑ |
| E-panel-03 | the splitter works from the keyboard | `grace-e2e/tests/panel.rs::the_splitter_works_from_the_keyboard` | ☑ |
| E-panel-04 | the panel stays within its limits | `bottom_panel::tests::splitter::dragging_resizes_within_the_limits_and_saves_on_release`, `the_keys_step_and_jump_and_save` | ☑ |
| E-panel-05 | the window cannot get too short for the layout | `bottom_panel::tests::splitter::a_smaller_window_shrinks_the_panel_without_forgetting_its_height` (headless: plan, Redesigns) | ☑ |
| E-panel-06 | the height survives a restart | `grace-e2e/tests/panel.rs::the_height_survives_a_restart` | ☑ |
| E-panel-07 | a smaller window shrinks the panel without forgetting its height | `bottom_panel::tests::splitter::a_smaller_window_shrinks_the_panel_without_forgetting_its_height` | ☑ |
| E-panel-08 | a bad saved height falls back to the default | `grace-e2e/tests/panel.rs::a_bad_saved_height_falls_back_to_the_default` | ☑ |
| E-panel-09 | a saved height taller than the window is clamped at start | `grace-e2e/tests/panel.rs::a_saved_height_taller_than_the_window_is_clamped_at_start`; `bottom_panel::tests::splitter::a_saved_height_taller_than_the_window_is_clamped` | ☑ |
| E-panel-10 | releasing a drag above the window keeps the maximum and ends the drag | `bottom_panel::tests::splitter::dragging_resizes_within_the_limits_and_saves_on_release` (released far above the window) | ☑ |
| E-panel-11 | focus cannot scroll the toolbar out of a cut-off layout | GPUI never scrolls the layout to the focus (plan, Redesigns) | ☑ |
| E-panel-12 | Tab moves focus past the splitter | `grace-e2e/tests/panel.rs::the_splitter_works_from_the_keyboard` | ☑ |
| E-panel-13 | the tabs can be dragged or moved with Alt+Left and Alt+Right, and their order survives a restart | `grace-e2e/tests/panel.rs::the_tabs_move_with_alt_left_and_alt_right_and_their_order_survives_a_restart`; `bottom_panel::tests::tabs::a_dragged_tab_takes_the_place_of_the_tab_it_is_dropped_on_and_is_saved` | ☑ |

### e2e/project-setup.spec.ts

Phase P4 · 8 tests

| ID | Test | Ported as | Ported |
|---|---|---|---|
| E-project-setup-01 | karate-pom.json gives the tests and the config, and a notice names the rest | `grace-e2e/tests/project_setup.rs::karate_pom_json_gives_the_tests_and_the_config_and_a_notice_names_the_rest` | ☑ |
| E-project-setup-02 | karate-pom.json starts the environment, filter and thread count | `grace-e2e/tests/project_setup.rs::karate_pom_json_starts_the_environment_filter_and_thread_count` | ☑ |
| E-project-setup-03 | Maven's karate.env starts the environment | `grace-e2e/tests/project_setup.rs::mavens_karate_env_starts_the_environment` | ☑ |
| E-project-setup-04 | Maven's compiled output is on the classpath | `grace-e2e/tests/project_setup.rs::mavens_compiled_output_is_on_the_classpath` | ☑ |
| E-project-setup-05 | a Maven project's libraries come from its build | `grace-e2e/tests/project_setup.rs::a_maven_projects_libraries_come_from_its_build` | ☑ |
| E-project-setup-06 | jars in .karate/ext are on the classpath | `grace-e2e/tests/project_setup.rs::jars_in_karate_ext_are_on_the_classpath` | ☑ |
| E-project-setup-07 | an empty folder offers the Karate project below it | `grace-e2e/tests/project_setup.rs::an_empty_folder_offers_the_karate_project_below_it` | ☑ |
| E-project-setup-08 | the not-built notice builds the project's Java code | `grace-e2e/tests/project_setup.rs::the_not_built_notice_builds_the_projects_java_code` | ☑ |

### e2e/report.spec.ts

Phase P3 · 1 tests

| ID | Test | Ported as | Ported |
|---|---|---|---|
| E-report-01 | Open the HTML report | `grace-e2e/tests/run.rs::report_opens_the_runs_html_report` (Run all in place of the outline feature's own button) | ☑ |

### e2e/run.spec.ts

Phase P2 · 4 tests

| ID | Test | Ported as | Ported |
|---|---|---|---|
| E-run-01 | Run all with live progress | `grace-e2e/tests/run.rs::run_all_with_live_progress` | ☑ |
| E-run-02 | Run one outline row | `grace-e2e/tests/run.rs::run_one_outline_row` | ☑ |
| E-run-03 | A feature edited outside the app | `grace-e2e/tests/run.rs::a_feature_edited_outside_the_app` | ☑ |
| E-run-04 | The project is not modified | `grace-e2e/tests/run.rs::the_project_is_not_modified` | ☑ |

### e2e/scrollbar.spec.ts

Phase P2 · 1 tests

| ID | Test | Ported as | Ported |
|---|---|---|---|
| E-scrollbar-01 | scroll areas get thin themed scrollbars | `grace::theme::tests::scrollbars_are_thin_themed_and_always_shown` | ☑ |

### e2e/startup.spec.ts

Phase P2 · 3 tests

| ID | Test | Ported as | Ported |
|---|---|---|---|
| E-startup-01 | the window opens painted in the app's theme | `grace-e2e/tests/appearance.rs::follow_windows_is_the_default`, `grace-e2e/tests/appearance.rs::a_saved_dark_is_in_force_at_start` | ☑ |
| E-startup-02 | the page starts with a static startup screen | GPUI Grace has no page and no startup screen: its first frame is its own, in the theme (plan, Redesigns) | n/a |
| E-startup-03 | a reload shows the app once | GPUI Grace has no page to reload (plan, Redesigns) | n/a |

### e2e/tags.spec.ts

Phase P2 · 11 tests

| ID | Test | Ported as | Ported |
|---|---|---|---|
| E-tags-01 | Chips list the project's tags | `grace-e2e/tests/tags.rs::chips_list_the_projects_tags` | ☑ |
| E-tags-02 | Include and exclude dim the tree | `grace-e2e/tests/tags.rs::include_and_exclude_dim_the_tree` | ☑ |
| E-tags-03 | Third click turns a chip off | `grace-e2e/tests/tags.rs::a_third_click_turns_a_chip_off` | ☑ |
| E-tags-04 | Hide non-matching | `grace-e2e/tests/tags.rs::hide_non_matching_hides_the_other_rows` | ☑ |
| E-tags-05 | Run all runs only matching tests | `grace-e2e/tests/tags.rs::run_all_runs_only_matching_tests` | ☑ |
| E-tags-06 | A feature run is filtered | `grace-e2e/tests/tags.rs::a_feature_run_is_filtered` | ☑ |
| E-tags-07 | A tag removed before a run does not widen it | `grace-e2e/tests/tags.rs::a_tag_removed_before_a_run_does_not_widen_it` | ☑ |
| E-tags-08 | Part of an outline matches | `grace-e2e/tests/tags.rs::part_of_an_outline_matches` | ☑ |
| E-tags-09 | Nothing matches | `grace-e2e/tests/tags.rs::nothing_matches` (the counter); Run all disabled: `grace::toolbar::tests` (WS-10) | ☑ |
| E-tags-10 | The filter survives a restart | `grace-e2e/tests/tags.rs::the_filter_survives_a_restart` | ☑ |
| E-tags-11 | A tag removed from the project leaves the filter | `grace-e2e/tests/tags.rs::a_tag_removed_from_the_project_leaves_the_filter` | ☑ |

### e2e/threads.spec.ts

Phase P2 · 8 tests

| ID | Test | Ported as | Ported |
|---|---|---|---|
| E-threads-01 | A project with no saved count runs with 1 thread | `grace-e2e/tests/threads.rs::a_project_with_no_saved_count_runs_with_1_thread` | ☑ |
| E-threads-02 | Run all uses the count in the box | `grace-e2e/tests/threads.rs::run_all_uses_the_count_in_the_box` | ☑ |
| E-threads-03 | A single test's run uses the count | `grace-e2e/tests/threads.rs::a_single_tests_run_uses_the_count` | ☑ |
| E-threads-04 | Re-run failed uses the current count | `grace-e2e/tests/threads.rs::rerun_failed_uses_the_current_count` | ☑ |
| E-threads-05 | The box starts from karate-pom.json and the person's count wins | `grace-e2e/tests/threads.rs::the_box_starts_from_karate_pom_json_and_the_persons_count_wins` | ☑ |
| E-threads-06 | The box is disabled while a run is going | `grace-e2e/tests/threads.rs::the_box_is_disabled_while_a_run_is_going` | ☑ |
| E-threads-07 | The count is saved per project | `grace-e2e/tests/threads.rs::the_count_is_saved_per_project` | ☑ |
| E-threads-08 | A value out of range is refused | `grace-e2e/tests/threads.rs::a_value_out_of_range_is_refused` | ☑ |

### e2e/trends.spec.ts

Phase P3 · 3 tests

| ID | Test | Ported as | Ported |
|---|---|---|---|
| E-trends-01 | the strip follows the tree selection | `grace-e2e/tests/trends.rs::the_strip_follows_the_tree_selection` | ☑ |
| E-trends-02 | a column finds its run in the table | `grace-e2e/tests/trends.rs::a_column_finds_its_run_in_the_table` | ☑ |
| E-trends-03 | a run on another environment has no column | `grace-e2e/tests/trends.rs::a_run_on_another_environment_has_no_column` | ☑ |

### e2e/updates.spec.ts

Phase P5 · 16 tests

| ID | Test | Ported as | Ported |
|---|---|---|---|
| E-updates-01 | the status bar shows the version on every view (R3.1) | `grace-e2e/tests/updates.rs::the_status_bar_shows_the_version_on_every_view` | ☑ |
| E-updates-02 | out of date on the pre-release channel shows the marker (R3.2) | `grace-e2e/tests/updates.rs::out_of_date_on_the_pre_release_channel_shows_the_marker` | ☑ |
| E-updates-03 | the startup check reads an http feed once, through main (R2.1) | `grace-e2e/tests/updates.rs::the_startup_check_reads_an_http_feed_once` (Windows) | ☑ |
| E-updates-04 | the last switch's result shows as a notice once the window is ready (R10.7) | `grace-e2e/tests/updates.rs::the_last_switchs_result_shows_as_a_notice_once_the_window_is_ready` | ☑ |
| E-updates-05 | the last switch's result outlasts the last project's reopening (R10.7) | `grace-e2e/tests/updates.rs::the_last_switchs_result_outlasts_the_last_projects_reopening` | ☑ |
| E-updates-06 | main refuses update requests with invalid arguments | `grace-e2e/tests/updates.rs::valid_update_requests_reach_the_updater` (What's new at the link seam, a channel change saved, the dev build's Update off); the invalid half is `n/a`: a version is a `Version` and a channel a `Channel`, so no invalid request can be made (plan, Redesigns), as E-appearance-06 and OE-07 | ☑ |
| E-updates-07 | skipping a version keeps the marker but not the modal (R4.3) | `grace-e2e/tests/updates.rs::skipping_a_version_keeps_the_marker_but_not_the_modal` | ☑ |
| E-updates-08 | a newer version after a skip shows the modal again | `grace-e2e/tests/updates.rs::a_newer_version_after_a_skip_shows_the_modal_again` | ☑ |
| E-updates-09 | closing the modal without a choice asks again (R4.5) | `grace-e2e/tests/updates.rs::closing_the_modal_without_a_choice_asks_again` | ☑ |
| E-updates-10 | a failed check is quiet (R2.5) | `grace-e2e/tests/updates.rs::a_failed_check_is_quiet` | ☑ |
| E-updates-11 | default channel follows the running version (R1.3) | `grace-e2e/tests/updates.rs::the_default_channel_follows_the_running_version` | ☑ |
| E-updates-12 | version list and dev-build install button (R6.3, R6.4) | `grace-e2e/tests/updates.rs::the_version_list_and_the_dev_builds_install_button` | ☑ |
| E-updates-13 | a channel change follows from the last check without a new request (R6.2) | `grace-e2e/tests/updates.rs::a_channel_change_follows_from_the_last_check_without_a_new_request` (Windows: it counts an HTTP feed's requests) | ☑ |
| E-updates-14 | Back returns to the open project unchanged (R6.1) | `grace-e2e/tests/updates.rs::back_returns_to_the_open_project_unchanged` | ☑ |
| E-updates-15 | a failed check shows its reason in the settings (R2.5) | `grace-e2e/tests/updates.rs::a_failed_check_shows_its_reason_in_the_settings` | ☑ |
| E-updates-16 | no network when the startup check is off (R2.3) | `grace-e2e/tests/updates.rs::no_network_when_the_startup_check_is_off` (Windows) | ☑ |

### e2e/virtual.spec.ts

Phase P2 · 9 tests

| ID | Test | Ported as | Ported |
|---|---|---|---|
| E-virtual-01 | Only the rows in view are drawn | `grace-e2e/tests/tree.rs::only_the_rows_in_view_are_drawn` (300 features, generated) | ☑ |
| E-virtual-02 | A moved-to row scrolls into view | `grace-e2e/tests/tree.rs::only_the_rows_in_view_are_drawn` (End, in place of 40 Down presses) | ☑ |
| E-virtual-03 | Focus survives scrolling away | `grace::tree::tests::focus_survives_scrolling_away` (headless: plan, Redesigns) | ☑ |
| E-virtual-04 | A new tree keeps the rows in view still | `grace::tree::tests::a_feature_opening_above_the_view_does_not_move_it` (headless: plan, Redesigns) | ☑ |
| E-virtual-05 | The filter bar keeps one line with 54 tags | `grace-e2e/tests/tags.rs::many_tags_keep_a_one_line_bar` (54 generated tags) | ☑ |
| E-virtual-06 | A filter change scrolls to the selected row | `grace-e2e/tests/tags.rs::a_filter_change_scrolls_to_the_selected_row` | ☑ |
| E-virtual-07 | A click shows neither the focus ring nor a tooltip | `grace::tree::tests::a_click_makes_the_row_focused`, `grace::tree::tests::a_cut_label_shows_whole_on_keyboard_focus` (a click shows no tooltip) | ☑ |
| E-virtual-08 | A click on an HTTP call shows no focus ring | `grace::http::tests::a_click_on_a_call_shows_no_focus_ring` (headless: P2 plan, Redesigns) | ☑ |
| E-virtual-09 | The keyboard shows the focus ring and a cut label's tooltip | `grace::tree::tests::a_cut_label_shows_whole_on_keyboard_focus`, `grace-e2e/tests/tree.rs::the_keys_move_through_the_rows` | ☑ |

### e2e/watch.spec.ts

Phase P4 · 1 tests

| ID | Test | Ported as | Ported |
|---|---|---|---|
| E-watch-01 | Re-run on save (docs/specs/2026-11-03-watch-mode.md) | `grace-e2e/tests/watch.rs::a_save_runs_the_saved_feature_while_watch_is_on` | ☑ |

### e2e/window.spec.ts

Phase P2 · 12 tests

| ID | Test | Ported as | Ported |
|---|---|---|---|
| E-window-01 | the window comes back where it was | `grace-e2e/tests/window.rs::the_window_comes_back_where_it_was` | ☑ |
| E-window-02 | a maximized window comes back maximized | `grace-e2e/tests/window.rs::a_maximized_window_comes_back_maximized` (Windows only: Xvfb has no window manager to maximize) | ☑ |
| E-window-03 | a move by the person is saved before the app closes | `grace-e2e/tests/window.rs::a_move_by_the_person_is_saved_before_the_app_closes` | ☑ |
| E-window-04 | a window closed while minimized opens normal | `grace-e2e/tests/window.rs::a_window_closed_while_minimized_opens_normal` (Windows only: Xvfb has no window manager to maximize) | ☑ |
| E-window-05 | a failed save does not stop the app from closing | `grace-e2e/tests/window.rs::a_failed_save_does_not_stop_the_app_from_closing` | ☑ |
| E-window-06 | a short saved window is held at the minimum height | `grace-e2e/tests/window.rs::a_short_saved_window_is_held_at_the_minimum_height` | ☑ |
| E-window-07 | a broken saved state opens the window as on a first start | `grace-e2e/tests/window.rs::a_broken_saved_state_opens_the_window_as_on_a_first_start` | ☑ |
| E-window-08 | a window partly off the screen is pulled onto it | `grace-e2e/tests/window.rs::a_window_partly_off_the_screen_is_pulled_onto_it` | ☑ |
| E-window-09 | a window flush with the screen edges keeps its size and place | `grace-e2e/tests/window.rs::a_window_flush_with_the_screen_edges_keeps_its_size_and_place` | ☑ |
| E-window-10 | a window bigger than the screen is shrunk to fit | `grace-e2e/tests/window.rs::a_window_bigger_than_the_screen_is_shrunk_to_fit` | ☑ |
| E-window-11 | a window on a screen that is gone opens on the main screen | `grace-e2e/tests/window.rs::a_window_on_a_screen_that_is_gone_opens_on_the_main_screen` | ☑ |
| E-window-12 | a maximized window on a screen that is gone opens maximized on the main screen | `grace-e2e/tests/window.rs::a_maximized_window_on_a_screen_that_is_gone_opens_maximized_on_the_main_screen` (Windows only: Xvfb has no window manager to maximize) | ☑ |

## Unit and component tests

Every Vitest file under `src/` at the go decision, with its number of tests. Logic tests move to `cargo test` in `grace-core` test for test, on the same fixtures; component tests become headless GPUI tests (`#[gpui::test]`) of the view that replaces the component ([guide R6](2026-11-08-gpui-migration.md#r6-tests)). A test that only checks something Electron, the DOM or Solid did (IPC plumbing, a Solid warning, a CSS class) is `n/a` with the reason. Tooling tests (`bench/`, `scripts/`) stay in Node and are not listed.

| File | Tests | Moves to | Ported |
|---|---|---|---|
| `src/main/batch.test.ts` | 2 | `grace-core::batch::tests` (4 tests, every Vitest test and the added ones) | ☑ |
| `src/main/editor.test.ts` | 10 | `grace_core::editor::tests` (`project_file` 6 and `vscode_url` 2 on the same strings; `validRequest` and `validPoint`, 2, are `n/a`: a path and a line are typed, plan P3, Redesigns, `app`; 9 more for `failed_at` and `editor_place`) | ☑ |
| `src/main/fingerprint.test.ts` | 10 | `grace-core::fingerprint::tests` (20 tests, every Vitest test and the added ones) | ☑ |
| `src/main/flaky.test.ts` | 19 | `grace-core::flaky::tests` (20 tests) | ☑ |
| `src/main/history.test.ts` | 19 | `grace-core::history::tests` (37 tests) | ☑ |
| `src/main/karate/argfile.test.ts` | 9 | `grace-core::karate::argfile::tests` (12 tests, every Vitest test and the added ones) | ☑ |
| `src/main/karate/command.test.ts` | 46 | `grace-core::karate::command::tests` (51 tests: the 46 Vitest tests on the same strings, and 5 for paths and the Linux classpath) | ☑ |
| `src/main/karate/compiled.test.ts` | 12 | `grace-core::karate::compiled::tests` (15 tests: the 12 of the Vitest file, one with its three runners apart, and 1 for a byte order mark and a source that is not UTF-8) | ☑ |
| `src/main/karate/debug.test.ts` | 8 | `grace_core::karate::debug::tests` (12 tests: the 8 of the Vitest file, test for test in [P4 slice 9](../plans/2026-11-25-gpui-p4-setup-watch-debugger.md), and 4 added: a second connection with the token, a silent connection closed with the session, a close with no connection, the token's form) | ☑ |
| `src/main/karate/environments.test.ts` | 10 | `grace-core::karate::environments::tests` (11 tests) | ☑ |
| `src/main/karate/events.test.ts` | 7 | `grace-core::karate::events::tests` (13 tests, every Vitest test and the added ones) | ☑ |
| `src/main/karate/http.test.ts` | 19 | `grace-core::karate::http::tests` (20 tests, every Vitest test and the added ones) | ☑ |
| `src/main/karate/libraries.test.ts` | 29 | `grace-core::karate::libraries::tests` (the 29 of the Vitest file, test for test, 3 of them Windows only, with 2 more for Windows and 4 for Linux) | ☑ |
| `src/main/karate/maven.test.ts` | 19 | `grace-core::karate::maven::tests` (20 tests: the 19 of the Vitest file, test for test, and 1 added: elements nested deeper than any pom) | ☑ |
| `src/main/karate/pom.test.ts` | 19 | `grace-core::karate::pom::tests` (`read_pom`, 23 tests) and `grace-core::runner::setup::tests::pom_start` (the 5 `pomStart` tests, test for test) | ☑ |
| `src/main/karate/process.test.ts` | 9 | `grace-core::karate::process::tests` (11 tests; the job object, Windows priority and `taskkill` bodies run on Windows CI) | ☑ |
| `src/main/karate/run-state.test.ts` | 24 | `grace-core::karate::run_state::tests` (26 tests, every Vitest test and the added ones) | ☑ |
| `src/main/karate/steps.test.ts` | 8 | `grace-core::karate::steps::tests` (9 tests, every Vitest test and the added ones) | ☑ |
| `src/main/karate/subfolders.test.ts` | 10 | `grace-core::karate::subfolders::tests` (12 tests: the 10 of the Vitest file, test for test in [P4 slice 5](../plans/2026-11-25-gpui-p4-setup-watch-debugger.md), and 2 added: names in `localeCompare`'s order, and a read that never returns) | ☑ |
| `src/main/karate/tree.test.ts` | 17 | `grace-core::karate::tree::tests` (20 tests, every Vitest test and the added ones) | ☑ |
| `src/main/mask.test.ts` | 15 | `grace-core::mask::tests` (26 tests; two gaps of Electron Grace fixed, #293) | ☑ |
| `src/main/propertiesFile.test.ts` | 12 | `grace-core::properties_file::tests` (13 tests, every Vitest test and the added ones) | ☑ |
| `src/main/recent.test.ts` | 6 | `grace-core::recent::tests` (7 tests) | ☑ |
| `src/main/report-zip.test.ts` | 6 | `grace_core::report_zip::tests` (10 tests: the 6 of the Vitest file, test for test, and 4 added: the destination that cannot be written, a secret in the files left out, a big report whole, Windows' own tar unpacking it) | ☑ |
| `src/main/runner.debug.test.ts` | 11 | `grace_core::runner::tests::debug` (16 tests: the 11 of the Vitest file, test for test, with the real Java, Karate and listener, 2 in [P4 slice 8](../plans/2026-11-25-gpui-p4-setup-watch-debugger.md) and 9 in slice 9; and 5 added: a row's steps, a silent connection, the token in no event, a command with no debug run, a secret cut at 64 KB) | ☑ |
| `src/main/runner.discovery.test.ts` | 11 | `grace-core::runner::tests::discovery` (11 tests, real Java and Karate) | ☑ |
| `src/main/runner.editor.test.ts` | 2 | `grace_core::runner::tests::editor` (3 tests, real Java and Karate) | ☑ |
| `src/main/runner.env.test.ts` | 12 | `grace-core::runner::tests::env` (12 tests, real Java and Karate) | ☑ |
| `src/main/runner.fingerprint.test.ts` | 10 | `grace-core::runner::tests::fingerprint` (10 tests, real Java and Karate) | ☑ |
| `src/main/runner.flaky.test.ts` | 3 | `grace-core::runner::tests::flaky` (3 tests, real Java and Karate) | ☑ |
| `src/main/runner.history.test.ts` | 15 | `grace-core::runner::tests::history` (16 tests, real Java and Karate) | ☑ |
| `src/main/runner.home.test.ts` | 13 | `grace-core::runner::tests::home` (13 tests, real Java and Karate) | ☑ |
| `src/main/runner.libraries.test.ts` | 31 | `grace-core::runner::tests::libraries` (19 tests: the 14 outside "the project's Java code" and 5 for the library specs) and `grace-core::runner::tests::build` (21 tests: its 17 and 4 for PL-12, BN-05, BN-07 and BN-10), real Java and Karate | ☑ |
| `src/main/runner.pom.test.ts` | 12 | `grace-core::runner::tests::pom` (15 tests: the 12 of the Vitest file, test for test, real Java and Karate, and 3 for PD-15 to PD-17) | ☑ |
| `src/main/runner.properties.test.ts` | 18 | `grace-core::runner::tests::properties` (19 tests, real Java and Karate) (one, a file another process holds, runs on Windows only) | ☑ |
| `src/main/runner.rerun.test.ts` | 11 | `grace-core::runner::tests::rerun` (11 tests, real Java and Karate) | ☑ |
| `src/main/runner.runs.test.ts` | 13 | `grace-core::runner::tests::runs` (14 tests, real Java and Karate) (and one new: a cancel just before Java starts) | ☑ |
| `src/main/runner.setup.test.ts` | 9 | `grace-core::runner::tests::setup` (9 tests, real Java and Karate) | ☑ |
| `src/main/runner.subfolders.test.ts` | 8 | `grace-core::runner::tests::subfolders` (12 tests: the 8 of the Vitest file, test for test in [P4 slice 5](../plans/2026-11-25-gpui-p4-setup-watch-debugger.md), real Java and Karate, and 4 added) | ☑ |
| `src/main/runner.tags.test.ts` | 13 | `grace-core::runner::tests::tags` (13 tests, real Java and Karate) | ☑ |
| `src/main/runner.threads.test.ts` | 8 | `grace-core::runner::tests::threads` (8 tests, real Java and Karate) | ☑ |
| `src/main/runner.trends.test.ts` | 2 | `grace-core::runner::tests::trends` (2 tests, real Java and Karate) | ☑ |
| `src/main/runner.watch.test.ts` | 18 | `grace-core::runner::tests::watch` (21 tests: 17 of the Vitest file's 18, test for test in [P4 slice 7](../plans/2026-11-25-gpui-p4-setup-watch-debugger.md), real Java and Karate, 1 `n/a` with WM-02, and 4 added) | ☑ |
| `src/main/secrets.test.ts` | 6 | `grace-core::secrets::tests` (10 tests, every Vitest test and the added ones) | ☑ |
| `src/main/settings.test.ts` | 62 | `grace-core::settings::tests` (80 tests: every Vitest case, `it.each` rows one test each, and the bytes Node writes) | ☑ |
| `src/main/trends.test.ts` | 10 | `grace-core::trends::tests` (11 tests) | ☑ |
| `src/main/updates/check.test.ts` | 11 | `grace-core::updates::check::tests` (19 tests on Windows, 10 on Linux: the 11 of the Vitest file test for test in [P5 slice 2](../plans/2026-12-04-gpui-p5-updates-release.md), their HTTP halves on Windows against a local server; and 8 added: Node's `isAbsolute` on Windows, a redirect, the headers sent, a body that stops coming, a body cut short, a file past the cap, a byte that is not UTF-8, the reason for each of the client's errors); the client under it, `updates::http::tests` (15, Windows: the limit, the cancel from another thread and at any moment, a call on a closed handle, every handle closed once) | ☑ |
| `src/main/updates/fetchZip.test.ts` | 11 | `grace-core::updates::fetch_zip::tests` (10 of the 11 test for test in [P5 slice 4](../plans/2026-12-04-gpui-p5-updates-release.md): download on Windows against a local server, verify on both systems, unpack on Windows; "uses the fetch it is given" has no counterpart, the updater replacing the whole download in its tests (Redesigns, `updates` (download)); 1 added: a GPUI layout with and without the `app.asar` marker) | ☑ |
| `src/main/updates/original-fs.test.ts` | 1 | `grace-core::updates::fetch_zip::tests::unpack::unpacks_and_removes_an_electron_install_whole` (#131; Rust has no asar-aware `fs`: Redesigns, `updates` (`original-fs`)) | ☑ |
| `src/main/updates/preflight.test.ts` | 14 | `grace-core::updates::preflight::tests` (19 tests on Windows, 17 on Linux: the 14 of the Vitest file test for test in [P5 slice 2](../plans/2026-12-04-gpui-p5-updates-release.md), the read-only parent and the real free space on Windows; and 5 added: a file named `.update`, names folded as JavaScript's `/i` folds them, the released zip's `app-files.json`, a size past `u64`, an install folder that cannot be read) | ☑ |
| `src/main/updates/startup.test.ts` | 32 | `grace-core::updates::startup::tests` (40 tests on Windows, 37 on Linux: the file's 33 `it` by grep, where this row counts 32, test for test in [P5 slice 3](../plans/2026-12-04-gpui-p5-updates-release.md), its `it.each` one test, the held folder and the wait for a script Windows only as there; and 7 added: the script's own `update-result.json`, `backup.json` and `switching`, Electron Grace's `plan.json`, a process the system refuses counted alive, a plan that cannot be read, a file where a folder is expected); the start's decisions in `grace::updates::tests` (7: the quit of R10.9, never for a cargo build or a stale switch, and the install folder of porting rule 2); `grace::instance::tests::a_start_on_a_lock_and_port_copied_from_a_backup_takes_the_folder`; `started` end to end in `grace-e2e/tests/updates.rs` (2, Windows) | ☑ |
| `src/main/updates/switch.test.ts` | 25 | `grace-core/tests/switch.rs` (Windows, `harness = false`, the real `switch.ps1` with this test's own executable copied as the stand-in `Grace.exe`): 24 of the 25 test for test, the `it.each` as one test per suffix, 25 runs; "is ASCII" is `grace-core::updates::switch::tests::writes_the_script_byte_for_byte_and_in_ascii`, on both systems. 3 added: `switch::tests::writes_the_plan_electron_grace_writes` against `test/fixtures/updates/plan.json`, "outlives the job of the Grace that hands over" and "starts in a job that forbids leaving it" ([P5 slice 5](../plans/2026-12-04-gpui-p5-updates-release.md); the count was 22 before slice 5, which missed the `it.each` and two names on their next line) | ☑ |
| `src/main/updates/updater.test.ts` | 36 | `grace-core::updates::updater::tests`, on fakes, on both systems ([P5 slice 6](../plans/2026-12-04-gpui-p5-updates-release.md)): 35 of the 36 test for test; "fetches through the fetch it is given" has no counterpart, the updater's dependencies replacing the whole fetch (a test that the feed is passed on stands in its place). The three idle tests give the wait's answer in place of counting polls (Redesigns, `updates` (waits)); "skip saves a valid version only" and "whatsNew opens only …" keep their valid half, a version being a `Version`. 4 added: a settings save that fails, a stop registered after the cancel, a cancel between steps and a cancel while Grace quits; and `runner::tests`' `wait_idle_returns_when_the_runner_turns_idle_or_at_its_limit` | ☑ |
| `src/main/watch.test.ts` | 14 | `grace-core::watch::tests` (24 tests on Windows, 19 on Linux: the 14 of the Vitest file as 15, its `it.each` 2, test for test in [P4 slice 6](../plans/2026-11-25-gpui-p4-setup-watch-debugger.md); one for two roots, 2 of the batch, the idle test, and Windows' 5) | ☑ |
| `src/main/window.test.ts` | 5 | `grace-core::window::tests` (13 tests, every Vitest test and the added ones) | ☑ |
| `src/renderer/Banner.test.tsx` | 10 | view `Banner` (`grace::ui`), headless: `console::tests::banner`; `banner::tests` (the states) | ☑ |
| `src/renderer/BottomPanel.test.tsx` | 19 | view `BottomPanel` (`grace::ui`), headless: `bottom_panel::tests` (the tabs, the drag, the keys, the saved order); the look tests with PR 6; the Variables tab in P4 slice 10: "shows only while a debug run is going" in `bottom_panel::tests::tabs::variables_shows_only_while_a_debug_run_is_going`, the Variables halves of "makes the three tabs draggable, and not Variables" and "allows the drop only over the three tabs" in `variables_cannot_be_dragged` and `a_tab_dropped_on_variables_moves_nothing`, and "does not move Variables with the keys" in `alt_left_does_not_move_variables` | ☑ |
| `src/renderer/CallDetails.test.tsx` | 16 | `grace::http::call_details::tests` (12 tests: 10 for 12 Vitest tests, 2 added) and `grace_core::http_list::tests::call_text` (7 tests, the rules the view only draws), test for test in [P3 plan, slice 4](../plans/2026-11-12-gpui-p3-panels.md#calldetailstesttsx-16-in-gracehttpcall_detailstests); 2 `n/a` (a clipboard write that fails), 2 by eye (Tailwind classes) | ☑ |
| `src/renderer/ConfigBanner.test.tsx` | 6 | `grace::failures::tests` (6 tests, one added) and `grace::window::tests::the_config_banner_sits_on_the_sheet_under_the_notice`, test for test in [P3 plan, slice 10](../plans/2026-11-12-gpui-p3-panels.md#configbannertesttsx-6-tests-in-gracefailurestests) | ☑ |
| `src/renderer/Console.test.tsx` | 30 | view `Console` (`grace::ui`), headless: `console::tests` (25 tests: the lines, find, errors); the highlight-API tests go (plan, Redesigns) | ☑ |
| `src/renderer/Details.test.tsx` | 33 | `grace::details::tests` and `grace-e2e/tests/details.rs`, test for test in [P2 plan, The component tests](../plans/2026-11-09-gpui-p2-main-screen.md#the-component-tests) (35 runs with the `it.each` cases: 22 ported, 1 `n/a` that counts Solid memo calls; 11 were the failure groups, ported in [P3 slice 10](../plans/2026-11-12-gpui-p3-panels.md#detailstesttsx-23-to-34-the-failure-groups-p2-left-for-this-slice-in-gracedetailstestsfailure_groups) (10 ported, 1 `n/a` for the focus); tests 14, 15, 17 and 29 in [P4 slice 8](../plans/2026-11-25-gpui-p4-setup-watch-debugger.md), `grace::details::tests::breakpoints`; test 16 in [P4 slice 10](../plans/2026-11-25-gpui-p4-setup-watch-debugger.md), `grace::details::tests::step_debugger`) | ☑ |
| `src/renderer/EmptyState.test.tsx` | 3 | `grace::ui::tests` (2 tests; "has no test id unless given one" is `n/a`: a DOM test id) | ☑ |
| `src/renderer/EnvPicker.test.tsx` | 18 | view `EnvPicker` (`grace::ui`), headless; ported in `grace::env_picker::tests` (18: the 3 `words` tests and 15 views) | ☑ |
| `src/renderer/Examples.test.tsx` | 10 | `grace::examples::tests` and `grace_core::examples::tests`, test for test in [P3 plan, Slice 9](../plans/2026-11-12-gpui-p3-panels.md#slice-9-the-data-driven-view) | ☑ |
| `src/renderer/FieldMessage.test.tsx` | 2 | `grace::ui::tests`, test for test in [P2 plan, The component tests](../plans/2026-11-09-gpui-p2-main-screen.md#the-component-tests) (5 runs with the `it.each` cases, all ported) | ☑ |
| `src/renderer/FilterBar.test.tsx` | 21 | `grace::filter_bar::tests` (20; the dimming and hiding of rows are `grace_core::rows`' and `grace::tree`'s tests, the plain-data test has no IPC to cross) | ☑ |
| `src/renderer/FlakyProof.test.tsx` | 8 | `grace::flaky_proof::tests` (8 headless Details checks) and `grace_core::flaky_proof::tests` | ☑ |
| `src/renderer/History.test.tsx` | 30 | `grace_core::history_list::tests` (15) and `grace::history::tests` (15), test for test in [P3 plan, slice 5](../plans/2026-11-12-gpui-p3-panels.md#historytesttsx-30-tests-in-grace_corehistory_listtests-and-gracehistorytests); 3 by eye (Tailwind classes); Export's half of tests 16 and 18: `grace::history::tests::export` (slice 6) | ☑ |
| `src/renderer/Home.test.tsx` | 26 | `grace::home::tests`, `grace::window::tests`, `grace::toolbar::tests`, `grace_core::state::tests` and `grace-e2e/tests/home.rs`, test for test in [P2 plan, The component tests](../plans/2026-11-09-gpui-p2-main-screen.md#the-component-tests) (all 26 ported) | ☑ |
| `src/renderer/HttpCalls.test.tsx` | 26 | `grace::http::tests` (23 tests: 20 for 21 Vitest tests, and 3 added), test for test in [P3 plan, slice 3](../plans/2026-11-12-gpui-p3-panels.md#httpcallstesttsx-26-in-gracehttptests); the list box and its options in `grace-e2e/tests/http.rs`; 3 by eye (Tailwind classes) | ☑ |
| `src/renderer/Icon.test.tsx` | 3 | `grace::elements::tests::draws_buttons_icons_and_marks_at_their_sizes`, `grace::assets::tests` ("one child per node" is `n/a`: GPUI draws the Lucide file); [P2 plan, The component tests](../plans/2026-11-09-gpui-p2-main-screen.md#the-component-tests) | ☑ |
| `src/renderer/Notice.test.tsx` | 6 | `grace::ui::tests` (6 tests) | ☑ |
| `src/renderer/Progress.test.tsx` | 18 | `grace::progress::tests` (all 18; the Chromium hold test is replaced by the spring, the palette test by `theme::tests::colours_come_only_from_the_theme`) | ☑ |
| `src/renderer/PropertiesDialog.test.tsx` | 54 | `grace-core::properties_draft::tests` (20) and `grace::properties::tests` (18), headless; the fade-out group goes (P2 plan, Redesigns); the look tests (spec R19) were checked by eye in the [P5 exit record](../checks/2026-12-07-gpui-p5-exit.md#properties-dialog) but the two secrets warnings, pictured by `grace-e2e/tests/screens.rs::{screens_secrets_unavailable, screens_secrets_unreadable}` ([P6 slice 5](../plans/2026-12-12-gpui-p6-cut-over.md#slice-5-the-en-us-rows-and-the-two-warnings)) and judged by the owner on 2026-12-22 ([unavailable](https://raw.githubusercontent.com/hpagniez/grace/548c9891ba99f93488fd1f81c838f7422ee18eef/pr-475/secrets-unavailable-after.png), [unreadable](https://raw.githubusercontent.com/hpagniez/grace/548c9891ba99f93488fd1f81c838f7422ee18eef/pr-475/secrets-unreadable-after.png)) | ☑ |
| `src/renderer/Settings.test.tsx` | 43 | `grace::settings::tests` and `grace-e2e/tests/appearance.rs`, test for test in [P2 plan, The component tests](../plans/2026-11-09-gpui-p2-main-screen.md#the-component-tests) (6 ported, the radios' accent by eye in PR 6d; the 36 of the Updates section in `grace::settings::tests::updates`, P5 slice 8) | ☑ |
| `src/renderer/StatusBar.test.tsx` | 18 | `grace::status_bar::tests`, test for test in [P2 plan, The component tests](../plans/2026-11-09-gpui-p2-main-screen.md#the-component-tests) (6 ported; the 12 of the update marker and version in `grace::status_bar::tests::updates`) | ☑ |
| `src/renderer/StatusMark.test.tsx` | 8 | `grace::elements::tests` (the statuses, shapes, colours, turning and sizes); [P2 plan, The component tests](../plans/2026-11-09-gpui-p2-main-screen.md#the-component-tests) | ☑ |
| `src/renderer/SwitchDialog.test.tsx` | 12 | `grace::switch_dialog::tests` (12, headless, test for test; P5 slice 8) | ☑ |
| `src/renderer/Threads.test.tsx` | 6 | view `Threads` (`grace::ui`), headless; ported in `grace::threads_box::tests` (14) | ☑ |
| `src/renderer/Toolbar.test.tsx` | 36 | `grace::toolbar::tests` and `grace::window::tests`, test for test in [P2 plan, The component tests](../plans/2026-11-09-gpui-p2-main-screen.md#the-component-tests) (30 ported, 2 by eye in PR 6d, 2 `n/a`: a CSS class and `title=`; tests 33 to 36 in P4 slice 7; tests 31 and 32 in [P4 slice 10](../plans/2026-11-25-gpui-p4-setup-watch-debugger.md), `grace::toolbar::tests::step_debugger` and, for the keys, `grace::window::tests`) | ☑ |
| `src/renderer/Tooltip.test.tsx` | 46 | `grace::tooltip::tests` (23 tests) and the toolbar's and tags' tests, test for test in [P2 plan, The component tests](../plans/2026-11-09-gpui-p2-main-screen.md#the-component-tests); 12 are `n/a` (the DOM's `popover`, CSS classes, Solid, describedby ids) | ☑ |
| `src/renderer/Tree.test.tsx` | 86 | `grace::tree::tests`, `grace_core::rows::tests` and `grace-e2e/tests/tree.rs`, test for test in [P2 plan, The component tests](../plans/2026-11-09-gpui-p2-main-screen.md#the-component-tests) (92 runs with the `it.each` cases: 80 ported, test 28 in [P3 slice 8](../plans/2026-11-12-gpui-p3-panels.md), `grace::tree::tests::a_flaky_test_has_its_mark_counted_above_and_explained_on_its_left`; the look of the selected row by eye in PR 6d, 3 `n/a` that count Solid memo calls; test 25 in [P4 slice 4](../plans/2026-11-25-gpui-p4-setup-watch-debugger.md), `grace::window::tests::offers_build_in_a_notice_that_asks_for_it_off_while_busy`; test 22 in P4 slice 5, `grace::tree::tests::offers_the_folders_below_an_empty_project`; test 84 in P4 slice 8, `grace::tree::tests::marks_the_feature_and_the_scenario_holding_a_breakpoint`; tests 41, 65, 73, 83 and 85 in P4 slice 10, `grace::tree::tests::step_debugger` and `grace-e2e/tests/debug.rs`) | ☑ |
| `src/renderer/Trends.test.tsx` | 15 | `grace::trends::tests` (headless, on the fake runner), test for test in [P3 plan, slice 7](../plans/2026-11-12-gpui-p3-panels.md#trendstesttsx-15-tests-in-gracetrendstests); 9 added | ☑ |
| `src/renderer/UpdateModal.test.tsx` | 13 | `grace::update_modal::tests`, headless, test for test | ☑ |
| `src/renderer/UpdateProgress.test.tsx` | 13 | `grace::update_progress::tests`, headless, test for test ; the fixed bar, the stripe, Escape after a failure and ADR 0030 added; `grace-e2e/tests/updates.rs` reads the dialog's tree | ☑ |
| `src/renderer/Variables.test.tsx` | 4 | `grace::variables::tests`, test for test in [P4 slice 10](../plans/2026-11-25-gpui-p4-setup-watch-debugger.md), and `grace_core::variables::tests` | ☑ |
| `src/renderer/VirtualList.test.tsx` | 28 | `grace::tree::tests` and `grace-e2e/tests/tree.rs` (the tree is the list), test for test in [P2 plan, The component tests](../plans/2026-11-09-gpui-p2-main-screen.md#the-component-tests); 3 `n/a` (a Solid prop and memo, DOM node identity); 1 (test 9, the table's arrow keys) is `grace::examples::tests::the_arrow_keys_move_without_opening_and_enter_opens`; test 23 is the HTTP tab's | ☑ |
| `src/renderer/bannerText.test.ts` | 15 | `grace::ui::bannerText`: `grace-core::banner::tests` | ☑ |
| `src/renderer/buttons.test.ts` | 2 | `grace::elements::tests::draws_buttons_icons_and_marks_at_their_sizes` | ☑ |
| `src/renderer/consoleFind.test.ts` | 9 | `grace::ui::consoleFind`: `grace-core::console_find::tests` | ☑ |
| `src/renderer/failures.test.ts` | 10 | `grace_core::failures::tests` (15 tests: the 10 Vitest tests and 5 added), test for test in [P3 plan, slice 10](../plans/2026-11-12-gpui-p3-panels.md#failurestestts-10-tests-in-grace_corefailurestests) | ☑ |
| `src/renderer/http.test.ts` | 9 | `grace_core::http_list::tests` (12 tests: 8 Vitest tests and 4 added); 1 `n/a` (a `WeakMap`'s object identity), its intent in `grace::http::tests::rows_are_built_again_only_when_what_they_show_changes` | ☑ |
| `src/renderer/importPlan.test.ts` | 6 | `grace-core::import_plan::tests` (6 tests) | ☑ |
| `src/renderer/lastChecked.test.ts` | 4 | `grace_core::last_checked::tests` (4 test for test, and `local_date` added; P5 slice 8) | ☑ |
| `src/renderer/nodes.test.ts` | 3 | `grace_core::rows::tests::feature_of` (all 3) | ☑ |
| `src/renderer/palette.test.ts` | 6 | `crates/grace::theme::tests::colours_come_only_from_the_theme`, which scans every file but `theme.rs` and knows its patterns. Its `dark:` and `title=` checks have nothing to find in GPUI, which has neither | ☑ |
| `src/renderer/panelHeight.test.ts` | 8 | `grace::ui::panelHeight`: `grace-core::panel_height::tests`; `settings::tests::panel_height` | ☑ |
| `src/renderer/panelTabs.test.ts` | 7 | `grace::ui::panelTabs`: `grace-core::panel_tabs::tests`; `settings::tests::panel_tabs` | ☑ |
| `src/renderer/placeTip.test.ts` | 16 | `grace::tooltip::tests::goes_beside_its_target_on_the_side_asked_and_below_by_default`, `stays_in_the_window_flipping_where_it_has_no_room`, `a_click_on_an_over_tooltip_within_its_target_reaches_the_target` (GPUI Kit's `Positioner` places it); [P2 plan, The component tests](../plans/2026-11-09-gpui-p2-main-screen.md#the-component-tests) | ☑ |
| `src/renderer/reduce.test.ts` | 45 | `grace-core::state::tests` (45 tests, every Vitest test; the state lives in `grace-core`, P2 plan, Redesigns) | ☑ |
| `src/renderer/store.test.tsx` | 8 | `grace-core::state::tests::create_app_store`, test for test in [P2 plan, The component tests](../plans/2026-11-09-gpui-p2-main-screen.md#the-component-tests) (8 ported, `toggleGroup` with the HTTP tab in P3) | ☑ |
| `src/renderer/tokens.test.ts` | 19 | `crates/grace::theme::tests`: every token in both themes and equal to `src/index.css` until the cut-over, the contrast rules, the primary's green, the focus ring, the sheet and the shadow's geometry. The CSS-only checks (the `::highlight` rules, `color-scheme`, Tailwind's palette reset) have no GPUI counterpart; the console's highlights port with the console (CS-*) | ☑ |
| `src/renderer/treeRows.test.ts` | 5 | `grace_core::rows::tests::tree_rows`, `row_name_…` (all 5) | ☑ |
| `src/renderer/trendLabels.test.ts` | 7 | `grace_core::trends::tests::labels` (7), test for test; the strip's column geometry and `scroll_to_show` are there too | ☑ |
| `src/renderer/ui.test.ts` | 1 | `n/a`: a closed GPUI dialog is not drawn, so it takes no pointer events | n/a |
| `src/renderer/virtual.test.ts` | 15 | `grace_core::rows::tests` (10; `drawnRange`'s 5 are `uniform_list`'s) | ☑ |
| `src/shared/env.test.ts` | 29 | `grace-core::model::env::tests` (54 tests, every Vitest test and the added ones) | ☑ |
| `src/shared/flaky.test.ts` | 6 | `grace-core::model::flaky::tests` (7 tests, every Vitest test and the added ones) | ☑ |
| `src/shared/history.test.ts` | 18 | `grace-core::model::history::tests` (22 tests, every Vitest test and the added ones) | ☑ |
| `src/shared/http.test.ts` | 19 | `grace-core::model::http::tests` (20 tests, every Vitest test and the added ones) | ☑ |
| `src/shared/sanity.test.ts` | 1 | Checked that Vitest runs; `cargo test` needs no such check | n/a |
| `src/shared/status.test.ts` | 9 | `grace-core::model::status::tests` (10 tests, every Vitest test and the added ones) | ☑ |
| `src/shared/tags.test.ts` | 14 | `grace-core::model::tags::tests` (15 tests, every Vitest test and the added ones) | ☑ |
| `src/shared/theme.test.ts` | 4 | `grace-core::model::theme::tests` (5 tests, every Vitest test and the added ones) | ☑ |
| `src/shared/threads.test.ts` | 3 | `grace-core::model::threads::tests` (14 tests, every Vitest test and the added ones) | ☑ |
| `src/shared/updates.test.ts` | 18 | `grace-core::model::updates::tests` (21 tests, every Vitest test and the added ones) | ☑ |
| `src/shared/version.test.ts` | 6 | `grace-core::model::version::tests` (7 tests, every Vitest test and the added ones) | ☑ |

