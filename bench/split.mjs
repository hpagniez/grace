// `bench.mjs --split`: the bench's Run all again, one thing taken away or added at a time, to find why a measure reads
// what it does (docs/checks/2026-12-22-gpui-p6-rehearsal-misses.md). It judges nothing: it prints each split's figures
// side by side. This file is what the splits are and what is made of their readings; bench.mjs does them.
import { median } from "./stats.mjs";

/** @typedef {{ name: string, ms: number }} Mark */
/** @typedef {Required<import("./system.mjs").Thread>} Thread */
/** @typedef {{ left: number, top: number, width: number, height: number }} Region */
/** @typedef {"select" | "expand" | "scroll" | "http"} Action */
/**
 * What a split does around Run all. `idle`: the four actions before it. `run`: the actions during it. `timed`: the
 * bench's own timing, GPUI Grace's pings and Electron Grace's frame log. `hidden`: the window is minimised for the run,
 * so nothing is drawn. `late`: the actions wait for the run's own Java, which comes after its dry run's, and for its
 * cores to be set, to every one. `roomy`: they are set to half of them, so Grace has the others. `stay`: the HTTP tab is left open, where the
 * bench goes back to the Console. Every split opens the first feature, on both apps; Electron Grace selects it too.
 * @typedef {{ idle: boolean, run: Action[], timed: boolean, hidden?: true, late?: true, roomy?: true, stay?: true }} Plan
 */

/** @type {Action[]} */
export const ACTIONS = ["select", "expand", "scroll", "http"];

/**
 * The splits of the run. `bench` is what the bench does; each other one names what is left of it. One thing at a time:
 * `bench`, `idle-actions` (no action in the run), `ping` (none before it either), `quiet`, `hidden`.
 */
/** @type {Record<string, Plan>} */
export const RUNS = {
  bench: { idle: true, run: ACTIONS, timed: true },
  actions: { idle: true, run: ACTIONS, timed: false },
  ping: { idle: false, run: [], timed: true },
  quiet: { idle: false, run: [], timed: false },
  hidden: { idle: false, run: [], timed: false, hidden: true },
  // one thing apart from each other, not from `bench`, whose actions come sooner
  late: { idle: true, run: ACTIONS, timed: true, late: true },
  roomy: { idle: true, run: ACTIONS, timed: true, late: true, roomy: true },
  // each is the one before it and one action, timed as the bench does
  "idle-actions": { idle: true, run: [], timed: true },
  "only-select": { idle: true, run: ["select"], timed: true },
  "only-expand": { idle: true, run: ["expand"], timed: true },
  "only-scroll": { idle: true, run: ["scroll"], timed: true },
  "only-http": { idle: true, run: ["http"], timed: true },
  "http-stay": { idle: true, run: ["http"], timed: true, stay: true },
};
/**
 * The splits that are not a run's. On GPUI Grace alone: `paint`, one click timed by its own marks and by the screen's
 * pixels, and `load`, the idle actions with every core kept busy. On both: `java`, the Java of the split before it, with no app.
 */
export const OTHERS = ["paint", "load", "java"];

/** @typedef {{ id: string, name: string, large: boolean }} Split */

/**
 * The splits that read a build: Electron Grace has no `paint` or `load`.
 * @param {Split[]} splits
 * @param {boolean} gpui
 */
export const forBuild = (splits, gpui) =>
  splits.filter(({ name }) => gpui || !["paint", "load"].includes(name));

/**
 * The splits of `--split a,b@10k`, in order. Throws on a name that is none.
 * @param {string} list
 * @returns {Split[]}
 */
export function parseSplits(list) {
  return list.split(",").map((id) => {
    const large = id.endsWith("@10k");
    const name = large ? id.slice(0, -"@10k".length) : id;
    if (!(name in RUNS) && !OTHERS.includes(name)) throw new Error(`no such split: ${name}`);
    return { id, name, large };
  });
}

/**
 * What held Grace's thread, from its marks: each frame's build (`draw` to `painted`: the views, the layout, the scene)
 * and present (to `frame`: the scene handed to the GPU, or to the CPU that stands in for one), and each batch of the
 * runner's events (`apply` to `applied`).
 * @param {Mark[]} marks
 * @returns {{ kind: "build" | "present" | "apply", from: number, to: number }[]}
 */
