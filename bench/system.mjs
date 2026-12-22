// What the bench reads off a Windows machine: memory and CPU of the app's process tree, the machine's load, the
// window's state and a folder's size (docs/specs/2026-10-31-light-and-fast.md). Measuring must not load the machine,
// so each question is one PowerShell call and the sampler is one long-lived loop, never a PowerShell per sample.
import { execFile, spawn } from "node:child_process";
import { readdirSync, statSync } from "node:fs";
import os from "node:os";
import path from "node:path";
import readline from "node:readline";
import { setTimeout as sleep } from "node:timers/promises";
import { promisify } from "node:util";

/** @typedef {{ privateMB: number, cpuMs: number }} Usage */
/** @typedef {{ app: Usage, java: Usage }} Sample `java.exe` and the `conhost.exe` under it are `java`, everything else is `app`. */
/** @typedef {{ id: number, parent: number, name: string, bytes: number, cpu: number }} Proc One process: its private working set in bytes and its CPU time in 100 ns ticks. */

const JAVA = /^java\.exe$/i;
const CONHOST = /^conhost\.exe$/i;
const PS_FLAGS = ["-NoProfile", "-NonInteractive", "-Command"];
const execFileAsync = promisify(execFile);
/** A cold PowerShell and its first CIM call take seconds on a loaded machine. */
const FIRST_SAMPLE_MS = 60_000;
/** How long `cpuLoad` watches the machine. */
const LOAD_WINDOW_MS = 1_000;

/** Runs `script` in a fresh PowerShell and gives its stdout; a failure carries PowerShell's own message, not the script. */
async function powershell(script) {
  try {
    const { stdout } = await execFileAsync("powershell.exe", [...PS_FLAGS, script], {
      encoding: "utf8",
      windowsHide: true,
      timeout: 60_000, // a hung PowerShell must not hold the bench for ever
    });
    return stdout;
  } catch (e) {
    throw new Error(`powershell failed: ${e.stderr?.trim() || e.message}`);
  }
}

/**
 * PowerShell that defines `Select-Tree $all $rootPid [$rootStarted]`: the ids of `rootPid` and everything under it, from
 * `$all` (Win32_Process with ProcessId, ParentProcessId and CreationDate). A process joins only when it started after the
 * parent it names: Windows keeps a dead parent's id in ParentProcessId and reuses ids, so an older process can name one of
 * the tree's ids without being its child. `$rootStarted` stands in for the root's start once the root is gone.
 */
export const SELECT_TREE = `
function Select-Tree($all, [int]$rootPid, $rootStarted) {
  $started = @{ $rootPid = $rootStarted }; foreach ($p in $all) { $started[[int]$p.ProcessId] = $p.CreationDate }
  $ids = [System.Collections.Generic.HashSet[int]]::new(); [void]$ids.Add($rootPid)
  do { $n = $ids.Count; foreach ($p in $all) { $parent = [int]$p.ParentProcessId; if ($ids.Contains($parent) -and $p.CreationDate -ge $started[$parent]) { [void]$ids.Add([int]$p.ProcessId) } } } while ($ids.Count -ne $n)
  ,$ids
}
`;

/** PowerShell that defines `Measure-Tree`: one JSON line, the processes of the tree under `rootPid` (a `Proc` each). */
function treeScript(rootPid) {
  if (!Number.isInteger(rootPid)) throw new TypeError(`not a process id: ${rootPid}`);
  return `${SELECT_TREE}
function Measure-Tree {
  $all = Get-CimInstance Win32_Process -Property ProcessId, ParentProcessId, CreationDate, Name, KernelModeTime, UserModeTime
  $ids = Select-Tree $all ${rootPid}
  # The raw class holds the same WorkingSetPrivate as the formatted one (Task Manager's Memory column) for a fifth of the cost.
  $private = @{}
  Get-CimInstance Win32_PerfRawData_PerfProc_Process -Filter (($ids | ForEach-Object { "IDProcess=$_" }) -join ' OR ') -Property IDProcess, WorkingSetPrivate |
    ForEach-Object { $private[[int]$_.IDProcess] = [long]$_.WorkingSetPrivate }
  $tree = @($all | Where-Object { $ids.Contains([int]$_.ProcessId) } | ForEach-Object {
    [pscustomobject]@{ id = [int]$_.ProcessId; parent = [int]$_.ParentProcessId; name = $_.Name; bytes = [long]$private[[int]$_.ProcessId]; cpu = [long]($_.KernelModeTime + $_.UserModeTime) }
  })
  ConvertTo-Json -Compress -InputObject $tree
}
`;
}

