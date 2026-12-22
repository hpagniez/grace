// Starts GPUI Grace (ADR 0031) the way the bench measures it, without Playwright (migration guide R7.2): its own data
// folder, and the probe on, so it prints `PROBE <name> <unix ms>` lines on stderr (crates/grace/src/probe.rs). The
// counterpart of app.mjs `startApp`, from the GPUI prototype's measure/windows/gpui-app.mjs.
import { execFile, spawn } from "node:child_process";
import { existsSync, mkdirSync, mkdtempSync, statSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import path from "node:path";
import { setTimeout as sleep } from "node:timers/promises";
import { promisify } from "node:util";
import { killTree, removeDir } from "./app.mjs";

/** Run all gets 30 minutes; a run that takes longer cannot be measured. */
const RUN_LIMIT_MS = 30 * 60_000;
/** A run that has not started a minute after the click never will: the click missed. */
const RUN_START_MS = 60_000;
/** How long a start may take until the tests tree shows: the dry run of the 10,000-test project is slow. */
const START_LIMIT_MS = 120_000;
/** How long it may take with watch mode on, which comes once the project is open. */
const WATCH_LIMIT_MS = 180_000;
/** How long an action may take to show its effect, as in probes.mjs: a slow build gives a number, a stuck one fails. */
const EFFECT_MS = 30_000;
/** How long a locate start may wait for its accessibility client to show: GPUI redraws the window when one connects. */
const A11Y_SHOWN_MS = 10_000;
/** The marks a run makes by the hundred: they are not what the app said. */
const EVERY_FRAME = new Set(["draw", "painted", "frame", "apply", "applied"]);
/** The notches the tree is scrolled by, as in probes.mjs `scrollTree`, and the settling after them. */
const NOTCHES = 60;
const SCROLL_SETTLE_MS = 300;

/** @typedef {{ x: number, y: number }} Point */
/**
 * Where the bench clicks and turns the wheel, in the screen's pixels: the middle of each control. `feature` and `folder`
 * are the chevrons of the first feature and of the top folder, `tests` the first two tests of that feature.
 * @typedef {{ runAll: Point, feature: Point, folder: Point, tests: Point[], tree: Point, http: Point, console: Point }} Controls
 */
/** A started Grace, as its measures need it. @typedef {{ pid: number, probes: ReturnType<typeof probeReader> }} Driven */
/**
 * The bench's hands on the window: `drive` runs `grace-drive` with `args` and gives what it printed, `ping` starts timing
 * the window's answers and gives what stops it, which gives the longest in ms, null when nothing timed them.
 * @typedef {{ drive: (args: string[]) => Promise<string>, ping: (pid: number) => Promise<() => Promise<number | null>> }} Hands
 */

/** The controls of a start on the bench's 2,000-test project, by the `Role:Name` that `grace-drive locate` takes. */
const CONTROLS = {
  runAll: "Button:Run all",
  feature: "Button:Expand feature-1.feature",
  folder: "Button:Collapse tests",
  tree: "Tree:Tests",
  http: "Tab:HTTP (0)",
  console: "Tab:Console",
};
/** The first two tests of that feature, once it is open (e2e/big-project.ts): one to select idle, one during a run. */
export const TEST_ROWS = [
  "TreeItem:scenario 1 checks that the, not run, area-1, module-1-1, smoke",
  "TreeItem:scenario 2 checks that the order, not run, area-1, module-1-1, regression",
];

/**
 * True for a GPUI build: Electron Grace keeps its app in `resources/app.asar` beside the exe, GPUI Grace has none, or
 * the empty one its zip ships for Electron Grace's updater (ADR 0034).
 * @param {string} exe
 */
export const isGpui = (exe) => {
  const asar = path.join(path.dirname(path.resolve(exe)), "resources", "app.asar");
  return !existsSync(asar) || statSync(asar).size === 0;
};

/**
 * One probe line, or null for any other line on stderr.
 * @param {string} line
 * @returns {{ name: string, ms: number } | null}
 */
export function parseProbe(line) {
  const m = /^PROBE (\S+) (\d+)$/.exec(line.replace(/\r$/, ""));
  return m ? { name: m[1], ms: Number(m[2]) } : null;
}

/**
 * Writes the `settings.json` of a measured start, as `bench/app.mjs` writes Electron Grace's: `project` reopened, the
 * window at `at` and 1400 x 900, and no update check, so no bench makes a request to GitHub. With `watch`, watch mode
 * is on for the project, keyed by the same string, as `grace_core::settings` reads it.
 * @param {string} dataDir
 * @param {{ project: string, at: { x: number, y: number }, watch?: boolean }} opts `project` an absolute path
 */
export function seedSettings(dataDir, { project, at, watch = false }) {
  const settings = {
    lastProject: project,
    ...(watch && { projects: { [project]: { watch: true } } }),
    updates: { checkAtStartup: false },
    window: { x: at.x, y: at.y, width: 1400, height: 900, maximized: false },
  };
  writeFileSync(path.join(dataDir, "settings.json"), JSON.stringify(settings));
}

/**
 * Takes the probes of a start one at a time: null until Grace is ready to be measured, then the first frame's and the
 * tree's times. Ready is the first frame drawn and the tests tree shown, and with `watch` also watch mode on
 * (`watch_on`).
 * @param {boolean} watch
 * @returns {(probe: { name: string, ms: number }) => { frame: number, tree: number } | null}
 */
export function readiness(watch) {
  /** @type {number | null} */
  let frame = null;
  /** @type {number | null} */
  let tree = null;
  let watching = !watch;
  return ({ name, ms }) => {
    if (name === "first_frame") frame ??= ms;
    if (name === "tree_shown") tree ??= ms;
    if (name === "watch_on") watching = true;
    return watching && frame !== null && tree !== null ? { frame, tree } : null;
  };
}

/**
 * The probes a running Grace has printed: `all` in order, the first time of each in `seen`, `waitFor` for the first of a
 * name and `next` for the one after another, come already or not, `fail` for an app that is gone, which rejects every
 * wait, and `check` for code that waits for something else.
 */
export function probeReader() {
  /** @type {{ name: string, ms: number }[]} */
  const all = [];
  /** @type {Map<string, number>} */
  const seen = new Map();
  /** @typedef {{ ms: number, at: number }} Seen when, and its place in `all` */
  /** @type {Set<{ name: string, resolve: (probe: Seen) => void, reject: (e: Error) => void }>} */
  const waiting = new Set();
  /** @type {Error | null} */
  let failed = null;
  /**
   * The first probe `name` from the place `from` in `all` on, now or once it comes; rejects with `why` after `timeoutMs`.
   * @returns {Promise<Seen>}
   */
  const next = (
    /** @type {string} */ name,
    /** @type {number} */ from,
    /** @type {number} */ timeoutMs,
    /** @type {string} */ why,
  ) => {
    const at = all.findIndex((p, i) => i >= from && p.name === name);
    if (at >= 0) return Promise.resolve({ ms: all[at].ms, at });
    if (failed) return Promise.reject(failed);
    return new Promise((resolve, reject) => {
      const w = {
        name,
        resolve: (/** @type {Seen} */ v) => settle(() => resolve(v)),
        reject: (/** @type {Error} */ e) => settle(() => reject(e)),
      };
      const timer = setTimeout(
        () => w.reject(new Error(`${why} in ${timeoutMs / 1000} s`)),
        timeoutMs,
      );
      const settle = (/** @type {() => void} */ f) => {
        clearTimeout(timer);
        waiting.delete(w);
        f();
      };
      waiting.add(w);
    });
  };
  return {
    all,
    seen,
    next,
    feed(/** @type {{ name: string, ms: number }} */ { name, ms }) {
      all.push({ name, ms });
      if (!seen.has(name)) seen.set(name, ms);
      for (const w of waiting) if (w.name === name) w.resolve({ ms, at: all.length - 1 });
    },
    fail(/** @type {Error} */ e) {
      failed ??= e;
      for (const w of waiting) w.reject(e);
    },
    /** Throws what `fail` was given, once the app is gone. */
    check() {
      if (failed) throw failed;
    },
    /**
     * The first time of the probe `name`, now or once it comes; rejects with `why` after `timeoutMs`.
     * @returns {Promise<number>}
     */
    waitFor: (
      /** @type {string} */ name,
      /** @type {number} */ timeoutMs,
      why = `no ${name} probe`,
    ) => next(name, 0, timeoutMs, why).then((p) => p.ms),
  };
}

/**
 * Throws when Grace printed `a11y_active`: a UI Automation client asked for its tree, and its views drew without their
 * cache from then on (`window.rs`, `cached_as`), so the round measured another Grace than the one a person runs. Grace
 * marks it in a render, so a client that connects while the window is minimised shows only at the next one.
 * @param {{ probes: { seen: Map<string, number> } }} app
 */
export function checkNoA11y(app) {
  if (app.probes.seen.has("a11y_active"))
    throw new Error(
      "an accessibility client connected to Grace during a measured round, so its views drew without their cache: " +
        "another program on the machine asked for its tree (a screen reader, an automation tool); quit it and measure again",
    );
}

/**
 * Starts GPUI Grace on `project` and waits for its first frame and its tests tree, and with `watch` for watch mode on
 * too. Rejects when it cannot start, dies first, or is not ready in 2 minutes (3 with `watch`); whatever it started is
 * stopped then. The rest is as app.mjs `startApp`: `dataDir` is a fresh temp folder unless given, the window opens at
 * `at`, and `onSpawn` gets the pid as soon as the process exists. `paintMs` and `treeMs` are from the spawn; `probes`
 * goes on reading what Grace prints until it stops. `split` asks Grace for the marks only `bench.mjs --split` reads.
 * `args` and `limitMs` are for the tests' stand-in for Grace.
 * @param {string} exe
 * @param {{ project: string, at: Point, dataDir?: string, watch?: boolean, split?: boolean, onSpawn?: (pid: number) => void, args?: string[], limitMs?: number }} opts
 * @returns {Promise<import("./app.mjs").App & { paintMs: number, treeMs: number, probes: ReturnType<typeof probeReader> }>}
 */
export async function startGpui(exe, opts) {
  const { project, at, dataDir, watch = false, split = false, onSpawn, args = [] } = opts;
  const { limitMs = watch ? WATCH_LIMIT_MS : START_LIMIT_MS } = opts;
  const dir = dataDir ?? mkdtempSync(path.join(tmpdir(), "grace-bench-"));
  mkdirSync(dir, { recursive: true });
  seedSettings(dir, { project, at, watch });
  const t0 = Date.now();
  // No windowsHide: it would hide the app's window as well as a console.
  const child = spawn(exe, args, {
    env: { ...process.env, GRACE_USER_DATA: dir, GRACE_PROBE: split ? "split" : "1" },
    stdio: ["ignore", "ignore", "pipe"],
  });
  if (child.pid !== undefined) onSpawn?.(child.pid);
  /** @type {Promise<void> | null} */
  let stopping = null;
  // Once only: a second call would kill whatever process has taken the pid since.
  const stop = ({ keepData = false } = {}) =>
    (stopping ??= (async () => {
      try {
        if (child.pid) await killTree(child.pid, t0);
      } finally {
        if (!keepData) await removeDir(dir);
      }
    })());

  /** @type {string[]} */
  const tail = [];
  const probes = probeReader();
  child.on("error", (e) => probes.fail(e));
  child.on("exit", (code) =>
    probes.fail(new Error(`${exe} exited (${code}):\n${tail.join("\n")}`)),
  );
  let buf = "";
  // Read for the app's life, so a full pipe never blocks it and a later probe is seen.
  child.stderr.setEncoding("utf8").on("data", (/** @type {string} */ d) => {
    buf += d;
    for (let i; (i = buf.indexOf("\n")) >= 0; buf = buf.slice(i + 1)) {
      const line = buf.slice(0, i);
      const probe = parseProbe(line);
      if (probe) probes.feed(probe);
      if (probe && EVERY_FRAME.has(probe.name)) continue; // they would push out what the app said
      tail.push(line);
      if (tail.length > 20) tail.shift();
    }
  });
  try {
    const ready = readiness(watch);
    const until = Date.now() + limitMs;
    /** @type {{ frame: number, tree: number } | null} */
    let times = null;
    const awaited = {
      first_frame: "the window drew no frame",
      tree_shown: "the tests tree did not show",
      ...(watch && { watch_on: "watch mode did not come on" }),
    };
    for (const [name, why] of Object.entries(awaited)) {
      const left = Math.max(1, until - Date.now());
      const ms = await probes.waitFor(name, left, why).catch((e) => {
        throw new Error(`${e.message}; the app said:\n${tail.join("\n")}`);
      });
      times = ready({ name, ms });
    }
    const { frame, tree } = /** @type {{ frame: number, tree: number }} */ (times);
    return {
      pid: /** @type {number} */ (child.pid),
      t0,
      dataDir: dir,
      page: null,
      cdp: null,
      paintMs: frame - t0,
      treeMs: tree - t0,
      probes,
      stop,
    };
  } catch (e) {
    await stop({ keepData: dataDir !== undefined }).catch(() => {});
    throw e;
  }
}

/**
 * Runs `grace-drive`, the command `cmd`, with `args` and gives what it printed; rejects with what it said when it fails.
 * @param {string[]} cmd
 * @param {string[]} args
 * @returns {Promise<string>}
 */
export const runHelper = ([exe, ...pre], args) =>
  promisify(execFile)(exe, [...pre, ...args], {
    encoding: "utf8",
    windowsHide: true,
    timeout: 180_000,
  }).then(
    ({ stdout }) => stdout.trim(),
    (e) => {
      throw new Error(`grace-drive ${args[0]} failed: ${(e.stderr || e.message).trim()}`);
    },
  );

/**
 * Starts `grace-drive ping` on the window of `pid`, and gives it once the window has answered: `stop` ends it, through
 * `stopFile`, and gives the longest answer since, in ms (ADR 0035); `at` then gives when that one was asked, in Unix
 * ms. It ends by itself when the window goes.
 * @param {string[]} cmd
 * @param {number} pid
 * @param {string} stopFile a path where nothing is yet
 * @returns {Promise<{ pid: number | undefined, stop(): Promise<number>, at(): number }>}
 */
export async function startPing([exe, ...pre], pid, stopFile) {
  const child = spawn(exe, [...pre, "ping", String(pid), stopFile], {
    stdio: ["ignore", "pipe", "pipe"],
    windowsHide: true,
  });
  let out = "";
  let err = "";
  child.stderr.setEncoding("utf8").on("data", (d) => (err += d));
  let at = NaN;
  const pinging = Promise.withResolvers();
  child.stdout.setEncoding("utf8").on("data", (d) => {
    out += d;
    if (out.includes("\n")) pinging.resolve(undefined);
  });
  /** @type {Promise<number>} */
  const longest = new Promise((resolve, reject) => {
    child.on("error", reject);
    child.on("close", (code) => {
      const [, ms, asked] = /^pinging\r?\n(\d+) (\d+)\r?\n$/.exec(out) ?? [];
      at = Number(asked);
      if (code === 0 && ms) resolve(Number(ms));
      else reject(new Error(`grace-drive ping failed: ${err.trim() || `it printed ${out}`}`));
    });
  });
  longest.catch(pinging.reject); // and `stop` reports it, once it is pinging
  await pinging.promise;
  return {
    pid: child.pid,
    stop() {
      writeFileSync(stopFile, "");
      return longest;
    },
    at: () => at,
  };
}

/** A point as `grace-drive`'s arguments. */
const pixels = (/** @type {Point} */ { x, y }) => [x, y].map((n) => String(Math.round(n)));

/**
 * Sends `input` (`click` or `wheel` and its arguments) to Grace's window and waits until Grace marks `effect`, then for
 * the frame that shows it. Gives the ms from the input to that frame, on one clock. A frame drawn between the two was
 * begun before Grace took the input, so it is not the one: during a run Grace draws all the time. Rejects when the
 * effect or the frame does not come: the input changed nothing.
 * @param {Driven} app
 * @param {Hands["drive"]} drive
 * @param {string} what for the error
 * @param {string[]} input
 * @param {string} effect
 * @param {number} [effectMs]
 */
async function act(app, drive, what, input, effect, effectMs = EFFECT_MS) {
  const [command, ...args] = input;
  const from = app.probes.all.length;
  const sent = Number(await drive([command, String(app.pid), ...args]));
  const doing = `${what}: ${input.join(" ")}`;
  const took = await app.probes.next(effect, from, effectMs, `${doing} changed nothing`);
  const frame = await app.probes.next("frame", took.at + 1, effectMs, `${doing} drew no frame`);
  return frame.ms - sent;
}

/**
 * Where the controls are on the window of `app`, a start of its own on the 2,000-test project that is never measured:
 * read through UI Automation, the tests' rows once their feature is open. That start must print `a11y_active`: it proves
 * the probe that fails a measured round is there and works.
 * @param {Driven} app
 * @param {Hands["drive"]} drive
 * @returns {Promise<Controls>}
 */
export async function locateControls(app, drive) {
  const locate = async (/** @type {string[]} */ controls) => {
    const found = JSON.parse(await drive(["locate", String(app.pid), ...controls]));
    return controls.map((c) => {
      const r = found[c];
      return { x: r.x + r.width / 2, y: r.y + r.height / 2 };
    });
  };
  const points = await locate(Object.values(CONTROLS));
  const at = Object.fromEntries(Object.keys(CONTROLS).map((name, i) => [name, points[i]]));
  await act(app, drive, "opening a feature", ["click", ...pixels(at.feature)], "toggled");
  const tests = await locate(TEST_ROWS);
  await app.probes.waitFor(
    "a11y_active",
    A11Y_SHOWN_MS,
    "the bench cannot tell a measured round with an accessibility client: the locate start, read through UI Automation, printed no a11y_active",
  );
  return /** @type {Controls} */ ({ ...at, tests });
}

/**
 * The four actions of the Smooth group on a started Grace, as bench.mjs `smoothProbes` does on Electron Grace: select a
 * test, close then open the top folder (the open is measured), scroll the tree, open the HTTP tab and go back to Console.
 * `.paint` is from the input to the first frame that shows it, `.frame` the longest time the window took to answer
 * meanwhile (ADR 0035). Idle, the first feature is opened before, so there are tests to select, and stays open for the
 * run. An action whose run is over before it starts reads null; one that changes nothing rejects. `only` leaves the
 * other actions undone and `stay` the HTTP tab open, for `bench.mjs --split`.
 * @param {Driven} app
 * @param {Hands} hands
 * @param {{ state: "idle" | "run", controls: Controls, effectMs?: number, only?: string[], stay?: boolean }} opts
 * @returns {Promise<Record<string, number | null>>}
 */
export async function smoothActions(
  app,
  { drive, ping },
  { state, controls, effectMs, only, stay },
) {
  /** @type {Record<string, number | null>} */
  const got = {};
  for (const action of ["select", "expand", "http"]) got[`smooth.${action}.${state}.paint`] = null;
  for (const action of ["select", "expand", "scroll", "http"])
    got[`smooth.${action}.${state}.frame`] = null;
  const going = (/** @type {string} */ action) =>
    (!only || only.includes(action)) && (state === "idle" || !app.probes.seen.has("run_over"));
  const click = (
    /** @type {string} */ what,
    /** @type {Point} */ at,
    /** @type {string} */ effect,
  ) => act(app, drive, what, ["click", ...pixels(at)], effect, effectMs);
  const wheel = (/** @type {string} */ what, /** @type {number} */ notches) => {
    const input = ["wheel", ...pixels(controls.tree), String(notches)];
    return act(app, drive, what, input, "tree_scrolled", effectMs);
  };
  const timed = async (
    /** @type {string} */ action,
    /** @type {() => Promise<number | null>} */ step,
  ) => {
    const { result, longest } = await pinged(ping, app.pid, step);
    if (result !== null) got[`smooth.${action}.${state}.paint`] = result;
    got[`smooth.${action}.${state}.frame`] = longest;
  };

  if (state === "idle") await click("opening a feature", controls.feature, "toggled");
  const test = controls.tests[state === "idle" ? 0 : 1];
  if (going("select")) await timed("select", () => click("selecting a test", test, "selected"));
  if (going("expand")) {
    await click("closing the top folder", controls.folder, "toggled");
    await timed("expand", () => click("opening the top folder", controls.folder, "toggled"));
  }
  if (going("scroll")) {
    await timed("scroll", async () => {
      await wheel("scrolling the tree", -NOTCHES);
      await sleep(SCROLL_SETTLE_MS);
      return null; // no paint: a wheel's turn is many frames
    });
    // back to the top, where the run's actions look for their rows
    if (state === "idle") await wheel("scrolling the tree back", NOTCHES);
  }
  if (going("http")) {
    await timed("http", () => click("opening the HTTP tab", controls.http, "panel_shown"));
    if (!stay) await click("going back to Console", controls.console, "panel_shown");
  }
  return got;
}

/**
 * Does `step` while the window's answers are timed, and gives its result and the longest answer in ms. The ping is
 * stopped whatever `step` does.
 * @template T
 * @param {Hands["ping"]} ping
 * @param {number} pid
 * @param {() => Promise<T>} step
 * @returns {Promise<{ result: T, longest: number | null }>}
 */
async function pinged(ping, pid, step) {
  const stop = await ping(pid);
  /** @type {T} */
  let result;
  try {
    result = await step();
  } catch (e) {
    await stop().catch(() => {}); // the step's error is the one to report
    throw e;
  }
  return { result, longest: await stop() };
}

/**
 * Run all on a started Grace, as bench.mjs `interactive` does on Electron Grace: the sampler on, a real click on Run
 * all where `grace-drive locate` found it, what `during` does once the run has started, then the run's figures once
 * Grace marks `run_over`. `run.finishedLag` is `run_finished` against Karate's last test, `smooth.run.frame` the longest
 * time the window took to answer from the click to the run's end. Rejects, and stops the sampler, when the click starts
 * no run in a minute (no run folder: the click missed), the run does not end in 30 minutes or ends other than Finished,
 * Grace dies, or it printed `a11y_active`.
 * @param {Driven} app
 * @param {Hands & {
 *   runAll: Point,
 *   startSampler: (pid: number) => { ready: Promise<void>, stop(): Promise<{ appPeakMB: number, javaPeakMB: number, appCpuMs: number, javaCpuMs: number }> },
 *   during: () => Promise<Record<string, number | null>>,
 *   eventsFile: () => string | null,
 *   lastExit: (eventsFile: string | null) => number | null,
 *   alive: (pid: number) => boolean,
 *   startMs?: number,
 *   limitMs?: number,
 * }} deps `eventsFile` is the newest run's events file, null while the project has no run
 * @returns {Promise<Record<string, number | null>>}
 */
export async function measureRun(app, deps) {
  const { runAll, eventsFile, startMs = RUN_START_MS, limitMs = RUN_LIMIT_MS } = deps;
  const sampler = deps.startSampler(app.pid);
  let stopped = false;
  const stop = () => ((stopped = true), sampler.stop());
  try {
    await sampler.ready; // its PowerShell is slow to start, and a run is short
    const at = pixels(runAll);
    const { result: smooth, longest } = await pinged(deps.ping, app.pid, async () => {
      await deps.drive(["click", String(app.pid), ...at]);
      for (const until = Date.now() + startMs; eventsFile() === null; await sleep(250)) {
        app.probes.check();
        if (Date.now() > until)
          throw new Error(
            `Run all did not start in ${startMs / 1000} s: the click at ${at.join(", ")} started no run`,
          );
      }
      const got = await deps.during();
      await app.probes.waitFor("run_over", limitMs, "Run all did not finish");
      return got;
    });
    const finished = app.probes.seen.get("run_finished");
    if (finished === undefined)
      throw new Error("Run all ended Cancelled or Run failed, not Finished");
    // the sampler ignores a root that exits mid-run and keeps its figures so far: that is not a measurement
    if (!deps.alive(app.pid)) throw new Error("the app exited during Run all");
    checkNoA11y(app);
    const peaks = await stop();
    const last = deps.lastExit(eventsFile());
    return {
      "run.memory.app": peaks.appPeakMB,
      "run.memory.java": peaks.javaPeakMB,
      "run.cpu.app": peaks.appCpuMs,
      "run.cpu.java": peaks.javaCpuMs,
      "run.finishedLag": last === null ? null : Math.round(finished - last),
      "smooth.run.frame": longest,
      ...smooth,
    };
  } finally {
    if (!stopped) await stop().catch(() => {});
  }
}