function work(marks) {
  /** @type {ReturnType<typeof work>} */
  const out = [];
  /** @type {Record<string, number | null>} */
  const at = { draw: null, painted: null, apply: null };
  const span = (
    /** @type {"build" | "present" | "apply"} */ kind,
    /** @type {string} */ start,
    /** @type {number} */ to,
  ) => {
    const from = at[start];
    if (from !== null) out.push({ kind, from, to });
    at[start] = null;
    return from !== null;
  };
  for (const { name, ms } of marks) {
    if (name === "draw" || name === "apply") at[name] = ms;
    else if (name === "painted" && span("build", "draw", ms)) at.painted = ms;
    else if (name === "frame") span("present", "painted", ms);
    else if (name === "applied") span("apply", "apply", ms);
  }
  return out;
}

/** The time in each kind of `work`, in all and at the longest, and how many frames were drawn. */
export function drawing(/** @type {Mark[]} */ marks) {
  const out = {
    frames: 0,
    buildMs: 0,
    presentMs: 0,
    applyMs: 0,
    buildMax: 0,
    presentMax: 0,
    applyMax: 0,
  };
  for (const { kind, from, to } of work(marks)) {
    if (kind === "present") out.frames++;
    out[`${kind}Ms`] += to - from;
    out[`${kind}Max`] = Math.max(out[`${kind}Max`], to - from);
  }
  return out;
}

/**
 * What Grace's thread did in the `ms` from `at`, the longest it left a ping unanswered: the ms of each kind of `work`,
 * and of none.
 * @param {Mark[]} marks
 * @param {number} at
 * @param {number} ms
 */
export function held(marks, at, ms) {
  const out = { build: 0, present: 0, apply: 0, other: ms };
  for (const { kind, from, to } of work(marks)) {
    const inside = Math.max(0, Math.min(to, at + ms) - Math.max(from, at));
    out[kind] += inside;
    out.other -= inside;
  }
  return out;
}

/**
 * For each click that changed something, from Grace's mark of it to the frame that shows it: the wait until that frame
 * starts, its build and its present, in ms.
 * @param {Mark[]} marks
 */
export function answers(marks) {
  const clicks = marks
    .map((mark, i) => ({ ...mark, i }))
    .filter((m) => ["selected", "toggled", "panel_shown"].includes(m.name));
  return clicks.flatMap(({ name, ms, i }) => {
    const next = (/** @type {string} */ of, /** @type {number} */ from) =>
      marks.findIndex((m, j) => j > from && m.name === of);
    const draw = next("draw", i);
    const painted = draw < 0 ? -1 : next("painted", draw);
    const frame = painted < 0 ? -1 : next("frame", painted);
    if (frame < 0) return [];
    return {
      name,
      at: ms,
      wait: marks[draw].ms - ms,
      build: marks[painted].ms - marks[draw].ms,
      present: marks[frame].ms - marks[painted].ms,
    };
  });
}

/**
 * When the first frame after an input at `sent` was drawn, whatever it shows: ADR 0035's end of `.paint`. Null when none.
 * @param {Mark[]} marks
 * @param {number} from the place in `marks` to look from
 * @param {number} sent
 */
export const firstFrame = (marks, from, sent) =>
  marks.slice(from).find((m) => m.name === "frame" && m.ms >= sent)?.ms ?? null;

/**
 * The CPU in ms each thread of a tree used between two `threads` readings, the most first, by its process and its name;
 * one with no name by the module it started in, and in an exe by the place too, which tells the main thread from others.
 * A thread that ended between the two is not seen.
 * @param {Thread[]} before
 * @param {Thread[]} after
 * @returns {Record<string, number>}
 */
export function threadCpu(before, after) {
  const was = new Map(before.map((t) => [`${t.pid}:${t.id}`, t.cpu]));
  /** @type {Map<string, number>} */
  const sums = new Map();
  for (const t of after) {
    const module = /\.exe\+/i.test(t.start) ? t.start : t.start.split("+")[0];
    const key = `${t.proc} ${t.name || module || "unknown"}`;
    sums.set(key, (sums.get(key) ?? 0) + t.cpu - (was.get(`${t.pid}:${t.id}`) ?? 0));
  }
  return Object.fromEntries([...sums].filter(([, ms]) => ms > 0).sort((a, b) => b[1] - a[1]));
}

/**
 * What a JVM says of itself in its `hsperfdata` file, which it keeps in the temp folder while it runs: its collections
 * and their time, the size of its heap and metaspace, and its command line. Null while the file holds none of it.
 * @param {Buffer} file
 */
