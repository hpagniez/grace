// `npm run bench`: measures a packaged Grace exe, or two to compare, and writes bench.json and bench.md
// (docs/specs/2026-10-31-light-and-fast.md, R2).
//
//   node bench/bench.mjs [--b <exe>] [--a <exe>] [--a-zip <zip>] [--b-zip <zip>] [--label-a <text>] [--label-b <text>]
//                        [--release] [--rounds <n>] [--out <dir>] [--watch]
//   node bench/bench.mjs --limits-from <bench.json> --commit <sha>
//
// B is the build under test (out/Grace-win32-x64/Grace.exe unless given), A the one it is compared with. Rounds run
// after one warm-up per build and alternate between the builds. Release mode adds the fresh-profile start, the minimised
// idle CPU and the 10,000-test project, and needs bench/limits.json. A worse number never fails the bench; only a failure
// to measure does (exit 1). The windows open on the first screen that is not the main one, when there is one.
// A GPUI build (ADR 0031; no resources/app.asar, or the empty one of ADR 0034) is started without Playwright
// (gpui.mjs), with the 2,000-test project open as Electron Grace is, and read through its probes: the size, start, tree,
// idle, wake-up, run and smooth measures, its minimised ones in every mode (migration guide R7, ADR 0035). It is driven
// by real input from grace-drive, built first with cargo; its controls are located once per build, on a start that is
// never measured.
// `--watch`, for GPUI builds, takes the start and idle measures with watch mode on for that project
// (docs/specs/2026-11-03-watch-mode.md, Cost).
// `--split <names>` finds why a measure reads what it does, in place of the bench: each round does each named split of
// Run all in turn on each build (split.mjs `RUNS` and `OTHERS`; `@10k` after a name for the 10,000-test project), and the
// figures go to split.json and bench.md. It judges nothing, and with `--release` it takes that mode's 5 rounds.
// `--limits-from` measures nothing: it turns the rounds of a release-mode bench.json of build B into bench/limits.json.
import { execFileSync, spawn } from "node:child_process";
import { once } from "node:events";
import {
  existsSync,
  mkdirSync,
  mkdtempSync,
  readFileSync,
  rmSync,
  statSync,
  writeFileSync,
} from "node:fs";
import os from "node:os";
import path from "node:path";
import { setTimeout as sleep } from "node:timers/promises";
import { parseArgs } from "node:util";
import { writeBigProject } from "../e2e/big-project.ts";
import { startApp, startTimes } from "./app.mjs";
import {
  checkNoA11y,
  isGpui,
  locateControls,
  measureRun,
  runHelper,
  smoothActions,
  startGpui,
  startPing,
} from "./gpui.mjs";
import { judge, makeLimits } from "./judge.mjs";
import { MEASURES, RUN_PHASE } from "./measures.mjs";
import {
  clickToPaint,
  finishedLagMs,
  framesDuring,
  instrument,
  lastTestExit,
  newestEventsFile,
  pageStats,
  scrollTree,
  TREE,
} from "./probes.mjs";
import { markdown } from "./report.mjs";
import {
  answers,
  detailsRegion,
  drawing,
  firstFrame,
  gcStats,
  held,
  javaArgs,
  parseSplits,
  RUNS,
  splitTable,
  threadCpu,
} from "./split.mjs";
import { median, order } from "./stats.mjs";
import {
  folderMB,
  minimise,
  sample,
  screens,
  splitTree,
  startSampler,
  threads,
  waitForQuiet,
  wakeups,
  windowSpot,
} from "./system.mjs";

/** @typedef {import("./judge.mjs").Report} Report */
/** @typedef {import("./judge.mjs").Values} Values */
/** @typedef {import("@playwright/test").Page} Page */
/** @typedef {import("./app.mjs").App} App */
/** @typedef {{ dir: string, rows: number }} Project `rows`: the tree's as it opens, its features closed (#224). */

/** The machine the limits are measured on (docs/specs/2026-10-31-light-and-fast.md, R5.2), and the screen the bench uses there. */
const REFERENCE_MACHINE = "Windows 11 Pro, Ryzen 7 5800X, 32 GB, second screen 2560x1440 at 59 Hz";

/** Idle: settle for 20 s after the start, then take the CPU over 60 s. */
const SETTLE_MS = 20_000;
const IDLE_CPU_MS = 60_000;
/** After minimising, the window's change of state is over before the CPU is counted. */
const MINIMISE_SETTLE_MS = 2_000;
/** How long the tree may take to hold the project (the dry run of 10,000 tests is slow). */
const TREE_LOAD_MS = 120_000;
/** Run all gets 30 minutes, the probes included; a run that takes longer cannot be measured. */
const RUN_LIMIT_MS = 30 * 60_000;
/** A run that has not started a minute after the click never will: the build cannot be driven. */
const RUN_START_MS = 60_000;
/** The helper that drives GPUI Grace's window (`crates/grace-e2e/src/bin/grace-drive.rs`), built by `buildDrive`. */
const DRIVE = path.resolve(import.meta.dirname, "..", "target", "release", "grace-drive.exe");

const NODE = "[data-testid=tree-node]";
const TEST_ROWS = `${NODE}[data-kind=scenario], ${NODE}[data-kind=row]`;
const TOP = `${NODE}[data-key="d:tests"]`;
const tab = (/** @type {string} */ id) => ({ sel: `[data-testid=tab-${id}]` });
const selected = (/** @type {{ sel: string, index?: number }} */ of) => ({
  attr: "aria-selected",
  of,
});

const log = (/** @type {string} */ msg) =>
  console.error(`[bench ${new Date().toTimeString().slice(0, 8)}] ${msg}`);
const round1 = (/** @type {number} */ n) => Math.round(n * 10) / 10;

/**
 * What is running that must not outlive the bench: apps and samplers (anything with a `stop` and a `pid`). An entry
 * leaves only once its stop has settled, so a signal during a stop still finds it.
 * @type {Set<{ pid: number | undefined, stop(...args: any[]): Promise<unknown> }>}
 */
const live = new Set();
/** Pids of apps spawned whose start has not returned yet: nothing to `stop` yet, but a process to kill. */
const starting = new Set();
/** @type {string | null} */
let workDir = null;
/** Where every window opens: chosen once per bench run, so each start draws on the same screen. */
let windowAt = { x: 40, y: 40 };

let dataCount = 0;
/** A data folder for one start, inside the work folder: removing that one folder removes them all. */
const freshDir = () => path.join(/** @type {string} */ (workDir), `data-${++dataCount}`);

/** Kills the trees of `pids` and waits. Synchronous, for a process that is about to exit. */
function killNow(/** @type {(number | undefined)[]} */ pids) {
  const list = pids.filter((p) => p !== undefined);
  if (!list.length) return;
  try {
    execFileSync("taskkill", ["/F", "/T", ...list.flatMap((p) => ["/PID", String(p)])], {
      stdio: "ignore",
      windowsHide: true,
    });
  } catch {
    // a process that is already gone
  }
}