/**
 * Which processes of a tree are Java's: `java.exe` is, and so is a `conhost.exe` whose parent is a `java.exe` of the tree:
 * Windows gives a console process a conhost, and only Java's belongs to Java. Any other conhost, such as one under a
 * console tool the app started, is the app's.
 * @param {Proc[]} procs
 * @returns {(p: Proc) => boolean}
 */
function javaOf(procs) {
  const javaIds = new Set(procs.filter((p) => JAVA.test(p.name)).map((p) => p.id));
  return (p) => javaIds.has(p.id) || (CONHOST.test(p.name) && javaIds.has(p.parent));
}

/**
 * Splits a process tree into the Java side and the app side (see `javaOf`).
 * @param {Proc[]} procs
 * @returns {Sample}
 */
export function splitTree(procs) {
  const isJava = javaOf(procs);
  const sums = { app: { bytes: 0, cpu: 0 }, java: { bytes: 0, cpu: 0 } };
  for (const p of procs) {
    const sum = isJava(p) ? sums.java : sums.app;
    sum.bytes += p.bytes;
    sum.cpu += p.cpu;
  }
  const usage = ({ bytes, cpu }) => ({
    privateMB: Math.round(bytes / 1e5) / 10,
    cpuMs: Math.round(cpu / 1e4),
  });
  return { app: usage(sums.app), java: usage(sums.java) };
}

/**
 * Adds up the CPU time each process of a tree used while it was watched, app and Java apart. A process counts from its
 * first reading (from zero when it appeared after the first reading) to its last, so one that has exited keeps what it
 * used: the tree's own total loses it, and the Karate JVM is gone by the time a run reads "Finished". What a process used
 * between its last reading and its exit, up to one sampling period, is not seen.
 * @returns {{ add(procs: Proc[]): void, total(): { appCpuMs: number, javaCpuMs: number } }}
 */
export function cpuMeter() {
  /** @type {Map<number, { java: boolean, base: number, last: number }>} */
  const seen = new Map();
  let first = true;
  return {
    add(procs) {
      const isJava = javaOf(procs);
      for (const p of procs) {
        const before = seen.get(p.id);
        seen.set(p.id, {
          java: isJava(p),
          base: before?.base ?? (first ? p.cpu : 0),
          last: Math.max(before?.last ?? 0, p.cpu),
        });
      }
      first = false;
    },
    total() {
      const sums = { app: 0, java: 0 };
      for (const { java, base, last } of seen.values()) sums[java ? "java" : "app"] += last - base;
      return { appCpuMs: Math.round(sums.app / 1e4), javaCpuMs: Math.round(sums.java / 1e4) };
    },
  };
}

/**
 * The processes in one `Measure-Tree` line, or null when `rootPid` is not among them: the process is gone, and zeros
 * would read as a tree that uses no memory.
 * @param {string} line
 * @param {number} rootPid
 * @returns {Proc[] | null}
 */
function parse(line, rootPid) {
  const procs = [JSON.parse(line)].flat();
  return procs.some((p) => p.id === rootPid) ? procs : null;
}

/**
 * Private working set (MB of 10^6 bytes) and CPU time (kernel plus user, ms) of the process tree under `rootPid`.
 * Rejects when `rootPid` is not running.
 * @param {number} rootPid
 * @returns {Promise<Sample>}
 */
export async function sample(rootPid) {
  const out = await powershell(
    `$ErrorActionPreference = 'Stop'\n${treeScript(rootPid)}\nMeasure-Tree`,
  );
  const procs = parse(out, rootPid);
  if (!procs) throw new Error(`process ${rootPid} is not running`);
  return splitTree(procs);
}