export function gcStats(file) {
  if (file.length < 32 || file.readUInt32BE(0) !== 0xcafec0c0) return null;
  /** @type {Map<string, any>} */
  const all = new Map();
  let at = file.readInt32LE(24);
  for (let n = file.readInt32LE(28); n > 0 && at + 20 <= file.length; n--) {
    const [length, nameAt, vector] = [0, 4, 8].map((o) => file.readInt32LE(at + o));
    const dataAt = at + file.readInt32LE(at + 16);
    if (length <= 0 || at + length > file.length) break;
    const name = file.toString("latin1", at + nameAt, file.indexOf(0, at + nameAt));
    if (vector) all.set(name, file.toString("utf8", dataAt, dataAt + vector).split("\0")[0]);
    else if (file[at + 12] === 0x4a) all.set(name, Number(file.readBigInt64LE(dataAt)));
    at += length;
  }
  const command = all.get("sun.rt.javaCommand");
  if (!command) return null;
  const sum = (/** @type {RegExp} */ of) =>
    [...all].reduce((n, [name, v]) => (of.test(name) ? n + v : n), 0);
  const mb = (/** @type {number} */ bytes) => Math.round(bytes / 1e5) / 10;
  return {
    collections: sum(/^sun\.gc\.collector\.\d+\.invocations$/),
    gcMs: Math.round(
      (sum(/^sun\.gc\.collector\.\d+\.time$/) * 1000) / all.get("sun.os.hrt.frequency"),
    ),
    heapMB: mb(sum(/^sun\.gc\.generation\.\d+\.capacity$/)),
    metaspaceMB: mb(all.get("sun.gc.metaspace.capacity") ?? 0),
    vmArgs: String(all.get("java.rt.vmArgs") ?? ""),
    classPath: String(all.get("java.property.java.class.path") ?? ""),
    command: String(command),
  };
}

/**
 * The arguments that start the Java `gcStats` read again, writing to `outDir`.
 * shortcut: split at the spaces, so it holds while no path of the bench has one, as on CI.
 * @param {{ vmArgs: string, classPath: string, command: string }} java
 * @param {string} outDir
 */
export function javaArgs({ vmArgs, classPath, command }, outDir) {
  const run = command.split(" ");
  run[run.indexOf("-o") + 1] = outDir;
  return [...vmArgs.split(" ").filter(Boolean), "-cp", classPath, ...run];
}

/**
 * The cores a `late` split sets its Java to, as a bit mask: half of them with `roomy`, else every one, so that the two
 * differ by the cores alone and not by the setting's own time and CPU.
 * @param {Plan} plan
 * @param {number} cores the machine's
 */
export const javaCores = ({ roomy }, cores) => 2 ** (roomy ? Math.max(1, cores >> 1) : cores) - 1;

/**
 * The details pane on the screen, from where the controls around it are.
 * @param {Pick<import("./gpui.mjs").Controls, "runAll" | "folder" | "tree" | "console">} controls
 * @returns {Region}
 */
export function detailsRegion({ runAll, folder, tree, console }) {
  const left = Math.round(2 * tree.x - folder.x + 50);
  const top = Math.round(folder.y + 8);
  return {
    left,
    top,
    width: Math.round(runAll.x) - left,
    height: Math.round(console.y - 80) - top,
  };
}

/** @typedef {{ build: "a" | "b", split: string, warmup: boolean, values: Record<string, number | null>, timeline?: unknown }} Row */

/**
 * One line per split and measure: each build's median, its range and how many rounds gave a value.
 * @param {{ machine: string, builds: { a: string | null, b: string }, rows: Row[] }} report
 */
export function splitTable({ machine, builds, rows }) {
  const lines = [
    `### Splits: ${builds.b}${builds.a ? ` against ${builds.a}` : ""}`,
    "",
    `Machine: ${machine}`,
    "",
    "Median (lowest to highest, rounds with a value) after a warm-up.",
    "",
    `| Split | Reading | A (${builds.a ?? "none"}) | B (${builds.b}) |`,
    "|---|---|---|---|",
  ];
  const measured = rows.filter((r) => !r.warmup);
  const cell = (
    /** @type {string} */ build,
    /** @type {string} */ split,
    /** @type {string} */ id,
  ) => {
    const of = measured.filter((r) => r.build === build && r.split === split);
    const got = of.map((r) => r.values[id] ?? null).filter((v) => v !== null);
    if (!got.length) return "–";
    const n = (/** @type {number | null} */ v) => String(Math.round(Number(v) * 10) / 10);
    return `${n(median(got))} (${n(Math.min(...got))} to ${n(Math.max(...got))}, ${got.length})`;
  };
  for (const split of new Set(measured.map((r) => r.split))) {
    const of = measured.filter((r) => r.split === split);
    for (const id of new Set(of.flatMap((r) => Object.keys(r.values))))
      lines.push(
        `| \`${split}\` | \`${id}\` | ${cell("a", split, id)} | ${cell("b", split, id)} |`,
      );
  }
  return `${lines.join("\n")}\n`;
}
