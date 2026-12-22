---
summary: "Rehearsal misses: found for 2 of 9 rows (the shown window and its actions cost GPUI CPU; full cores stall its scroll), 4 in part, 3 not"
---

# GPUI Grace check: why the release rehearsal read a miss

Date: 2026-12-22
Commits: GPUI Grace of `develop` at 75e9903 with this slice's marks (`869c2da`, `d48c290`, `d9b080d`, and `8a006f5` for runs 3 and 4), against the released Electron Grace `1.0.0-rc.9`.
Machine: GitHub's Windows VMs, 4 threads, 16 GB, no graphics card, a 1024 x 768 screen. Runs 1 and 2 were on an AMD EPYC 9V74; runs 3 and 4 on an EPYC 7763, as the rehearsal.
Run by: an agent, on CI only.

Part of #285 and #334: slice 5b of the [P6 plan](../plans/2026-12-12-gpui-p6-cut-over.md#slice-5b-the-causes-of-the-rehearsals-misses). It looks for the causes of nine of the 15 rows that [rehearsal 51074909206](https://github.com/hpagniez/grace/actions/runs/51074909206) read as misses (table in PR 476): those where GPUI Grace read worse than Electron Grace beyond the noise, or was over a limit Electron Grace was within. The other six were over their limit for Electron Grace too, and were not looked at: `run.cpu.java`, `run.finishedLag`, `smooth.expand.run.paint`, `smooth.select.run.frame`, and `smooth.select.run.paint` and `.frame` at 10,000 tests. It fixes nothing, and does not say whether a cause blocks the cut-over: that is the owner's, at slice 6.

## Results

Figures are medians of 5 rounds in ms, with the lowest and highest, unless they say otherwise. "Found" means that changing one thing took the row to a miss or from one, that the rounds before and after do not overlap, and that a second reading rules out what else changed with it. "Found in part" means that a measured difference points to something the row holds, or to the same action elsewhere, and says what is missing. "Not found" means that the reason is not known, even where the time goes is.