/**
 * Samples the tree under `rootPid` every `everyMs` from one PowerShell loop. `ready` settles with the first sample: wait
 * for it before what is to be measured starts, or the PowerShell's slow start eats the beginning. `stop()` ends the
 * loop, waiting for the first sample if none came yet, and gives the peak private memory seen and the CPU time used
 * since the first sample (see `cpuMeter`); `pid` is its PowerShell's, for a caller that must kill it. `ready` and `stop()` reject, rather than give figures that under-report,
 * when `rootPid` was not running at the first sample, no sample came in a minute, or the sampler's PowerShell died
 * before `stop()`. A root that exits later just ends the samples: the figures so far stand.
 * @param {number} rootPid
 * @param {number} [everyMs]
 * @param {(procs: Proc[]) => void} [onSample] gets each sample's processes
 * @returns {{ pid: number | undefined, ready: Promise<void>, stop(): Promise<{ appPeakMB: number, javaPeakMB: number, appCpuMs: number, javaCpuMs: number }> }}
 */
export function startSampler(rootPid, everyMs = 500, onSample) {
  if (!Number.isInteger(everyMs) || everyMs < 1)
    throw new TypeError(`not a period in ms: ${everyMs}`);
  const ps = spawn(
    "powershell.exe",
    [
      ...PS_FLAGS,
      `${treeScript(rootPid)}
while ($true) {
  $tick = [Diagnostics.Stopwatch]::StartNew()
  [Console]::Out.WriteLine((Measure-Tree))
  $rest = ${everyMs} - $tick.ElapsedMilliseconds
  if ($rest -gt 0) { Start-Sleep -Milliseconds $rest }
}`,
    ],
    { stdio: ["ignore", "pipe", "ignore"], windowsHide: true },
  );
  const exited = new Promise((resolve) => {
    ps.once("exit", resolve);
    ps.once("error", resolve);
  });
  const first = Promise.withResolvers();
  first.promise.catch(() => {}); // `stop` reports it; until then it is not unhandled
  const fail = (/** @type {Error} */ e) => {
    clearTimeout(late);
    first.reject(e);
  };
  const late = setTimeout(
    () => fail(new Error(`no sample in ${FIRST_SAMPLE_MS / 1000} s`)),
    FIRST_SAMPLE_MS,
  );
  ps.once("error", fail);
  ps.once("exit", (code) =>
    fail(new Error(`the sampler exited (${code}) before its first sample`)),
  );

  let appPeakMB = 0;
  let javaPeakMB = 0;
  let sampled = false;
  const meter = cpuMeter();
  readline.createInterface({ input: ps.stdout }).on("line", (line) => {
    const procs = parse(line, rootPid);
    if (!procs) {
      if (!sampled) fail(new Error(`process ${rootPid} is not running`));
      return;
    }
    const s = splitTree(procs);
    meter.add(procs);
    onSample?.(procs);
    appPeakMB = Math.max(appPeakMB, s.app.privateMB);
    javaPeakMB = Math.max(javaPeakMB, s.java.privateMB);
    sampled = true;
    clearTimeout(late);
    first.resolve();
  });

  return {
    pid: ps.pid,
    ready: first.promise,
    async stop() {
      const died = ps.exitCode !== null || ps.signalCode !== null;
      try {
        if (died) throw new Error("the sampler died");
        await first.promise;
      } finally {
        ps.kill();
        await exited;
      }
      return { appPeakMB, javaPeakMB, ...meter.total() };
    },
  };
}

/** Busy and total CPU time of every core since boot, ms. Windows' kernel time (idle included) is split into sys and idle. */
function cpuTimes() {
  let busy = 0;
  let total = 0;
  for (const { times } of os.cpus()) {
    busy += times.user + times.sys;
    total += times.user + times.sys + times.idle;
  }
  return { busy, total };
}

/**
 * The machine's CPU use, 0 to 100, over the last second. Read in-process: no PowerShell to load the machine it asks about.
 * @returns {Promise<number>}
 */
export async function cpuLoad() {
  const before = cpuTimes();
  await sleep(LOAD_WINDOW_MS);
  const after = cpuTimes();
  return (100 * (after.busy - before.busy)) / (after.total - before.total);
}

