import {
  appendFileSync,
  existsSync,
  mkdirSync,
  mkdtempSync,
  readFileSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import path from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { writeBigProject } from "../e2e/big-project";
import {
  checkNoA11y,
  isGpui,
  locateControls,
  measureRun,
  parseProbe,
  probeReader,
  readiness,
  runHelper,
  seedSettings,
  smoothActions,
  startGpui,
  startPing,
  TEST_ROWS,
} from "./gpui.mjs";

describe("parseProbe", () => {
  it("reads the line crates/grace/src/probe.rs prints", () => {
    expect(parseProbe("PROBE first_frame 1762640000123")).toEqual({
      name: "first_frame",
      ms: 1762640000123,
    });
    expect(parseProbe("PROBE first_frame 1762640000123\r")).toEqual({
      name: "first_frame",
      ms: 1762640000123,
    });
  });

  it("ignores any other line", () => {
    for (const line of [
      "",
      "PROBE",
      "PROBE first_frame",
      "PROBE first_frame soon",
      "[WARN] PROBE x 1",
    ])
      expect(parseProbe(line), line).toBeNull();
  });
});

describe("isGpui", () => {
  let dir = "";
  afterEach(() => rmSync(dir, { recursive: true, force: true }));

  it("tells a GPUI build from an Electron one by its resources/app.asar, missing or empty in GPUI's", () => {
    dir = mkdtempSync(path.join(tmpdir(), "grace-gpui-test-"));
    const exe = path.join(dir, "Grace.exe");
    writeFileSync(exe, "");
    expect(isGpui(exe)).toBe(true);
    mkdirSync(path.join(dir, "resources"));
    // the marker of ADR 0034, which `cargo xtask package-gpui` writes
    writeFileSync(path.join(dir, "resources", "app.asar"), "");
    expect(isGpui(exe)).toBe(true);
    writeFileSync(path.join(dir, "resources", "app.asar"), "asar");
    expect(isGpui(exe)).toBe(false);
  });
});

describe("a start", () => {
  let dir = "";
  afterEach(() => rmSync(dir, { recursive: true, force: true }));
  const at = { x: 40, y: 60 };
  const WINDOW = { x: 40, y: 60, width: 1400, height: 900, maximized: false };

  it("opens the project, in the window bench/app.mjs gives Electron Grace, with no update check", () => {
    dir = mkdtempSync(path.join(tmpdir(), "grace-gpui-test-"));
    const project = path.join(dir, "tests-2000");
    seedSettings(dir, { project, at });
    expect(JSON.parse(readFileSync(path.join(dir, "settings.json"), "utf8"))).toEqual({
      lastProject: project,
      updates: { checkAtStartup: false },
      window: WINDOW,
    });
  });

  it("with watch mode on keys it by the same string, as grace-core reads it", () => {
    dir = mkdtempSync(path.join(tmpdir(), "grace-gpui-test-"));
    const project = path.join(dir, "tests-2000");
    seedSettings(dir, { project, at, watch: true });
    expect(JSON.parse(readFileSync(path.join(dir, "settings.json"), "utf8"))).toEqual({
      lastProject: project,
      projects: { [project]: { watch: true } },
      updates: { checkAtStartup: false },
      window: WINDOW,
    });
  });

  it("is ready once the first frame is drawn and the tree shown, and gives both times", () => {
    const ready = readiness(false);
    expect(ready({ name: "first_frame", ms: 5 })).toBeNull();
    expect(ready({ name: "other", ms: 6 })).toBeNull();
    expect(ready({ name: "tree_shown", ms: 9 })).toEqual({ frame: 5, tree: 9 });
  });

  it("with watch mode on is ready only once watch mode is on too", () => {
    const ready = readiness(true);
    expect(ready({ name: "first_frame", ms: 5 })).toBeNull();
    expect(ready({ name: "tree_shown", ms: 9 })).toBeNull();
    expect(ready({ name: "watch_on", ms: 12 })).toEqual({ frame: 5, tree: 9 });
  });
});

describe("the probes after the start", () => {
  it("keeps the first time of each, and waits for one to come", async () => {
    const probes = probeReader();
    probes.feed({ name: "tree_shown", ms: 3 });
    const finished = probes.waitFor("run_finished", 1000);
    probes.feed({ name: "run_finished", ms: 7 });
    probes.feed({ name: "run_finished", ms: 9 });
    await expect(finished).resolves.toBe(7);
    await expect(probes.waitFor("run_finished", 1000)).resolves.toBe(7);
    expect(probes.seen.get("tree_shown")).toBe(3);
  });

  it("gives up after the time it was given, naming the probe", async () => {
    await expect(probeReader().waitFor("run_finished", 10)).rejects.toThrow(
      /run_finished.*0\.01 s/,
    );
  });

  it("fails every wait when the app dies", async () => {
    const probes = probeReader();
    const waiting = probes.waitFor("run_finished", 1000);
    probes.fail(new Error("Grace.exe exited (1)"));
    await expect(waiting).rejects.toThrow("exited");
    await expect(probes.waitFor("tree_shown", 1000)).rejects.toThrow("exited");
  });

  it("gives the next one after another, though it has come before", async () => {
    const probes = probeReader();
    probes.feed({ name: "frame", ms: 3 });
    probes.feed({ name: "selected", ms: 5 });
    probes.feed({ name: "frame", ms: 5 });
    const took = await probes.next("selected", 0, 1000, "the click changed nothing");
    expect(took).toEqual({ ms: 5, at: 1 });
    expect(await probes.next("frame", took.at + 1, 1000, "")).toEqual({ ms: 5, at: 2 });
    const later = probes.next("frame", 3, 1000, "");
    probes.feed({ name: "frame", ms: 9 });
    expect(await later).toEqual({ ms: 9, at: 3 });
    await expect(probes.next("selected", 2, 10, "the click changed nothing")).rejects.toThrow(
      "the click changed nothing in 0.01 s",
    );
  });
});

describe("a measured round", () => {
  it("fails once Grace has printed a11y_active: its views then draw without their cache", () => {
    const probes = probeReader();
    probes.feed({ name: "tree_shown", ms: 3 });
    expect(() => checkNoA11y({ probes })).not.toThrow();
    probes.feed({ name: "a11y_active", ms: 4 });
    expect(() => checkNoA11y({ probes })).toThrow(/accessibility client/);
  });
});

describe("Run all", () => {
  const PEAKS = { appPeakMB: 120, javaPeakMB: 300, appCpuMs: 900, javaCpuMs: 4000 };

  /** A started Grace and the bench's hands, recording what is done in order; `events` is the run's events file. */
  function stub(
    opts: { started?: boolean; finished?: boolean; a11y?: boolean; lastExit?: number | null } = {},
  ) {
    const { started = true, finished = true, a11y = false, lastExit = 1000 } = opts;
    const steps: string[] = [];
    const probes = probeReader();
    const app = { pid: 7, probes };
    let clicked = false;
    const deps = {
      runAll: { x: 300, y: 40 },
      startSampler: (pid: number) => {
        steps.push(`sampler ${pid}`);
        return {
          ready: Promise.resolve().then(() => void steps.push("sampler ready")),
          stop: async () => (steps.push("sampler stopped"), PEAKS),
        };
      },
      drive: async (args: string[]) => {
        steps.push(`drive ${args.join(" ")}`);
        clicked = true;
        if (started)
          setTimeout(() => {
            if (a11y) probes.feed({ name: "a11y_active", ms: 1100 });
            if (finished) probes.feed({ name: "run_finished", ms: 1250 });
            probes.feed({ name: "run_over", ms: 1250 });
          }, 5);
        return "990";
      },
      ping: async (pid: number) => {
        steps.push(`ping ${pid}`);
        return async () => (steps.push("ping stopped"), 17);
      },
      during: async () => (steps.push("during"), { "smooth.select.run.paint": 8 }),
      eventsFile: () => (clicked && started ? "events.jsonl" : null),
      lastExit: (file: string | null) => (steps.push(`last exit of ${file}`), lastExit),
      alive: () => true,
      startMs: 50,
    };
    return { app, deps, steps };
  }

  it("starts the sampler and the ping, clicks Run all, acts during the run, waits for Finished, then takes the figures", async () => {
    const { app, deps, steps } = stub();
    await expect(measureRun(app, deps)).resolves.toEqual({
      "run.memory.app": 120,
      "run.memory.java": 300,
      "run.cpu.app": 900,
      "run.cpu.java": 4000,
      "run.finishedLag": 250,
      "smooth.run.frame": 17,
      "smooth.select.run.paint": 8,
    });
    expect(steps).toEqual([
      "sampler 7",
      "sampler ready",
      "ping 7",
      "drive click 7 300 40",
      "during",
      "ping stopped",
      "sampler stopped",
      "last exit of events.jsonl",
    ]);
  });

  it("reads no lag when the run left no test in its events file", async () => {
    const { app, deps } = stub({ lastExit: null });
    expect((await measureRun(app, deps))["run.finishedLag"]).toBeNull();
  });

  it("fails soon when the click started no run, and stops the ping and the sampler", async () => {
    const { app, deps, steps } = stub({ started: false });
    await expect(measureRun(app, deps)).rejects.toThrow(/Run all did not start.*300, 40/);
    expect(steps.slice(-2)).toEqual(["ping stopped", "sampler stopped"]);
  });

  it("says how Grace died when the click on Run all killed it, not that the click missed", async () => {
    const { app, deps } = stub({ started: false });
    const drive = async (args: string[]) => {
      app.probes.fail(new Error("Grace.exe exited (3)"));
      return deps.drive(args);
    };
    await expect(measureRun(app, { ...deps, drive })).rejects.toThrow(/exited \(3\)/);
  });

  it("fails at once when the run ends other than Finished", async () => {
    const { app, deps } = stub({ finished: false });
    await expect(measureRun(app, deps)).rejects.toThrow(/not Finished/);
  });

  it("fails the round when an accessibility client connected during the run", async () => {
    const { app, deps } = stub({ a11y: true });
    await expect(measureRun(app, deps)).rejects.toThrow(/accessibility client/);
  });

  it("fails when Grace died during the run", async () => {
    const { app, deps } = stub();
    await expect(measureRun(app, { ...deps, alive: () => false })).rejects.toThrow(/exited/);
  });
});

const CONTROLS = {
  runAll: { x: 300.4, y: 40 },
  feature: { x: 10, y: 100 },
  folder: { x: 11, y: 28 },
  tests: [
    { x: 12, y: 124 },
    { x: 12, y: 148 },
  ],
  tree: { x: 200, y: 200 },
  http: { x: 13, y: 500 },
  console: { x: 14, y: 500 },
};

describe("an action's .paint", () => {
  it("is the time from the input to the first frame drawn after it took effect", async () => {
    const probes = probeReader();
    // what Grace marks after each input, in ms since it: a frame drawn before the click took effect is not its frame
    const marks: [string, number][][] = [
      [
        ["frame", 5],
        ["selected", 20],
        ["frame", 40],
        ["frame", 56],
      ], // selecting a test
      [
        ["toggled", 1],
        ["frame", 2],
      ], // closing the top folder, which is not measured
      [
        ["frame", 3],
        ["toggled", 9],
        ["frame", 31],
      ], // opening it
      [
        ["tree_scrolled", 4],
        ["frame", 6],
      ],
      [
        ["frame", 8],
        ["frame", 16],
        ["panel_shown", 18],
        ["frame", 25],
      ], // the HTTP tab
      [
        ["panel_shown", 1],
        ["frame", 2],
      ], // back to Console
    ];
    let sent = 0;
    const drive = async () => {
      sent += 1000;
      for (const [name, after] of marks[sent / 1000 - 1]) probes.feed({ name, ms: sent + after });
      return String(sent);
    };
    const ping = async () => async () => 1;
    const got = await smoothActions(
      { pid: 7, probes },
      { drive, ping },
      { state: "run", controls: CONTROLS },
    );
    expect(got).toMatchObject({
      "smooth.select.run.paint": 40,
      "smooth.expand.run.paint": 31,
      "smooth.http.run.paint": 25,
    });
  });
});

/**
 * GPUI Grace and grace-drive as processes that only talk as they do (LF-06): a script that prints the probes it is
 * started with, then whatever is added to `say` in its data folder, until it is stopped.
 */
describe("a stand-in process", { timeout: 60_000 }, () => {
  const GRACE = `
    const { existsSync, readFileSync } = require("node:fs");
    const probe = (name) => name && console.error("PROBE " + name + " " + Date.now());
    const [code, ...probes] = process.argv.slice(2);
    probes.forEach(probe);
    if (code !== "stays") process.exit(Number(code));
    const say = process.env.GRACE_USER_DATA + "/say";
    let said = 0;
    setInterval(() => {
      if (!existsSync(say)) return;
      const lines = readFileSync(say, "utf8").split("\\n").slice(0, -1);
      while (said < lines.length) probe(lines[said++]);
    }, 5);`;
  const at = { x: 40, y: 60 };
  let dir = "";
  let stop: (() => Promise<void>) | null = null;
  beforeEach(() => {
    dir = mkdtempSync(path.join(tmpdir(), "grace-gpui-test-"));
    writeFileSync(path.join(dir, "grace.cjs"), GRACE);
  });
  afterEach(async () => {
    await stop?.();
    stop = null;
    rmSync(dir, { recursive: true, force: true, maxRetries: 20, retryDelay: 100 });
  });

  async function start(args: string[], limitMs = 5000) {
    const app = await startGpui(process.execPath, {
      args: [path.join(dir, "grace.cjs"), ...args],
      project: dir,
      dataDir: path.join(dir, "data"),
      at,
      limitMs,
    });
    stop = () => app.stop();
    return app;
  }

  /** grace-drive's `click` and `wheel` on the stand-in: each call makes Grace mark what `effects` says, in turn. */
  function hands(effects: string[][]) {
    const calls: string[] = [];
    let pings = 0;
    return {
      calls,
      drive: async ([command, , ...args]: string[]) => {
        calls.push([command, ...args].join(" "));
        const sent = Date.now();
        const marks = effects[calls.length - 1] ?? [];
        appendFileSync(path.join(dir, "data", "say"), marks.map((m) => `${m}\n`).join(""));
        return String(sent);
      },
      ping: async () => async () => ++pings,
    };
  }

  it("that never draws fails the start, and says so", async () => {
    await expect(start(["stays"], 1000)).rejects.toThrow(/drew no frame in 1 s/);
  });

  it("whose tree never shows fails the start, and says so", async () => {
    await expect(start(["stays", "first_frame"], 1000)).rejects.toThrow(
      /tests tree did not show in [\d.]+ s/,
    );
  });

  it("is asked for a split's marks only by a split", async () => {
    const says = path.join(dir, "level.cjs");
    writeFileSync(
      says,
      `for (const p of ["first_frame", "tree_shown", "asked_" + process.env.GRACE_PROBE]) console.error("PROBE " + p + " 1");
      setInterval(() => {}, 1000);`,
    );
    for (const [split, asked] of [
      [undefined, "asked_1"],
      [true, "asked_split"],
    ] as const) {
      const dataDir = path.join(dir, `data-${asked}`);
      const app = await startGpui(process.execPath, {
        args: [says],
        project: dir,
        dataDir,
        at,
        split,
      });
      stop = () => app.stop();
      await app.probes.waitFor(asked, 5000);
      await stop();
      stop = null;
    }
  });

  it("that dies first fails the start with its exit code", async () => {
    await expect(start(["3", "first_frame"])).rejects.toThrow(/exited \(3\)/);
  });

  it("takes the four actions idle, each with its own ping", async () => {
    const app = await start(["stays", "first_frame", "tree_shown"]);
    const { calls, ...h } = hands([
      ["toggled", "frame"],
      ["selected", "frame"],
      ["toggled", "frame"],
      ["toggled", "frame"],
      ["tree_scrolled", "frame"],
      ["tree_scrolled", "frame"],
      ["panel_shown", "frame"],
      ["panel_shown", "frame"],
    ]);
    const got = await smoothActions(app, h, { state: "idle", controls: CONTROLS });
    expect(calls).toEqual([
      "click 10 100",
      "click 12 124",
      "click 11 28",
      "click 11 28",
      "wheel 200 200 -60",
      "wheel 200 200 60",
      "click 13 500",
      "click 14 500",
    ]);
    expect(Object.keys(got).sort()).toEqual([
      "smooth.expand.idle.frame",
      "smooth.expand.idle.paint",
      "smooth.http.idle.frame",
      "smooth.http.idle.paint",
      "smooth.scroll.idle.frame",
      "smooth.select.idle.frame",
      "smooth.select.idle.paint",
    ]);
    // each action's own ping, in the order they ran
    expect(got).toMatchObject({
      "smooth.select.idle.frame": 1,
      "smooth.expand.idle.frame": 2,
      "smooth.scroll.idle.frame": 3,
      "smooth.http.idle.frame": 4,
    });
    for (const action of ["select", "expand", "http"]) {
      const ms = got[`smooth.${action}.idle.paint`];
      expect(ms).toBeGreaterThanOrEqual(0);
      expect(ms).toBeLessThan(5000);
    }
  });

  it("takes only the actions it is asked for, the feature opened all the same", async () => {
    const app = await start(["stays", "first_frame", "tree_shown"]);
    const { calls, ...h } = hands([
      ["toggled", "frame"],
      ["panel_shown", "frame"],
      ["panel_shown", "frame"],
    ]);
    const got = await smoothActions(app, h, { state: "idle", controls: CONTROLS, only: ["http"] });
    expect(calls).toEqual(["click 10 100", "click 13 500", "click 14 500"]);
    expect(got["smooth.http.idle.paint"]).toBeGreaterThanOrEqual(0);
    expect(got["smooth.select.idle.paint"]).toBeNull();
  });

  it("gives no .frame when nothing timed the answers, not a 0", async () => {
    const app = await start(["stays", "first_frame", "tree_shown"]);
    const { drive } = hands([
      ["toggled", "frame"],
      ["panel_shown", "frame"],
      ["panel_shown", "frame"],
    ]);
    const ping = async () => async () => null;
    const what = { state: "idle" as const, controls: CONTROLS, only: ["http"] };
    const got = await smoothActions(app, { drive, ping }, what);
    expect(got["smooth.http.idle.frame"]).toBeNull();
    expect(got["smooth.http.idle.paint"]).toBeGreaterThanOrEqual(0);
  });

  it("leaves the HTTP tab open when it is asked to", async () => {
    const app = await start(["stays", "first_frame", "tree_shown"]);
    const { calls, ...h } = hands([["panel_shown", "frame"]]);
    const what = { state: "run" as const, controls: CONTROLS, only: ["http"], stay: true };
    await smoothActions(app, h, what);
    expect(calls).toEqual(["click 13 500"]);
  });

  it("whose run ends before an action leaves that action unmeasured", async () => {
    const app = await start(["stays", "first_frame", "tree_shown"]);
    // in Grace's order: it marks the run's end as it draws, before the frame. After it, the bench could go on from the
    // frame before it read the end (#480)
    const { calls, ...h } = hands([["selected", "run_over", "frame"]]);
    const got = await smoothActions(app, h, { state: "run", controls: CONTROLS });
    expect(calls).toEqual(["click 12 148"]);
    expect(got["smooth.select.run.paint"]).toBeGreaterThanOrEqual(0);
    expect(got).toMatchObject({
      "smooth.expand.run.paint": null,
      "smooth.expand.run.frame": null,
      "smooth.scroll.run.frame": null,
      "smooth.http.run.paint": null,
      "smooth.http.run.frame": null,
    });
  });

  it("that a click changes nothing in fails the round, though it drew, and says which click", async () => {
    const app = await start(["stays", "first_frame", "tree_shown"]);
    const { calls, ...h } = hands([["toggled", "frame"], ["frame"]]);
    let pinging = 0;
    const ping = async () => (pinging++, async () => pinging--);
    await expect(
      smoothActions(app, { ...h, ping }, { state: "idle", controls: CONTROLS, effectMs: 300 }),
    ).rejects.toThrow(/selecting a test: click 12 124 changed nothing in 0\.3 s/);
    expect(calls).toHaveLength(2);
    expect(pinging).toBe(0);
  });

  it("whose run never finishes fails the round, and says so", async () => {
    const app = await start(["stays", "first_frame", "tree_shown"]);
    const h = hands([]);
    await expect(
      measureRun(app, {
        ...h,
        runAll: CONTROLS.runAll,
        startSampler: () => ({
          ready: Promise.resolve(),
          stop: async () => ({ appPeakMB: 1, javaPeakMB: 1, appCpuMs: 1, javaCpuMs: 1 }),
        }),
        during: async () => ({}),
        eventsFile: () => "events.jsonl",
        lastExit: () => null,
        alive: () => true,
        limitMs: 300,
      }),
    ).rejects.toThrow(/Run all did not finish in 0\.3 s/);
    expect(h.calls).toEqual(["click 300 40"]);
  });

  /** A grace-drive that runs `body` with `args`, what it was asked. */
  function helper(body: string) {
    const file = path.join(dir, "drive.cjs");
    writeFileSync(file, `const args = process.argv.slice(2);\n${body}`);
    return [process.execPath, file];
  }

  it("of grace-drive that does not find a control fails the locate start, and says which", async () => {
    const app = await start(["stays", "first_frame", "tree_shown"]);
    const cmd = helper(
      `console.error("grace-drive: not all of [HTTP (0)] shown"); process.exit(1);`,
    );
    await expect(locateControls(app, (args) => runHelper(cmd, args))).rejects.toThrow(
      /grace-drive locate failed: .*not all of \[HTTP \(0\)\] shown/,
    );
  });

  it("of grace-drive locates every control's middle, the tests' once their feature is open", async () => {
    const app = await start(["stays", "first_frame", "tree_shown"]);
    const cmd = helper(`
      const [command, , ...controls] = args;
      const say = (m) => require("node:fs").appendFileSync(${JSON.stringify(path.join(dir, "data", "say"))}, m);
      if (command === "click") { say("toggled\\nframe\\na11y_active\\n"); console.log(Date.now()); }
      else console.log(JSON.stringify(Object.fromEntries(
        controls.map((c, i) => [c, { x: i * 10, y: controls.length, width: 4, height: 6 }]))));`);
    const got = await locateControls(app, (args) => runHelper(cmd, args));
    expect(Object.keys(got).sort()).toEqual(Object.keys(CONTROLS).sort());
    expect(got.runAll).toEqual({ x: 2, y: 9 });
    expect(got.tests).toEqual([
      { x: 2, y: 5 },
      { x: 12, y: 5 },
    ]);
  });

  it("of grace-drive ping gives the longest answer once it is stopped", async () => {
    const stopFile = path.join(dir, "stop");
    const cmd = helper(`
      console.log("pinging");
      const t = setInterval(() => {
        if (require("node:fs").existsSync(args[2])) { console.log("23 1766400000123"); clearInterval(t); }
      }, 5);`);
    const ping = await startPing(cmd, 7, stopFile);
    expect(existsSync(stopFile)).toBe(false);
    await expect(ping.stop()).resolves.toBe(23);
    expect(ping.at()).toBe(1766400000123); // when it was asked, on the probes' clock
  });

  it("of grace-drive ping that cannot ask fails, and says why", async () => {
    const cmd = helper(`console.error("process 7 has no visible window"); process.exit(1);`);
    await expect(startPing(cmd, 7, path.join(dir, "stop"))).rejects.toThrow(
      /grace-drive ping failed: process 7 has no visible window/,
    );
    const dies = helper(
      `console.log("pinging"); console.error("the window is gone"); process.exit(1);`,
    );
    const ping = await startPing(dies, 7, path.join(dir, "stop"));
    await expect(ping.stop()).rejects.toThrow(/the window is gone/);
  });

  it("finds the tests it selects in the bench's project", () => {
    writeBigProject(dir, 1);
    const feature = readFileSync(path.join(dir, "tests/area-1/module-1/feature-1.feature"), "utf8");
    const above = feature.split("\n")[0].replaceAll("@", "").split(" ");
    const names = [...feature.matchAll(/^(@.*)\nScenario: (.*)$/gm)].map(([, tags, name]) =>
      [`TreeItem:${name}`, "not run", ...above, ...tags.replaceAll("@", "").split(" ")].join(", "),
    );
    expect(TEST_ROWS).toEqual(names.slice(0, 2));
  });
});