/** What an exit that skipped `cleanup` (a crash, `process.exit`) leaves; `taskkill` also needs the root alive, so this is the last resort. */
const owned = () => [...starting, ...[...live].map((x) => x.pid)];

/** Removes the folder of the projects and data; best effort, as Windows may still hold a file of a process just killed. */
function removeWork() {
  if (!workDir) return;
  // Synchronous, so it works in an exit handler; rmSync's own retries do not wait, so wait here, up to 10 s.
  for (let tries = 0; ; tries++) {
    try {
      return rmSync(workDir, { recursive: true, force: true });
    } catch (e) {
      if (tries === 40)
        return console.error(`could not remove ${workDir}: ${/** @type {Error} */ (e).message}`);
      Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0, 250);
    }
  }
}

/** Stops what is still running and removes the projects. Safe to call twice, and never rejects. */
async function cleanup() {
  killNow([...starting]); // an app still starting has no `stop` yet
  await Promise.allSettled([...live].map((x) => x.stop().then(() => live.delete(x))));
  removeWork();
}

// The last line of defence: whatever the bench still owns when the process exits is killed, whatever the reason.
process.on("exit", () => {
  killNow(owned());
  removeWork();
});

/** An error nobody caught, or a signal: clean up, then exit with 1. Once only. */
let dying = false;
function die(/** @type {string} */ why) {
  if (dying) return;
  dying = true;
  console.error(why);
  process.exitCode = 1;
  cleanup().finally(() => process.exit(1));
}

/** @returns {Promise<App>} */
async function launch(
  /** @type {string} */ exe,
  /** @type {Parameters<typeof startApp>[1]} */ opts,
) {
  /** @type {number | undefined} */
  let pid;
  try {
    const app = await startApp(exe, {
      ...opts,
      at: windowAt,
      onSpawn: (p) => starting.add((pid = p)),
    });
    live.add(app);
    return app;
  } finally {
    // A failed start has stopped what it spawned before it rejected.
    if (pid !== undefined) starting.delete(pid);
  }
}

/**
 * Starts a GPUI build on `project`, its window where the bench puts Electron Grace's, and waits for its tests tree.
 * @returns {Promise<Awaited<ReturnType<typeof startGpui>>>}
 */
async function launchGpui(
  /** @type {string} */ exe,
  /** @type {{ project: string, dataDir?: string, watch?: boolean }} */ opts,
) {
  /** @type {number | undefined} */
  let pid;
  try {
    const app = await startGpui(exe, {
      ...opts,
      at: windowAt,
      onSpawn: (p) => starting.add((pid = p)),
    });
    live.add(app);
    return app;
  } finally {
    if (pid !== undefined) starting.delete(pid);
  }
}

/** Builds `grace-drive` in release, as GPUI Grace is; fails when it is still missing. */
function buildDrive() {
  log("building grace-drive");
  execFileSync(
    "cargo",
    ["build", "--release", "--locked", "-p", "grace-e2e", "--bin", "grace-drive"],
    {
      stdio: ["ignore", "inherit", "inherit"],
    },
  );
  if (!existsSync(DRIVE)) throw new Error(`${DRIVE} is missing after cargo build`);
}

const drive = (/** @type {string[]} */ args) => runHelper([DRIVE], args);

let pings = 0;
/** The longest answer of each ping that has ended and when it was asked, for `--split`. */
/** @type {{ at: number, ms: number }[]} */
const longest = [];
/** Times the answers of the window of `pid` until what it gives is called, which gives the longest in ms. */
async function ping(/** @type {number} */ pid) {
  const stopFile = path.join(/** @type {string} */ (workDir), `ping-${++pings}`);
  const helper = await startPing([DRIVE], pid, stopFile);
  live.add(helper);
  return async () => {
    try {
      const ms = await helper.stop();
      longest.push({ at: helper.at(), ms });
      return ms;
    } finally {
      live.delete(helper);
    }
  };
}

/** Where `locate` found the controls, by build. */
const located = new Map();

/**
 * Where the controls the bench clicks are on `exe`'s window: read once per build (`gpui.mjs` `locateControls`), on a
 * start of its own on the 2,000-test project that is never measured, with the window where every measured start puts it.
 * @returns {Promise<import("./gpui.mjs").Controls>}
 */
async function locateOnce(/** @type {string} */ exe, /** @type {string} */ project) {
  const known = located.get(exe);
  if (known) return known;
  const app = await launchGpui(exe, { project, dataDir: freshDir() });
  try {
    const controls = await locateControls(app, drive);
    log(`the controls are at ${JSON.stringify(controls)}`);
    located.set(exe, controls);
    return controls;
  } finally {
    await halt(app);
  }
}

/**
 * The Run and Smooth groups on one project for a GPUI build, as `interactive` takes them of Electron Grace: a start of
 * its own with the tree shown, the actions idle, then Run all with the sampler on and the same actions during it
 * (`gpui.mjs` `smoothActions`, `measureRun`). `tag` suffixes every id (`@10k`). `plan` is the split's, and `watch` gets
 * what a split reads beside the figures.
 * @param {string} exe
 * @param {Project} project
 * @param {string} tag
 * @param {import("./gpui.mjs").Controls} controls
 * @param {import("./split.mjs").Plan} [plan]
 * @param {ReturnType<typeof runWatch>} [watch]
 * @returns {Promise<Values>}
 */
async function interactiveGpui(exe, { dir }, tag, controls, plan = RUNS.bench, watch) {
  const app = await launchGpui(exe, { project: dir, dataDir: freshDir() });
  const hands = { drive, ping: plan.timed ? ping : async () => async () => 0 };
  try {
    const idle = plan.idle ? await smoothActions(app, hands, { state: "idle", controls }) : {};
    await watch?.before(app);
    const run = await measureRun(app, {
      ...hands,
      runAll: controls.runAll,
      during: async () => {
        if (plan.hidden) await watch?.hidden(app);
        return smoothActions(app, hands, {
          state: "run",
          controls,
          only: plan.run,
          stay: plan.stay,
        });
      },
      startSampler: (pid) => {
        const sampler = startSampler(pid, undefined, watch?.sample);
        live.add(sampler);
        const stop = () => sampler.stop().finally(() => live.delete(sampler));
        return { ready: sampler.ready, stop };
      },
      eventsFile: () => newestEventsFile(app.dataDir, dir),
      lastExit: lastTestExit,
      alive: isAlive,
      limitMs: RUN_LIMIT_MS,
    });
    await watch?.after(app, newestEventsFile(app.dataDir, dir), app.probes.all);
    return Object.fromEntries(Object.entries({ ...idle, ...run }).map(([id, v]) => [id + tag, v]));
  } finally {
    await halt(app);
  }
}

