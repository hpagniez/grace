---
status: draft
issue: 285
summary: "GPUI phase 6 in ten slices: the bench measures and judges GPUI Grace, the cut-over's gates, the Electron app removed on develop, release 1.0.0-rc.10"
---

# Plan: GPUI migration, phase P6 the cut-over

Date 2026-12-12. Issue [#285](https://github.com/hpagniez/grace/issues/285), under [#278](https://github.com/hpagniez/grace/issues/278). Spec: the [migration guide](../specs/2026-11-08-gpui-migration.md) (R5.4, R7, R10, feature map P6), [light and fast](../specs/2026-10-31-light-and-fast.md), [en-US locale](../specs/2026-11-02-en-us-locale.md), [ADR 0031](../decisions/0031-move-grace-to-rust-and-gpui.md), [release steps](../process/release.md). Checklist: [parity](../specs/2026-11-08-gpui-migration-parity.md). Model: the [P5 plan](2026-12-04-gpui-p5-updates-release.md).

P6 is the last phase. It teaches the bench to measure and judge GPUI Grace (#334), proves the guide's cut-over conditions, removes the Electron app, and ships `1.0.0-rc.10`, whose zip holds GPUI `Grace.exe`. GPUI Grace itself changes only where a row or a gate asks for it: the bench's probes, and whatever a gate finds broken.

## Rows to tick

Counted from the parity file on `develop` at `49d61aa`: 9 rows are `☐`, 881 are `☑` and 16 are `n/a`.

| Row | What it needs | Slice |
|---|---|---|
| LF-01 The bench measures the packaged app | The tree, run and smooth measures on a GPUI build (#334) | 1, 2 |
| LF-06 A bench that cannot measure fails | A test of it for GPUI Grace | 2 |
| LF-07 Smoothness is measured idle and during a run | The frame probe and the driven actions (guide R7.2) | 2 |
| LF-09 Numbers on a PR | `perf` builds and measures GPUI Grace | 4 |
| EN-01 to EN-04 | A proof each, or `n/a` with its reason: GPUI Grace has no locale files | 5 |
| `PropertiesDialog.test.tsx` | The two secrets warnings seen: a picture of each for the owner | 5 |

## What is already there

- `bench/gpui.mjs` starts GPUI Grace with `GRACE_PROBE` and reads `PROBE <name> <unix ms>` lines from its stderr (`crates/grace/src/probe.rs`: `init`, `on`, `mark`). `bench/bench.mjs` takes size, start paint, idle and the minimised wake-ups of a GPUI build, then stops: "size, start, idle and wake-ups only". `isGpui` tells the builds apart by `resources\app.asar`, missing or empty.
- The bench measures Electron Grace through `bench/app.mjs` and `bench/probes.mjs`, on `@playwright/test` (`connectOverCDP`). The release benchmark's build A is Electron `1.0.0-rc.9`, so this path is still needed for the cut-over's release.
- `bench/judge.mjs`: in release mode a measure with a limit that build B did not give is "not measured", which is a miss. `bench/limits.json` holds 8 `page.*` limits, which GPUI Grace can never give. `raisedLimits` reads a limit that is removed as raised, so `scripts/check-pr.mjs` fails the PR that removes one without a new file under `docs/decisions/`.
- `bench/measures.mjs`: `idle.wakeups.minimised` is `reported`, with an aim of 5 and no limit, "until the cut-over". ADR 0031 gives it the limit 5.
- `crates/grace-e2e`: `UiaDriver`, which finds a control by role and name and presses it. `docs/checks/2026-11-10-gpui-p2-exit/vl.mjs` took the run and tree measures from outside with a C# helper; it is a record, not tooling.
- `perf.yml` builds the PR's base and head with `npm run package` and runs `bench/bench.mjs --a` on them, only for the `electron` area of `cargo xtask scope`. `cargo xtask package-gpui --no-zip` exists on `develop` since P5's slice 10.
- `release.yml` has the input `app` (`electron` by default, `gpui` by hand only); a tag builds Electron Grace. Its gpui path runs `test/rc9-updates-to-gpui.test.ts`: `1.0.0-rc.9`'s own unpack and hand-over on the GPUI zip.
- No tag or branch of `1.0.0-rc.10` exists on the remote: the release of that number was a no-go ([#259](https://github.com/hpagniez/grace/issues/259)) and its branch is gone. `package.json` says `1.0.0-rc.9`.
- The P5 exit record ([2026-12-07](../checks/2026-12-07-gpui-p5-exit.md)): a `1.0.0-rc.9` built from its tag updated to a GPUI test build and GPUI Grace rolled back to the released `1.0.0-rc.9`, by hand on the reference machine.

## What the owner changed in the guide

Answered on 2026-12-12, each on the planning session's recommendation. The owner's reason for the first: nobody uses the app yet, so backward compatibility is not worth a check by hand. This plan's PR writes them into the guide's R10.

1. **R10.4, the update and rollback by hand, is not repeated.** It is met by the P5 exit record. The updater stays as P5 built it: no contract part changes and no code is removed. What stays unproven until `1.0.0-rc.10` is published: a released `1.0.0-rc.9` finding and installing a real GPUI release. The releases are immutable, so a failure there is repaired by `1.0.0-rc.11`, never by changing rc.10.
2. **The Electron app is removed on `develop`, in slices,** not on the release branch: a PR into a release branch gets no CI. It happens only after the gates hold and the owner says go. The release branch carries the version bump, the check record and fixes, as [release.md](../process/release.md) says. An Electron hotfix, if one were ever wanted, is cut from `main`.
3. **The bench stays JavaScript.** P6 removes the Electron app, Solid, Vite, Tailwind, Electron Forge and the Playwright suite. Node, `package.json` (the version's home), oxlint, TypeScript's check, Vitest for the bench's and the scripts' tests, and the scripts stay. Porting the bench to Rust is a follow-up issue.
4. **R10.2, the three e2e runs, are on CI only:** three runs in a row of `test.yml` by hand on GitHub's Windows runner. The reference machine is used for the release benchmark and the Narrator check only.

## Gates

The guide's R10, as changed above. Slice 6 records them in one check record; the removal starts only once all five hold and the owner has written `Decision: go` in it.

| Gate | How it is met |
|---|---|
| R10.1 Every parity row ported or an accepted `n/a` | No `☐` row after slice 5; the record lists every `n/a` row with its reason, and the owner accepts the list |
| R10.2 The whole e2e suite green three times running on Windows | Three `test.yml` runs by hand on `develop`, one after the other, each green on its first attempt in GPUI Grace's Windows e2e step. A failed attempt starts the count again and gets an issue |
| R10.3 The release benchmark against `1.0.0-rc.9` | `node bench/bench.mjs --release` with build A the released rc.9 and build B the GPUI zip, on the reference machine, on the owner's go: pass, or a miss with an analysis and the owner's `Decision: go` |
| R10.4 Update and rollback by hand | Met by the P5 exit record (answer 1) |
| R10.5 Narrator reads the main flows | By hand on the reference machine, on the owner's go: open, run, read a failure, the HTTP list, settings |

## Slices

One PR each, in this order, each `Part of #285`, each from the merged `develop`. Slices 1 to 5 change nothing a person using Electron Grace sees, and `develop` can still ship it after each. Slices 7 to 9 start only after slice 6's go. A slice ends when its rows are ticked with their proofs and the checks of its area pass: for Rust, those of [GPUI Grace's rules](../../.claude/rules/gpui.md), with the Windows run by hand (`gh workflow run test.yml --ref <branch>`); for the bench and the scripts, `npm run lint`, `npm run typecheck` and `npm test`.

| Slice | What it does | Rows or checks that end it | Model |
|---|---|---|---|
| 1 | The bench takes GPUI Grace's tree and run measures | The measures in a `gpui-idle` run's table; no row | `opus` |
| 2 | The bench takes the smooth measures, and fails when it cannot measure | LF-01, LF-06, LF-07 | `opus` |
| 3 | The bench judges a GPUI build: `page.*` retired, the wake-ups limit | A decision record; `judge.test.ts` | `sonnet` |
| 4 | `perf` builds and measures GPUI Grace; a release benchmark rehearsed on CI | LF-09; the rehearsal's table | `opus` |
| 5 | The en-US rows, the two secrets warnings | EN-01 to EN-04, `PropertiesDialog.test.tsx` | `sonnet` |
| 6 | The gates | The check record with the owner's `Decision: go` | `sonnet` |
| 7 | A tag builds GPUI Grace: `release.yml` and the release steps | `release.yml`'s run by hand | `opus` |
| 8 | The Electron app removed | Every check green with `src/` and `e2e/` gone | `opus` |
| 9 | The rules and the public docs, for one app | `cargo xtask check-rules`; the README's pictures | `sonnet` |
| 10 | Release `1.0.0-rc.10` | The release's check record; the tag, by the owner | `sonnet` |

Five slices are marked hard. Slices 1 and 2 add probes to the app's hot paths, the frame loop among them, that must cost one check when off, and drive a real window from Node through a helper; a wrong measure there decides the release. Slice 4 changes a workflow every PR waits for, which can only be tried by its own runs. Slice 7 changes what a tag publishes, and a tag cannot be tried. Slice 8 deletes most of the repository's JavaScript, and what it breaks shows only in the checks of other areas.

### Slice 1: the tree and run measures

1. A helper that presses and reads GPUI Grace's controls for the bench: a binary `grace-drive` in `crates/grace-e2e` on its `UiaDriver`, taking a process id, a role and a name. No new crate. The bench builds it with `cargo build --release -p grace-e2e --bin grace-drive` and fails when it is missing. Windows only: the bench measures only there.
2. Probes, each one `probe::mark` behind `probe::on()`: `tree_shown` when the tests tree first draws its rows, `run_finished` when the summary shows "Finished". A test for each that nothing is printed without `GRACE_PROBE`.
3. `bench/gpui.mjs` and `bench/bench.mjs`: `start.tree.fresh` and `start.tree.reused` from `tree_shown`; Run all pressed through `grace-drive`; `run.memory.*`, `run.cpu.*` from the bench's own sampler, as for Electron Grace; `run.finishedLag` from `run_finished` against Karate's last event; the same on the 10,000-test project in release mode. `bench/gpui.test.ts` for what can be tested without a window (the probes' parsing, the order of a round).
4. `npm run bench:gpui` on CI (`gpui-idle`) shows the new measures; the PR quotes its table.

LF-01 stays open until slice 2. Says `Part of #334`.

### Slice 2: the smooth measures

1. The frame probe: with `GRACE_PROBE` on, Grace marks each frame it draws; off, the cost is the one check. Where it hooks into GPUI's frame loop is the builder's (guide, Left to the builder); it must not make Grace draw a frame it would not have drawn, and `idle.wakeups.minimised` must read the same with it on.
2. The actions, idle and during a run, through `grace-drive` or synthetic input: select a test, expand a folder, open the HTTP tab, scroll the tree. From them `smooth.<action>.<state>.paint` (the action to the next frame), `smooth.<action>.<state>.frame` (the longest frame), `smooth.run.fps` and `smooth.run.frame`, as `bench/measures.mjs` names them.
3. A bench that cannot measure GPUI Grace fails and says what failed: a window that never draws, a tree that never shows, a press that finds no control, a run that never finishes. Each has a test in `bench/gpui.test.ts` with a stand-in process (LF-06).
4. `gpui-idle` still passes: the probe adds no wake-up.

Ticks LF-01, LF-06, LF-07. Says `Part of #334`; the owner closes #334 once it is merged.

### Slice 3: the bench judges a GPUI build

1. A decision record, `docs/decisions/0035-<title>.md`: at the cut-over the `page.*` measures and their 8 limits go, as ADR 0031 said they would, and `idle.wakeups.minimised` is judged against 5 a second. `check-pr.mjs` asks for the record, since a removed limit reads as raised.
2. `bench/limits.json` loses the `page.*` entries and gains `idle.wakeups.minimised`. `bench/measures.mjs`: the `page.*` ids are taken and shown for an Electron build only, never judged; `idle.wakeups.minimised` is no longer `reported`. `idle.wakeups.gpu` stays reported.
3. `bench/judge.test.ts`: a release-mode report with build A Electron and build B GPUI is a pass when B is within every limit; a `page.*` value on A alone is no miss; a wake-ups median over 5 is a miss.

The limits themselves stay Electron Grace's numbers of `e3cfe3b7`: GPUI Grace must be within them, and lowering them to its own numbers is a follow-up after the release.

### Slice 4: `perf` on GPUI Grace

1. `perf.yml` builds base and head with `cargo xtask package-gpui --no-zip`, each with its own `target` under one cache, and runs the bench in PR mode on the two. It runs for the `gpui` area of `cargo xtask scope`, no longer for `electron`. The PR's comment keeps its form.
2. `crates/xtask/src/scope.rs` and its tests; `.claude/rules/ci.md`'s `perf` row and the sentence on the comment; the parity row LF-09.
3. A rehearsal of the release benchmark, by hand on a GitHub Windows VM: `perf.yml`'s `workflow_dispatch` gains an input that downloads the released `1.0.0-rc.9` zip and runs `bench.mjs --release --a <rc.9 exe> --a-zip <rc.9 zip> --b-zip <GPUI zip>`. Its numbers are not judged (a VM is not the reference machine); it proves the command, the Electron path and the table before the owner's machine is asked for. The PR quotes the table and how long the run took.
4. The workflow's own run on this PR is its test; `cargo-updates` runs `perf` by hand on its bump PRs, so one of those is read after the merge.

A cold Rust build is several minutes, twice: the PR states what `perf` takes with a warm cache and without.

### Slice 5: the en-US rows and the two warnings

1. EN-01 (the package holds one locale): a `package_gpui` test that the zip holds no `locales` folder and no `.pak` file. EN-02 (the contract does not change): the proofs P5's contract table names. EN-03 (Grace starts on a machine with another language): GPUI Grace reads no system locale for its text; a test that starts the app with another UI language set, where the system offers a way a test can use, else `n/a` with that reason. EN-04 (a file dialog keeps the machine's language): the dialog is Windows' own; `n/a` or by hand at the Narrator sitting, whichever the builder can prove.
2. The Properties dialog's two warnings (secrets unavailable, secrets unreadable): a `screens` test for each, through a seam that makes the secret store fail, and the `screens` label on the PR. The owner judges the pictures; the row is ticked on his word.

### Slice 6: the gates

A check record, `docs/checks/<date>-gpui-p6-gates.md`, docs only.

1. R10.1: the audit of the parity file (no `☐`), and the table of every `n/a` row with its reason, for the owner to accept.
2. R10.2: the three Windows runs, with their run numbers and counts.
3. R10.3: the release benchmark on the reference machine, on the owner's go, after asking for the download of the rc.9 zip (name, source, size). The session says how long it takes from slice 4's rehearsal. The JSON is kept beside the record. On a miss: an `### Analysis`, then the owner's `Decision:`; an agent never writes that line.
4. R10.5: the session packages a test build and gives the owner the list of flows; the owner listens and says what Narrator read. About 15 minutes, on his go.
5. The open issues the owner has said block the cut-over (question 2), each closed or accepted.
6. The record ends with the owner's line: `Decision: go` or `Decision: no-go` for the cut-over.

The session follows [owner-machine](../process/owner-machine.md): a worktree under the temp folder, a fresh data folder, everything removed after.

### Slice 7: a tag builds GPUI Grace

1. `release.yml`: the `app` input goes; a tag and a run by hand both build the GPUI zip with `cargo xtask package-gpui` and run `test/rc9-updates-to-gpui.test.ts` on it. The tag check against `package.json`, the `sign` job and the publish step do not change.
2. `package.json` does not change here: Electron Grace's e2e job still packages it until slice 8.
3. [release.md](../process/release.md): the release benchmark's command with the GPUI zip; `npm run make` replaced.
4. The commit is `build(release)!:` with the footer `BREAKING CHANGE: stored secret values must be entered again` (guide R5.4; question 4).
5. `release.yml` by hand on the branch: the zip's name, its layout, the rc.9 test; nothing published.

### Slice 8: the Electron app removed

The first step is a scratch deletion: delete, then run everything, and repair what fails. The table is what is known to break; it is not the whole list.

| Goes | What it breaks | Repair, in the same PR |
|---|---|---|
| `src/` | `grace-core`'s `updates/switch.rs` embeds `src/main/updates/switch.ps1` | Move the file to `crates/grace-core/src/updates/switch.ps1`, byte for byte: its `git hash-object` equals the blob at `8b8dac8`, and `.gitattributes` keeps its line ends |
| `src/index.css` | `grace`'s `theme.rs` tests compare the tokens with it | Those three tests go: `theme.rs` is the tokens' only home. The contrast and "colours only from the theme" tests stay |
| `src/renderer/` | `assets.rs`'s `has_the_icons_of_electron_grace` | The test goes |
| `e2e/` | `bench/bench.mjs` imports `e2e/big-project.ts` | Move it to `bench/` |
| `test/*.ts` helpers of the Electron tests | Nothing that stays, to be checked | `test/fixtures/` and `test/rc9-updates-to-gpui.test.ts` stay, with what they import |
| `forge.config.mts`, `vite.*.config.mts`, `index.html`, `playwright*.config.ts` | `package.json`'s scripts and `main`, `tsconfig.json`, `.oxlintrc.json`, `vitest.config.mts` | Trim each to the bench, the scripts and the rc.9 test. Of the scripts, `start`, `package`, `make`, `release`, `e2e`, `screens` and `screens:readme` go; `bench` measures GPUI Grace, as `bench:gpui` did, which goes, in `test.yml`'s `gpui-idle` too |
| The dependencies: Electron, Electron Forge, Solid, Vite's plugins, Tailwind, jsdom, the testing library, the fontsource fonts, lucide | `package-lock.json`; `cargo xtask audit`'s list | `npm install`; drop an advisory entry that no longer applies |
| `test.yml`'s `e2e` job and the two halves of `unit` | `merge-when-green` and `ci.md` name them | One `unit` job for the bench's and scripts' tests; `scope.rs` loses the `electron` area |
| `.claude/rules/electron.md`, `both-apps.md` | `cargo xtask check-rules` fails a glob that matches no file; the bench's rules live in `electron.md` | Remove both; a new `.claude/rules/bench.md` for `bench/**` with the bench's rules; `karate.md`'s paths; the table in `AGENTS.md` |
| | `scripts/bump-pr.mjs` names `src/shared/env.ts` and a `src/main` test in the PR text it writes | Name the Rust files |

Stays, on purpose: `@playwright/test`, for `bench/app.mjs` and `bench/probes.mjs` (the release benchmark's build A is Electron `1.0.0-rc.9`) and `scripts/make-icon.mjs`; `listener/`; `scripts/`; `vendor`'s scripts; `assets/`; the dated docs, which keep their `src/` paths as history. The PR lists what else it found.

Checks: `cargo test --workspace` on both systems, the Windows run by hand, `cargo xtask check-rules`, lint, typecheck, `npm test`, and `release.yml` by hand once more.

### Slice 9: the rules and the public docs

1. `AGENTS.md`: the paragraph on the move, the rules table, Commands, and the sentence on JavaScript scripts, for one app. `.claude/rules/gpui.md` becomes the app's rules; `ci.md`'s workflow table; `docs.md`'s map; [owner-machine](../process/owner-machine.md). ADR 0001, 0004 and 0005 stay as they are, superseded by ADR 0031.
2. `README.md` (build from source, badges, status, features as GPUI Grace has them) and `CONTRIBUTING.md`.
3. The README's six pictures in `docs/images/`, retaken from GPUI Grace (question 5).
4. The guide's frontmatter stays `approved` until #278 closes.

### Slice 10: release `1.0.0-rc.10`

[release.md](../process/release.md), on `release/v1.0.0-rc.10` cut from `develop`.

1. The version bump in `package.json`, and wherever `Cargo.toml` repeats it.
2. The check record `docs/checks/<date>-release-1.0.0-rc.10-packaged.md` with `## Public docs` and `## Performance`. The performance section is slice 6's benchmark when no file of the app changed since it was measured (question 1); else the benchmark again, on the owner's go.
3. The PR into `main`, merged by hand by the owner; the tag, pushed by the owner; then the merge back into `develop`. An agent pushes no tag and publishes nothing.
4. After the release is published, and only on the owner's word: a released `1.0.0-rc.9` updates to it, once, on the reference machine, added to the record.
5. This plan, the guide and the parity list set to `built` in the PR that says it closes #285; #261's run-memory part is answered by the benchmark; #278's State.

## Questions for the owner

Each with the planning session's recommendation first.

1. **The release benchmark, once or twice.** It takes the reference machine, quiet, for about an hour by the bench's own comment; slice 4's rehearsal gives the real time. (a) Once, at the gates; the release's record reuses that run when `git diff <measured commit> release/v1.0.0-rc.10 -- crates/grace crates/grace-core Cargo.lock scripts/vendor.json` is empty, and says which commit was measured. (b) Twice: at the gates and again on the release branch, as `release.md` reads today.
2. **Which open issues block the go.** Recommended to fix first: [#458](https://github.com/hpagniez/grace/issues/458) (Copy as cURL changes the body) and [#293](https://github.com/hpagniez/grace/issues/293) (a secret not masked inside a `json` value). [#433](https://github.com/hpagniez/grace/issues/433) (CPU while minimised with a project open) will show in the benchmark, now that wake-ups are judged: fix it, or decide on the numbers. The looks, [#457](https://github.com/hpagniez/grace/issues/457), [#459](https://github.com/hpagniez/grace/issues/459), [#460](https://github.com/hpagniez/grace/issues/460), and the verdicts not given in [#407](https://github.com/hpagniez/grace/issues/407): not blocking unless the owner says so. Each fix is its own Small PR beside the slices.
3. **SignPath.** While `SIGNPATH_ORGANIZATION_ID` is unset, a tag publishes an unsigned `Grace.exe`, as rc.9 was. (a) Do not wait. (b) Hold the tag until SignPath has accepted the project and signed a test build.
4. **The commit with the `BREAKING CHANGE:` footer.** (a) Slice 7's, which makes a tag build GPUI Grace. (b) Slice 8's, which removes the Electron app.
5. **The README's pictures.** (a) From a Windows run on CI, if the `screens` tests can run there, taken by slice 9; else one run on the reference machine on the owner's go. (b) From the Linux `screens` run, whose headings are not semibold.
6. **The version.** (a) `1.0.0-rc.10`: the number of the no-go release, which was never tagged. (b) `1.0.0-rc.11`, to keep rc.10 for the record of #259.

## Follow-ups, not P6

Each gets an issue when its slice lands, none blocks the release.

- Remove the bench's Electron path, `page.*` and `@playwright/test` once the previous release is a GPUI one.
- Port the bench and `scripts/check-pr.mjs` to Rust (`AGENTS.md`, Scripts).
- Lower `bench/limits.json` to GPUI Grace's own numbers, an ordinary commit.
- Whether the updater still needs the empty `resources\app.asar` once no Electron release can update (ADR 0034).

## Traps

- The bench's Electron path must still work on the release branch: slice 8 keeps `bench/app.mjs`, `bench/probes.mjs` and `@playwright/test`. Removing them before the release leaves no way to make the record `check-pr.mjs` asks for.
- A limit removed from `bench/limits.json` reads as raised: slice 3's PR adds its decision record or `checks` fails.
- A probe that draws a frame, or a helper left running, changes the idle measures it sits beside: `gpui-idle` is run on slices 1 and 2.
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

The five gates recorded with the owner's go; the Electron sources, dependencies and Playwright suite gone from `develop`; the rules and the README written for one app; `1.0.0-rc.10` published with GPUI `Grace.exe` in its zip.

## Cost

- **The app.** One check of `probe::on()` at each probe when the bench is not measuring; nothing else is added. Removing Electron changes nothing GPUI Grace does. Cost at idle: none.
- **CI.** `perf` builds two Rust trees: several minutes each cold, stated by slice 4 with a warm cache. `test.yml` loses the Electron unit halves and both e2e shards.
- **The repository.** About 14,500 lines of TypeScript, the Playwright suite and most npm dependencies go. `@playwright/test` stays until the follow-up.
- **The owner's machine.** One release benchmark, about an hour, the Narrator check of about 15 minutes, and, if he wants it, one update by hand after the release.
