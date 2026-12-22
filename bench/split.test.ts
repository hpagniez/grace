import { describe, expect, it } from "vitest";
import {
  answers,
  detailsRegion,
  drawing,
  firstFrame,
  forBuild,
  gcStats,
  held,
  javaArgs,
  javaCores,
  parseSplits,
  RUNS,
  splitTable,
  threadCpu,
} from "./split.mjs";

describe("parseSplits", () => {
  it("reads the splits in order, each on the 2,000-test project unless it says @10k", () => {
    expect(parseSplits("bench,quiet@10k,paint")).toEqual([
      { id: "bench", name: "bench", large: false },
      { id: "quiet@10k", name: "quiet", large: true },
      { id: "paint", name: "paint", large: false },
    ]);
  });

  it("refuses a name it does not know, and an empty list", () => {
    expect(() => parseSplits("bench,silent")).toThrow(/no such split: silent/);
    expect(() => parseSplits("")).toThrow(/no such split/);
  });
});

describe("forBuild", () => {
  it("leaves Electron Grace the splits that read it too, so its warm-up is one of them", () => {
    const splits = parseSplits("paint,load,bench,java");
    expect(forBuild(splits, true)).toEqual(splits);
    expect(forBuild(splits, false).map((s) => s.id)).toEqual(["bench", "java"]);
  });
});

/** Grace's marks: two frames with the events of a batch applied between them. */
const MARKS = [
  { name: "draw", ms: 100 },
  { name: "painted", ms: 108 },
  { name: "frame", ms: 130 },
  { name: "apply", ms: 140 },
  { name: "applied", ms: 143 },
  { name: "selected", ms: 150 },
  { name: "draw", ms: 151 },
  { name: "painted", ms: 155 },
  { name: "frame", ms: 160 },
];

describe("drawing", () => {
  it("adds up what held Grace's thread: building the frames, presenting them, applying the events", () => {
    expect(drawing(MARKS)).toEqual({
      frames: 2,
      buildMs: 12,
      presentMs: 27,
      applyMs: 3,
      buildMax: 8,
      presentMax: 22,
      applyMax: 3,
    });
  });

  it("leaves out a frame whose start came before the marks", () => {
    expect(drawing(MARKS.slice(1)).frames).toBe(1);
  });
});

describe("held", () => {
  it("says what the thread did while it left a question unanswered", () => {
    expect(held(MARKS, 104, 40)).toEqual({ build: 4, present: 22, apply: 3, other: 11 });
  });
});

describe("answers", () => {
  it("breaks up the time from what a click changed to the frame that shows it", () => {
    expect(answers(MARKS)).toEqual([{ name: "selected", at: 150, wait: 1, build: 4, present: 5 }]);
  });

  it("leaves out a click whose frame never came, and marks that are no click's", () => {
    expect(answers(MARKS.slice(0, 7))).toEqual([]);
    expect(answers([{ name: "tree_shown", ms: 1 }, ...MARKS.slice(0, 3)])).toEqual([]);
  });
});

describe("firstFrame", () => {
  it("is the first frame drawn after the input, whatever it shows", () => {
    expect(firstFrame(MARKS, 0, 90)).toBe(130);
    expect(firstFrame(MARKS, 0, 131)).toBe(160);
    expect(firstFrame(MARKS, 0, 161)).toBeNull();
  });
});

describe("threadCpu", () => {
  const t = (pid: number, id: number, cpu: number, name: string, start: string, proc = "app") => ({
    pid,
    id,
    cs: 0,
    cpu,
    name,
    start,
    proc,
  });

  it("adds up the CPU between two readings by thread name, or by where the thread started", () => {
    const before = [t(1, 1, 100, "", "Grace.exe+0x10"), t(1, 2, 50, "", "d3d10warp.dll+0x5")];
    const after = [
      t(1, 1, 400, "", "Grace.exe+0x10"),
      t(1, 2, 250, "", "d3d10warp.dll+0x5"),
      t(1, 3, 40, "", "d3d10warp.dll+0x5"),
      t(1, 4, 30, "VSyncProvider", "Grace.exe+0x90"),
      t(9, 1, 70, "CrRendererMain", "x.dll+0x1", "renderer"),
    ];
    expect(threadCpu(before, after)).toEqual({
      "app Grace.exe+0x10": 300,
      "app d3d10warp.dll": 240,
      "renderer CrRendererMain": 70,
      "app VSyncProvider": 30,
    });
  });
});