/** Stops `app`. A failure is reported and fails the bench at the end, but never hides the error that got us here. */
async function halt(/** @type {App} */ app, /** @type {{ keepData?: boolean }} */ opts = {}) {
  await app.stop(opts).then(
    () => live.delete(app), // only once it is gone: a signal during the stop must still find it
    (e) => {
      console.error(`could not stop the app: ${e.message}`);
      process.exitCode = 1;
    },
  );
}

/**
 * One start on `dataDir` (a fresh folder when not given): paint and tree times, null when the build shows no tree. A GPUI
 * build with `watch` is started with watch mode on, and stopped once it is.
 */
async function starts(
  /** @type {string} */ exe,
  /** @type {string} */ project,
  dataDir = freshDir(),
  gpui = false,
  watch = false,
) {
  if (gpui) {
    // its first frame and its tree are the probes'
    const app = await launchGpui(exe, { project, dataDir, watch });
    await halt(app, { keepData: true });
    checkNoA11y(app);
    return { dataDir: app.dataDir, paintMs: app.paintMs, treeMs: app.treeMs };
  }
  const app = await launch(exe, { project, dataDir, cdp: true });
  try {
    const times = await startTimes(app).catch((e) => {
      log(`no start times: ${e.message}`);
      return { paintMs: null, treeMs: null };
    });
    return { dataDir: app.dataDir, ...times };
  } finally {
    await halt(app, { keepData: true });
  }
}

/** CPU time the tree has used in all, app and Java. */
const cpu = (/** @type {Awaited<ReturnType<typeof sample>>} */ s) => s.app.cpuMs + s.java.cpuMs;

/**
 * Idle on `dataDir` with no CDP: memory after 20 s, then the CPU over 60 s shown and, in release mode or for a GPUI
 * build, minimised, with the wake-ups of the tree's threads over that minute (ADR 0031). A GPUI build's 20 s start once
 * its tree shows, Electron Grace's at the spawn; with `watch`, once watch mode is on too.
 */
async function idle(
  /** @type {string} */ exe,
  /** @type {string} */ project,
  /** @type {string} */ dataDir,
  /** @type {boolean} */ release,
  gpui = false,
  watch = false,
) {
  const app = gpui
    ? await launchGpui(exe, { project, dataDir, watch })
    : await launch(exe, { project, dataDir, cdp: false });
  try {
    await sleep(SETTLE_MS);
    const first = await sample(app.pid);
    /** @type {Values} */
    const out = { "idle.memory": round1(first.app.privateMB + first.java.privateMB) };
    await sleep(IDLE_CPU_MS);
    out["idle.cpu.shown"] = cpu(await sample(app.pid)) - cpu(first);
    if (release || gpui) {
      await minimise(app.pid);
      await sleep(MINIMISE_SETTLE_MS);
      const before = await sample(app.pid);
      // a reading takes seconds: the span runs from the middle of one to the middle of the next
      const read = async () => {
        const from = Date.now();
        const all = await threads(app.pid);
        return { all, at: (from + Date.now()) / 2 };
      };
      const first = await read();
      await sleep(IDLE_CPU_MS);
      const last = await read();
      out["idle.cpu.minimised"] = cpu(await sample(app.pid)) - cpu(before);
      const woke = wakeups(first.all, last.all, (last.at - first.at) / 1000);
      out["idle.wakeups.minimised"] = woke.own;
      out["idle.wakeups.gpu"] = woke.gpu;
    }
    if ("probes" in app) checkNoA11y(/** @type {Awaited<ReturnType<typeof startGpui>>} */ (app));
    return out;
  } finally {
    await halt(app);
  }
}

/** The run's outcome as the page shows it ("" until a run starts). */
const outcome = (/** @type {Page} */ page) =>
  page.evaluate(
    () => document.querySelector("[data-testid=run-outcome]")?.textContent?.trim() ?? "",
  );

/** Waits until the outcome reads like `pattern`; a timeout is the caller's failure to measure. */
const waitForOutcome = (
  /** @type {Page} */ page,
  /** @type {RegExp} */ pattern,
  timeout = RUN_LIMIT_MS,
) =>
  page.waitForFunction(
    (source) =>
      new RegExp(source).test(
        document.querySelector("[data-testid=run-outcome]")?.textContent?.trim() ?? "",
      ),
    pattern.source,
    { timeout, polling: 250 },
  );

/**
 * Clicks Run all and waits until the run has started: null once it has, else why not (no button to click in 30 s, or no
 * run a minute after the click). Any other error, such as a page that crashed, is the caller's failure to measure.
 * @param {Page} page
 * @returns {Promise<string | null>}
 */
async function startRun(page) {
  const timedOut = (/** @type {any} */ e, /** @type {string} */ why) => {
    if (e?.name !== "TimeoutError") throw e;
    return why;
  };
  try {
    await page.getByTestId("run-all-button").click({ timeout: 30_000 });
  } catch (e) {
    return timedOut(e, "no Run all button to click in 30 s");
  }
  try {
    await waitForOutcome(page, /^(Running|Finished|Cancelled|Run failed)/, RUN_START_MS);
    return null;
  } catch (e) {
    return timedOut(e, `Run all did not start in ${RUN_START_MS / 1000} s`);
  }
}

/**
 * Waits for the tree to hold at least `expected` rows, the project's folders and features, and gives its row count. A
 * build whose tree never does (it reads differently) gives the rows it has after 2 minutes, and the probes read null
 * rather than the bench waits for ever.
 */
async function treeRows(/** @type {Page} */ page, /** @type {number} */ expected) {
  // A virtual list draws only the rows in view and says how many there are in data-rows.
  const rows = () =>
    page
      .evaluate(
        ([box, node]) =>
          Number(/** @type {HTMLElement | null} */ (document.querySelector(box))?.dataset.rows) ||
          document.querySelectorAll(node).length,
        [TREE, NODE],
      )
      .catch(() => 0); // the page may be mid-navigation at first
  const until = Date.now() + TREE_LOAD_MS;
  let count = await rows();
  while (count < expected && Date.now() < until) {
    await sleep(250);
    count = await rows();
  }
  if (count < expected)
    log(`the tree has ${count} rows, not ${expected}, after ${TREE_LOAD_MS / 1000} s`);
  return count;
}

/**
 * The four actions of the Smooth group, in the state `state` ("idle" or "run"): select a test, close then open the top
 * folder (the open is measured), scroll the tree, open the HTTP tab and go back to Console. A probe that finds nothing
 * to act on reads null, and so does its frame. In a run, an action starts only while the run is still going: one that
 * never got to start reads null. `index` is the test row to select, one that is not selected already, or the click
 * would time nothing.
 * @param {Page} page
 * @param {{ state: "idle" | "run", index: number, total: number, plan?: import("./split.mjs").Plan }} opts `total` is the tree's rows with its folders and first feature open; `plan` a split's.
 * @returns {Promise<Values>}
 */
