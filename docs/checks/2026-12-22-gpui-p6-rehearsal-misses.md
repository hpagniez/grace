---
summary: "Rehearsal misses: drawing doubles GPUI's 2,000-test CPU with no graphics card, full cores stall it, select paint clocks differ, Java gap not reproduced"
---

# GPUI Grace check: why the release rehearsal read a miss

Date: 2026-12-22
Commits: GPUI Grace of `develop` at 75e9903 with this slice's marks (`869c2da`, `d48c290`, `d9b080d`), against the released Electron Grace `1.0.0-rc.9`.
Machine: GitHub's Windows VMs, 4 threads, 16 GB, no graphics card, a 1024 x 768 screen. The two runs the figures come from were both on an AMD EPYC 9V74; the rehearsal was on an EPYC 7763.
Run by: an agent, on CI only.

Part of #285 and #334: slice 5b of the [P6 plan](../plans/2026-12-12-gpui-p6-cut-over.md#slice-5b-the-causes-of-the-rehearsals-misses). It looks for the causes of the nine rows that [rehearsal 51074909206](https://github.com/hpagniez/grace/actions/runs/51074909206) read as misses (table in PR 476). It fixes nothing, and does not say whether a cause blocks the cut-over: that is the owner's, at slice 6.

## Results

Figures are medians of 5 rounds in ms, unless they say otherwise. "R" is the rehearsal, "1" and "2" the runs below.