describe("gcStats", () => {
  /** A `hsperfdata` file as HotSpot writes it: a prologue of 32 bytes, then one entry after another. */
  function perfData(entries: [string, bigint | string][]) {
    const blocks = entries.map(([name, value]) => {
      const text = typeof value === "string" ? Buffer.from(`${value}\0`) : null;
      const nameAt = 20;
      const dataAt = Math.ceil((nameAt + name.length + 1) / 8) * 8;
      const entry = Buffer.alloc(Math.ceil((dataAt + (text?.length ?? 8)) / 8) * 8);
      entry.writeInt32LE(entry.length, 0);
      entry.writeInt32LE(nameAt, 4);
      entry.writeInt32LE(text?.length ?? 0, 8);
      entry.write(text ? "B" : "J", 12, "latin1");
      entry.writeInt32LE(dataAt, 16);
      entry.write(name, nameAt, "latin1");
      if (text) text.copy(entry, dataAt);
      else entry.writeBigInt64LE(value as bigint, dataAt);
      return entry;
    });
    const head = Buffer.alloc(32);
    head.writeUInt32BE(0xcafec0c0, 0);
    head.writeInt32LE(32, 24);
    head.writeInt32LE(entries.length, 28);
    return Buffer.concat([head, ...blocks]);
  }

  it("reads the collections, their time, the heap's size and Java's command line", () => {
    const file = perfData([
      ["sun.os.hrt.frequency", 10_000_000n],
      ["sun.gc.collector.0.invocations", 40n],
      ["sun.gc.collector.0.time", 5_000_000n],
      ["sun.gc.collector.1.invocations", 2n],
      ["sun.gc.collector.1.time", 1_000_000n],
      ["sun.gc.generation.0.capacity", 100_000_000n],
      ["sun.gc.generation.1.capacity", 60_000_000n],
      ["sun.gc.metaspace.capacity", 30_000_000n],
      ["java.rt.vmArgs", "-Xms64m -Xmx2g"],
      ["java.property.java.class.path", "karate.jar;p"],
      ["sun.rt.javaCommand", "io.karatelabs.Main run -T 5"],
    ]);
    expect(gcStats(file)).toEqual({
      collections: 42,
      gcMs: 600,
      heapMB: 160,
      metaspaceMB: 30,
      vmArgs: "-Xms64m -Xmx2g",
      classPath: "karate.jar;p",
      command: "io.karatelabs.Main run -T 5",
    });
  });

  it("gives null for a file that is not one, or not written yet", () => {
    expect(gcStats(Buffer.alloc(0))).toBeNull();
    expect(gcStats(Buffer.alloc(64))).toBeNull();
  });
});

describe("javaArgs", () => {
  it("makes the command line again, with another output folder", () => {
    const java = {
      vmArgs: "-Xms64m -Xmx2g",
      classPath: "karate.jar;p",
      command: "io.karatelabs.Main run -w p -o was -T 5 p",
    };
    expect(javaArgs(java, "new")).toEqual(
      "-Xms64m -Xmx2g -cp karate.jar;p io.karatelabs.Main run -w p -o new -T 5 p".split(" "),
    );
  });
});

describe("javaCores", () => {
  it("gives roomy's Java half the cores and late's every one, both set the same way", () => {
    expect(javaCores(RUNS.roomy, 4)).toBe(0b0011);
    expect(javaCores(RUNS.late, 4)).toBe(0b1111);
    expect(javaCores(RUNS.roomy, 1)).toBe(1);
    // `late` is `roomy` but for the cores
    expect({ ...RUNS.late, roomy: true }).toEqual(RUNS.roomy);
  });
});

describe("detailsRegion", () => {
  it("is the right pane: right of the tree, under the top row, above the bottom panel", () => {
    // where a 1024 x 768 screen puts them
    const controls = {
      runAll: { x: 969, y: 34.5 },
      folder: { x: 29.5, y: 166.5 },
      tree: { x: 261, y: 327 },
      console: { x: 63.5, y: 524.5 },
    };
    expect(detailsRegion(controls)).toEqual({ left: 543, top: 175, width: 426, height: 270 });
  });
});

describe("splitTable", () => {
  it("gives each split's median and range of each build, without the warm-up", () => {
    const row = (build: "a" | "b", warmup: boolean, ms: number | null) => ({
      build,
      split: "quiet",
      warmup,
      values: { "run.cpu.app": ms },
    });
    const table = splitTable({
      machine: "a VM",
      builds: { a: "rc.9", b: "head" },
      rows: [
        row("a", true, 9000),
        row("a", false, 10),
        row("a", false, 30),
        row("a", false, 20),
        row("b", false, 5),
        row("b", false, null),
      ],
    });
    expect(table).toContain("| `quiet` | `run.cpu.app` | 20 (10 to 30, 3) | 5 (5 to 5, 1) |");
    expect(table).not.toContain("9000");
  });
});