async function smoothProbes(page, { state, index, total, plan = RUNS.bench }) {
  /** @type {Values} */
  const got = {};
  for (const action of ["select", "expand", "http"]) got[`smooth.${action}.${state}.paint`] = null;
  for (const action of ["select", "expand", "http", "scroll"])
    got[`smooth.${action}.${state}.frame`] = null;
  const going = async (/** @type {import("./split.mjs").Action} */ action) =>
    state === "idle" || (plan.run.includes(action) && (await outcome(page)).startsWith("Running"));
  const timed = async (
    /** @type {string} */ action,
    /** @type {() => Promise<number | null>} */ act,
  ) => {
    if (!plan.timed) return void (await act());
    /** @type {number | null} */
    let paint = null;
    const { frameMs } = await framesDuring(page, async () => {
      paint = await act();
    });
    if (paint === null) return;
    got[`smooth.${action}.${state}.paint`] = paint;
    got[`smooth.${action}.${state}.frame`] = frameMs;
  };

  const row = { sel: TEST_ROWS, index };
  if (await going("select"))
    await timed("select", () => clickToPaint(page, { ...row, label: true }, selected(row)));
  if (await going("expand")) {
    const toggle = { sel: `${TOP} button` };
    await clickToPaint(page, toggle, { rows: "tree", under: 10 });
    await timed("expand", () => clickToPaint(page, toggle, { rows: "tree", atLeast: total }));
  }
  if (await going("scroll")) got[`smooth.scroll.${state}.frame`] = (await scrollTree(page)).frameMs;
  if (await going("http")) {
    await timed("http", () => clickToPaint(page, tab("http"), selected(tab("http"))));
    if (state === "idle" || !plan.stay)
      await clickToPaint(page, tab("console"), selected(tab("console")));
  }
  return got;
}

/**
 * The Run group, the Smooth group and the Page group on one project: start with CDP, probe idle, Run all with the
 * sampler on and the same probes during it. A Run all that cannot be started reads null for every run figure (the
 * idle ones stand). `tag` suffixes every id (`@10k`). `plan` and `watch` are a split's, as for `interactiveGpui`.
 * @param {string} exe
 * @param {Project} project
 * @param {string} tag
 * @param {import("./split.mjs").Plan} [plan]
 * @param {ReturnType<typeof runWatch>} [watch]
 * @returns {Promise<Values>}
 */
async function interactive(exe, { dir, rows }, tag, plan = RUNS.bench, watch) {
  const app = await launch(exe, { project: dir, dataDir: freshDir(), cdp: true });
  /** @type {Values} */
  const out = {};
  const put = (/** @type {string} */ id, /** @type {number | null} */ v) => (out[id + tag] = v);
  /** @type {ReturnType<typeof startSampler> | null} */
  let sampler = null;
  try {
    const page = /** @type {Page} */ (app.page);
    const cdp = /** @type {import("@playwright/test").CDPSession} */ (app.cdp);
    await treeRows(page, rows);
    // A test to select (#224 R2.1): a click on a feature's name opens it, and never closes the open one of a base build.
    await page.locator(`${NODE}[data-kind=feature]`).first().locator("button").nth(1).click();
    const total = await treeRows(page, rows + 1);
    await instrument(page); // before Run all: the watch on "Finished" starts here
    if (plan.idle)
      for (const [id, v] of Object.entries(
        await smoothProbes(page, { state: "idle", index: 4, total, plan }),
      ))
        put(id, v);
    const open = await pageStats(cdp);
    put("page.nodes.open", open.nodes);
    put("page.heap.open", open.heapMB);

    await watch?.before(app);
    sampler = startSampler(app.pid, undefined, watch?.sample);
    live.add(sampler);
    await sampler.ready; // its PowerShell is slow to start, and a run is short
    const clickedAt = Date.now();
    const left = () => Math.max(1, RUN_LIMIT_MS - (Date.now() - clickedAt)); // a timeout of 0 is none
    const over = /^(Finished|Cancelled|Run failed)/;
    // A build the bench cannot drive (an older base, a renamed test id) gives no run figures, not a failed bench.
    const notStarted = await startRun(page);
    if (notStarted) {
      log(`${notStarted}: every run figure${tag && ` ${tag}`} reads null this round`);
      for (const id of RUN_PHASE) put(id, null);
      return out;
    }
    // The same probes as idle, now while Karate runs; each one that cannot start before the run ends reads null.
    const probeAndWait = async () => {
      if (plan.hidden) await watch?.hidden(app);
      for (const [id, v] of Object.entries(
        await smoothProbes(page, { state: "run", index: 5, total, plan }),
      ))
        put(id, v);
      await waitForOutcome(page, over, left());
    };
    const running = (await outcome(page)).startsWith("Running");
    const frames =
      running && plan.timed
        ? await framesDuring(page, probeAndWait)
        : await probeAndWait().then(() => null);
    const end = await outcome(page);
    if (end !== "Finished") throw new Error(`Run all ended as "${end}", not Finished`);
    // The sampler ignores a root that exits mid-run and keeps its figures so far: that is not a measurement.
    if (!isAlive(app.pid)) throw new Error("the app exited during Run all");

    const peaks = await sampler.stop().finally(() => live.delete(sampler));
    put("run.memory.app", peaks.appPeakMB);
    put("run.memory.java", peaks.javaPeakMB);
    put("run.cpu.app", peaks.appCpuMs);
    put("run.cpu.java", peaks.javaCpuMs);
    put("run.finishedLag", await finishedLagMs(page, newestEventsFile(app.dataDir, dir)));
    put("smooth.run.fps", frames?.fps ?? null);
    put("smooth.run.frame", frames?.frameMs ?? null);
    const after = await pageStats(cdp);
    put("page.nodes.run", after.nodes);
    put("page.heap.run", after.heapMB);
    await watch?.after(app, newestEventsFile(app.dataDir, dir));
    return out;
  } finally {
    if (sampler && live.has(sampler))
      await sampler
        .stop()
        .then(
          () => {},
          () => {},
        )
        .finally(() => live.delete(sampler));
    await halt(app);
  }
}

/** Signal 0 only asks whether the process exists; EPERM means it does. */
function isAlive(/** @type {number} */ pid) {
  try {
    process.kill(pid, 0);
    return true;
  } catch (e) {
    return /** @type {any} */ (e).code === "EPERM";
  }
}

/**
 * One round of one build: the starts, idle, then Run all on the 2,000-test project, and in release mode on the 10,000-test one.
 * @param {string} exe
 * @param {{ small: Project, large: Project | null }} projects
 * @param {boolean} release
 * @param {boolean} [gpui]
 * @param {boolean} [watch]
 * @returns {Promise<Values>}
 */
