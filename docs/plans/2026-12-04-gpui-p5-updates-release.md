---
status: approved
issue: 284
summary: "GPUI phase 5 in eleven slices: the updater in grace-core on WinHTTP and the same switch.ps1, its views, the Rust exe in the release zip, the update by hand"
---

# Plan: GPUI migration, phase P5 in-app updates and the release build

Date 2026-12-04. Issue [#284](https://github.com/hpagniez/grace/issues/284), under [#278](https://github.com/hpagniez/grace/issues/278). Spec: the [migration guide](../specs/2026-11-08-gpui-migration.md) (R1 to R9, feature map P5, regressions #119, #131, #160, #238), [app updates](../specs/2026-10-28-app-updates.md), [ADR 0019](../decisions/0019-update-the-zip-install-from-github-releases.md), [ADR 0024](../decisions/0024-sign-grace-exe-with-signpath-foundation.md), [ADR 0031](../decisions/0031-move-grace-to-rust-and-gpui.md). Checklist: [parity](../specs/2026-11-08-gpui-migration-parity.md). Model: the [P4 plan](2026-11-25-gpui-p4-setup-watch-debugger.md).

P5 ports the updater: the startup check, the status bar's marker and version, the startup modal, auto-update, skip, the Updates section of Settings with its version table, rollback and the data choice, the progress dialog, the data backup and the hand-over to the same `switch.ps1`; and what a new version reads at start (`update-result.json`, `plan.json`, `started`, `switching`, the leftovers). Every part of ADR 0019's contract stays as it is: an Electron release must install a GPUI release, and a GPUI release must install, and roll back to, any Electron release. The release workflow learns to build and sign the Rust `Grace.exe` into the same zip, by hand only: a tag keeps publishing Electron Grace until the cut-over (P6, guide R10). It ends when the rows below are ticked and its exit check is recorded. The Electron app does not change.

## Rows to tick

Counted from the parity file on `develop` at `8b8dac8`, by its Ported column: every `☐` row whose section says phase P5, and the rows earlier phases handed on to P5 in their Proof text.

| Part of the list | Open | Of which |
|---|---|---|
| Spec scenarios | 26 | AU-01 to AU-26 |
| End-to-end tests | 17 | E-updates-01 to 16, and E-appearance-05's tooltip half from P2 |
| Unit and component files | 11 files, 169 tests | `check.test.ts` 11, `fetchZip.test.ts` 11, `original-fs.test.ts` 1, `preflight.test.ts` 14, `startup.test.ts` 32, `switch.test.ts` 22, `updater.test.ts` 36, `SwitchDialog.test.tsx` 12, `UpdateModal.test.tsx` 13, `UpdateProgress.test.tsx` 13, `lastChecked.test.ts` 4 |
| Tests waiting in files P2 ticked | 48 | `StatusBar.test.tsx` 1 to 10, 12, 13 and `Settings.test.tsx` 1 to 3, 5 to 32, 35 to 39 (the numbers of the [P2 plan's tables](2026-11-09-gpui-p2-main-screen.md#the-component-tests)) |
| Handed on to P6 | 4 and an issue | LF-01, LF-06, LF-07, LF-09 and [#334](https://github.com/hpagniez/grace/issues/334), the bench's tree, run and smooth measures |

`switch.test.ts` holds 25 tests on `develop` by grep (26 runs with its `it.each` of 2), where the checklist counts 22: it missed the `it.each` and the two `it(` whose name is on the next line. The file has not changed since the go decision. Slice 5 ports the 25 and corrects the row's count. LF-01, LF-06, LF-07 and LF-09 go to P6 (answered question 3): they are bench tooling with no part in the updater, P5's exit check needs no bench measure but its reported start and idle, and their first user is the cut-over's release benchmark (R7.4, R10.3); LF-09 needs `perf` to build GPUI Grace, which the guide puts at P6. #278's State says "Needed for the cut-over's release benchmark (P5, P6)": the exit slice changes it to P6. Five open rows belong to no P5 section: EN-01 to EN-04 are P6's by their section (EN-02 says the contract does not change, which P5's proofs feed), and `PropertiesDialog.test.tsx`, P2's row, waits for its look tests by eye, which slice 11 takes (answered question 5).

## What is already there

- `grace-core::model::updates` (P1, `src/shared/updates.test.ts` ticked, 21 tests): `Channel`, `Release`, `parse_releases` (the tag, the zip name, the `sha256:` digest, the download URL prefix, `FIRST_UPDATER`), `on_channel`, `latest_on`, `UpdateSettings`, `channel_of`, `prompt_for`, `auto_update_to`, `Backup`, `UpdateView`, `UpdateStep`, `UpdateProgress`, `RELEASES_API`, `APP_FILES`, `release_page`, `zip_name`, `download_prefix`; `model::version` (`version.test.ts`).
- `grace-core::settings`: `parse_update_settings`, `load_update_settings`, `save_update_settings` (`settings::tests::update_settings`, the channel written only once picked), and the file's bytes as Node writes them, an `updates` key among them (`settings::tests::the_file::writes_the_text_the_typescript_writes`).
- `grace-core::model::events` has `Updates`, `UpdatePrompt` and `UpdateProgress`, carrying `serde_json::Value` until P5 types them; `state` keeps them (`state.rs`, `updates`, `update_prompt`, `update_progress`).
- `grace-core::karate::process`: Grace's job object allows a child to break away (`JOB_OBJECT_LIMIT_BREAKAWAY_OK`), for the switch script (guide R4). `grace-core::watch::sys`: the pattern for Windows FFI, one module, each `unsafe` block with its `// SAFETY:` comment.
- `grace`: `build.rs` sets `GRACE_VERSION` from `package.json` (`1.0.0-rc.9`); `build/res.rs` puts the icon in `Grace.exe`, and no version resource; `seams::open_url` (What's new, the release page); the status bar and the Settings page with their P5 places empty (P2 plan, Redesigns, `status_bar`, `settings`); `instance.rs`, the single-instance lock (`instance.lock`, `instance.port` in the data folder).
- `scripts/package-gpui.mjs` (`npm run package:gpui`, tested by `scripts/package-gpui.test.ts`): the zip `Grace-win32-x64-<version>.zip` with `Grace.exe` at its root and `resources\` holding `jre\`, `karate.jar`, `listener.jar`, `licenses\` and `app-files.json`. It writes no `resources\app.asar`, which slice 10 adds ([ADR 0034](../decisions/0034-ship-an-empty-app-asar-in-the-gpui-zip.md)).
- Not there: all of `src/main/updates` (check, preflight, startup, download, verify, unpack, the hand-over, the `Updater`); an HTTP client (`cargo tree -p grace -i hyper --target all` finds `gpui-pre-reqwest` on `wasm32` only: nothing on Windows or Linux); the views; the e2e launcher's empty feed; `bench/gpui.mjs`'s `checkAtStartup: false`, which `bench/app.mjs` writes; a Rust build in `release.yml`; fixtures of the contract's files (`test/fixtures` holds `events/` and `projects/` only).

## Porting rules

The rules of [P1](2026-11-09-gpui-p1-core.md#porting-rules) to [P4](2026-11-25-gpui-p4-setup-watch-debugger.md#porting-rules) hold: logic in `grace-core` and drawing in `grace`, the same words and accessible names, accessibility by hand, the outside world behind seams, port and do not transcribe. And for P5:

1. **Nothing reaches GitHub or a real install in a test.** The updater's outside world is the `Updater`'s dependencies, as `UpdaterDeps` was: fetching the release list and the zip, the folder check, verify, unpack, starting the script, whether the runner is busy, quitting, and the clock; tests give fakes, as `updater.test.ts` does. The HTTP code is tested against a server on `127.0.0.1` (`std::net::TcpListener`), the script against folders under the test's temp folder with a stand-in Grace.
2. **The install folder** is the parent of `std::env::current_exe()` as Windows gives it, never canonicalised: a `\\?\` path fails the script's `Get-Grace` (`StartsWith`) and Electron Grace's `sameFolder`, which compare plain paths. Slice 3 pins it with a test. Everywhere else it is a parameter.
3. **Packaged** means `resources\app-files.json` sits beside `Grace.exe` (Redesigns, `updates` (packaged)). A cargo build, the e2e build included, is not packaged: it checks and shows, never installs (R13.1), and honours `GRACE_UPDATE_FEED` (R13.2).
4. **Windows only, as shipped; both systems in tests.** Linux has no Updates section and no startup check (guide R5.3). `grace-core::updates` builds on both; the network, `tar.exe`, PowerShell, free space and process checks are Windows functions, each behind one function (R5.3). The e2e build turns the updater on on Linux when its seams say so, so Linux CI runs the e2e tests that read a feed file and takes the screenshots under Xvfb; a test with an HTTP feed is Windows only. `cargo test` runs on Windows on every PR (`test.yml`'s `rust` job); Windows e2e runs by hand (`gh workflow run test.yml --ref <branch>`).
5. **The script is one file.** GPUI Grace embeds `src/main/updates/switch.ps1` with `include_str!` and writes those bytes, never a copy (P6 moves the file when the Electron sources go). The guide's feature map puts `switch.ps1` in the zip's `resources\`; neither zip has it there, since the running version writes the script it carries (Electron Grace's is inside `app.asar`), and this plan follows the code.
6. **A row is ticked in the slice that proves it.** A row two slices share is ticked by the later one.
7. **By hand in the spec, by test here.** The spec checks AU-20 to AU-26 by hand, since Playwright could not drive the packaged exe (ADR 0004). AU-22, AU-23, AU-25 and AU-26 are proven by the script's own tests and the updater's on fakes, which run the same script in every Windows `cargo test`; AU-20 and AU-21 stay by hand in slice 11.
8. **No version bump is committed.** `package.json` stays as `develop` has it; the exit check's test build sets its version in a scratch worktree only (answered question 1).

## The updater's contract

Nothing below may change (ADR 0019, app updates R11.2, AGENTS.md); a part the port cannot keep is a new decision record. Byte for byte means: a fixture written by Electron Grace's code is read by the Rust code, and the Rust code writes the same bytes from the same input, so Electron Grace reads what GPUI Grace writes. Slice 1 makes the fixtures in `test/fixtures/updates/`, marked `-text` in `.gitattributes`, whose `* text=auto eol=lf` would otherwise change their line ends.

| Part | Who writes, who reads | Proven in | By |
|---|---|---|---|
| Tag `v<version>`, asset `Grace-win32-x64-<version>.zip`, its URL and `sha256:` digest | GitHub; the updater | 1, 10 | `model::updates::tests` on `releases.json`, a saved answer of the releases API for `v1.0.0-rc.1` to `v1.0.0-rc.9` (rc.1 to rc.3 below `FIRST_UPDATER`, so the filter is tested; rc.3 is the one it alone drops, rc.1 and rc.2 also carrying the app's old zip name); `release.yml`'s tag check, which slice 10 leaves as it is, and the zip's name in slice 10's run |
| The zip's layout: the app at its root, `Grace.exe`, `resources\app-files.json`, and the empty `resources\app.asar` of [ADR 0034](../decisions/0034-ship-an-empty-app-asar-in-the-gpui-zip.md), the one file it adds | the build; the updater's unpack and folder check | 4, 10, 11 | Rust's side: `fetch_zip::tests` unpack an Electron-layout zip and a GPUI-layout zip, with and without the marker; the package test (slice 10). Electron's side: `1.0.0-rc.9`'s own `unpack` and `startSwitch` under Vitest on the GPUI zip (slice 10, step 5), and a patched packaged `1.0.0-rc.9` updating to it by hand (slice 11, step 3) |
| `resources\app-files.json` as the mark of a Grace folder, in `.old` and `.failed` too | the build; `preflight`, `startup`, `switch.ps1` | 2 | `preflight::tests` on `app-files.json` from the `v1.0.0-rc.9` zip |
| `<install>.update\plan.json`, its `to` and `installDir` | the running version; `switch.ps1`, the new version | 5, 3 | `switch::tests::writes_the_plan_electron_grace_writes` against `plan.json`, written by `JSON.stringify` of a `SwitchPlan` as `startSwitch` writes it; `startup::tests` read it |
| The names in `<install>.update` (`plan.json`, `switch.ps1`, `switching`, `started`, `app`, `old`, `failed`, the zip) | the app and the script | 2, 3 | `preflight::tests` (`own_staging`), `startup::tests` (leftovers) |
| `started` | the new version, once its window shows; the script | 3, 5 | `startup::tests` (`mark_started` only for `plan.to`); slice 3's test of a packaged layout that writes it after its first frame; slice 5's script tests with a stand-in that writes it |
| `switching` (the script's process id) | the script; the app at start | 3, 5 | `startup::tests` (a live pid, a pid the system denies access to counted alive, an empty file within 30 s, a file older than 30 min); slice 5 reads the real script's file |
| `update-result.json`, `reverted` missing as `false`, the carried `updates` with a `null` channel as not picked | the script; the new version | 3, 5 | `startup::tests` on `update-result.json` as Windows PowerShell 5.1's `ConvertTo-Json` writes it; slice 5's script tests read the real script's result with `take_result` |
| The backups: `<data>\backups\<version>\backup.json` with `version` and `savedAt`, three kept | the script; the app | 3, 5 | `startup::tests` (`list_backups`) on `backup.json`; slice 5's script tests |
| The `updates` key of `settings.json` | the app | 1 | already proven: `settings::tests::update_settings`, `the_file::writes_the_text_the_typescript_writes` |
| `switch.ps1` | the running version writes it | 5, 11 | `switch::tests::writes_the_script_byte_for_byte_and_in_ascii`; slice 11: `git diff 8b8dac8 -- src/main/updates/switch.ps1` is empty |

## Slices

One PR each, in this order, each `Part of #284`, each from the merged `develop`. A slice ends when its rows are ticked with their proofs, its Redesigns rows are written, and the checks of [GPUI Grace's rules](../../.claude/rules/gpui.md) pass: format, clippy, `cargo test --workspace` on both systems, the whole e2e suite on CI with its summary in the PR (the draft PR's Linux job, and `gh workflow run test.yml --ref <branch>` for Windows, which is also the Windows run by hand; never on the owner's machine, [owner-machine](../process/owner-machine.md#run-e2e-on-ci-first)), and before and after screenshots where the look changes.

| Slice | What it does | Rows that end it | Model |
|---|---|---|---|
| 1 | Record what P1 to P4 built of the contract; the contract's fixtures | No row of the list: the contract table's slice 1 parts | `sonnet` |
| 2 | The release check over WinHTTP and the feed; the folder check | `check.test.ts`, `preflight.test.ts` | `opus` |
| 3 | What a switch leaves, read at start: the result, `started`, `switching`, R10.9's message, the leftovers, the backups; the install folder's form | `startup.test.ts` | `opus` |
| 4 | Download, verify, unpack | `fetchZip.test.ts`, `original-fs.test.ts` | `sonnet` |
| 5 | The hand-over to `switch.ps1`, and the script's tests with their stand-in Grace | AU-26; `switch.test.ts` | `opus` |
| 6 | The `Updater` and the typed update events | `updater.test.ts` | `sonnet` |
| 7 | At start: the check and the result's notice; the status bar's marker and version; the startup modal | AU-01 to AU-03, AU-05 to AU-08, AU-10, AU-22, AU-23; E-updates-01 to 05, 07 to 10, 16; `UpdateModal.test.tsx`; `StatusBar.test.tsx`'s 12 | `sonnet` |
| 8 | Settings › Updates, the version table, the rollback and data-choice dialog | AU-04, AU-11 to AU-17, AU-24; E-updates-06, 11 to 15, E-appearance-05; `SwitchDialog.test.tsx`, `lastChecked.test.ts`; `Settings.test.tsx`'s 36 | `sonnet` |
| 9 | Installing from the window: the progress dialog, auto-update, the quit | AU-09, AU-18, AU-19, AU-25; `UpdateProgress.test.tsx` | `sonnet` |
| 10 | The release build: the version resource, the zip and its marker, `release.yml` building and signing the Rust exe by hand, `1.0.0-rc.9`'s updater run on the GPUI zip | The workflow's run by hand | `opus` |
| 11 | The exit check, with the checks P2 and P4 left for the same sitting | AU-20, AU-21; the regressions table; the check record | `sonnet` |

Four slices are marked hard. Slice 2 holds ten to fifteen `unsafe` WinHTTP calls (open, connect, request, send, receive, query, read, close), a read that another thread cancels, and the trust of every byte the updater takes in. Slice 3 deletes folders beside the install folder, outside the data folder, where a wrong test of "a switch made this" deletes someone's files; decides at start, before the single-instance lock, whether this Grace must quit; and writes `started`, without which every update to GPUI Grace is switched back after 2 minutes. Slice 5 is the switch itself: a wrong plan, a script that does not start, or a script that dies with Grace leaves a person with an old version, a new one that never starts, or no working app. Slice 10 changes the release workflow, which cannot be tried without a tag: its run by hand must prove everything a tag would do short of publishing. Spec rows: 0 + 0 + 0 + 0 + 1 + 0 + 10 + 9 + 4 + 0 + 2 = 26. E2e rows: 0 + 0 + 0 + 0 + 0 + 0 + 10 + 7 + 0 + 0 + 0 = 17. Unit tests: 25 + 32 + 12 + 22 + 36 + 13 + 16 + 13 = 169 (slices 2 to 9; slice 5's 22 is the checklist's count of `switch.test.ts`, 25 once corrected). Tests waiting in ticked files: 12 + 36 = 48 (slices 7 and 8).

### Slice 1: what is already built, and the fixtures

1. For each part of the contract table, find the test P1 built and name it in the PR; write a test where none reads the part.
2. `test/fixtures/updates/`, marked `-text` in `.gitattributes`: `releases.json` (a saved answer of `RELEASES_API`, the real releases `v1.0.0-rc.1` to `v1.0.0-rc.9`), `app-files.json` (from the `v1.0.0-rc.9` zip), `plan.json` (`JSON.stringify` of a `SwitchPlan` with a non-ASCII install folder and carried settings with no channel, as `startSwitch` writes it), `update-result.json` and `backup.json` (written by `switch.ps1`'s own `Write-Json` under Windows PowerShell 5.1), `switching`. A `README.md` beside them says how each was made. Read by `model::updates::tests` now; by slices 2 to 5 as they land.

No row ends here: every AU row and every E-updates test needs a view or a module still to port.

What slice 1 built: the seven fixtures in `test/fixtures/updates/`, `-text`, with their README, and `model::updates::tests::fixtures`, 8 tests that compare the six small ones byte for byte and check every field Grace reads of `releases.json`. No production code, no Redesigns row, no row ticked, and the look does not change. Of the fixtures, those `git ls-files --eol` shows with line ends are `update-result.json`, `update-result-ok.json` and `backup.json`, CRLF between the lines and none at the end; `switching` is the process id alone. `app-files.json` is the released zip's. `plan.json` is Electron Grace's `Updater.install` and `startSwitch` with the PowerShell launch replaced, and the check, download, verify and unpack faked; its install folder is under the temp folder of the machine that made it. Of rc.1 to rc.3, only rc.3 tests `FIRST_UPDATER` by itself: rc.1 and rc.2 would be dropped by their zip's name too (added to the contract table). For slices 3 and 5: PowerShell 5.1 writes an apostrophe as `\u0027`, keeps a `null` channel as `null` and `lastChecked` as its text, and indents the carried `updates` by 20 spaces.

What P1 to P4 had built of the contract, by test: the tag, asset, URL and digest, `model::updates::tests`' `names_and_links` and `parse_releases`; the `updates` key, `settings::tests::update_settings` and `the_file::writes_the_text_the_typescript_writes`; of the zip's layout, the package step's side only, `scripts/package-gpui.test.ts` (`app-files.json` and the zip's name included); of `switch.ps1`, Grace's job letting it break away, `karate::process`'s `puts_java_in_the_job_that_ends_with_grace`. Nothing in Rust yet reads `plan.json`, `started`, `switching`, `update-result.json`, the backups or the staging folder's names: slices 2, 3 and 5.

### Slice 2: the release check and the folder check

1. `grace-core::updates::http` on WinHTTP (`windows`' `Win32_Networking_WinHttp`, Redesigns, `updates` (HTTP)), with `WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY` (the per-user and PAC settings `net.fetch` honoured, which `DEFAULT_PROXY` ignores), redirects followed and `User-Agent: Grace`. Two calls with their own limits: the check's GET of the release list, 15 s for the whole answer, body included (`check.ts`); and the download's stream to a callback, with no overall limit, as `fetchZip.ts` has none (a 220 MB zip on a slow link must not fail), slice 4's caller. A blocked read is cancelled by closing the request's handle from another thread. The ten to fifteen FFI calls sit in one `#[cfg(windows)] mod sys`, each `unsafe` block with its `// SAFETY:` comment, as `watch::sys` does. Linux has no client.
2. `grace-core::updates::check` from `check.ts`: `update_feed` (`GRACE_UPDATE_FEED`, a path or `http://127.0.0.1:`, only when not packaged), `fetch_releases` with the R2.5 reasons word for word. `check.test.ts` test for test in `updates::check::tests`: the file feeds on both systems, the HTTP ones on Windows against a local server.
3. `grace-core::updates::preflight` from `preflight.ts`: `is_grace_folder`, `own_staging`, `preflight` with its four messages word for word, free space by `GetDiskFreeSpaceExW`. `preflight.test.ts` test for test in `updates::preflight::tests`, the free space given by the test, as there.

Linux CI proves the feed files, the release parsing and the folder rules; Windows the HTTP. The look does not change. The PR states the size the new `windows` feature adds; it makes this a Feature slice, never a Small PR.

What slice 2 built: `grace-core::updates` with `check`, `preflight` and, on Windows only, `http`, its FFI in `http::sys`. `http::stream` GETs a URL and hands each piece of a 2xx body to a callback until it ends, the callback fails or `http::Cancel` closes the request; `http::get` runs it on a thread of its own and returns at its limit, closing the request, which ends that thread. The request's handle sits in the `Cancel` and is closed once by whoever takes it; a cancel before the request opens is kept. Three things WinHTTP does that the plan did not say, each with its test: a synchronous `WinHttpReadData` waits to fill its whole buffer, so each read takes only what `WinHttpQueryDataAvailable` says has come (`a_cancel_from_another_thread_stops_a_blocked_read`); a body cut short ends as if whole, so its length is checked against `Content-Length` (`fails_on_a_body_cut_short`); and `WinHttpCrackUrl` reads a length of 0 as "up to the NUL", which read past an empty URL's buffer until the URL was kept NUL-terminated (`refuses_a_url_with_a_user_name_or_one_it_cannot_read`, an access violation before the fix). `check::get` maps the client's errors to R2.5's reasons; `fetch_releases` takes the fetch as `fetchReleases` took `fetchFn`, so Linux runs every test that needs no server. `preflight::free_space` is `GetDiskFreeSpaceExW`. `own_staging` compares names in ASCII as JavaScript's `/i` does, never folding `ſ` to `s`. One request runs at a time in the process, so a handle closed by a cancel just as its thread calls on it can never have had its value given to another request (found by the branch's review). Redesigns: `updates` (HTTP limits), `updates` (preflight). No view, no caller yet: slice 4 calls `stream`, slices 6 and 7 `get` and `preflight`.

### Slice 3: what a switch leaves, read at start

1. `grace-core::updates::startup` from `startup.ts`: `SwitchResult`, `take_result` (a byte order mark tolerated, the file deleted), `result_notice` and `settings_after` word for word, `switch_running` (a live process id by `OpenProcess`, one the system denies access to counted alive as `startup.ts` counts `EPERM`, the 30 s and 30 min ages), `switch_in_progress`, `mark_started`, `list_backups`, `remove_leftovers` (only what `plan.json` proves a switch of this install made, moved whole into `.update` before removal; each removal tried 5 times 200 ms apart, as `rm`'s `maxRetries` did, since `std::fs::remove_dir_all` does not retry). `startup.test.ts` test for test in `updates::startup::tests`, on slice 1's fixtures.
2. The start of `grace` (`lib.rs::run`), as `src/main.ts`: the install folder (porting rule 2, with its test); before `instance::start`, a packaged Grace that `switch_in_progress` names shows "Grace is finishing an update and starts on its own in a moment." in a message box that does not block and quits after 5 s or when closed, with no window (R10.9); `mark_started` after the window's first frame, when packaged (R10.6); after the window, `remove_leftovers` on a background thread, waiting without a poll (Redesigns, `updates` (waits)). `take_result` is called from slice 7, with the updater that applies it.
3. `started`, tested end to end: `grace-e2e/tests/updates.rs::a_packaged_grace_writes_started_once_its_window_shows` (Windows) copies the e2e build into a temp folder with `resources\app-files.json`, a `<install>.update\plan.json` naming its version, and a data folder with `checkAtStartup: false`, and waits for `started`; and the same with another version in `to`, which writes none.
4. `grace::instance::tests`: a start with an `instance.lock` and `instance.port` copied from a backup, as a restore leaves them, takes the lock.

Linux CI proves the result, the plan, the backups and the leftovers on temp folders; Windows the process checks, `started` and the message box's decision (a `grace` unit test; no e2e, as Electron Grace had none).

### Slice 4: download, verify, unpack

1. `grace-core::updates::fetch_zip` from `fetchZip.ts`: `download` (streams to the file through slice 2's download call, stops past the release's size, removes the file on any failure or cancel, #119), `verify` (size and SHA-256 with `sha2`, streamed: the hash is the API's `digest`, from the same origin as the zip, so it proves integrity, not authenticity, as in Electron Grace; checked before unpacking), `unpack` (`%SystemRoot%\System32\tar.exe -xf -` run in the target folder with the zip's handle on its input, so no path is on its command line, #238; then the check of `Grace.exe` and `resources\app-files.json`, never `app.asar`, [ADR 0034](../decisions/0034-ship-an-empty-app-asar-in-the-gpui-zip.md): a test passes it on a GPUI layout with the marker and without it, and on an Electron layout). No zip crate.
2. `fetchZip.test.ts` test for test in `fetch_zip::tests` (download on Windows against a local server with a redirect; verify on both; unpack on Windows, from and into folders outside the ANSI code page). `original-fs.test.ts`: Rust has no asar-aware `fs`; its intent, #131, is `fetch_zip::tests::unpacks_and_removes_an_electron_install_whole`.

Linux CI proves `verify`; the rest runs in Windows' `cargo test`.

### Slice 5: the hand-over and the switch script

1. `grace-core::updates::switch` from `switch.ts`: `SwitchPlan` written with `JSON.stringify`'s key order and form; `start_switch(plan, env)` removes `switching` and `started`, writes `plan.json` and the embedded script, starts `powershell.exe` from `System32` by absolute path with the same arguments, in the staging folder, with `CREATE_NO_WINDOW` (never `DETACHED_PROCESS`: a detached PowerShell has no console and runs nothing, `switch.ts`) and `CREATE_BREAKAWAY_FROM_JOB` when the job allows it, waits up to 60 s, and fails unless it exited 0 and `switching` exists. The script starts its own copy that outlives Grace. `env` is what the script and the Grace it starts inherit: the tests' stand-in reads it.
2. `switch.test.ts`'s 25 in `crates/grace-core/tests/switch.rs`, Windows only, running the real script on temp folders: a test with `harness = false` whose own executable, copied (never linked) as `Grace.exe`, is the stand-in Grace when its environment says so, as Electron Grace's tests used `node.exe` with a stub; each test sets its own `TMP`, so the script's `grace-switch.log` lands in its folder and is read, as there; the harness kills every stand-in it started before it ends. #160's "reads each process's path once" among them. AU-26 from "keeps the copies of the 3 most recently backed-up versions". The checklist's count of the file corrected to 25.

Linux CI proves the plan's bytes; the rest runs in Windows' `cargo test`.

### Slice 6: the updater

1. `grace-core::updates::Updater` from `updater.ts`: `view`, `progress`, `startup`, one `check` at a time, `set_settings`, `skip`, `whats_new` (the URL built from a valid version), `install` (the refusals, the steps, the staging folder removed only when it is Grace's own, a run started during the download refused), `cancel`; the progress sent at most every 100 ms; a settings save that fails is a notice and still applies.
2. Auto-update waits for the runner to be idle on the runner's own busy-to-idle change, up to 120 s (Redesigns, `updates` (waits)).
3. `model::events` and `state` take the typed `UpdateView`, `Release` and `UpdateProgress` in place of `serde_json::Value`; `state::tests` follow. `Backend` gains the updater's calls.
4. `updater.test.ts` test for test in `updates::updater::tests`, on fakes, on both systems.

`sonnet`, not `opus`: when the staging folder goes is decided by `own_staging` (slice 2) and `updater.ts`'s order of refusals, both ported test for test, and that folder sits beside the install, never in it.

### Slice 7: at start, the status bar and the startup modal

1. The start, as `src/main.ts`: the `Updater` made with the install folder, packaged and the feed; once the last project is reopened, `startup(take_result(..))` on a background task, never delaying the window or the reopen (R2.2).
2. The status bar (`grace::status_bar`): the amber marker "<latest> available" with Update, "Grace <version>", their accessible names (R3.4), both opening Settings › Updates. `StatusBar.test.tsx`'s 12 in `grace::status_bar::tests::updates`.
3. The startup modal (`grace::update_modal`, a GPUI Kit dialog as the Properties dialog): title, text, What's new through `seams::open_url`, the checkbox, Skip this version, Update and restart focused; Escape saves nothing; the focus stays inside and returns. `UpdateModal.test.tsx` test for test in `grace::update_modal::tests`.
4. No test reaches GitHub: the e2e launcher (`grace-e2e`'s `launch`) gives every test an empty feed file unless the test gives its own, as `e2e/helpers.ts` does, and `bench/gpui.mjs` writes `updates.checkAtStartup: false`, as `bench/app.mjs` does. Both land in this slice, before the check runs at start.
5. `updates.rs`: E-updates-01 to 05, 07 to 10 and 16 (03 and 16 on Windows: a local server counts the requests). AU-22 and AU-23 end here: the switch tests of slice 5, `startup::tests` of slice 3, and E-updates-04 with a failure result. `screens_update_marker` and `screens_update_modal`, light and dark.

Linux CI proves the bar and the modal, headless and through AT-SPI, all but E-updates-03 and 16.

### Slice 8: Settings › Updates

1. The page opens on Updates, and its list switches to Appearance and back (`Settings.test.tsx` 39). The section (R6.2): the version and Update to <latest>, Last checked with Check for updates and "Checking…", the reason of a failed check, the channel's radios, the two checkboxes (auto-update off while the check is off), the version table (R6.3: newest first, the running row, the tags, Install and Roll back; off with "Finish or cancel the run first" or "Updates install only in the packaged app" as their tooltip).
2. The dialog of R7 (`grace::switch_dialog`): Roll back to <version>? with and without a saved copy, the amber warning, and Install <version>? with its two choices; Cancel focused; the focus back to the row's button.
3. `grace_core::last_checked` from `lastChecked.ts`, `lastChecked.test.ts` test for test. `Settings.test.tsx`'s 36 in `grace::settings::tests::updates`; `SwitchDialog.test.tsx` test for test in `grace::switch_dialog::tests`.
4. `updates.rs`: E-updates-11 to 15 (13 on Windows: it counts an HTTP feed's requests), and E-updates-06: its invalid requests have nothing to refuse, as E-appearance-06 and OE-07 (no IPC; a version is a `Version`, a channel a `Channel`), and its valid half is What's new through the e2e seams' `open_url`, the channel change, and the dev build's install refused (`updater::tests`). `appearance.rs`: E-appearance-05's tooltip half (Escape closes the Update button's tooltip first, then the page goes back). `screens_settings_updates`, `screens_switch_dialog`, light and dark, and at 760 px.

Linux CI proves the section, the table and the dialog, headless and through AT-SPI, all but E-updates-13.

### Slice 9: installing from the window

1. `grace::update_progress` (R8): Updating to or Rolling back to <version>, the bar, "Downloading… 92 of 218 MB", "Checking…", "Unpacking…", "Restarting Grace…" without Cancel; a failure's message, one line, with Close and the release page. `UpdateProgress.test.tsx` test for test in `grace::update_progress::tests`.
2. The buttons of slices 7 and 8 start `Updater::install` on a background thread; the hand-over quits Grace the normal way (the window's close path, the runner disposed). Auto-update shows this dialog with no modal (AU-09).
3. AU-09, AU-18, AU-19 and AU-25 end with `updater::tests` on fakes and this dialog's tests: an e2e build is not packaged, so no e2e test installs (R13.1). `screens_update_progress`.

Linux CI proves the dialog and the updater's refusals; nothing installs on either system in a test.

### Slice 10: the release build

1. A version resource in `Grace.exe` (`build/res.rs`, no crate): product name `Grace`, product version `package.json`'s, which `.signpath/artifact-configuration.xml` requires before SignPath signs it; a test reads it back from the `.res`.
2. The marker of [ADR 0034](../decisions/0034-ship-an-empty-app-asar-in-the-gpui-zip.md): the package step writes an empty `resources\app.asar`, and its test checks the zip holds it, empty. Touching `scripts/package-gpui.mjs` ports it to `cargo xtask package-gpui` with its tests (AGENTS.md, Grace's own); `npm run package:gpui` calls it; BD-12's Proof, the `paths:` and Commands row of `.claude/rules/gpui.md` and `cargo xtask scope`'s table follow, or `check-rules` fails on a dead glob.
3. `release.yml`: a `workflow_dispatch` input `app`, `electron` by default or `gpui`; with `gpui`, `build` runs `rustup` from `rust-toolchain.toml`, the Cargo cache as `test.yml`'s, `npm ci`, `npm run vendor` and the package step, and uploads the GPUI zip as `unsigned`. `sign` and `release` do not change: `release` runs only on a tag push, and a tag keeps building Electron Grace until P6 changes the default. SignPath's action SHA does not change, so the owner's allowed-actions list needs nothing.
4. Before the merge, `gh workflow run release.yml --ref <branch> -f app=gpui`, and once with `electron`: each builds and publishes nothing. The slice does not wait for SignPath (answered question 4): while `SIGNPATH_ORGANIZATION_ID` is unset, `sign` is skipped, and the run proves the build, the zip's name and layout and `Grace.exe`'s version resource. Unproven until it is set, and written in the PR and in slice 11's record: that SignPath takes the GPUI `Grace.exe` (its product name and version against `.signpath/artifact-configuration.xml`) and signs it in the test-signing mode.
5. Electron's updater on the GPUI zip (answered question 1, (ii)): `v1.0.0-rc.9`'s `fetchZip.ts`, `switch.ts` and `switch.ps1`, copied verbatim from the tag into `test/fixtures/updates/v1.0.0-rc.9/` (`-text`), run under Vitest (which maps `original-fs`, `ac2cf21`) against the zip `npm run package:gpui` lays out: rc.9's `unpack` accepts it, and its `startSwitch` hands a stand-in install over to the unpacked GPUI app, which starts, writes `started` and takes `update-result.json`. A test, not a script; it runs in CI, in `release.yml`'s `gpui` build right after the package step, with no network. It proves that released Electron code unpacks and switches to the GPUI zip. It does not prove rc.9's check, download or digest, nor its window.

### Slice 11: the exit check

1. The regressions of P5, with their tests:

   | Bug | What must hold | Test |
   |---|---|---|
   | #119 | A failed download leaves no empty file | `fetch_zip::tests`' cancel, non-2xx and past-size downloads (slice 4) |
   | #131 | Updating does not hang at Unpacking | `fetch_zip::tests::unpacks_and_removes_an_electron_install_whole` (slice 4) |
   | #160 | The script survives a process exiting while it lists Grace's | `switch.rs`'s "reads each process's path once" (slice 5) |
   | #238 | Unpacking under a folder name outside the ANSI code page | `fetch_zip::tests`' unpack outside the ANSI code page (slice 4) |

2. Every row of the contract table proven, and `git diff 8b8dac8 -- src/main/updates/switch.ps1` empty.
3. By hand on the reference machine (answered question 1, (iii)), each run with the owner's go, in a scratch folder with a fresh data folder, the test build's version above `1.0.0-rc.9` and set in a scratch worktree (porting rule 8): a packaged `1.0.0-rc.9` patched in that folder, so it honours a local feed and its URL pin points at a local server that serves the GPUI test zip with its digest, updates to the GPUI test build (AU-20: the notice, the data, the backup); then GPUI → Electron, Roll back to `1.0.0-rc.9` downloaded from GitHub by GPUI's updater, which is the rollback, with the data saved for `1.0.0-rc.9` restored (AU-21); the startup check of the packaged GPUI build reaching GitHub (`lastChecked` saved, no channel). It proves the whole Electron path by hand, check, download, digest, unpack, switch and window, on the released code with only its feed and URL pin changed. Neither this nor slice 10's step 5 proves a real install finding a real GPUI release on GitHub: that first happens at the cut-over (R10.4), whose check record covers it. #284's exit wording, "an update Electron → GPUI → Electron and a rollback work by hand on the reference machine", is met this way; the planning session edits the issue to say so.
4. Left for this sitting by P2 and P4, each run with the owner's go, recorded in this check and ticked in their own phase's rows, not P5's: `PropertiesDialog.test.tsx`'s look tests by eye (spec R19; P2's row, answered question 5); the debugger by hand in the packaged build, run D's four items of the [P4 exit record](../checks/2026-11-26-gpui-p4-exit.md#debug-run-by-hand); the Cargo bump's five checks of [#407](https://github.com/hpagniez/grace/issues/407).
5. SignPath: what slice 10 could not prove while `SIGNPATH_ORGANIZATION_ID` is unset is listed as still for a person.
6. `npm run bench:gpui` on the GPUI build, reported not judged (R7.1).
7. The record in `docs/checks/<date>-gpui-p5-exit.md`; every row above ticked or handed on by its Proof text; #278's State edited, its #334 line saying P6. #284 stays open until the owner closes it by hand.

## Redesigns

Changes from Electron Grace's design (guide R3.6). The rows below are decided by this plan; each slice adds its own in its PR. None touches the contract.

| Module | Change from Electron Grace | Why | Parity kept by |
|---|---|---|---|
| `updates` (HTTP) | WinHTTP through the `windows` 0.62.2 crate Grace already links, one more feature (`Win32_Networking_WinHttp`), where Electron Grace had `net.fetch`: the automatic proxy, Windows' certificate store, redirects, a stream that can stop. No new crate, so no decision record (guide, "Left to the builder"); the PR states the size it adds. Linux has no client, since it has no updater | Grace.exe has no HTTP client on Windows (only `wasm32` gets GPUI's `reqwest`); an HTTP crate would be a new crate with its decision record, where WinHTTP gives what `net.fetch` gave | `check.test.ts`, `fetchZip.test.ts`'s download against a local server; slice 11's real download from GitHub |
| `updates` (HTTP limits) | The check reads at most 8 MiB (`check::MAX`), a feed file too, where `res.text()` read any size: past it, "GitHub's answer could not be read". WinHTTP's own waits stay on: a server silent for 30 s fails the call, the download's included, where `net.fetch` waited forever on a stalled download; a name lookup is bounded at 30 s. A URL with a user name or password, or a control character, is refused, where `check.ts`'s `http://127.0.0.1:` test let `http://127.0.0.1:5000@evil.example/` through. Redirects follow WinHTTP's default, never from https to http. One request at a time in the process: a check made during a download waits for it, its 15 s counting the wait, where `net.fetch` ran both at once | Every byte from the network is untrusted: a bounded body, no wait without an end, no request to a host the feed did not name. One at a time, because a cancel can close a request just as its thread calls on it: that call then fails on the closed handle (`http::tests::a_call_on_a_closed_request_fails`), and with no other request no other handle can have taken its value | `check::tests::refuses_an_answer_past_the_cap`, `gives_the_r2_5_reason_for_each_of_the_clients_errors`; `http::tests::get_stops_past_its_cap`, `refuses_a_url_with_a_user_name_or_one_it_cannot_read`, `follows_a_redirect`, `cancels_at_any_moment_close_once_and_never_crash` |
| `updates` (preflight) | `app-files.json`'s entries that are not strings name nothing, where `String(n)` named `1` or `null`; the drive in "Not enough free space on" is the install folder's own, never resolved against the working folder as `path.resolve` did | The build writes names only; the install folder is always absolute (porting rule 2) | `preflight::tests` |
| `updates` (waits) | No poll: auto-update waits for the runner's busy-to-idle change with a 120 s timeout, where `updater.ts` asked every 500 ms; the leftovers wait on the script's process handle (from `switching`) with a 3 min timeout, where `startup.ts` looked every second; an empty `switching` is waited out by its 30 s age in one timed wait | ADR 0030: no poll in Grace's own code | `updater.test.ts`'s idle tests, `startup.test.ts`'s `removeLeftovers` tests |
| `updates` (packaged) | Packaged is `resources\app-files.json` beside `Grace.exe`, where Electron had `app.isPackaged` | A Rust exe has no packaged flag; that file is what the zip's layout already gives, and what marks a Grace folder | E-updates-12 (the dev build's Install), AU-15, slice 3's `started` test |
| `updates` (`original-fs`) | No `original-fs`: Rust's `std::fs` has no asar layer. `original-fs.test.ts`'s intent, #131, is a test that unpacks and removes an Electron install whole | The test guarded a Node module choice that Rust does not have | `fetch_zip::tests::unpacks_and_removes_an_electron_install_whole` |

## Questions, answered by the owner

Each was answered by the owner on 2026-12-04, who took the planning session's recommendation ("lgtm"). The facts, the options and the reasons below are the plan's.

1. **How a released Electron Grace reaches the GPUI test build.** The code leaves no way short of publishing: a packaged Electron Grace ignores `GRACE_UPDATE_FEED` (`check.ts`) and an unpackaged one refuses to install (`updater.ts`); a release's URL must be `https://github.com/hpagniez/grace/releases/download/v<version>/…` (`shared/updates.ts`); and only `X.Y.Z` and `X.Y.Z-rc.N` at or above `FIRST_UPDATER` are taken, so no version hides a test release. The options were (i) a replay by hand of `1.0.0-rc.9`'s hand-over; (ii) `v1.0.0-rc.9`'s `unpack` and `startSwitch` under Vitest on the GPUI zip; (iii) a packaged `1.0.0-rc.9` patched in a scratch folder (a local feed, its URL pin on a local server); (iv) a published test pre-release, which every install on the pre-release channel would be offered, releases being immutable. Answer: (ii) and (iii) together, no published test release. (ii) is slice 10's step 5, (iii) slice 11's step 3. What neither proves, a real install finding a real GPUI release, happens first at the cut-over (R10.4).
2. **`resources\app.asar`.** The options were (a) an empty marker that Rust's check also requires, (a′) an empty marker for Electron Grace only, (b) a bridge Electron release. Answer: (a′), with a decision record, [ADR 0034](../decisions/0034-ship-an-empty-app-asar-in-the-gpui-zip.md). The GPUI zip carries an empty `resources\app.asar` so that Electron Grace `1.0.0-rc.6` to `1.0.0-rc.9` can update to it (slice 10); the Rust updater checks `Grace.exe` and `resources\app-files.json` only and never reads the marker (slice 4).
3. **#334 and LF-01, LF-06, LF-07, LF-09.** Answer: to P6, for the reasons in Rows to tick.
4. **SignPath.** Answer: the plan does not wait for it. Slice 10 proves the exe in the workflow's by-hand mode, where `sign` is skipped while `SIGNPATH_ORGANIZATION_ID` is unset; what stays unproven is written in slice 10 and slice 11.
5. **`PropertiesDialog.test.tsx`'s look tests by eye** (P2's row, spec R19). Answer: in P5's exit check, in the same sitting as the by-hand update (slice 11, step 4).

Still open: whether SignPath Foundation has accepted the project.

## Traps

- Headless `#[gpui::test]` windows build no accessibility tree: names, roles and states are e2e tests (`crates/grace-e2e`).
- The e2e driver cannot scroll a list or focus one without clicking a row: the version table's keyboard and the focus back to a row's button are headless view tests.
- On Linux AT-SPI drops a button's disabled state and a row's level and expanded state: an e2e test of Install off while busy checks what the button did. A read of the tree can go unanswered: since #427 it is cut at 10 s and read again (#411).
- `line_clamp` and text with a newline panic GPUI's single-line shaping: `tar.exe`'s error, a WinHTTP message and the script's `error` are one line each where they are cut.
- No test reaches GitHub or a real install: the empty feed in the e2e launcher and `checkAtStartup: false` in `bench/gpui.mjs` land with the startup check (slice 7), and the script's tests run on temp folders only. `Get-Grace` matches every process under the install folder: a test's install folder is its own temp folder, never under `target\`.
- Windows PowerShell 5.1 reads a script without a byte order mark in the ANSI code page: the embedded script stays the ASCII file it is. The script writes `grace-switch.log` in `TMP`: each script test sets its own, as Electron Grace's do.
- `CREATE_BREAKAWAY_FROM_JOB` fails when Grace's own parent job forbids it (some terminals, CI): start without it then; the script's own copy still outlives Grace.
- `started` is written only when `plan.to` equals the running version, `GRACE_VERSION` from `package.json`: a test build with another version is switched back after 2 minutes.
- A backup copies GPUI Grace's `instance.lock` and `instance.port`, which the script's skip list (Chromium's names) does not know and cannot learn; slice 3's test proves a restored pair does not stop a start.
- `.gitattributes` turns text to LF: a fixture compared byte for byte is `-text`.
- `release.yml` cannot run its tag path before P6: never push a tag; a PR that changes a workflow's steps runs it by hand once before merging.
- E2e and the bench run on CI, and anything on the owner's machine needs his go per run ([owner-machine](../process/owner-machine.md)); the exit check's update downloads about 220 MB and replaces folders.
- A Small PR may not add a dependency: slice 2's `windows` feature is in a Feature slice.
- A feature order or timing a test assumes is a flake waiting (P4 found three): the startup check may finish before or after the reopen, and the modal after the first frame; wait for the state, never for an order.
- Commit headers at most 72 characters, checked before the first push: agents cannot force-push. A PR body has `Tier:`, `Spec:` and `Plan:` from its first push.
- Never write "closes", "fixes" or "resolves" next to an issue number in a PR body or commit unless it is meant: the sentence "The owner closes #283." closed #283 on merge. Commits say `Part of #284`.
- A slice's session never merges its PR, by any means, and starts no other session.

## Exit check (from #284)

The parity rows of phase P5 ticked; on a test build, an update Electron → GPUI → Electron and a rollback work by hand on the reference machine.

## Cost

- **Idle.** Nothing. The startup check is one request after the window shows and the last project is reopened, only when Check for updates is on; then nothing until the person checks again. No timer, no poll, no thread left (ADR 0030; Redesigns, `updates` (waits)). The idle measures are taken against #433's open baseline.
- **Start.** Before the window, three small file reads (`switching`, `plan.json`, then `update-result.json` after the reopen); the check never delays the first frame. The bench starts with `checkAtStartup: false`, so its start measures no network.
- **During an install.** The zip streamed to disk and hashed in chunks, the window told at most every 100 ms; `tar.exe` and PowerShell as processes; 4 times the zip's size on the drive (ADR 0019).
- **Size.** No new crate: one `windows` feature, the 13 KB script and a version resource, stated in each PR; and an empty `resources\app.asar` in the zip ([ADR 0034](../decisions/0034-ship-an-empty-app-asar-in-the-gpui-zip.md)).
