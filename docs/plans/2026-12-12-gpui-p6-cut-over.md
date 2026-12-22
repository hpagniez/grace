---
status: approved
issue: 285
summary: "GPUI phase 6 in eleven slices: the bench measures and judges GPUI Grace, the cut-over's gates, the Electron app removed on develop, release 1.0.0-rc.10"
---

# Plan: GPUI migration, phase P6 the cut-over

Date 2026-12-12. Issue [#285](https://github.com/hpagniez/grace/issues/285), under [#278](https://github.com/hpagniez/grace/issues/278). Spec: the [migration guide](../specs/2026-11-08-gpui-migration.md) (R5.4, R7, R10, feature map P6), [light and fast](../specs/2026-10-31-light-and-fast.md), [en-US locale](../specs/2026-11-02-en-us-locale.md), [ADR 0031](../decisions/0031-move-grace-to-rust-and-gpui.md), [release steps](../process/release.md). Checklist: [parity](../specs/2026-11-08-gpui-migration-parity.md). Model: the [P5 plan](2026-12-04-gpui-p5-updates-release.md).

P6 is the last phase. It teaches the bench to measure and judge GPUI Grace (#334), proves the guide's cut-over conditions, removes the Electron app, and ships `1.0.0-rc.10`, whose zip holds GPUI `Grace.exe`. GPUI Grace itself changes only where a row or a gate asks for it: the bench's probes, and whatever a gate finds broken.

## Rows to tick

Counted from the parity file on `develop` at `49d61aa`: 9 rows are `☐`, 881 are `☑` and 16 are `n/a`.

| Row | What it needs | Slice |
|---|---|---|
| LF-01 The bench measures the packaged app | The tree, run and smooth measures on a GPUI build (#334) | 1, 3 |
| LF-06 A bench that cannot measure fails | A test of it for GPUI Grace | 3 |
| LF-07 Smoothness is measured idle and during a run | The frame probe and the driven actions (guide R7.2) | 3 |
| LF-09 Numbers on a PR | `perf` builds and measures GPUI Grace | 4 |
| EN-01 to EN-04 | A proof each, or `n/a` with its reason: GPUI Grace has no locale files | 5 |
| `PropertiesDialog.test.tsx` | The two secrets warnings seen: a picture of each for the owner | 5 |

## What is already there

- `bench/gpui.mjs` starts GPUI Grace on the home screen (a project only with `--watch`), where `bench/app.mjs` starts Electron Grace with the 2,000-test project open: today the two apps' start and idle measures are not of the same thing. It starts GPUI Grace with `GRACE_PROBE` and reads `PROBE <name> <unix ms>` lines from its stderr (`crates/grace/src/probe.rs`: `init`, `on`, `mark`). `bench/bench.mjs` takes size, start paint, idle and the minimised wake-ups of a GPUI build, then stops: "size, start, idle and wake-ups only". `isGpui` tells the builds apart by `resources\app.asar`, missing or empty.
- The bench measures Electron Grace through `bench/app.mjs` and `bench/probes.mjs`, on `@playwright/test` (`connectOverCDP`). The release benchmark's build A is Electron `1.0.0-rc.9`, so this path is still needed for the cut-over's release.
- `bench/judge.mjs`: in release mode a measure with a limit that build B did not give is "not measured", which is a miss. `bench/limits.json` holds 8 `page.*` limits, which GPUI Grace can never give. `raisedLimits` reads a limit that is removed as raised, so `scripts/check-pr.mjs` fails the PR that removes one without a new file under `docs/decisions/`.
- `bench/measures.mjs`: `idle.wakeups.minimised` is `reported`, with an aim of 5 and no limit, "until the cut-over". ADR 0031 gives it the limit 5. A `reported` measure can still read "worse" when build A has a value (`judge.test.ts`).
- The smooth measures of Electron Grace come from `requestAnimationFrame` (`bench/probes.mjs`, `framesDuring`): `fps` is the frames counted over the time, `frame` the longest gap between two. The limits say `smooth.run.fps` at least 112 and `smooth.run.frame` at most 33 ms. GPUI Grace draws only when something changed, so a gap between its frames is no stutter, and a count of them is no rate.
- `crates/grace/src/window.rs` `cached_as`: once a UI Automation client has asked for the tree (`window.is_a11y_active()`), views are no longer cached. A Grace driven through UI Automation is not the Grace a person runs.
- `bench.mjs` takes build B from `out/Grace-win32-x64/Grace.exe`, Electron Grace's folder, unless `--b` names it; `--b-zip` only gives `size.zip`.
- `crates/grace-e2e`: `UiaDriver`, which finds a control by role and name, presses it through its pattern, clicks it and sends keys; it has no wheel. `docs/checks/2026-11-10-gpui-p2-exit/vl.mjs` took the run and tree measures from outside with a C# helper; it is a record, not tooling.
- `perf.yml` builds the PR's base and head with `npm run package` and runs `bench/bench.mjs --a` on them, only for the `electron` area of `cargo xtask scope`. `cargo xtask package-gpui --no-zip` exists on `develop` since P5's slice 10, and not on `main`, which is `1.0.0-rc.9` and has no `crates/`. It copies three licence files out of `node_modules` (lucide and the two fontsource fonts) and fails without them. The job stops at 60 minutes; a cold release build of GPUI Grace is most of an hour (`release.yml`).
- `release.yml` has the input `app` (`electron` by default, `gpui` by hand only); a tag builds Electron Grace. Its gpui path runs `test/rc9-updates-to-gpui.test.ts`: `1.0.0-rc.9`'s own unpack and hand-over on the GPUI zip.
- No tag or branch of `1.0.0-rc.10` exists on the remote: the release of that number was a no-go ([#259](https://github.com/hpagniez/grace/issues/259)) and its branch is gone. `package.json` says `1.0.0-rc.9`.
- The P5 exit record ([2026-12-07](../checks/2026-12-07-gpui-p5-exit.md)): a `1.0.0-rc.9` built from its tag updated to a GPUI test build and GPUI Grace rolled back to the released `1.0.0-rc.9`, by hand on the reference machine.

## What the owner changed in the guide

Answered on 2026-12-12, each on the planning session's recommendation: the first four before the plan was written, the fifth with its approval ([question 1](#questions-answered-by-the-owner)). The owner's reason for the first: nobody uses the app yet, so backward compatibility is not worth a check by hand. This plan's PR writes them into the guide's R10.

1. **R10.4, the update and rollback by hand, is not repeated.** It is met by the P5 exit record. The updater stays as P5 built it: no contract part changes and no code is removed. What stays unproven until `1.0.0-rc.10` is published: a released `1.0.0-rc.9` finding and installing a real GPUI release. The releases are immutable, so a failure there is repaired by `1.0.0-rc.11`, never by changing rc.10.
2. **The Electron app is removed on `develop`, in slices,** not on the release branch: a PR into a release branch gets no CI. It happens only after the gates hold and the owner says go. The release branch carries the version bump, the check record and fixes, as [release.md](../process/release.md) says. An Electron hotfix, if one were ever wanted, is cut from `main`.
3. **The bench stays JavaScript.** P6 removes the Electron app, Solid, Vite, Tailwind, Electron Forge and the Playwright suite. Node, `package.json` (the version's home), oxlint, TypeScript's check, Vitest for the bench's and the scripts' tests, and the scripts stay. Porting the bench to Rust is a follow-up issue.
4. **R10.2, the three e2e runs, are on CI only:** three runs in a row of `test.yml` by hand on GitHub's Windows runner. The reference machine is used for the release benchmark and the Narrator check only.
5. **R10.3, the release benchmark, conditions the release, not the removal.** It is run and judged once, on the release branch, as [release.md](../process/release.md) says. What is known before the removal is slice 4's rehearsal on CI. The new bench's first judged run on the reference machine therefore comes after the Electron app is gone, and a miss holds the release.

## Gates

The guide's R10, as changed above. Slice 6 records them in one check record; the removal starts only once they hold and the owner has written `Decision: go` in it. The benchmark is the one gate judged after the removal, and it can only hold the release: a miss is repaired in GPUI Grace, since Electron Grace is not coming back whatever it reads (ADR 0031).

| Gate | How it is met |
|---|---|
| R10.1 Every parity row ported or an accepted `n/a` | No `☐` row after slice 5; the record lists every `n/a` row with its reason, and the owner accepts the list |
| R10.2 The whole e2e suite green three times running on Windows | Three `test.yml` runs by hand on one commit of `develop`, each started once the one before has ended (a second run on the same ref cancels the first), each green on its first attempt in GPUI Grace's Windows e2e step, with its commit recorded. A failed attempt, or a merge into `develop` between two runs, starts the count again; a failure gets an issue |
| R10.3 The release benchmark against `1.0.0-rc.9` | Before the removal: slice 4's rehearsal on a GitHub VM, reported and not judged, and the causes of its misses (slice 5b). Judged once, on the release branch (slice 10, answer 5): build A the released rc.9, build B the GPUI zip, on the reference machine, on the owner's go: pass, or a miss with an analysis and the owner's `Decision: go` |
| R10.4 Update and rollback by hand | Met by the P5 exit record (answer 1) |
| R10.5 Narrator reads the main flows | By hand on the reference machine, on the owner's go: open, run, read a failure, the HTTP list, settings |

## Slices

One PR each, in this order, each `Part of #285`, each from the merged `develop`. Slices 1 to 5 change nothing a person using Electron Grace sees, and `develop` can still ship it after each. Slice 5b, added by the owner on 2026-12-22 once slice 4's rehearsal read a miss, comes before slice 6. Slices 7 to 9 start only after slice 6's go. A slice ends when its rows are ticked with their proofs and the checks of its area pass: for Rust, those of [GPUI Grace's rules](../../.claude/rules/gpui.md), with the Windows run by hand (`gh workflow run test.yml --ref <branch>`); for the bench and the scripts, `npm run lint`, `npm run typecheck` and `npm test`.

| Slice | What it does | Rows or checks that end it | Model |
|---|---|---|---|
| 1 | The bench takes GPUI Grace's tree and run measures, with the project open as for Electron Grace | The measures in a `gpui-idle` run's table; no row | `opus` |
| 2 | How the bench judges a GPUI build: `page.*` and `smooth.run.fps` retired, the wake-ups limit, what a frame measure means | A decision record; `judge.test.ts` | `sonnet` |
| 3 | The bench takes the smooth measures, and fails when it cannot measure | LF-01, LF-06, LF-07 | `opus` |
| 4 | `perf` builds and measures GPUI Grace; a release benchmark rehearsed on CI | LF-09; the rehearsal's table | `opus` |
| 5 | The en-US rows, the two secrets warnings | EN-01 to EN-04, `PropertiesDialog.test.tsx` | `sonnet` |
| 5b | The causes of the rehearsal's misses: why GPUI Grace read worse than Electron Grace, row by row | A check record with a cause per row, each shown by a measured difference; an issue per cause that is Grace's | `opus` |
| 6 | The gates | The check record with the owner's `Decision: go` | `sonnet` |
| 7 | A tag builds GPUI Grace: `release.yml` and the release steps | `release.yml`'s run by hand | `opus` |
| 8 | The Electron app removed | Every check green with `src/` and `e2e/` gone | `opus` |
| 9 | The rules and the public docs, for one app | `cargo xtask check-rules`; the README's pictures | `sonnet` |
| 10 | Release `1.0.0-rc.10` | The release's check record; the tag, by the owner | `sonnet` |

Six slices are marked hard. Slices 1 and 3 add probes to the app's hot paths, the frame loop among them, that must cost one check when off, and drive a real window from Node through a helper without changing what they measure; a wrong measure there decides the release. Slice 4 changes a workflow every PR waits for, which can only be tried by its own runs. Slice 5b looks for causes no one knows yet, with measures only a CI VM can take, about an hour a run. Slice 7 changes what a tag publishes, and a tag cannot be tried. Slice 8 deletes most of the repository's JavaScript, and what it breaks shows only in the checks of other areas.

### How the bench drives GPUI Grace

For slices 1 and 3. A measured Grace must never have a UI Automation client: it would draw without its view cache.

- A helper binary, `grace-drive`, in `crates/grace-e2e`; no new crate; Windows only, as the bench measures only there. The bench builds it with `cargo build --release -p grace-e2e --bin grace-drive` and fails when it is missing.
- `grace-drive locate` reads, through `UiaDriver`, where the named controls are (Run all, a test's row, a folder's row, the HTTP tab, the tree) and prints their rectangles. It runs once per build, on a start of its own that is not measured: same window size and place, same project, so the rectangles hold for the measured starts.
- `grace-drive click`, `key` and `wheel` send real input (`SendInput`) at a point or to the window, and print the time they sent it, in the probe's clock (Unix ms). An action's start is that printed time, never the time Node started the helper. Run all may use its key, F5, where a key does the same as the button.
- A probe `a11y_active`, marked when the window first reports an accessibility client. The bench fails a measured round that prints it, and says so: another program on the machine asked for the tree.

### Slice 1: the tree and run measures

1. The same start for both apps: `bench/gpui.mjs` seeds `lastProject`, so GPUI Grace starts and idles with the 2,000-test project open, as `bench/app.mjs` does for Electron Grace. `gpui-idle` then measures idle with a project open, and again with watch mode on; the home-screen step goes, in `.claude/rules/ci.md`'s `test` row too.
2. `grace-drive` with `locate`, `click` and `key`, and the `a11y_active` probe ([above](#how-the-bench-drives-gpui-grace)).
3. Probes, each one `probe::mark` behind `probe::on()`: `tree_shown` when the tests tree first draws its rows, `run_finished` when the summary shows "Finished". A test for each that nothing is printed without `GRACE_PROBE`.
4. `bench/gpui.mjs` and `bench/bench.mjs`: `start.tree.fresh` and `start.tree.reused` from `tree_shown`; Run all; `run.memory.*` and `run.cpu.*` from the bench's own sampler, as for Electron Grace; `run.finishedLag` from `run_finished` against Karate's last event; the same on the 10,000-test project in release mode. `bench/gpui.test.ts` for what can be tested without a window (the probes' parsing, the order of a round, a round failed by `a11y_active`).
5. `npm run bench:gpui` on CI (`gpui-idle`) shows the new measures; the PR quotes its table.

LF-01 stays open until slice 3. Says `Part of #334`.

### Slice 2: how the bench judges a GPUI build

1. A decision record, `docs/decisions/0035-<title>.md`, as the owner answered (question 7):
   - The `page.*` measures and their 8 limits go at the cut-over, as ADR 0031 said.
   - `idle.wakeups.minimised` is judged against 5 a second, as ADR 0031 said.
   - On a GPUI build, `smooth.<action>.<state>.paint` is the time from the input to the first frame drawn after it, and `smooth.<action>.<state>.frame` and `smooth.run.frame` are the longest time the window's thread took to answer a message during the action or the run (a `WM_NULL` sent in a loop from outside, as the [P2 exit check](../checks/2026-11-10-gpui-p2-exit.md) measured VL-26 to VL-29). That is what a long gap between two frames meant in Electron Grace: the window not answering.
   - `smooth.run.fps` and its two limits go: GPUI Grace draws when something changed, not at the screen's rate.
   `check-pr.mjs` asks for the record, since a removed limit reads as raised.
2. `bench/limits.json` loses the `page.*` and `smooth.run.fps` entries and gains `idle.wakeups.minimised`. `bench/measures.mjs`: the `page.*` and `smooth.run.fps` ids are taken and shown for an Electron build only; `idle.wakeups.minimised` is no longer `reported`; `idle.wakeups.gpu` stays reported.
3. `bench/judge.mjs`: a `reported` measure never makes a miss, whatever build A gave. When build A is Electron Grace and build B GPUI Grace, a `.frame` row is judged on its limit alone, never as better or worse than A: the two numbers are not the same measure.
4. `bench/judge.test.ts`: a release-mode report with build A Electron and build B GPUI is a pass when B is within every limit; a `page.*` or `smooth.run.fps` value on A alone is no miss; a wake-ups median over 5 is a miss; `idle.wakeups.gpu` worse than A is no miss; a `.frame` value worse than Electron A's and within its limit is no miss.

The other limits stay Electron Grace's numbers of `e3cfe3b7`: GPUI Grace must be within them, and lowering them to its own numbers is a follow-up after the release. Until slice 4, `perf` still measures Electron Grace, whose `page.*` and `smooth.run.fps` are then shown and not judged.

### Slice 3: the smooth measures

1. The frame probe: with `GRACE_PROBE` on, Grace marks each frame it draws; off, the cost is the one check. Where it hooks into GPUI's frame loop is the builder's (guide, Left to the builder); it must not make Grace draw a frame it would not have drawn, and `idle.wakeups.minimised` must read the same with it on.
2. `grace-drive wheel`, and `grace-drive ping`: the `WM_NULL` loop of slice 2's record, which prints the longest answer between its start and a stop file.
3. The actions, idle and during a run: select a test, expand a folder, open the HTTP tab, scroll the tree. From them the `.paint` and `.frame` measures and `smooth.run.frame`, as slice 2's record defines them and `bench/measures.mjs` names them.
4. A bench that cannot measure GPUI Grace fails and says what failed: a window that never draws, a tree that never shows, a control `locate` does not find, a click that changes nothing, a run that never finishes. Each has a test in `bench/gpui.test.ts` with a stand-in process (LF-06).
5. `gpui-idle` still passes: the probe adds no wake-up.

Ticks LF-01, LF-06, LF-07. Says `Part of #334`; the owner closes #334 once it is merged.

### Slice 4: `perf` on GPUI Grace

1. `perf.yml` builds base and head with `cargo xtask package-gpui --no-zip` (after `npm ci` in each, for the licence files), each with its own `target` under one cache, and runs the bench in PR mode on the two, build B named with `--b`. A base that cannot build GPUI Grace (no `crates/xtask/src/package_gpui.rs`: `main`, until rc.10 is merged) is not built: the head is measured alone. The PR's comment keeps its form.
2. It runs for the `gpui` area of `cargo xtask scope` and for a change under `bench/`, no longer for `electron`: `crates/xtask/src/scope.rs` and its tests.
3. The job's time limit, from the measured times: two cold builds and the bench do not fit in today's 60 minutes. `scripts/bump-cargo.mjs` gives up on a run after 110 minutes: raise it with the job's limit.
4. A rehearsal of the release benchmark, by hand on a GitHub Windows VM: `perf.yml`'s `workflow_dispatch` gains an input that downloads the released `1.0.0-rc.9` zip and runs `bench.mjs --release --a <rc.9 exe> --a-zip <rc.9 zip> --b out/gpui/Grace-win32-x64/Grace.exe --b-zip <GPUI zip>`. Its numbers are not judged (a VM is not the reference machine); it proves the command, the Electron path and the table before the owner's machine is asked for. The PR quotes the table and how long the run took.
5. `.claude/rules/ci.md`'s `perf` row and the sentence on the comment; the parity row LF-09.
6. The workflow's own run on this PR is its test; `cargo-updates` runs `perf` by hand on its bump PRs, so one of those is read after the merge.

The PR states what `perf` takes with a warm cache and without.

### Slice 5: the en-US rows and the two warnings

1. EN-01 (the package holds one locale): a `package_gpui` test that the zip holds no `locales` folder and no `.pak` file. EN-02 (the contract does not change): the proofs P5's contract table names. EN-03 (Grace starts on a machine with another language): GPUI Grace reads no system locale for its text; a test that starts the app with another UI language set, where the system offers a way a test can use, else `n/a` with that reason. EN-04 (a file dialog keeps the machine's language): the dialog is Windows' own; `n/a` or by hand at the Narrator sitting, whichever the builder can prove.
2. The Properties dialog's two warnings (secrets unavailable, secrets unreadable): a `screens` test for each, through a seam that makes the secret store fail, their names added to `screens.yml`'s steps, and the `screens` label on the PR. `screens.yml` builds the base with the PR's `screens.rs`: the seam is an environment value the base ignores, so the base compiles and only its two "before" pictures are missing. The owner judges the pictures; the row is ticked on his word.

### Slice 5b: the causes of the rehearsal's misses

Slice 4's rehearsal ([run 51074909206](https://github.com/hpagniez/grace/actions/runs/51074909206): `1.0.0-rc.9` and GPUI Grace on one GitHub VM) read `Result: miss`. A VM is not judged, but the judged run comes after the removal (slice 10), when a miss can only be repaired in GPUI Grace. This slice finds why before the gates. It fixes nothing.

1. The rows. Worse than Electron Grace beyond the noise: `run.cpu.app` (2,000 tests: 5,063 to 5,547 ms against 2,469 to 3,047 ms; 10,000 tests: 14,688 to 15,688 ms against 20,094 to 21,938 ms), `smooth.select.idle.paint`, `smooth.select.run.paint`, `run.memory.java@10k`, `smooth.select.idle.paint@10k`. Above their limit where Electron Grace was within it: `smooth.http.run.paint`, `smooth.http.run.frame`, `smooth.scroll.run.frame`, `smooth.run.frame`, and three of the first five.
2. How. Every comparison is two readings on one VM in one run (`cargo xtask bench-release`, slice 4), five rounds each. A cause is shown by a measured difference when one thing changes, never by elimination. What the slice needs to measure (an option of the bench or of `bench-release`, a probe that costs one check when off) is built test first, in its PR.
3. What a cause must pass. For `run.cpu.app`, it explains both 1.9 times at 2,000 tests and 0.7 times at 10,000; the first split is the same run with no action and no ping, with the ping only, and with the actions only, which says whether the cost is the bench's or Grace's (slice 3 saw about 2 s more once the actions joined the run). For a `.paint` row, the difference of definition is ruled out first: slice 3's `.paint` ends at the first frame after Grace marks the effect, where [ADR 0035](../decisions/0035-judge-a-gpui-build-on-what-it-can-measure.md) says the first frame drawn after the input, and how Electron Grace's is taken is read from `bench/` and set beside it. A `.frame` row is read against its limit alone (ADR 0035). For `run.memory.java@10k`, the Java command line and what each app sends Karate are compared first.
4. What ends it. A check record, `docs/checks/<date>-gpui-p6-rehearsal-misses.md`: for each row, the cause with its runs and figures, or "not found" with what was ruled out. A cause that is Grace's gets an issue with its measured size; a cause that is the bench's (a measure that does not read the same thing on the two apps) is named as such, with the correction proposed. Whether a cause blocks the go is the owner's, at slice 6.

### Slice 6: the gates

A check record, `docs/checks/<date>-gpui-p6-gates.md`, docs only.

1. R10.1: the audit of the parity file (no `☐`), and the table of every `n/a` row with its reason, for the owner to accept.
2. R10.2: the three Windows runs, with their run numbers and counts.
3. R10.3: slice 4's rehearsal, its table and what it cannot say, and slice 5b's record of the causes with their issues; the judged run is slice 10's.
4. R10.5: the session packages a test build and gives the owner the list of flows; the owner listens and says what Narrator read. About 15 minutes, on his go.
5. The issues that block the go (question 2): #458 and #293 closed, #433 closed or decided by the owner on its numbers.
6. The record ends with the owner's line: `Decision: go` or `Decision: no-go` for the cut-over.

The session follows [owner-machine](../process/owner-machine.md): a worktree under the temp folder, a fresh data folder, everything removed after.

### Slice 7: a tag builds GPUI Grace

1. `release.yml`: the `app` input goes, with the two time limits it chose between; a tag and a run by hand both build the GPUI zip with `cargo xtask package-gpui` and run `test/rc9-updates-to-gpui.test.ts` on it. The tag check against `package.json`, the `sign` job and the publish step do not change.
2. `package.json` does not change here: Electron Grace's e2e job still packages it until slice 8.
3. [release.md](../process/release.md): the release benchmark's command with `--b out/gpui/Grace-win32-x64/Grace.exe` and the GPUI zip; `npm run make` replaced; the README's pictures no longer from `npm run screens:readme` (slice 9 says how).
4. The commit is `build(release)!:` with the footer `BREAKING CHANGE: stored secret values must be entered again` (guide R5.4; question 4).
5. `release.yml` by hand on the branch: the zip's name, its layout, the rc.9 test; nothing published.

### Slice 8: the Electron app removed

The first step is a scratch deletion: delete, then run everything, and repair what fails. The table is what is known to break; it is not the whole list.

| Goes | What it breaks | Repair, in the same PR |
|---|---|---|
| `src/` | `grace-core`'s `updates/switch.rs` embeds `src/main/updates/switch.ps1`, and `updates/switch/tests.rs` compares what Grace writes with that file | Move the file to `crates/grace-core/src/updates/switch.ps1`, byte for byte: its `git hash-object` equals the blob at `8b8dac8`, and `.gitattributes` keeps its line ends. The test, which would now compare the file with itself, pins that blob's hash instead |
| `src/shared/updates.ts`, `forge.config.mts` | `package_gpui.rs`'s tests read both, to hold its file list and licences to Electron Grace's | Those tests go; the lists are `package_gpui.rs`'s own |
| `src/index.css`, `index.html` | `grace-core`'s `model/theme.rs` tests read both | Those tests go |
| `src/index.css` | `grace`'s `theme.rs` tests compare the tokens with it | Those three tests go: `theme.rs` is the tokens' only home. The contrast and "colours only from the theme" tests stay |
| `src/renderer/` | `assets.rs`'s `has_the_icons_of_electron_grace` | The test goes |
| `e2e/` | `bench/bench.mjs` imports `e2e/big-project.ts` | Move it to `bench/` |
| `test/*.ts` helpers of the Electron tests | Nothing that stays, to be checked | `test/fixtures/` and `test/rc9-updates-to-gpui.test.ts` stay, with what they import |
| `forge.config.mts`, `vite.*.config.mts`, `index.html`, `playwright*.config.ts` | `package.json`'s scripts and `main`, `tsconfig.json`, `.oxlintrc.json`, `vitest.config.mts` | Trim each to the bench, the scripts and the rc.9 test. Of the scripts, `start`, `package`, `make`, `release`, `e2e`, `screens` and `screens:readme` go; `bench` measures GPUI Grace, as `bench:gpui` did, which goes, in `test.yml`'s `gpui-idle` too |
| The dependencies: Electron, Electron Forge, Solid, Vite's plugins, Tailwind, jsdom, the testing library, the fontsource fonts, lucide | `package-lock.json`; `package_gpui.rs` copies three licence files from `node_modules` (lucide, the two fonts) into the zip and fails without them; `dependabot.yml`'s groups name Solid and Electron Forge | `npm install`; the three licence texts committed under `crates/grace/assets/licenses/` and `LICENSES` pointed at them; the groups trimmed |
| `test.yml`'s `e2e` job and the two halves of `unit` (`SECOND_HALF` names `src/main` files) | `merge-when-green` and `ci.md` name them; `vitest.config.mts` imports `vite.renderer.config.mjs` and holds the `original-fs` alias the rc.9 test's fixtures need | One `unit` job for the bench's and scripts' tests; the alias kept. `scope.rs` loses the `electron` area: `bench/`, `test/`, `package-lock.json`, `tsconfig.json` and `vitest.config.mts` go to `scripts`, and `bench/` keeps running `perf` |
| `.claude/rules/electron.md`, `both-apps.md` | `cargo xtask check-rules` fails a glob that matches no file; the bench's rules live in `electron.md`; `rules.rs`'s tests name both files, and need `package.json` to load the rule "A PR that adds a dependency states its size" | Remove both; a new `.claude/rules/bench.md` for `bench/**` and `package.json` with the bench's rules and that line; `karate.md`'s paths; `rules.rs`'s tests; the table in `AGENTS.md` |
| | `scripts/bump-pr.mjs` names `src/shared/env.ts` and a `src/main` test in the PR text it writes | Name the Rust files |

Stays, on purpose: `@playwright/test`, for `bench/app.mjs` and `bench/probes.mjs` (the release benchmark's build A is Electron `1.0.0-rc.9`) and `scripts/make-icon.mjs`; `listener/`; `scripts/`; `vendor`'s scripts; `assets/`; the dated docs, which keep their `src/` paths as history. The PR lists what else it found.

Checks: `cargo test --workspace` on both systems, the Windows run by hand, `cargo xtask check-rules`, lint, typecheck, `npm test`, and `release.yml` by hand once more. The scratch deletion cannot show what only a PR into `main` runs: read `test.yml`'s `base_ref == 'main'` conditions and `merge-when-green.yml`'s rule for a merge back, which looks in that PR's runs for steps named `e2e`; GPUI Grace's Windows e2e step keeps that name, and the PR says what the release PR will run.

### Slice 9: the rules and the public docs

1. `AGENTS.md`: the paragraph on the move, the rules table, Commands, and the sentence on JavaScript scripts, for one app. `.claude/rules/gpui.md` becomes the app's rules; `ci.md`'s workflow table; `docs.md`'s map; [owner-machine](../process/owner-machine.md). ADR 0001, 0004 and 0005 stay as they are, superseded by ADR 0031.
2. `README.md` (build from source, badges, status, features as GPUI Grace has them) and `CONTRIBUTING.md`.
3. The README's six pictures in `docs/images/`, retaken from GPUI Grace (question 5).
4. The guide's and the parity list's frontmatter stay `approved`: their issue is #278.

### Slice 10: release `1.0.0-rc.10`

[release.md](../process/release.md), on `release/v1.0.0-rc.10` cut from `develop`.

1. The version bump in `package.json`, the version's only home: `crates/grace/build.rs` reads it.
2. The check record `docs/checks/<date>-release-1.0.0-rc.10-packaged.md` with `## Public docs` and `## Performance`: the release benchmark on the reference machine, on the owner's go, after asking for the download of the rc.9 zip (name, source, size), with the time slice 4's rehearsal took. The JSON is kept beside the record. On a miss: an `### Analysis`, then the owner's `Decision:`; an agent never writes that line.
3. The PR into `main`, merged by hand by the owner; the tag, pushed by the owner; then the merge back into `develop`. An agent pushes no tag and publishes nothing.
4. After the release is published, and only on the owner's word: a released `1.0.0-rc.9` updates to it, once, on the reference machine, added to the record.
5. After the release, a docs PR into `develop` that says it closes #285 sets this plan to `built` (a release branch is exempt from that check, and GitHub ignores a closing keyword in a PR into `main`). The guide and the parity list become `built` only in a PR that closes #278, on the owner's word. #261's run-memory part is answered by the benchmark; #278's State.

## Questions, answered by the owner

Each was answered by the owner on 2026-12-12, who took the planning session's recommendation ("Approve all"). The facts, the options and the reasons below are the plan's.

1. **The release benchmark, once or twice.** It takes the reference machine, quiet, for about an hour by the bench's own comment; slice 4's rehearsal gives the real time. The options were (a) once, on the release branch, the removal not waiting for it; (b) twice, at the gates before anything is removed and again on the release branch, since a run at the gates cannot stand for the release's (slice 8 changes both crates, and the weekly Cargo bump moves `Cargo.lock`). Answer: (a), which is the fifth change to the guide [above](#what-the-owner-changed-in-the-guide).
2. **Which open issues block the go.** Answer: [#458](https://github.com/hpagniez/grace/issues/458) (Copy as cURL changes the body) and [#293](https://github.com/hpagniez/grace/issues/293) (a secret not masked inside a `json` value) are fixed first. [#433](https://github.com/hpagniez/grace/issues/433) (CPU while minimised with a project open) will show in the benchmark, now that GPUI Grace idles with a project open there (slice 1) and wake-ups are judged (slice 2): it is fixed, or the owner decides on the numbers. The looks, [#457](https://github.com/hpagniez/grace/issues/457), [#459](https://github.com/hpagniez/grace/issues/459), [#460](https://github.com/hpagniez/grace/issues/460), and the verdicts not given in [#407](https://github.com/hpagniez/grace/issues/407), do not block. Each fix is its own Small PR beside the slices, started on the owner's word.
3. **SignPath.** While `SIGNPATH_ORGANIZATION_ID` is unset, a tag publishes an unsigned `Grace.exe`, as rc.9 was. Answer: the release does not wait for it.
4. **The commit with the `BREAKING CHANGE:` footer.** Answer: slice 7's, which makes a tag build GPUI Grace; not slice 8's, which removes the Electron app.
5. **The README's pictures.** Answer: from a Windows run on CI, if the `screens` tests can run there, taken by slice 9; else one run on the reference machine on the owner's go. Not from the Linux `screens` run, whose headings are not semibold.
6. **The version.** Answer: `1.0.0-rc.10`, the number of the no-go release, which was never tagged.
7. **What a frame measure means on GPUI Grace** (slice 2's decision record). The options were (a) `.frame` is the longest time the window took to answer, measured from outside, and `smooth.run.fps` goes with its limits; (b) the names' first meaning, the gap between two frames and the frames a second, with Grace drawing every screen refresh while the bench measures, which measures a Grace that draws more than the one a person runs. Answer: (a). GPUI Grace draws only on a change, so gaps between frames and a frame rate say nothing of stutter. Against rc.9 those rows are judged on their limits only: "better or worse than the last release" has no meaning between a gap and an answer time.

Still open: whether SignPath Foundation has accepted the project.

## Redesigns

Changes from Electron Grace's design or stock GPUI (guide R3.6). Each PR adds its own row.

| Module | Change | Why | Parity kept by |
|---|---|---|---|
| `patches` | A third patch to `gpui-pre-windows`, `gpui-pre-windows-clipboard-line-ends.patch`: the Windows clipboard write puts the text as given, where stock 0.3.14 turned every LF into CRLF | Copy as cURL must copy the body byte for byte ([#458](https://github.com/hpagniez/grace/issues/458)); every copy goes through that one write, Grace's seam and GPUI Kit's selection and inputs alike | The patched crate's `test_clipboard`, which reads the raw `CF_UNICODETEXT` back (`test.yml`, `rust`, Windows) |
| `grace::init` | The layout is set left to right, where stock `gpui_base::init` takes its direction from the system's preferred language | Grace's words are English, and Electron Grace's page never mirrored; an Arabic or Hebrew Windows would have mirrored GPUI Grace (EN-03) | `grace::tests::the_layout_reads_left_to_right_whatever_the_machines_language` |

## Follow-ups, not P6

Each gets an issue when its slice lands, none blocks the release.

- Remove the bench's Electron path, `page.*` and `@playwright/test` once the previous release is a GPUI one.
- Port the bench and `scripts/check-pr.mjs` to Rust (`AGENTS.md`, Scripts).
- Lower `bench/limits.json` to GPUI Grace's own numbers, an ordinary commit.
- Whether the updater still needs the empty `resources\app.asar` once no Electron release can update (ADR 0034).

## Traps

- `AGENTS.md` is 8,996 bytes of the 9,000 `cargo xtask check-rules` allows: slices 8 and 9 cut before they add.
- A measured Grace with a UI Automation client draws without its view cache: `grace-drive locate` runs on a start of its own, and a round that prints `a11y_active` fails.
- Build B is named with `--b` in every bench command: the default is Electron Grace's folder until slice 8.
- The bench's Electron path must still work on the release branch: slice 8 keeps `bench/app.mjs`, `bench/probes.mjs` and `@playwright/test`. Removing them before the release leaves no way to make the record `check-pr.mjs` asks for.
- A limit removed from `bench/limits.json` reads as raised: slice 2's PR adds its decision record or `checks` fails.
- A probe that draws a frame, or a helper left running, changes the idle measures it sits beside: `gpui-idle` is run on slices 1 and 3.
- `perf` uses the workflow of the PR's head and builds the base with it: the base must already build with the new steps, which `develop` does since P5's slice 10.
- The weekly `cargo-updates` PR and Dependabot's PRs run `checks`, `test` and `perf` on whatever `develop` holds: after slices 4, 7 and 8, read the next bot PR's runs.
- `cargo xtask check-rules` fails a rules file whose glob matches no tracked file: slice 8 changes the rules files' paths in the PR that deletes what they matched.
- `switch.ps1` is compared byte for byte and read by Windows PowerShell 5.1 as ASCII: a move that changes a line end breaks every update.
- A PR that closes an issue must name a `built` spec and plan: slices say `Part of`, and #334 is closed by the owner.
- Never write "closes", "fixes" or "resolves" next to an issue number unless it is meant.
- E2e and the bench run on CI; each run on the owner's machine needs his go, and each download his yes with its name, source and size.
- Commit headers at most 72 characters, types from `AGENTS.md` only, checked before the first push: agents cannot force-push.
- A slice's session never merges its PR, by any means, never marks a release's `Decision:`, pushes no tag, and starts no other session.

## Exit check (from #285)

The gates recorded with the owner's go; the release benchmark passed, or missed with his `Decision: go`; the Electron sources, dependencies and Playwright suite gone from `develop`; the rules and the README written for one app; `1.0.0-rc.10` published with GPUI `Grace.exe` in its zip.

## Cost

- **The app.** One check of `probe::on()` at each probe when the bench is not measuring; nothing else is added. Removing Electron changes nothing GPUI Grace does. Cost at idle: none.
- **CI.** `perf` builds two Rust trees: most of an hour each cold, stated by slice 4 with a warm cache. `test.yml` loses the Electron unit halves and both e2e shards. Slice 5b runs the rehearsal several times, about an hour of a Windows VM each, and states how many.
- **The repository.** About 14,500 lines of TypeScript, the Playwright suite and most npm dependencies go. `@playwright/test` stays until the follow-up. Three licence texts are added.
- **The owner's machine.** The Narrator check of about 15 minutes at the gates, one release benchmark of about an hour on the release branch, and, if he wants it, one update by hand after the release.