async function measureRound(exe, { small, large }, release, gpui = false, watch = false) {
  /** @type {Values} */
  const values = {};
  /** @type {string | undefined} */
  let dataDir;
  try {
    const fresh = await starts(exe, small.dir, undefined, gpui, watch);
    dataDir = fresh.dataDir;
    if (release) {
      values["start.paint.fresh"] = fresh.paintMs;
      values["start.tree.fresh"] = fresh.treeMs;
    }
    const reused = await starts(exe, small.dir, dataDir, gpui, watch);
    values["start.paint.reused"] = reused.paintMs;
    values["start.tree.reused"] = reused.treeMs;
    Object.assign(values, await idle(exe, small.dir, dataDir, release, gpui, watch));
  } finally {
    if (dataDir) rmSync(dataDir, { recursive: true, force: true, maxRetries: 20, retryDelay: 250 });
  }
  if (gpui) {
    // no page measures, and no frame rate: they are Electron Grace's (ADR 0035). With watch mode on, the start and
    // idle ones only
    if (watch) return values;
    const controls = await locateOnce(exe, small.dir);
    Object.assign(values, await interactiveGpui(exe, small, "", controls));
    if (large) Object.assign(values, await interactiveGpui(exe, large, "@10k", controls));
    return values;
  }
  Object.assign(values, await interactive(exe, small, ""));
  if (large) Object.assign(values, await interactive(exe, large, "@10k"));
  return values;
}

/** The Java of each split run, by build and project: what the `java` split starts again. */
const javas = new Map();

/**
 * What a split reads beside a run's figures, handed to `interactive` and `interactiveGpui`: each thread's CPU over the
 * run, every sample of the sampler, what the run's Java says of its heap, what held Grace's thread, and how long the run
 * took. `values` has them once `after` is done, `timeline` every sample.
 * @param {string} key the build and project, for `javas`
 * @param {import("./split.mjs").Plan} plan
 */
function runWatch(key, plan) {
  /** @type {Values} */
  const values = {};
  /** @type {{ at: number, app: number[], java: number[], javas: number }[]} */
  const timeline = [];
  /** @type {ReturnType<typeof gcStats>} */
  let java = null;
  /** @type {Awaited<ReturnType<typeof threads>>} */
  let was = [];
  const put = (/** @type {string} */ group, /** @type {Record<string, number>} */ of) => {
    for (const [id, v] of Object.entries(of)) values[`${group}.${id}`] = round1(v);
  };
  /** Javas already kept to half the cores. */
  const kept = new Set();
  const javaNow = (/** @type {import("./system.mjs").Proc[]} */ procs) => {
    const file = procs.find((p) => /^java\.exe$/i.test(p.name));
    if (!file) return;
    if (plan.roomy && !kept.has(file.id)) {
      kept.add(file.id);
      const half = 2 ** Math.max(1, os.cpus().length >> 1) - 1;
      const set = `(Get-Process -Id ${file.id}).ProcessorAffinity = ${half}`;
      spawn("powershell.exe", ["-NoProfile", "-NonInteractive", "-Command", set], {
        stdio: "ignore",
        windowsHide: true,
      });
    }
    const dir = path.join(os.tmpdir(), `hsperfdata_${os.userInfo().username}`);
    try {
      java = gcStats(readFileSync(path.join(dir, String(file.id)))) ?? java;
    } catch {
      // not written yet, or gone with its Java: the last reading stands
    }
  };
  return {
    values,
    timeline,
    async before(/** @type {App} */ app) {
      was = await threads(app.pid);
      longest.length = 0;
    },
    sample(/** @type {import("./system.mjs").Proc[]} */ procs) {
      const s = splitTree(procs);
      timeline.push({
        at: Date.now(),
        app: [s.app.privateMB, s.app.cpuMs],
        java: [s.java.privateMB, s.java.cpuMs],
        javas: procs.filter((p) => /^java\.exe$/i.test(p.name)).length,
      });
      javaNow(procs);
    },
    /** What the run's Java said of its heap last. */
    jvm() {
      if (!java) return;
      javas.set(key, java);
      const { collections, gcMs, heapMB, metaspaceMB } = java;
      put("jvm", { collections, gcMs, heapMB, metaspaceMB });
    },
    /** Minimises the window until the run's Java has come and gone: nothing is drawn meanwhile. */
    async hidden(/** @type {App} */ app) {
      const from = Date.now();
      await drive(["show", String(app.pid), "minimised"]);
      for (let ran = false; ; await sleep(250)) {
        const last = timeline.at(-1);
        if (last && last.at > from && last.javas) ran = true;
        else if (ran) break;
        if (Date.now() - from > RUN_LIMIT_MS) throw new Error("the run's Java never came and went");
      }
      await drive(["show", String(app.pid), "restored"]);
    },
    async after(
      /** @type {App} */ app,
      /** @type {string | null} */ eventsFile,
      /** @type {import("./split.mjs").Mark[] | undefined} */ marks,
    ) {
      put("thread", threadCpu(was, await threads(app.pid)));
      const times = eventsFile
        ? [...readFileSync(eventsFile, "utf8").matchAll(/"timeStamp":(\d+)/g)].map((m) =>
            Number(m[1]),
          )
        : [];
      if (times.length) values["run.ms"] = Math.max(...times) - Math.min(...times);
      this.jvm();
      if (!marks) return;
      const start = timeline[0]?.at ?? 0;
      const ofRun = marks.filter((m) => m.ms >= start);
      put("draw", drawing(ofRun));
      // the marks the actions leave, in their order; the feature is opened first, idle
      const clicks = {
        select: ["select"],
        expand: ["close", "expand"],
        scroll: [],
        http: ["http", ...(plan.stay ? [] : ["console"])],
      };
      const label = (
        /** @type {string} */ state,
        /** @type {string[]} */ ids,
        /** @type {ReturnType<typeof answers>} */ got,
      ) => {
        if (ids.length !== got.length)
          return log(`${got.length} answers ${state}, not ${ids.length}`);
        for (const [i, id] of ids.entries()) {
          const { wait, build, present } = got[i];
          put(`answer.${id}.${state}`, { wait, build, present });
        }
      };
      if (plan.idle)
        label(
          "idle",
          ["feature", "select", "close", "expand", "http", "console"],
          answers(marks.filter((m) => m.ms < start)),
        );
      label(
        "run",
        plan.run.flatMap((a) => clicks[a]),
        answers(ofRun),
      );
      // the actions' pings end in turn, the run's last
      const names = [...plan.run, "run"];
      if (longest.length === names.length)
        for (const [i, { at, ms }] of longest.entries()) {
          put(`held.${names[i]}`, { ms, ...held(marks, at, ms) });
          values[`held.${names[i]}.after`] = at - start;
        }
    },
  };
}

/** How long the paint split lets a window settle between two clicks. */
const SETTLED_MS = 700;

/**
 * One click after another on a start of its own, idle then during Run all, each timed on two clocks at once: the app's
 * own, as the bench reads it, and the screen's pixels (`grace-drive watch`), which mean the same for both apps.
 * `<click>.handled` is from the input to the app taking it, `.own` what the bench reads as `.paint` (Electron Grace's from
 * the click it takes, GPUI Grace's from the input), `.first` ADR 0035's end, `.screen` from the input to the pixels.
 * `move` has the pointer jump to the control with the click, as the bench does; with `rest` it is there already.
 * @param {string} exe
 * @param {Project} project
 * @param {import("./gpui.mjs").Controls | null} located null for Electron Grace
 * @param {string} outDir where a picture of a page that failed goes
 * @returns {Promise<Values>}
 */