/**
 * Reads the load every `everyMs` until it is under `under` percent, or `maxMs` pass. Gives the last reading either way:
 * a caller that must have a quiet machine checks `load`.
 * @param {{ under?: number, maxMs?: number, everyMs?: number, read?: () => Promise<number> }} [opts]
 * @returns {Promise<{ load: number, waitedMs: number }>}
 */
export async function waitForQuiet({
  under = 35,
  maxMs = 300_000,
  everyMs = 2_000,
  read = cpuLoad,
} = {}) {
  const start = Date.now();
  for (;;) {
    const load = await read();
    const waitedMs = Date.now() - start;
    if (load < under || waitedMs >= maxMs) return { load, waitedMs };
    await sleep(everyMs);
  }
}

/**
 * Minimises the main window of process `pid` (SW_MINIMIZE). Rejects when the process has none: CDP cannot reach the main
 * process, so this is a Win32 call, and silently leaving the window up would measure "minimised" CPU on a shown window.
 * @param {number} pid
 * @returns {Promise<void>}
 */
export async function minimise(pid) {
  if (!Number.isInteger(pid)) throw new TypeError(`not a process id: ${pid}`);
  await powershell(`
Add-Type -Namespace Win32 -Name User32 -MemberDefinition '[DllImport("user32.dll")] public static extern bool ShowWindow(IntPtr hWnd, int nCmdShow);'
$handle = (Get-Process -Id ${pid}).MainWindowHandle
if ($handle -eq 0) { [Console]::Error.WriteLine('process ${pid} has no window'); exit 1 }
[void][Win32.User32]::ShowWindow($handle, 6)`);
}

/**
 * Keeps process `pid` to the cores of the bit mask `mask`, and reads it back. Rejects when it did not take: a split that
 * kept nothing back would read as one that did.
 * @param {number} pid
 * @param {number} mask
 * @returns {Promise<void>}
 */
export async function keepTo(pid, mask) {
  if (!Number.isInteger(pid)) throw new TypeError(`not a process id: ${pid}`);
  if (!Number.isInteger(mask) || mask < 1) throw new TypeError(`not a mask of cores: ${mask}`);
  const out = await powershell(`$ErrorActionPreference = 'Stop'
(Get-Process -Id ${pid}).ProcessorAffinity = ${mask}
(Get-Process -Id ${pid}).ProcessorAffinity.ToInt64()`);
  if (Number(out) !== mask)
    throw new Error(`process ${pid} runs on cores ${out.trim()}, not ${mask}`);
}

/** @typedef {{ name: string, primary: boolean, x: number, y: number, width: number, height: number }} Screen A screen's device name and its work area (the screen less the taskbar). */

/**
 * Every screen of the machine with its work area, from one PowerShell call.
 * @returns {Promise<Screen[]>}
 */
export async function screens() {
  const out = await powershell(`
Add-Type -AssemblyName System.Windows.Forms
$all = @([System.Windows.Forms.Screen]::AllScreens | ForEach-Object { [pscustomobject]@{ name = $_.DeviceName; primary = $_.Primary; x = $_.WorkingArea.X; y = $_.WorkingArea.Y; width = $_.WorkingArea.Width; height = $_.WorkingArea.Height } })
ConvertTo-Json -Compress -InputObject $all`);
  return JSON.parse(out);
}

/**
 * Where a `width` x `height` window goes: centred in the work area of the first screen that is not the main one, by
 * device name, so every run uses the same screen and the person at the machine keeps the main one; at 40, 40 on the
 * main screen when there is no other (CI). A work area smaller than the window gets it at its top left corner.
 * shortcut: PowerShell's pixels equal Electron's at 100% scaling; at another scale the window may sit off centre
 * (the app keeps it on the screen it overlaps most), take the scale from Electron if that matters.
 * @param {Screen[]} all
 * @returns {{ x: number, y: number, screen: Screen | null }}
 */
export function windowSpot(all, width = 1400, height = 900) {
  const [other] = all.filter((s) => !s.primary).sort((p, q) => p.name.localeCompare(q.name));
  if (!other) return { x: 40, y: 40, screen: null };
  const centre = (
    /** @type {number} */ start,
    /** @type {number} */ room,
    /** @type {number} */ size,
  ) => start + Math.max(0, Math.round((room - size) / 2));
  return {
    x: centre(other.x, other.width, width),
    y: centre(other.y, other.height, height),
    screen: other,
  };
}

