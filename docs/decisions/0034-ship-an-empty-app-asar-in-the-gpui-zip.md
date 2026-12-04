---
status: accepted
date: 2026-12-04
decision-makers: Tusquito
---

# Ship an empty `resources\app.asar` in the GPUI zip

## Context and Problem Statement

GPUI Grace keeps the updater's contract of [ADR 0019](0019-update-the-zip-install-from-github-releases.md) ([ADR 0031](0031-move-grace-to-rust-and-gpui.md)): the last Electron release installs the first GPUI release with its own updater. Electron Grace's updater, after it unpacks a release, refuses it unless `Grace.exe` and `resources\app.asar` exist in the unpacked folder ([app updates spec](../specs/2026-10-28-app-updates.md) R8.4). The check is `promises.access` from `original-fs` on each path, existence only (`src/main/updates/fetchZip.ts`), unchanged since `1fcfb78`, so an empty file passes it in `1.0.0-rc.6` to `1.0.0-rc.9`. `1.0.0-rc.4` and `1.0.0-rc.5` read the folder through Electron's asar-aware `node:fs` and cannot install any release ([#131](https://github.com/hpagniez/grace/issues/131)). Electron Grace's own switch tests already make their stand-in installs with an empty `app.asar`.

GPUI Grace has no `app.asar`: its zip, laid out by `npm run package:gpui`, holds `Grace.exe` and `resources\` with the JRE, `karate.jar`, `listener.jar`, `licenses\` and `app-files.json`. As laid out, no released Electron Grace can update to it. ADR 0019's contract list does not name `app.asar`; the spec's R8.4 does. How does an Electron install reach GPUI Grace? Tracked in [#284](https://github.com/hpagniez/grace/issues/284), plan [docs/plans/2026-12-04-gpui-p5-updates-release.md](../plans/2026-12-04-gpui-p5-updates-release.md).

## Considered Options

1. (a) An empty `resources\app.asar` in every GPUI zip, and the Rust updater keeps R8.4's check of `Grace.exe` and `resources\app.asar`.
2. (a′) An empty `resources\app.asar` in every GPUI zip for Electron Grace's updater only; the Rust updater checks `Grace.exe` and `resources\app-files.json` and never reads the marker.
3. (b) A bridge Electron release whose updater checks something else.

## Decision Outcome

Chosen: option 2, (a′), answered by the owner on 2026-12-04, who took the planning session's recommendation ("lgtm").

- **The marker.** Every GPUI zip holds `resources\app.asar`, an empty file. `app-files.json` lists the folder's top-level names, so it does not change. The package step writes it (P5 plan, slice 10), and its test checks the zip holds it, empty.
- **The Rust check.** GPUI Grace's updater, after it unpacks a release, requires `Grace.exe` and `resources\app-files.json`, which every Electron release since the updater and every GPUI release holds. It never reads `app.asar`: a test passes it on an unpacked GPUI release with the marker and without it, and on an Electron release (P5 plan, slice 4).
- **Proof on Electron's side.** `1.0.0-rc.9`'s own `unpack` and `startSwitch`, run under Vitest against the GPUI zip, pass with the marker (P5 plan, slice 10).
- **How it stands to ADR 0019.** It adds one file to the zip's layout. It changes nothing else of the contract: the tag, the asset name, the app at the zip's root, `app-files.json` as the mark of a Grace folder, `update-result.json`, `plan.json`, the `started` and `switching` files, the backups and the `updates` key stay as ADR 0019 set them.
- **When the marker can go.** Once no Electron Grace can be the one updating: every install that runs Electron Grace has updated to a GPUI release, or is no longer supported. The cut-over release (guide R10) is the first GPUI release such an install can reach, so the marker stays at least in it and in every later release an Electron install may pick. From the first stable release, `1.0.0`, ADR 0019's rule that every version reads the data of every earlier stable version holds as well. Removing the marker is a new record, which says which Electron installs it strands.

Why not the others:

- Option 1 makes the marker part of what GPUI Grace itself requires, so every GPUI release carries it for GPUI's sake too, a shim that outlives Electron Grace, which AGENTS.md's "No backward compatibility" otherwise forbids.
- Option 3 strands every Electron install that has not first updated to the bridge release, and it changes the contract, which itself needs a record.

### Consequences

- Good: `1.0.0-rc.6` to `1.0.0-rc.9`, and any later Electron release, update to GPUI Grace in one click, with nothing changed in their code.
- Good: GPUI Grace's own check reads a file its builds hold for their own reason, so the marker can go without touching the Rust updater.
- Neutral: an empty file in every GPUI install, 0 bytes.
- Bad: a file that means nothing to GPUI Grace, and a record to write before it can go.
- Neutral: `1.0.0-rc.4` and `1.0.0-rc.5` still cannot update to anything (#131); people on them download a release by hand, as before.