async function paintSplit(exe, { dir, rows }, located, outDir) {
  /** @type {Values} */
  const out = {};
  const app = located
    ? await launchGpui(exe, { project: dir, dataDir: freshDir() })
    : await launch(exe, { project: dir, dataDir: freshDir(), cdp: true });
  try {
    const gpui = located ? /** @type {Awaited<ReturnType<typeof startGpui>>} */ (app) : null;
    const page = /** @type {Page} */ (app.page);
    const click = (/** @type {{ x: number, y: number }} */ p) =>
      drive(["click", String(app.pid), String(Math.round(p.x)), String(Math.round(p.y))]);
    let controls = located;
    if (gpui) await click(/** @type {NonNullable<typeof located>} */ (located).feature);
    else {
      await treeRows(page, rows);
      // its chevron, as on GPUI Grace: a click on its name would select it, and fill the details pane. By name: the first
      // on the page need not be the first in view, and a run opens feature-1, which would move the rows under it
      await page
        .getByRole("button", { name: "Expand feature-1.feature", exact: true })
        .click({ timeout: 30_000 });
      await treeRows(page, rows + 1);
      await instrument(page);
      controls = await pageControls(app);
    }
    const c = /** @type {NonNullable<typeof located>} */ (controls);
    const details = detailsRegion(c);
    // the Console tab stops looking selected; its label never changes, which the HTTP tab's count does
    const consoleTab = {
      left: Math.round(c.console.x) - 20,
      top: Math.round(c.console.y) - 6,
      width: 40,
      height: 12,
    };
    const timed = async (
      /** @type {string} */ id,
      /** @type {{ x: number, y: number }} */ at,
      /** @type {typeof details} */ area,
      /** @type {"move" | "rest"} */ how,
      /** @type {string} */ effect,
      /** @type {any} */ done,
    ) => {
      await sleep(SETTLED_MS);
      const from = gpui?.probes.all.length ?? 0;
      if (!gpui) await page.evaluate((d) => void (/** @type {any} */ (window).bench.arm(d)), done);
      const args = [at.x, at.y, area.left, area.top, area.width, area.height].map((n) =>
        String(Math.round(n)),
      );
      const said = await drive(["watch", String(app.pid), ...args, how]);
      const [sent, shown, step] = said.split(" ").map(Number);
      out[`${id}.screen`] = shown - sent;
      out[`${id}.step`] = step;
      if (gpui) {
        const took = await gpui.probes.next(effect, from, 30_000, `${id} changed nothing`);
        const frame = await gpui.probes.next("frame", took.at + 1, 30_000, `${id} drew no frame`);
        out[`${id}.handled`] = took.ms - sent;
        out[`${id}.own`] = frame.ms - sent;
        out[`${id}.first`] = (firstFrame(gpui.probes.all, from, sent) ?? NaN) - sent;
        const [{ wait, build, present }] = answers(gpui.probes.all.slice(took.at));
        Object.assign(out, {
          [`${id}.wait`]: wait,
          [`${id}.build`]: build,
          [`${id}.present`]: present,
        });
        out[`${id}.framesBefore`] = gpui.probes.all
          .slice(from, took.at)
          .filter((m) => m.name === "frame" && m.ms >= sent).length;
      } else {
        const own = await page.evaluate(() => /** @type {any} */ (window).bench.armed);
        out[`${id}.handled`] = own.at - sent;
        out[`${id}.own`] = own.ms;
      }
    };
    const select = (
      /** @type {string} */ id,
      /** @type {number} */ i,
      /** @type {"move" | "rest"} */ how,
    ) => timed(id, c.tests[i], details, how, "selected", selected({ sel: TEST_ROWS, index: i }));
    const http = async (/** @type {string} */ id, /** @type {"move" | "rest"} */ how) => {
      await timed(id, c.http, consoleTab, how, "panel_shown", selected(tab("http")));
      await sleep(SETTLED_MS);
      await click(c.console);
    };
    await select("select.first", 0, "move");
    await select("select.second", 1, "move");
    await select("select.again", 0, "move");
    await select("select.rest", 1, "rest");
    await select("select.restAgain", 0, "rest");
    await http("http.first", "move");
    await http("http.again", "move");
    await http("http.rest", "rest");
    await click(c.runAll);
    for (
      const until = Date.now() + RUN_START_MS;
      newestEventsFile(app.dataDir, dir) === null;
      await sleep(100)
    )
      if (Date.now() > until) throw new Error("Run all did not start");
    await select("select.run", 1, "move");
    await http("http.run", "move");
    if (gpui) checkNoA11y(gpui);
    return out;
  } catch (e) {
    // what the page looked like: the click may have been on something else
    await app.page?.screenshot({ path: path.join(outDir, "paint-failed.png") }).catch(() => {});
    throw e;
  } finally {
    await halt(app);
  }
}

/**
 * Where Electron Grace's controls are on the screen, as `locateControls` gives GPUI Grace's: read from the page, whose
 * place on the screen a real pointer event tells.
 * @returns {Promise<import("./gpui.mjs").Controls>}
 */
async function pageControls(/** @type {App} */ app) {
  const page = /** @type {Page} */ (app.page);
  await page.evaluate(() => {
    const w = /** @type {any} */ (window);
    w.benchAt = new Promise((resolve) =>
      addEventListener("wheel", (e) => resolve([e.screenX - e.clientX, e.screenY - e.clientY]), {
        capture: true,
        once: true,
      }),
    );
  });
  // a notch up over the tree, which is at its top: a real event that changes nothing
  const over = [windowAt.x + 200, windowAt.y + 300].map(String);
  await drive(["wheel", String(app.pid), ...over, "1"]);
  return page.evaluate(
    async ([tests, top, tree]) => {
      const [dx, dy] = await /** @type {any} */ (window).benchAt;
      const at = (/** @type {Element | null | undefined} */ el) => {
        if (!el) throw new Error("a control is not on the page");
        const r = el.getBoundingClientRect();
        return { x: dx + r.x + r.width / 2, y: dy + r.y + r.height / 2 };
      };
      const one = (/** @type {string} */ sel) => at(document.querySelector(sel));
      // a row's label takes the click; its tag chips, in its middle when the window is narrow, take none
      const label = (/** @type {Element | undefined} */ row) =>
        at([...(row?.querySelectorAll("button") ?? [])].find((b) => !b.hasAttribute("aria-label")));
      const rows = [...document.querySelectorAll(tests)].sort(
        (a, b) => a.getBoundingClientRect().top - b.getBoundingClientRect().top,
      );
      return {
        runAll: one("[data-testid=run-all-button]"),
        feature: one("[data-testid=tree-node][data-kind=feature] button"),
        folder: one(`${top} button`),
        tests: [label(rows[0]), label(rows[1])],
        tree: at(document.querySelector(tree)?.parentElement),
        http: one("[data-testid=tab-http]"),
        console: one("[data-testid=tab-console]"),
      };
    },
    [TEST_ROWS, TOP, TREE],
  );
}

