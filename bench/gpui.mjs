// Starts GPUI Grace (ADR 0031) the way the bench measures it, without Playwright (migration guide R7.2): its own data
// folder, and the probe on, so it prints `PROBE <name> <unix ms>` lines on stderr (crates/grace/src/probe.rs). The
// counterpart of app.mjs `startApp`, from the GPUI prototype's measure/windows/gpui-app.mjs.
import { spawn } from "node:child_process";
import { existsSync, mkdirSync, mkdtempSync, statSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import path from "node:path";
import { setTimeout as sleep } from "node:timers/promises";
import { killTree, removeDir } from "./app.mjs";

/** Run all gets 30 minutes; a run that takes longer cannot be measured. */
const RUN_LIMIT_MS = 30 * 60_000;
/** A run that has not started a minute after the click never will: the click missed. */
const RUN_START_MS = 60_000;
/** How long a start may take until the tests tree shows: the dry run of the 10,000-test project is slow. */
const START_LIMIT_MS = 120_000;
/** How long it may take with watch mode on, which comes once the project is open. */
const WATCH_LIMIT_MS = 180_000;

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
 * The probes a running Grace has printed: the first time of each in `seen`, `waitFor` for one still to come, and `fail`
 * for an app that is gone, which rejects every wait.
 */
export function probeReader() {
  /** @type {Map<string, number>} */
  const seen = new Map();
  /** @type {Set<{ name: string, resolve: (ms: number) => void, reject: (e: Error) => void }>} */
  const waiting = new Set();
  /** @type {Error | null} */
  let failed = null;
  return {
    seen,
    feed(/** @type {{ name: string, ms: number }} */ { name, ms }) {
      if (seen.has(name)) return;
      seen.set(name, ms);
      for (const w of waiting) if (w.name === name) w.resolve(ms);
    },
    fail(/** @type {Error} */ e) {
      failed ??= e;
      for (const w of waiting) w.reject(e);
    },
    /**
     * The time of the probe `name`, now or once it comes; rejects after `timeoutMs`.
     * @returns {Promise<number>}
     */
    waitFor(/** @type {string} */ name, /** @type {number} */ timeoutMs) {
      const ms = seen.get(name);
      if (ms !== undefined) return Promise.resolve(ms);
      if (failed) return Promise.reject(failed);
      return new Promise((resolve, reject) => {
        const w = {
          name,
          resolve: (/** @type {number} */ v) => settle(() => resolve(v)),
          reject: (/** @type {Error} */ e) => settle(() => reject(e)),
        };
        const timer = setTimeout(
          () => w.reject(new Error(`no ${name} probe in ${timeoutMs / 1000} s`)),
          timeoutMs,
        );
        const settle = (/** @type {() => void} */ f) => {
          clearTimeout(timer);
          waiting.delete(w);
          f();
        };
        waiting.add(w);
      });
    },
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
 * goes on reading what Grace prints until it stops.
 * @param {string} exe
 * @param {{ project: string, at: { x: number, y: number }, dataDir?: string, watch?: boolean, onSpawn?: (pid: number) => void }} opts
 * @returns {Promise<import("./app.mjs").App & { paintMs: number, treeMs: number, probes: ReturnType<typeof probeReader> }>}
 */
export async function startGpui(exe, { project, at, dataDir, watch = false, onSpawn }) {
  const dir = dataDir ?? mkdtempSync(path.join(tmpdir(), "grace-bench-"));
  mkdirSync(dir, { recursive: true });
  seedSettings(dir, { project, at, watch });
  const t0 = Date.now();
  // No windowsHide: it would hide the app's window as well as a console.
  const child = spawn(exe, [], {
    env: { ...process.env, GRACE_USER_DATA: dir, GRACE_PROBE: "1" },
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
  const limit = watch ? WATCH_LIMIT_MS : START_LIMIT_MS;
  const awaited = watch ? "tests tree with watch mode on" : "tests tree";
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
      tail.push(line);
      if (tail.length > 20) tail.shift();
      const probe = parseProbe(line);
      if (probe) probes.feed(probe);
    }
  });
  try {
    const ready = readiness(watch);
    const until = Date.now() + limit;
    /** @type {{ frame: number, tree: number } | null} */
    let times = null;
    for (const name of ["first_frame", "tree_shown", ...(watch ? ["watch_on"] : [])]) {
      const ms = await probes.waitFor(name, Math.max(1, until - Date.now())).catch((e) => {
        throw new Error(
          `no ${awaited} in ${limit / 1000} s (${e.message}); the app said:\n${tail.join("\n")}`,
        );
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
 * Run all on a started Grace, as bench.mjs `interactive` does on Electron Grace: the sampler on, a real click on Run
 * all where `grace-drive locate` found it, then the run's figures once Grace marks `run_over`. `run.finishedLag` is
 * `run_finished` against Karate's last test. Rejects, and stops the sampler, when the click starts no run in a minute
 * (no run folder: the click missed), the run does not end in 30 minutes or ends other than Finished, Grace dies, or it
 * printed `a11y_active`.
 * @param {{ pid: number, probes: ReturnType<typeof probeReader> }} app
 * @param {{
 *   runAll: { x: number, y: number },
 *   startSampler: (pid: number) => { ready: Promise<void>, stop(): Promise<{ appPeakMB: number, javaPeakMB: number, appCpuMs: number, javaCpuMs: number }> },
 *   drive: (args: string[]) => Promise<string>,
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
    const at = [runAll.x, runAll.y].map((n) => String(Math.round(n)));
    await deps.drive(["click", String(app.pid), ...at]);
    for (const until = Date.now() + startMs; eventsFile() === null; await sleep(250))
      if (Date.now() > until)
        throw new Error(
          `Run all did not start in ${startMs / 1000} s: the click at ${at.join(", ")} started no run`,
        );
    await app.probes.waitFor("run_over", limitMs);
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
    };
  } finally {
    if (!stopped) await stop().catch(() => {});
  }
}
