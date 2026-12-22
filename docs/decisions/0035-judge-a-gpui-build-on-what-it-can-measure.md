---
status: accepted
date: 2026-12-22
decision-makers: Tusquito
---

# Judge a GPUI build's bench on what it can measure

## Context and Problem Statement

`bench/limits.json` holds Electron Grace's numbers ([ADR 0023](0023-run-lightly-as-a-release-requirement.md)), and the cut-over release is judged against them and against the last Electron release ([ADR 0031](0031-move-grace-to-rust-and-gpui.md)). Some measures cannot be taken of GPUI Grace, or mean something else there: `page.*` reads the DOM and the JS heap, and `smooth.*.frame` and `smooth.run.fps` come from the gap between two frames, while GPUI Grace draws only when something changed. How does the bench judge a GPUI build? The owner answered question 7 of the [P6 plan](../plans/2026-12-12-gpui-p6-cut-over.md) on 2026-12-12, taking the planning session's recommendation ("Approve all").

## Considered Options

1. (a) On a GPUI build, a `.frame` measure is the longest time the window took to answer, measured from outside, and `smooth.run.fps` goes with its limits.
2. (b) The names' first meaning, the gap between two frames and the frames a second, with Grace drawing every screen refresh while the bench measures.

## Decision Outcome

Chosen: option 1. Option 2 measures a Grace that draws more than the one a person runs.

- The `page.*` measures and their 8 limits go at the cut-over, as ADR 0031 said. The limits go now; until the cut-over the values of an Electron build are shown and not judged.
- `idle.wakeups.minimised` is judged against 5 a second, as ADR 0031 said, on every machine. `idle.wakeups.gpu` stays reported.
- On a GPUI build, `smooth.<action>.<state>.paint` is the time from the input to the first frame drawn after it. `smooth.<action>.<state>.frame` and `smooth.run.frame` are the longest time the window's thread took to answer a message during the action or the run: a `WM_NULL` sent in a loop from outside, as the [P2 exit check](../checks/2026-11-10-gpui-p2-exit.md) measured VL-26 to VL-29. That is what a long gap between two frames meant in Electron Grace: the window not answering.
- `smooth.run.fps` and its two limits go: GPUI Grace draws when something changed, not at the screen's rate.
- A `.frame` row of a GPUI build against an Electron one is judged on its limit alone, never as better or worse: there is no comparison between a gap and an answer time. The `.paint` rows are compared as any measure, which narrows ADR 0031's "not with the last Electron release".

The other limits stay Electron Grace's numbers: GPUI Grace must be within them, and lowering them to its own numbers is an ordinary commit after the release.

### Consequences

- Good: the cut-over release is judged on numbers that mean something for both builds.
- Good: a timer or redraw that wakes a minimised GPUI Grace now fails a limit.
- Bad: nothing compares the longest stall of a GPUI release with the last Electron one.
- Bad: Electron Grace was never held to the wake-ups limit and was measured at 8.7 a second (P2 exit check), so a release benchmark of an Electron build now misses it, and needs the owner's `Decision: go`.