/** GPUI Grace's four actions idle, with a process on every core at Java's priority: what the machine's load adds. */
async function loadSplit(
  /** @type {string} */ exe,
  /** @type {Project} */ { dir },
  /** @type {import("./gpui.mjs").Controls} */ controls,
) {
  const app = await launchGpui(exe, { project: dir, dataDir: freshDir() });
  const burners = os
    .cpus()
    .map(() =>
      spawn(process.execPath, ["-e", "for (;;);"], { stdio: "ignore", windowsHide: true }),
    );
  try {
    for (const { pid } of burners)
      if (pid) os.setPriority(pid, os.constants.priority.PRIORITY_BELOW_NORMAL);
    await sleep(1000);
    return await smoothActions(app, { drive, ping }, { state: "idle", controls });
  } finally {
    for (const b of burners) b.kill();
    await halt(app);
  }
}

/** The Java of the last run of `key` again, its command line the same but for the output folder, with no app beside it. */
async function javaSplit(
  /** @type {string} */ exe,
  /** @type {Project} */ { dir },
  /** @type {string} */ key,
) {
  const known = javas.get(key);
  if (!known) throw new Error("the java split needs a run's split before it, on the same project");
  const watch = runWatch(key, RUNS.quiet);
  const args = javaArgs(known, freshDir());
  const java = path.join(path.dirname(path.resolve(exe)), "resources", "jre", "bin", "java.exe");
  const child = spawn(java, args, {
    cwd: dir,
    stdio: ["ignore", "pipe", "pipe"],
    windowsHide: true,
  });
  const over = once(child, "close");
  child.stdout.resume();
  child.stderr.resume();
  if (child.pid === undefined) throw (await once(child, "error"))[0];
  os.setPriority(child.pid, os.constants.priority.PRIORITY_BELOW_NORMAL);
  const sampler = startSampler(child.pid, undefined, watch.sample);
  live.add(sampler);
  try {
    const started = Date.now();
    await over;
    const peaks = await sampler.stop();
    watch.jvm();
    return {
      "run.memory.java": peaks.javaPeakMB,
      "run.cpu.java": peaks.javaCpuMs,
      "java.ms": Date.now() - started,
      ...watch.values,
    };
  } finally {
    live.delete(sampler);
    child.kill();
  }
}

/**
 * `--split`: each round does every split on each build in turn, the builds' order flipping as in the bench. The first
 * round, of the first split alone, is the warm-up. A split that fails is logged, reads nothing and fails the bench at the
 * end, but the others go on: a run takes an hour of a machine.
 * @param {string} list
 * @param {{ a: { label: string, exe: string } | null, b: { label: string, exe: string } }} builds
 * @param {{ small: Project, large: Project | null }} projects
 * @param {number} rounds
 * @param {string} outDir
 */
async function splitBench(list, builds, projects, rounds, outDir) {
  const splits = parseSplits(list);
  /** @type {import("./split.mjs").Row[]} */
  const rows = [];
  const report = {
    machine: machine(),
    builds: { a: builds.a?.label ?? null, b: builds.b.label },
    rows,
  };
  mkdirSync(outDir, { recursive: true });
  const keys = builds.a ? /** @type {const} */ (["a", "b"]) : /** @type {const} */ (["b"]);
  for (let round = 0; round <= rounds; round++)
    for (const key of round % 2 ? keys : [...keys].reverse())
      for (const { id, name, large } of round ? splits : splits.slice(0, 1)) {
        const { exe } = /** @type {{ exe: string }} */ (builds[key]);
        const gpui = isGpui(exe);
        if (name === "load" && !gpui) continue; // its `.frame` is GPUI Grace's own
        const project = /** @type {Project} */ (large ? projects.large : projects.small);
        const of = `${key}${large ? "@10k" : ""}`;
        const { load } = await waitForQuiet();
        log(`round ${round} of ${rounds}, build ${key}, ${id}, machine load ${round1(load)}%`);
        try {
          const controls = gpui ? await locateOnce(exe, projects.small.dir) : null;
          /** @type {Values} */
          let values;
          /** @type {ReturnType<typeof runWatch>["timeline"] | undefined} */
          let timeline;
          if (name === "paint") values = await paintSplit(exe, project, controls, outDir);
          else if (name === "load")
            values = await loadSplit(
              exe,
              project,
              /** @type {NonNullable<typeof controls>} */ (controls),
            );
          else if (name === "java") values = await javaSplit(exe, project, of);
          else {
            const watch = runWatch(of, RUNS[name]);
            const run = controls
              ? await interactiveGpui(exe, project, "", controls, RUNS[name], watch)
              : await interactive(exe, project, "", RUNS[name], watch);
            values = { ...run, ...watch.values };
            timeline = watch.timeline;
          }
          rows.push({
            build: key,
            split: id,
            warmup: round === 0,
            values,
            ...(timeline && { timeline }),
          });
        } catch (e) {
          console.error(
            `split ${id} of build ${key} failed: ${/** @type {Error} */ (e).stack ?? e}`,
          );
          process.exitCode = 1;
        }
        // written each time: a run stopped half way keeps what it has
        writeFileSync(
          path.join(outDir, "split.json"),
          JSON.stringify({ ...report, javas: Object.fromEntries(javas) }, null, 1) + "\n",
        );
      }
  const table = splitTable(report);
  writeFileSync(path.join(outDir, "bench.md"), table);
  console.log(table);
}

/** A description of this machine for the table's header. */
function machine() {
  const cpus = os.cpus();
  return `${os.version()}, ${cpus[0].model.trim()} (${cpus.length} threads), ${Math.round(os.totalmem() / 2 ** 30)} GB`;
}

/** Exits with a message and code 2: a usage error is not a failure to measure. */
function usage(/** @type {string} */ message) {
  console.error(message);
  process.exit(2);
}