| Row | Cause | Whose | After runs 3 and 4 |
|---|---|---|---|
| [`run.cpu.app`](#runcpuapp) | **Found.** Showing the window (1,719 ms of a 2,000-test run) and acting on it during the run (1,437): 3,156 ms for GPUI Grace, 844 for Electron Grace, on a machine with no graphics card (an EPYC 9V74). The rest of GPUI Grace's work costs less than Electron Grace's, more so with more tests, so at 10,000 its total is lower | Grace, [#481](https://github.com/hpagniez/grace/issues/481) | Unchanged |
| [`smooth.scroll.run.frame`](#the-frame-rows) | **Found.** The window stalls when the cores are full | Grace, [#482](https://github.com/hpagniez/grace/issues/482) | Unchanged. On the rehearsal's processor the bench itself was over the limit in only 7 rounds of 17 |
| [`smooth.http.run.frame`](#the-frame-rows) | **Found in part.** Full cores add to it: 24 ms, and 10 with Java kept to two, no round overlapping. But 24 is within its limit: full cores can bring the miss and do not always. When the click falls seems to matter too | Grace, #482 | Unchanged; now shown during a run too |
| [`smooth.run.frame`](#the-frame-rows) | **Found in part.** With Java kept to two cores it goes from 86 ms to 20, no round overlapping, but the run is then slower too, and this row has no idle reading to tell the two apart | Grace, #482 | Unchanged |
| [`smooth.select.idle.paint`](#the-paint-rows) | **Found in part.** The two apps are read on different clocks, and on one clock, on another machine, GPUI Grace was not slower. How much of the gap here that explains was not measured | The bench's, at least in part | Unchanged |
| [`smooth.select.idle.paint@10k`](#the-paint-rows) | **Found in part.** The same, on weaker figures: on one clock the two apps read about level | The bench's, at least in part | Unchanged |
| [`smooth.http.run.paint`](#the-paint-rows) | **Not found.** Grace takes the click late, by 22 ms at the median on the rehearsal's processor. The bench's ping alone does not explain it. It may be when in the run the click falls | Not known | Unchanged; the ping is ruled out as the only cause |
| [`smooth.select.run.paint`](#the-paint-rows) | **Not found.** The clocks differ here too, by the code, but no run timed both apps on one clock during a run. Too few cores for Grace is not shown to be it | Not known | Unchanged |
| [`run.memory.java@10k`](#runmemoryjava10k) | **Not found.** The rehearsal's gap did not come back in any split, and single rounds of the same Java with no app range as wide | Not known | Unchanged; not in these runs |

## The runs

Each is `perf.yml`'s rehearsal by hand with `bench-args`, both apps on one VM in turns. `bench.mjs --split` does the bench's Run all again with one thing taken away or added; its splits are in `bench/split.mjs`. The warm-up is the first split alone, and the splits of a round always come in the same order. In run 2 the first split was the paint one, which failed on Electron Grace: before its first round of the bench it had been started twice, with no Run all. A split writes `split.json` and `split.md`, never over a bench's own `bench.json` and `bench.md` (in the runs below, before that, the table was `bench.md`).

| Run | Rounds | What | Time |
|---|---|---|---|
| [51099808740](https://github.com/hpagniez/grace/actions/runs/51099808740) | 1 | A trial | 17 min 33 s |
| [51104832834](https://github.com/hpagniez/grace/actions/runs/51104832834) | 1 | A second trial | 15 min 57 s |
| 1: [51104841735](https://github.com/hpagniez/grace/actions/runs/51104841735) | 5 | CPU and Java's memory, 2,000 and 10,000 tests ([rounds](2026-12-22-gpui-p6-rehearsal-misses/cpu.split.json)) | 62 min 7 s |
| 2: [51108930975](https://github.com/hpagniez/grace/actions/runs/51108930975) | 5 | Paint and frames ([rounds](2026-12-22-gpui-p6-rehearsal-misses/frames.split.json)) | 29 min 5 s |
| 3: [51163077305](https://github.com/hpagniez/grace/actions/runs/51163077305) | 12 | The bench with its ping and without ([rounds](2026-12-22-gpui-p6-rehearsal-misses/ping.split.json)) | 28 min 29 s |
| 4: [51163082330](https://github.com/hpagniez/grace/actions/runs/51163082330) | 5 | Java on every core and kept to two ([rounds](2026-12-22-gpui-p6-rehearsal-misses/cores.split.json)) | 23 min 10 s |

Six runs, 2 h 56 min 21 s. The trials and run 2 ended red, on Electron Grace's half of the paint split alone ([below](#what-was-not-measured)).

## `run.cpu.app`

Run 1. Each line takes one thing away from the line above it, but for the third: **with no action before the run either, GPUI Grace had no feature open, while Electron Grace still had its first one open and selected.** The lines below it carry that difference between the two apps. The splits at 10,000 tests have no second line.

| App CPU (ms) | Electron, 2,000 | GPUI, 2,000 | GPUI / Electron | Electron, 10,000 | GPUI, 10,000 | GPUI / Electron |
|---|---|---|---|---|---|---|
| The bench | 1,922 (1,500 to 1,953) | 3,859 (3,516 to 3,969) | 2.0 | 13,516 (13,188 to 13,719) | 10,281 (9,906 to 11,031) | 0.8 |
| No action during the run | 1,625 (1,609 to 1,656) | 2,422 (2,359 to 2,547) | 1.5 | – | – | – |
| No action before it either (feature closed on GPUI Grace only) | 1,672 (1,250 to 1,766) | 2,156 (1,906 to 2,250) | 1.3 | 13,141 (12,297 to 13,156) | 8,875 (8,828 to 9,094) | 0.7 |
| No ping or frame log (the same) | 1,750 (1,547 to 1,797) | 2,203 (1,922 to 2,422) | 1.3 | 12,313 (10,797 to 13,422) | 9,250 (8,266 to 9,563) | 0.8 |
| The window minimised as the run starts (the same) | 1,203 (1,156 to 1,375) | 484 (375 to 547) | 0.4 | 7,406 (6,891 to 7,453) | 1,859 (1,656 to 2,031) | 0.3 |

All the actions with no ping read 1,906 against 3,688 ms at 2,000 tests, 12,969 against 10,578 at 10,000; Electron Grace's frame log still ran during its scroll there.

The rehearsal's miss came back on its own processor: in run 3, 12 rounds, 2,742 ms (2,578 to 3,141) against 4,938 (4,484 to 5,500), 1.8 times.

**Is it the bench's cost or Grace's?** The ping costs nothing that shows: 47 ms less with it when nothing is done, 171 more with the actions, 171 less in run 3's 12 rounds, and the rounds overlap each time. The actions during the run cost GPUI Grace 1,437 ms, no round overlapping, and Electron Grace 297, its rounds overlapping. Slice 3 saw about 2 s on other machines. The scroll of the tree alone costs 1,187 of them (3,609 against 2,422, no round overlaps). A person who scrolls pays it too, so it is Grace's.

**What the 1,937 ms between the two apps at 2,000 tests are made of**, line by line:

| | Adds to the gap (ms) | Share |
|---|---|---|
| The actions during the run | +1,140 | 59 % |
| The actions before it, and the ping and the frame log: 219 ms of GPUI Grace's, which includes its feature closed, and −125 of Electron Grace's, whose feature stays open | +344 | 18 % |
| Showing the window, its feature closed on GPUI Grace only | +1,172 | 61 % |
| All the rest, the same | −719 | −37 % |

A shown window, acted on or not, explains more than the whole gap. With the window minimised GPUI Grace uses 0.4 times Electron Grace's CPU. That the actions' part is drawing as well is likely, not shown: they come with 54 more frames, 147 against 93, and a minimised window cannot be acted on.

**Why 2.0 times at 2,000 tests and 0.8 at 10,000.** Two costs grow differently.

- With the window minimised, a test costs Electron Grace 0.78 ms and GPUI Grace 0.17 (from the two sizes).
- Shown and left alone, GPUI Grace draws at the same rate at both sizes, about 15 frames a second from the sampler's first sample to its last: 97 in 6.4 s, 284 in 18.1. A frame takes 9 ms to build with 2,000 tests and 15 with 10,000. Showing the window costs it 1,719 ms, then 7,391. Electron Grace's cost goes from 547 to 4,907.

At 2,000 tests the shown window weighs most and GPUI Grace loses. At 10,000 Electron Grace's cost per test does.

**What a machine with a graphics card would read: these runs cannot say.** Shown and left alone, GPUI Grace's CPU is in threads of the Windows thread pool (1,281 ms) and in the window's own (1,016); minimised, 328 and 141. Pixels drawn by the processor in place of a card would show as the first, but the reading does not name those threads. The latest figures from a machine with a card are [VL-29](2026-11-12-gpui-p2-vl29.md)'s, on the reference machine, with no action: 1,156 ms against 4,922. On that machine, builds before #351 read 6,875 ms against 4,625 with a scroll during the run ([P2 exit check](2026-11-10-gpui-p2-exit.md), a UI Automation client connected) and 5,438 against 4,156 without ([recheck](2026-11-10-gpui-p2-recheck.md)). The actions have not been measured there since.

## The frame rows

A `.frame` of GPUI Grace is the longest time its window took to answer, read against its limit alone (ADR 0035).

| Longest answer (ms) | Limit | Rehearsal | Run 1 | Run 2 | Run 2, Java kept to two cores | Run 2, idle | Run 2, idle, a busy process on every core |
|---|---|---|---|---|---|---|---|
| `smooth.scroll.run.frame` | 25 | 32 | 45 (21 to 86) | 36 (27 to 41) | 10 (9 to 13) | 6 (6 to 7) | 56 (45 to 82) |
| `smooth.run.frame` | 33 | 66 | 44 (33 to 79) | 34 (27 to 40) | 14 (12 to 16) | – | – |
| `smooth.http.run.frame` | 26 | 38 | 32 (11 to 43) | 13 (12 to 16) | 9 (8 to 12) | 6 (5 to 11) | 31 (16 to 53) |

**The same rows on the rehearsal's processor.** Run 4 has two splits that differ by Java's cores alone. In both the actions wait for the run's own Java, whose cores are then set and read back, to all four or to two; they start 2.6 to 2.9 s in. From there, between two samples half a second apart, GPUI Grace's Java peaked at 2.7 to 2.8 cores in the rounds of the first and at 1.9 to 2.0 in those of the second.

| Longest answer (ms) | Limit | Run 3, the bench | Run 4, the bench | Run 4, Java on all four cores | Run 4, Java kept to two |
|---|---|---|---|---|---|
| `smooth.scroll.run.frame` | 25 | 24 (15 to 39) | 32 (22 to 131) | 87 (54 to 97) | 14 (11 to 22) |
| `smooth.run.frame` | 33 | 72 (43 to 121) | 70 (44 to 116) | 86 (55 to 96) | 20 (17 to 22) |
| `smooth.http.run.frame` | 26 | 41 (13 to 62) | 38 (13 to 88) | 24 (15 to 45) | 10 (8 to 11) |

- **Full cores.** In run 4, with Java kept to two cores, all three rows fall, and no round overlaps. (In run 2 the HTTP tab's rounds meet at 12 ms.) The scroll's and the whole run's are one stall counted twice: with Java on four cores the scroll holds the run's longest in 4 rounds of 5. Fill the cores with no run at all and the stall comes too, on the scroll and on the HTTP tab, no round overlapping: run 2, on the other processor. Idle scrolls with no load are not always quick: 5 of 77 took 26 to 39 ms.
- **On the HTTP tab full cores can bring the miss, and do not always.** Idle, with every core busy, 3 rounds of 5 were over its limit of 26 (31 ms, run 2). In a run with Java on four cores 2 of 5 were (42 and 45 ms, the click at 5.3 s). When the click falls seems to matter too: in the bench of runs 3 and 4 all five clicks before 4.4 s were within the limit, and 11 of the 12 from 4.4 to 4.7 s over it.
- **What comes with fewer cores for Java.** The run is slower: 8.1 to 9.0 s in place of 5.6, and Grace's own CPU goes from 4,547 ms to 5,938, no round overlapping. So a run alone does not tell freer cores from slower tests. The idle readings do, for the scroll and the HTTP tab; the whole run's row has none, and is found in part.
- **Full cores are not enough for the whole run's row.** In run 2, with the HTTP tab as the only action and then left open, Java used as many cores as in the bench and the row read 18 to 29 ms, within its limit.
- **What is late** is the building of one frame, 31 of the 34 ms in run 2. The same thread builds an idle action's frame in 5 to 15 ms there and in 5 to 14 in runs 3 and 4; one in run 1 took 27.
- **When.** The run's longest stall has a place in it: 4.2 to 4.8 s after the sampler's first sample in all 17 rounds of the bench in runs 3 and 4 and all five with Java on four cores, 2.0 to 2.6 s after the run's Java shows. With Java kept to two cores it is anywhere from 1.9 to 8.4 s. In runs 1 and 2, on the other processor, it came at 3.3 to 3.4 s in 7 rounds of 10 and at 4.2 to 5.4 in three, and the scroll's own longest at 3.2 to 3.4 s in all ten. So the scroll's row likely says when the scroll falls as much as what scrolling costs: with the actions later, on that moment, it read 87 ms in place of 32, though the rounds overlap.
- **The scroll and the whole run's row**, in run 1. Over the limit of 33 in 4 rounds of 5 with the scroll as the run's only action (19 to 42 ms), but the stall was outside the scroll itself, whose own longest was 12 to 20. In none of 25 with no action in the run or with only a selection, a folder or the HTTP tab (14 to 30; five of them are run 2's), though a trial read 48 with the HTTP tab alone. In 2 of 5 with no action at all, before or during (14 to 35). What sets the stall off is not known.
- **The miss itself** came back for the scroll in 9 rounds of 10 in runs 1 and 2 and in 7 of 17 in runs 3 and 4; for the whole run in 7 of 10 and 17 of 17; for the HTTP tab in 3 of 10 and 11 of 17.
- **Run 2's own way of keeping Java to two cores**, in the first table, was weaker: a PowerShell set it once Java showed, while the actions had begun, and nothing read it back.
- **Not known:** why Grace's thread is late, when Java and the busy processes run below normal priority, and which threads hold the cores then.
- **On the reference machine**, with 16 threads, the [P2 exit check](2026-11-10-gpui-p2-exit.md) read 18 to 21 ms over a run and 10 to 21 while scrolling, on an older build.

## The paint rows

**What each reading is**, from the code:

| | Electron Grace (`bench/probes.mjs`, `clickToPaint`) | GPUI Grace (`bench/gpui.mjs`, `act`) |
|---|---|---|
| Starts | in the page, as its script calls `click()` | before Windows is given the click |
| Ends | in the page, at a frame's callback and the timer after it: before that frame is on the screen | once the frame is handed to Windows |

For a selection Electron Grace's reading is shorter still. A click on its row calls `flush()` (`VirtualList.tsx:269` at `v1.0.0-rc.9`), so the bench finds the row selected at once and stops at the very next frame. Other actions take one frame more: 12 ms for a selection against 23 for the HTTP tab (run 1, idle).

**ADR 0035's end is ruled out when idle.** The first frame after the input was the one that showed the click in every idle click of run 2, 80 of 80. During a run it is not always: 16 against 30 ms for the HTTP tab. The bench's end is the right one of the two: the earlier frame does not show the click.

**What GPUI Grace's reading is made of:**

| Median (ms) | Rehearsal | Reading | Before Grace takes the click | Wait for the screen's next refresh | Build | Present |
|---|---|---|---|---|---|---|
| `smooth.select.idle.paint`, run 1 | 40 | 19 | 0 (0 to 1) | 7 (6 to 9) | 10 | 1 |
| `smooth.select.idle.paint`, run 2 | | 21 | 1 (0 to 1) | 9 (8 to 23) | 10 | 1 |
| `smooth.select.idle.paint@10k`, run 1 | 27 | 22 | 1 (0 to 2) | 8 (6 to 24) | 11 | 1 |
| `smooth.select.run.paint`, run 1 | 26 | 24 | 1 (0 to 32) | 9 (7 to 24) | 12 | 2 |
| `smooth.http.run.paint`, run 1 | 64 | 32 | 16 (0 to 28) | 1 (0 to 11) | 15 | 2 |
| `smooth.http.run.paint`, run 2 | | 31 | 1 (0 to 18) | 4 (1 to 16) | 13 | 2 |

Idle readings jump by 16 ms (19, 35, 21, 35, 20 in run 2): the wait takes one refresh or two. The first selection builds in 11 ms, the next in 8. A pointer already at rest on the row changes nothing (24 and 24).

**The two idle selections.** What GPUI Grace's clock holds and Electron Grace's cannot, before the click is taken and the present, is 2 ms of a gap of 7 to 11. The wait and the build are the rest, and Electron Grace's clock holds a wait and page work of its own, so they do not by themselves say whose the gap is. The P2 exit check has both clocks, on the reference machine, 3 rounds, idle:

| A selection (ms) | Electron, 2,000 | GPUI, 2,000 | Electron, 10,000 | GPUI, 10,000 |
|---|---|---|---|---|
| The bench's clock | 8 | – | 24 | – |
| From the click to the first changed pixel | 41 | 26 | 41 | 34 |
| The same, with the ping running, as in the bench | – | 35 | – | 42 |

So Electron Grace's clock read 33 and 17 ms less than the pixels took. The two are not one change apart: the bench clicks from the page's script, the check with the mouse. On the screen's clock GPUI Grace was the faster at 2,000 tests and about level at 10,000. It was an older build, with a UI Automation client connected to both. The rehearsal's 40 ms at 2,000 tests did not come back either: 19 and 21 in runs 1 and 2, 39, 48 and 23 in the trials, and 27 (13 to 41) in run 3 on its own processor, against Electron Grace's 9 (7 to 11). GPUI Grace's clock leaves time out too, but how much is not known: `grace-drive watch` read 46 ms on the screen where the clock read 24, and gives the time after a look that itself lasts about 31, so 46 is only the most it can be.

The ping is not shown to add to it. Run 3 reads 27 ms with it and 17 (15 to 32) without, the rounds overlapping, and the check above 9 and 8 ms more with it. But run 1 reads 19 with it and 19 without, and run 3's idle click on the HTTP tab goes the other way, 14 against 23.

**`smooth.select.run.paint`.** Nothing measured says why it reads 22 to 27 ms in the four runs against Electron Grace's 6 to 13. In the bench its parts are those of the idle selection, and in 26 rounds of 27 Grace took the click within 1 ms. Without the ping 5 of run 3's 12 clicks were 6 to 16 ms late.

- **Too few cores for Grace is not shown to be it**: in run 4 it read 37 ms (32 to 53) with Java on four cores and 29 (25 to 43) with Java kept to two. The rounds overlap.
- **Just after Java's cores are set it is worse.** The bench clicks 2.0 to 2.3 s in, and read 27 (20 to 30) in run 4. The same click at 2.7 to 2.9 s, right after a PowerShell had set the run's Java to all four cores, read 37 (32 to 53): no round overlaps, and Grace took it 19 to 34 ms late in all five. Set to two cores it was 13 to 32 ms late too, though its readings overlap the bench's. The later moment is not needed for it: in run 2 a PowerShell was setting the cores while the selection was clicked, in three rounds of five within 50 ms of the bench's own moment, and it read 44 (27 to 67) against 22 (17 to 26), 15 to 51 ms late. What the two runs share is the setting of the cores, not the time. The bench sets none, so this is not what makes its own reading a miss.
- At 10,000 tests, a row not looked at here, the click was 10 to 37 ms late in all five rounds of run 1: 42 ms (26 to 60) against Electron Grace's 10.

**`smooth.http.run.paint`.** Its limit is 32. The bench read 32 (24 to 54) and 31 (18 to 44) in runs 1 and 2, and on the rehearsal's processor 49 (34 to 67) in run 3 and 63 (24 to 110) in run 4: over the limit in all 12 rounds and in 4 of 5.

- **The ping alone does not explain it.** In run 3, with the same actions and no ping, it read 36 (17 to 129), over the limit in 10 rounds of 12. Grace took the click late in every round of both: 6 to 36 ms with the ping (22 at the median), 5 to 48 without (15). Whether the ping adds to it is not shown: the rounds overlap. Run 1, with five rounds, had no late click without it.
- **The late click is the gap to Electron Grace, not most of the reading.** Counted from when Grace takes the click, as Electron Grace's is, run 3's bench reads 28 ms (17 to 41), against Electron Grace's 26 (18 to 32). In the three slowest rounds without the ping (88, 96 and 129 ms) most of it was one frame's build, 49 to 70. Why the click is late is not known.
- **It may be when the click falls.** As the run's only action it comes at 1.7 to 2.0 s, and Grace took it within 1 ms in all ten rounds of runs 1 and 2: 21 ms (20 to 24) and 27 (21 to 47). In the bench it comes at 3.7 s or later. But the lone click has no action before it either, so what those leave may be it too. The late selections above do not bear on it: they came with the setting of Java's cores. No run moved the HTTP click alone, on one machine: that would settle it.
- **Too few cores for Grace is not shown to be it**: 44 ms (37 to 55) with Java on four cores, 39 (22 to 63) kept to two, and the click late in all but one of those ten rounds. Idle, busy cores take its median from 21 (15 to 30) to 48 ms (20 to 67) in run 2, on the other processor, but the rounds overlap.

**Correction proposed, not made.** Time both apps on the screen's pixels. `grace-drive watch` does it for GPUI Grace since this slice, but it looked only every 31 ms at the median (52 at worst) on these VMs: it needs a finer look before it can judge a limit of 12 ms. Until then the comparison of a selection between the two apps says little. Its four limits (12, 9, 14 and 10 ms) are Electron Grace's page clock, less than one refresh of a 60 Hz screen and one frame of GPUI Grace, so GPUI Grace can read over them on any machine. Replacing them needs a decision record.

## `run.memory.java@10k`

| Java's peak (MB) | With Electron Grace | With GPUI Grace |
|---|---|---|
| The rehearsal | 269 (266 to 290) | 324 (299 to 335) |
| Run 1, the bench | 293 (271 to 301) | 292 (286 to 310) |
| Run 1, no action, no ping | 287 (262 to 301) | 295 (281 to 315) |
| Run 1, the window minimised | 315 (277 to 340) | 280 (266 to 314) |
| Run 1, all 25 rounds | 287 (250 to 340) | 295 (266 to 320) |
| Run 1, the same Java, no app | 291 (266 to 321) | 301 (286 to 309) |

The rehearsal's gap was 55 MB, and its rounds did not overlap. Run 1's bench has none (−1 MB), and no two medians of its splits are more than 43 apart. Not a cause that is always there:

- **The command line**: the same for both apps but for the paths of the exe's `karate.jar` and of the run's folder: `-Xms64m -Xmx2g -XX:CICompilerCount=2`, one thread.
- **What the app does meanwhile**: with no app at all, single rounds of the same command line range over 55 MB, as wide as the rehearsal's gap. Its two medians differ by 10.
- **The actions, the ping and the window**: not shown, as no split moves the row beyond its rounds.

The limit, 281.3 MB, is inside that spread: Java alone read above it in 9 rounds of 10 here. What made all five of the rehearsal's GPUI rounds higher is not known. A lead, not tested at 10,000 tests: in run 4, at 2,000, Java's peak with GPUI Grace went from 172 MB (164 to 174) on four cores to 238 (175 to 244) on two, and with Electron Grace from 173 to 232, its rounds overlapping. Java also reads near 240 MB on four cores, in 18 of run 3's 48 rounds, so its cores may change how often it does, not how far it goes. It would be settled by Java's own log of its heap (`-Xlog:gc*`), in rounds of both apps on a VM where the gap shows.

## What was not measured

- **Electron Grace's click on the screen's clock**, after three tries: the click landed on "Open in VS Code" by the script's own first step (read from the source, not seen), then on a row's tag chip, which takes no click (seen on a picture), then found no "Expand feature-1.feature" button by that name. It would settle the three select rows, idle and during a run, on one VM. To make it work: click the row's label button, and find the chevron through its row (`data-key`), not by its name. That half is no longer in the bench.
- **Any of this on a machine with a graphics card**, or with more than four threads.
- **Which threads** hold the cores in the stalls, and whether the pool's threads are the ones that draw.
- **The other splits as they are now.** Since run 2 every split opens the first feature on both apps and one that times nothing gives no figure: in the files of runs 1 and 2, a `.frame` of GPUI Grace's in `actions`, `quiet` and `hidden` is 0 where nothing was timed. Only the splits of runs 3 and 4 have run since.
- **What the splits' own marks cost**: two lines a frame and two a batch of events, in every GPUI Grace figure of the runs here. The rehearsal had none of them. Since then only `--split` asks for them (`GRACE_PROBE=split`), so `perf` and the release benchmark do not pay for them.