/**
 * Size of the files under `dir`, in MB of 10^6 bytes to one decimal.
 * @param {string} dir
 * @returns {number}
 */
export function folderMB(dir) {
  let bytes = 0;
  for (const entry of readdirSync(dir, { recursive: true, withFileTypes: true }))
    if (entry.isFile()) bytes += statSync(path.join(entry.parentPath, entry.name)).size;
  return Math.round(bytes / 1e5) / 10;
}

/**
 * A GPU driver's user-mode DLL: NVIDIA's D3D and OpenGL ones, AMD's and Intel's. Any app with a D3D11 device gets a
 * thread of the driver's that wakes on its own, and the app cannot stop it, so it is reported apart from the app's own
 * wake-ups (ADR 0031, "Wake-ups while minimised count only Grace's own threads").
 */
export const GPU_DRIVER =
  /^(nvwgf2umx?|nvd3dumx?|nvoglv(32|64)|nvldumdx?|amdxx(32|64)|amdxc(32|64)|atidxx(32|64)|atiumd(64|6a)|aticfx(32|64)|igd10iumd(32|64)|igd12umd(32|64)|igdumdim(32|64)|igc(32|64))\.dll$/i;

/** @typedef {{ pid: number, id: number, cs: number, start: string, cpu?: number, name?: string, proc?: string }} Thread One thread: its context switches so far and the module its start address is in (`name.dll+0x…`, or a bare address); for a split, its CPU in ms so far, the name it gave itself (often none) and its process, Electron's `--type`, else `app`. */

/**
 * Every thread of the tree under `rootPid`, from one PowerShell call: its context switches so far and where it
 * started. Needs no admin rights. From the GPUI prototype's `measure/windows/thread-wakeups.ps1`.
 * With `split`, for `bench.mjs --split`, its CPU, its name and its process too: more to read, so never in a judged
 * round, whose two readings fall inside `idle.cpu.minimised`.
 * @param {number} rootPid
 * @param {{ split?: boolean }} [opts]
 * @returns {Promise<Thread[]>}
 */
export async function threads(rootPid, { split = false } = {}) {
  /** What the script says only for a split. */
  const only = (/** @type {string} */ text) => (split ? text : "");
  if (!Number.isInteger(rootPid)) throw new TypeError(`not a process id: ${rootPid}`);
  const out = await powershell(`$ErrorActionPreference = 'Stop'
${SELECT_TREE}
Add-Type -Namespace Bench -Name Thread -MemberDefinition @'
[DllImport("kernel32.dll")] public static extern IntPtr OpenThread(uint access, bool inherit, uint id);
[DllImport("kernel32.dll")] public static extern bool CloseHandle(IntPtr h);
[DllImport("ntdll.dll")] public static extern int NtQueryInformationThread(IntPtr h, int cls, out IntPtr info, int size, IntPtr ret);${only(`
[DllImport("kernel32.dll")] public static extern int GetThreadDescription(IntPtr h, [MarshalAs(UnmanagedType.LPWStr)] out string name);`)}
'@
$all = Get-CimInstance Win32_Process -Property ProcessId, ParentProcessId, CreationDate${only(", CommandLine")}
$ids = Select-Tree $all ${rootPid}${only(`
$proc = @{}; foreach ($p in $all) { $proc[[int]$p.ProcessId] = if ($p.CommandLine -match '--type=([\\w-]+)') { $Matches[1] } else { 'app' } }`)}
if (-not ($all | Where-Object { $_.ProcessId -eq ${rootPid} })) { [Console]::Error.WriteLine('process ${rootPid} is not running'); exit 1 }
$rows = foreach ($p in $ids) {
  $mods = try { (Get-Process -Id $p).Modules | ForEach-Object { [pscustomobject]@{ n = $_.ModuleName; b = $_.BaseAddress.ToInt64(); e = $_.BaseAddress.ToInt64() + $_.ModuleMemorySize } } } catch { @() }
  Get-CimInstance -Query "SELECT IDThread, ContextSwitchesPersec${only(", PercentProcessorTime")} FROM Win32_PerfRawData_PerfProc_Thread WHERE IDProcess=$p" | ForEach-Object {
    $start = ''${only("; $name = ''")}
    $h = [Bench.Thread]::OpenThread(0x0040, $false, [uint32]$_.IDThread) # THREAD_QUERY_INFORMATION
    if ($h -ne [IntPtr]::Zero) {
      $a = [IntPtr]::Zero
      if ([Bench.Thread]::NtQueryInformationThread($h, 9, [ref]$a, [IntPtr]::Size, [IntPtr]::Zero) -eq 0) { # ThreadQuerySetWin32StartAddress
        $v = $a.ToInt64(); $m = $mods | Where-Object { $v -ge $_.b -and $v -lt $_.e } | Select-Object -First 1
        $start = if ($m) { '{0}+0x{1:x}' -f $m.n, ($v - $m.b) } else { '0x{0:x}' -f $v }
      }
${only("      [void][Bench.Thread]::GetThreadDescription($h, [ref]$name)\n")}      [void][Bench.Thread]::CloseHandle($h)
    }
    [pscustomobject]@{ pid = $p; id = [int]$_.IDThread; cs = [long]$_.ContextSwitchesPersec; start = $start${only("; cpu = [long]$_.PercentProcessorTime / 1e4; name = [string]$name; proc = $proc[[int]$p]")} }
  }
}
ConvertTo-Json -Compress -InputObject @($rows)`);
  return [JSON.parse(out)].flat();
}

