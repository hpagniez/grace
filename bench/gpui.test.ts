import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import path from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import {
  checkNoA11y,
  isGpui,
  measureRun,
  parseProbe,
  probeReader,
  readiness,
  seedSettings,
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
  function stand(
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
      eventsFile: () => (clicked && started ? "events.jsonl" : null),
      lastExit: (file: string | null) => (steps.push(`last exit of ${file}`), lastExit),
      alive: () => true,
      startMs: 50,
    };
    return { app, deps, steps };
  }

  it("starts the sampler, clicks Run all, waits for Finished, then takes the figures", async () => {
    const { app, deps, steps } = stand();
    await expect(measureRun(app, deps)).resolves.toEqual({
      "run.memory.app": 120,
      "run.memory.java": 300,
      "run.cpu.app": 900,
      "run.cpu.java": 4000,
      "run.finishedLag": 250,
    });
    expect(steps).toEqual([
      "sampler 7",
      "sampler ready",
      "drive click 7 300 40",
      "sampler stopped",
      "last exit of events.jsonl",
    ]);
  });

  it("reads no lag when the run left no test in its events file", async () => {
    const { app, deps } = stand({ lastExit: null });
    expect((await measureRun(app, deps))["run.finishedLag"]).toBeNull();
  });

  it("fails soon when the click started no run, and stops the sampler", async () => {
    const { app, deps, steps } = stand({ started: false });
    await expect(measureRun(app, deps)).rejects.toThrow(/Run all did not start.*300, 40/);
    expect(steps.at(-1)).toBe("sampler stopped");
  });

  it("fails at once when the run ends other than Finished", async () => {
    const { app, deps } = stand({ finished: false });
    await expect(measureRun(app, deps)).rejects.toThrow(/not Finished/);
  });

  it("fails the round when an accessibility client connected during the run", async () => {
    const { app, deps } = stand({ a11y: true });
    await expect(measureRun(app, deps)).rejects.toThrow(/accessibility client/);
  });

  it("fails when Grace died during the run", async () => {
    const { app, deps } = stand();
    await expect(measureRun(app, { ...deps, alive: () => false })).rejects.toThrow(/exited/);
  });
});