| Row | Cause | Whose | Evidence |
|---|---|---|---|
| `run.cpu.app` | **Found.** Drawing: a window shown and acted on costs GPUI Grace 3,375 ms of a 2,000-test run on this machine, and Electron Grace 719. The rest of its work costs less than Electron Grace's, more so with more tests, so at 10,000 the total is lower | Grace, [#481](https://github.com/hpagniez/grace/issues/481) | [CPU](#runcpuapp) |
| `smooth.scroll.run.frame` | **Found.** The window's thread waits for a core while a run fills them, and the bench's scroll falls on the worst moment | Grace, [#482](https://github.com/hpagniez/grace/issues/482) | [Frames](#the-frame-rows) |
| `smooth.run.frame` | **Found.** The same | Grace, #482 | [Frames](#the-frame-rows) |
| `smooth.http.run.frame` | **Found**, but the miss itself came back in one run of two. The same | Grace, #482 | [Frames](#the-frame-rows) |
| `smooth.http.run.paint` | **Found in part.** The click waits 0 to 28 ms before Grace takes it, which Electron Grace's reading cannot hold. Full cores more than double the same action idle; but giving Grace two cores did not bring it down | The bench's and Grace's, #482 | [Paint](#the-paint-rows) |
| `smooth.select.idle.paint` | **Found.** The two readings do not start or stop at the same point. On one clock, the screen's, GPUI Grace was not the slower | The bench's | [Paint](#the-paint-rows) |
| `smooth.select.idle.paint@10k` | **Found.** The same | The bench's | [Paint](#the-paint-rows) |
| `smooth.select.run.paint` | **Found in part.** The same clocks, read from the code; no run timed both apps on one clock during a run | The bench's | [Paint](#the-paint-rows) |
| `run.memory.java@10k` | **Not found.** The rehearsal's gap did not come back. The same Java with no app beside it varies by as much as that gap | Not known | [Java's memory](#runmemoryjava10k) |

## The runs

Each is `perf.yml`'s rehearsal by hand with `bench-args`, both apps on one VM in turns, after a warm-up. `bench.mjs --split` does the bench's Run all again with one thing taken away or added; its splits are in `bench/split.mjs`.

| Run | Rounds | What | Time |
|---|---|---|---|
| [51099808740](https://github.com/hpagniez/grace/actions/runs/51099808740) | 1 | A trial | 17 min 33 s |
| [51104832834](https://github.com/hpagniez/grace/actions/runs/51104832834) | 1 | A second trial | 15 min 57 s |
| 1: [51104841735](https://github.com/hpagniez/grace/actions/runs/51104841735) | 5 | CPU and Java's memory, 2,000 and 10,000 tests ([rounds](2026-12-22-gpui-p6-rehearsal-misses/cpu.split.json)) | 62 min 7 s |
| 2: [51108930975](https://github.com/hpagniez/grace/actions/runs/51108930975) | 5 | Paint and frames ([rounds](2026-12-22-gpui-p6-rehearsal-misses/frames.split.json)) | 29 min 5 s |

Four runs, 2 h 4 min 42 s. All but run 1 ended red, on Electron Grace's half of the paint split alone ([below](#what-was-not-measured)). No figure here comes from a trial.

## `run.cpu.app`

Run 1. Each line takes one thing away from the line above it.

| App CPU (ms) | Electron, 2,000 | GPUI, 2,000 | GPUI / Electron | Electron, 10,000 | GPUI, 10,000 | GPUI / Electron |
|---|---|---|---|---|---|---|
| The bench | 1,922 (1,500 to 1,953) | 3,859 (3,516 to 3,969) | 2.0 | 13,516 (13,188 to 13,719) | 10,281 (9,906 to 11,031) | 0.8 |
| No action | 1,672 (1,250 to 1,766) | 2,156 (1,906 to 2,250) | 1.3 | 13,141 (12,297 to 13,156) | 8,875 (8,828 to 9,094) | 0.7 |
| No ping or frame log either | 1,750 (1,547 to 1,797) | 2,203 (1,922 to 2,422) | 1.3 | 12,313 (10,797 to 13,422) | 9,250 (8,266 to 9,563) | 0.8 |
| The window minimised too, from the run's start | 1,203 (1,156 to 1,375) | 484 (375 to 547) | 0.4 | 7,406 (6,891 to 7,453) | 1,859 (1,656 to 2,031) | 0.3 |

The actions alone, with no ping, read 1,906 against 3,688 ms at 2,000 tests and 12,969 against 10,578 at 10,000.

**Is it the bench's cost or Grace's?** The ping costs nothing that shows: 47 ms less with it than without. The actions cost GPUI Grace 1,703 ms and Electron Grace 250. They are the 2 s slice 3 saw. The scroll of the tree is most of it: 1,187 ms (3,609 with it, 2,422 without; no round overlaps). A person who scrolls pays it too, so it is Grace's.

**What the 1,937 ms between the two apps at 2,000 tests are made of**, by the lines above:

| | Adds to the gap (ms) | Share |
|---|---|---|
| The actions | +1,453 | 75 % |
| The ping and the frame log | +31 | 2 % |
| Showing the window, with no action | +1,172 | 61 % |
| All the rest | −719 | −37 % |

So drawing explains more than the whole gap: without it GPUI Grace uses 0.4 times Electron Grace's CPU. That the actions' part is drawing too is read from the marks, not split: they add 49 frames to the run's 98, and the window's thread and the thread pool both grow with them. A minimised window cannot be acted on.

**Why 2.0 times at 2,000 tests and 0.8 at 10,000.** Two costs grow differently.

- With the window minimised, a test costs Electron Grace 0.78 ms and GPUI Grace 0.17 (from the two sizes).
- GPUI Grace draws about 20 frames a second whatever the tests do: 97 frames in a 4.4 s run, 284 in 13.4 s, with no action. Showing the window costs it 1,719 ms, then 7,391. Electron Grace's cost goes from 547 to 4,907.

At 2,000 tests the frames weigh most and GPUI Grace loses. At 10,000 Electron Grace's cost per test does.

**What a machine with a graphics card would read: these runs cannot say.** Without the actions, 1,281 of GPUI Grace's 2,203 ms are threads of the Windows thread pool and 1,016 the window's own; minimised, 328 and 141. The pool's part is what one would expect of pixels drawn by the processor in place of a card, but the reading does not name those threads. The only figures from a machine with a card are [VL-29](2026-11-12-gpui-p2-vl29.md)'s, on the reference machine, with no action and an older build: 1,156 ms against 4,922. No one has measured the actions there.

## The frame rows

A `.frame` of GPUI Grace is the longest time its window took to answer, read against its limit alone (ADR 0035).

| Longest answer (ms) | Limit | R | Run 1 | Run 2 | Run 2, Java kept to two cores | Run 2, idle | Run 2, idle, a busy process on every core |
|---|---|---|---|---|---|---|---|
| `smooth.scroll.run.frame` | 25 | 32 | 45 (21 to 86) | 36 (27 to 41) | 10 (9 to 13) | 6 (6 to 7) | 56 (45 to 82) |
| `smooth.run.frame` | 33 | 66 | 44 (33 to 79) | 34 (27 to 40) | 14 (12 to 16) | – | – |
| `smooth.http.run.frame` | 26 | 38 | 32 (11 to 43) | 13 (12 to 16) | 9 (8 to 12) | 6 (5 to 11) | 31 (16 to 53) |

Two changes, one thing each, say the same: take cores from Java during a run and the stall goes; fill the cores with no run at all and it comes. No round overlaps on the scroll in either.

- **What waits** is the building of one frame, 31 of the 34 ms in run 2. The same thread builds a frame in 8 to 11 ms idle.
- **When:** in all ten rounds of the bench the scroll's longest stall came 3.2 to 3.4 s after the start, about a second and a half after the run's Java started. The run has it with no action too (31 ms, 14 to 35). A scroll that came earlier, alone in the run, read 17 ms (12 to 20), within its limit. So the row says when the scroll falls, more than what scrolling costs.
- **Not known:** why Grace's thread waits, when Java and the busy processes run below normal priority, and which threads hold the cores then.
- **On the reference machine**, with 16 threads, the [P2 exit check](2026-11-10-gpui-p2-exit.md) read 18 to 21 ms over a run and 10 to 21 while scrolling, on an older build.

## The paint rows

**What each reading is**, from the code:

| | Electron Grace (`bench/probes.mjs`, `clickToPaint`) | GPUI Grace (`bench/gpui.mjs`, `act`) |
|---|---|---|
| Starts | in the page, as its script calls `click()` | before Windows is given the click |
| Ends | in the page, at a frame's callback and the timer after it: before that frame is on the screen | once the frame is handed to Windows |

For a selection Electron Grace's reading is shorter still. A click on its row calls `flush()` (`VirtualList.tsx:269` at `v1.0.0-rc.9`), so the bench finds the row selected at once and stops at the very next frame. Other actions take one frame more: 12 ms for a selection against 23 for the HTTP tab (run 1, idle).

**ADR 0035's end** is ruled out as the cause when idle. The first frame after the input was the one that showed the click in every idle click of run 2, 80 of 80. During a run it is not always: 16 against 30 ms for the HTTP tab. The end the bench uses is the right one of the two: the earlier frame does not show the click.

**What GPUI Grace's reading is made of:**

| Median (ms) | R | Reading | Before Grace takes the click | Wait for the screen's next refresh | Build | Present |
|---|---|---|---|---|---|---|
| `smooth.select.idle.paint`, run 1 | 40 | 19 | 0 (0 to 1) | 7 (6 to 9) | 10 | 1 |
| `smooth.select.idle.paint`, run 2 | | 21 | 1 (0 to 1) | 9 (8 to 23) | 10 | 1 |
| `smooth.select.idle.paint@10k`, run 1 | 27 | 22 | 1 (0 to 2) | 8 (6 to 24) | 11 | 1 |
| `smooth.select.run.paint`, run 1 | 26 | 24 | 1 (0 to 32) | 9 (7 to 24) | 12 | 2 |
| `smooth.http.run.paint`, run 1 | 64 | 32 | 16 (0 to 28) | 1 (0 to 11) | 15 | 2 |
| `smooth.http.run.paint`, run 2 | | 31 | 1 (0 to 18) | 4 (1 to 16) | 13 | 2 |

- Idle readings jump by 16 ms (19, 35, 21, 35, 20 in run 2): the wait takes one refresh or two. The first selection builds in 11 ms, the next in 8. A pointer already at rest on the row changes nothing (24 and 24).
- **On one clock the gap goes.** The [P2 exit check](2026-11-10-gpui-p2-exit.md) timed a selection on both apps the same way, from the click to the first changed pixel, idle, on the reference machine, 3 rounds: 26 ms against Electron Grace's 41 at 2,000 tests, 34 against 41 at 10,000. With the ping running beside it, as in the bench, GPUI Grace read 35 and 42. Its build was older, and a UI Automation client was connected to both.
- **`smooth.http.run.paint`:** its limit is 32, and runs 1 and 2 read 32 and 31. Counted from when Grace takes the click, as Electron Grace's is, it reads 23 and 19 against Electron Grace's 28 and 22. Idle, it goes from 21 to 48 ms with every core busy. But with Java on two cores it read 48 in a run, 15 to 37 of them before Grace took the click, and that is not explained.

**Correction proposed, not made.** Time both apps on the screen's pixels: `grace-drive watch` does it for GPUI Grace since this slice. Until then the comparison of a selection between the two apps says nothing, and its four limits (12, 9, 14 and 10 ms) are Electron Grace's page clock: less than one refresh of a 60 Hz screen and one frame of GPUI Grace. Raising or replacing them needs a decision record. The reference machine will probably read them over too.

## `run.memory.java@10k`

| Java's peak (MB) | With Electron Grace | With GPUI Grace |
|---|---|---|
| The rehearsal | 269 (266 to 290) | 324 (299 to 335) |
| Run 1, the bench | 293 (271 to 301) | 292 (286 to 310) |
| Run 1, no action, no ping | 287 (262 to 301) | 295 (281 to 315) |
| Run 1, the window minimised | 315 (277 to 340) | 280 (266 to 314) |
| Run 1, all 25 rounds | 287 (250 to 340) | 295 (266 to 320) |
| Run 1, the same Java, no app | 291 (266 to 321) | 301 (286 to 309) |

The rehearsal's gap was 55 MB. Run 1's bench has none (−1 MB). Ruled out as a cause that is always there:

- **The command line**: the same for both apps but for the paths of the exe's `karate.jar` and of the run's folder: `-Xms64m -Xmx2g -XX:CICompilerCount=2`, one thread.
- **What the app does meanwhile**: with no app at all the same command line spreads over 55 MB, as wide as the rehearsal's gap.
- **The actions, the ping and the drawing**: no split moves the row beyond its rounds.

The limit, 281.3 MB, is inside that spread: Java alone read above it in 9 rounds of 10 here. What made all five of the rehearsal's GPUI rounds higher is not known. A quicker run goes with a higher peak (correlation −0.44 over 60 rounds), a lead and not a cause. It would be settled by Java's own log of its heap (`-Xlog:gc*`), in rounds of both apps on a VM where the gap shows.

## What was not measured

- **Electron Grace's click on the screen's clock**, after three tries: the click landed on "Open in VS Code" by the script's own first step, then on a row's tag chip, which takes no click, then found no "Expand feature-1.feature" button by that name. To settle it: click the row's label button, and find the chevron through its row (`data-key`), not by its name. That half is no longer in the bench.
- **Any of this on a machine with a graphics card**, or with more than four threads.
- **The share of each kind of thread** in the stalls, and whether the pool's threads are the ones that draw.