async function main() {
  let args;
  try {
    ({ values: args } = parseArgs({
      options: {
        a: { type: "string" },
        b: { type: "string" },
        "a-zip": { type: "string" },
        "b-zip": { type: "string" },
        "label-a": { type: "string" },
        "label-b": { type: "string" },
        release: { type: "boolean" },
        rounds: { type: "string" },
        out: { type: "string" },
        "limits-from": { type: "string" },
        commit: { type: "string" },
        watch: { type: "boolean" },
        split: { type: "string" },
      },
    }));
  } catch (e) {
    return usage(/** @type {Error} */ (e).message);
  }
  const limitsFile = path.join(import.meta.dirname, "limits.json");
  if (args["limits-from"]) {
    if (!args.commit) return usage("--limits-from needs --commit");
    const report = JSON.parse(readFileSync(args["limits-from"], "utf8"));
    const limits = makeLimits(report, { machine: REFERENCE_MACHINE, commit: args.commit });
    const missing = Object.keys(MEASURES).filter(
      (id) => !MEASURES[id].reported && !limits.measures[id],
    );
    if (missing.length) console.error(`no value for ${missing.join(", ")}: they get no limit`);
    writeFileSync(limitsFile, JSON.stringify(limits, null, 2) + "\n");
    return console.error(`wrote ${limitsFile}`);
  }
  const release = args.release === true;
  if (release && !existsSync(limitsFile))
    return usage(`${limitsFile} is missing: a release bench is judged against it`);
  const rounds = Number(args.rounds ?? (release ? 5 : 3));
  if (!Number.isInteger(rounds) || rounds < 1)
    return usage(`--rounds must be a whole number of 1 or more`);
  if (!args.a && (args["a-zip"] || args["label-a"])) return usage("--a-zip and --label-a need --a");
  const watch = args.watch === true;
  const repo = path.resolve(import.meta.dirname, "..");
  const builds = {
    a: args.a
      ? {
          label: String(args["label-a"] ?? "build A"),
          exe: String(args.a),
          zip: /** @type {string | undefined} */ (args["a-zip"]),
        }
      : null,
    b: {
      label: String(args["label-b"] ?? (watch ? "this build, watch mode on" : "this build")),
      exe: String(args.b ?? path.join(repo, "out", "Grace-win32-x64", "Grace.exe")),
      zip: /** @type {string | undefined} */ (args["b-zip"]),
    },
  };
  if (watch && Object.values(builds).some((build) => build && !isGpui(build.exe)))
    return usage("--watch is for GPUI builds");
  if (args.split !== undefined)
    try {
      parseSplits(args.split);
    } catch (e) {
      return usage(/** @type {Error} */ (e).message);
    }
  const outDir = path.resolve(String(args.out ?? "bench-out"));
  if (!watch && Object.values(builds).some((build) => build && isGpui(build.exe))) buildDrive();

  const spot = await screens().then(windowSpot, (e) => {
    log(`could not read the screens, so the windows open on the main one: ${e.message}`);
    return windowSpot([]);
  });
  windowAt = { x: spot.x, y: spot.y };
  const screen = spot.screen
    ? `${spot.screen.name.replace(/^\\\\\.\\/, "")}, not the main screen (work area ${spot.screen.width} x ${spot.screen.height} at ${spot.screen.x}, ${spot.screen.y})`
    : "the main screen";
  log(`windows open at ${spot.x}, ${spot.y} on ${screen}`);

  workDir = mkdtempSync(path.join(os.tmpdir(), "grace-bench-projects-"));
  /** @type {{ small: Project, large: Project | null }} */
  const projects = {
    small: makeProject("tests-2000", 5),
    large: release || args.split?.includes("@10k") ? makeProject("tests-10000", 25) : null,
  };
  function makeProject(/** @type {string} */ name, /** @type {number} */ perModule) {
    const dir = path.join(/** @type {string} */ (workDir), name);
    return { dir, rows: writeBigProject(dir, perModule).rows };
  }

  if (args.split !== undefined) return splitBench(args.split, builds, projects, rounds, outDir);

  const sizes = Object.fromEntries(
    Object.entries(builds)
      .filter(([, build]) => build)
      .map(([key, build]) => [
        key,
        {
          "size.unpacked": folderMB(path.dirname(path.resolve(build.exe))),
          ...(build.zip && { "size.zip": round1(statSync(build.zip).size / 1e6) }),
        },
      ]),
  );

  /** @type {Report["rounds"]} */
  const results = [];
  const keys = builds.a
    ? /** @type {("a" | "b")[]} */ (["a", "b"])
    : /** @type {("a" | "b")[]} */ (["b"]);
  const sequence = order(rounds, keys);
  for (const [i, key] of sequence.entries()) {
    const warmup = i < keys.length;
    log(`run ${i + 1} of ${sequence.length}: build ${key}${warmup ? " (warm-up)" : ""}`);
    const { load, waitedMs } = await waitForQuiet();
    log(
      `machine load ${round1(load)}% after waiting ${Math.round(waitedMs / 1000)} s${load >= 35 ? ", not quiet: going ahead" : ""}`,
    );
    const started = Date.now();
    const gpui = isGpui(builds[key].exe);
    if (gpui) log(`build ${key} is GPUI Grace: no page measures or frame rate (ADR 0035)`);
    const values = {
      ...sizes[key],
      ...(await measureRound(builds[key].exe, projects, release, gpui, watch)),
    };
    log(`run ${i + 1} took ${Math.round((Date.now() - started) / 1000)} s`);
    results.push({ build: key, warmup, load: round1(load), values });
  }

  const medians = (/** @type {"a" | "b"} */ key) => {
    const rs = results.filter((r) => r.build === key && !r.warmup);
    const ids = new Set(rs.flatMap((r) => Object.keys(r.values)));
    return Object.fromEntries(
      [...ids].map((id) => [id, median(rs.map((r) => r.values[id] ?? null))]),
    );
  };
  // bench.json may be committed (a release's record): the home folder must not name the person
  const shown = (/** @type {string} */ exe) =>
    path.resolve(exe).replace(os.homedir(), "~").replaceAll("\\", "/");
  /** @type {Report} */
  const report = {
    mode: release ? "release" : "pr",
    machine: machine(),
    screen,
    builds: {
      a: builds.a && {
        label: builds.a.label,
        exe: shown(builds.a.exe),
        gpui: isGpui(builds.a.exe),
      },
      b: { label: builds.b.label, exe: shown(builds.b.exe), gpui: isGpui(builds.b.exe) },
    },
    rounds: results,
    medians: { a: builds.a ? medians("a") : null, b: medians("b") },
  };
  // written first: a limits file that cannot be read must not lose an hour of rounds
  mkdirSync(outDir, { recursive: true });
  writeFileSync(path.join(outDir, "bench.json"), JSON.stringify(report, null, 2) + "\n");
  const limits = existsSync(limitsFile)
    ? JSON.parse(readFileSync(limitsFile, "utf8"))
    : { machine: "", commit: "", measures: {} };
  const table = markdown(report, judge(report, limits));
  writeFileSync(path.join(outDir, "bench.md"), table);
  console.log(table);
}

for (const signal of ["SIGINT", "SIGTERM", "SIGHUP", "SIGBREAK"])
  process.on(signal, () => die(`bench stopped by ${signal}`));
for (const event of ["uncaughtException", "unhandledRejection"])
  process.on(event, (e) => die(`bench failed: ${/** @type {Error} */ (e)?.stack ?? e}`));

try {
  await main();
} catch (e) {
  console.error(`bench failed: ${/** @type {Error} */ (e).stack ?? e}`);
  process.exitCode = 1;
} finally {
  await cleanup();
}