/**
 * Wake-ups a second between two `threads` readings `seconds` apart: the context switches of the tree's threads, the
 * GPU driver's (`GPU_DRIVER`) apart from the rest. A thread that started between the readings counts from zero; one
 * that ended is not seen, and neither is what it did.
 * @param {Thread[]} before
 * @param {Thread[]} after
 * @param {number} seconds
 * @returns {{ own: number, gpu: number }}
 */
export function wakeups(before, after, seconds) {
  if (!(seconds > 0)) throw new RangeError(`not a time span: ${seconds}`);
  const was = new Map(before.map((t) => [`${t.pid}:${t.id}`, t.cs]));
  const sums = { own: 0, gpu: 0 };
  for (const t of after) {
    const module = t.start.split("+")[0];
    sums[GPU_DRIVER.test(module) ? "gpu" : "own"] += Math.max(
      0,
      t.cs - (was.get(`${t.pid}:${t.id}`) ?? 0),
    );
  }
  const rate = (/** @type {number} */ n) => Math.round((n / seconds) * 10) / 10;
  return { own: rate(sums.own), gpu: rate(sums.gpu) };
}

/**
 * Moves and sizes the main window of process `pid` (SetWindowPos, in screen pixels). For an app that cannot be told
 * where to open, such as GPUI Grace before it remembers its window (phase P2). Rejects when the process has no window.
 * @param {number} pid
 * @param {{ x: number, y: number, width: number, height: number }} at
 * @returns {Promise<void>}
 */
export async function placeWindow(pid, { x, y, width, height }) {
  if (!Number.isInteger(pid)) throw new TypeError(`not a process id: ${pid}`);
  for (const n of [x, y, width, height])
    if (!Number.isInteger(n)) throw new TypeError(`not a whole number of pixels: ${n}`);
  await powershell(`
Add-Type -Namespace Win32 -Name Place -MemberDefinition '[DllImport("user32.dll")] public static extern bool SetWindowPos(IntPtr hWnd, IntPtr after, int x, int y, int cx, int cy, uint flags);'
$handle = (Get-Process -Id ${pid}).MainWindowHandle
if ($handle -eq 0) { [Console]::Error.WriteLine('process ${pid} has no window'); exit 1 }
if (-not [Win32.Place]::SetWindowPos($handle, [IntPtr]::Zero, ${x}, ${y}, ${width}, ${height}, 0x0014)) { [Console]::Error.WriteLine('SetWindowPos failed'); exit 1 } # SWP_NOZORDER | SWP_NOACTIVATE`);
}
