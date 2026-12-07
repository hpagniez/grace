// Electron Grace 1.0.0-rc.9's own updater, copied verbatim from the tag (fixtures/updates/v1.0.0-rc.9), unpacks the
// GPUI zip and switches a stand-in install to it (P5 plan, slice 10, step 5; ADR 0034). The real GPUI Grace.exe starts
// from the switched folder, writes `started` and takes `update-result.json`. Windows only, and only with the zip that
// `npm run package:gpui` laid out, named by GRACE_GPUI_ZIP: release.yml's gpui build sets it; `npm test` skips this.
// No network: the zip is on disk, and the data folder's settings and the plan's carried ones turn the startup check off.
import { execFileSync } from "node:child_process";
import {
  existsSync,
  mkdirSync,
  mkdtempSync,
  readFileSync,
  rmSync,
  statSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import path from "node:path";
import { afterAll, describe, expect, it } from "vitest";

const zip = process.env.GRACE_GPUI_ZIP ?? "";
const version: string = JSON.parse(
  readFileSync(path.join(import.meta.dirname, "..", "package.json"), "utf8"),
).version;

/** A module of rc.9, imported by a path tsc does not follow: the copies are not this tree's code to type-check. */
const rc9 = (file: string) => import(/* @vite-ignore */ `./fixtures/updates/v1.0.0-rc.9/${file}`);

const POWERSHELL = path.join(
  process.env.SystemRoot ?? "C:\\Windows",
  "System32",
  "WindowsPowerShell",
  "v1.0",
  "powershell.exe",
);

function powershell(command: string, env: Record<string, string>): string {
  return execFileSync(POWERSHELL, ["-NoProfile", "-NonInteractive", "-Command", command], {
    env: { ...process.env, ...env },
    encoding: "utf8",
    windowsHide: true,
  }).trim();
}

/** Waits for `done`, looking every 250 ms, up to `seconds`. */
async function until(done: () => boolean, seconds: number): Promise<boolean> {
  const deadline = Date.now() + seconds * 1000;
  while (!done()) {
    if (Date.now() > deadline) return false;
    await new Promise((r) => setTimeout(r, 250));
  }
  return true;
}

describe.skipIf(!zip)("1.0.0-rc.9's updater on the GPUI zip", () => {
  let dir = "";
  let install = "";

  afterAll(() => {
    if (!install) return;
    // the script, if a failure left it running, by the id it wrote; then the GPUI Grace it started and anything that
    // Grace started, all running from the install folder
    const switching = path.join(`${install}.update`, "switching");
    const pid = existsSync(switching) ? readFileSync(switching, "utf8").trim() : "";
    powershell(
      "if ($env:SCRIPT) { Stop-Process -Id $env:SCRIPT -Force -ErrorAction SilentlyContinue }; " +
        "Get-Process | Where-Object { $p = $_.Path; $p -and $p.StartsWith($env:INSTALL + '\\', 'OrdinalIgnoreCase') } | Stop-Process -Force -ErrorAction SilentlyContinue",
      { INSTALL: install, SCRIPT: /^\d+$/.test(pid) ? pid : "" },
    );
    rmSync(dir, { recursive: true, force: true, maxRetries: 10, retryDelay: 500 });
  });

  it(
    "unpacks the zip with its empty app.asar and switches a stand-in install to GPUI Grace, which starts",
    { timeout: 300_000 },
    async () => {
      expect(existsSync(zip), `${zip} exists`).toBe(true);
      // a space and a letter outside ASCII in every path, as the switch tests have
      dir = mkdtempSync(path.join(tmpdir(), "grace rc9 é-"));
      install = path.join(dir, "Grace é");
      const staging = `${install}.update`;
      const data = path.join(dir, "data é");
      const updates = {
        channel: null,
        checkAtStartup: false,
        autoUpdate: false,
        skipped: null,
        failed: null,
        lastChecked: null,
      };
      // the stand-in: the version that updates, nothing of it running
      mkdirSync(path.join(install, "resources"), { recursive: true });
      writeFileSync(path.join(install, "Grace.exe"), "rc.8");
      writeFileSync(path.join(install, "resources", "app.asar"), "");
      writeFileSync(path.join(install, "resources", "app-files.json"), '["Grace.exe","resources"]');
      mkdirSync(data, { recursive: true });
      writeFileSync(path.join(data, "settings.json"), JSON.stringify({ updates }));

      const { unpack } = await rc9("fetchZip.ts");
      const app = path.join(staging, "app");
      await unpack(zip, app);
      expect(statSync(path.join(app, "resources", "app.asar")).size).toBe(0);
      expect(existsSync(path.join(app, "resources", "app-files.json"))).toBe(true);
      // the version resource SignPath and Explorer read (`.signpath/artifact-configuration.xml`)
      const info = powershell(
        "$v = (Get-Item -LiteralPath $env:EXE).VersionInfo; $v.ProductName + '|' + $v.ProductVersion",
        { EXE: path.join(app, "Grace.exe") },
      );
      expect(info).toBe(`Grace|${version}`);

      const { startSwitch } = await rc9("switch.ts");
      // `to` is the zip's own version, or GPUI Grace never writes `started` and the script switches back
      const plan = {
        pid: process.pid,
        from: "1.0.0-rc.8",
        to: version,
        rollback: false,
        restore: false,
        installDir: install,
        stagingDir: staging,
        dataDir: data,
        updates,
        exitTimeoutSec: 60,
        startTimeoutSec: 120,
        keepBackups: 3,
      };
      startSwitch(plan, { ...process.env, GRACE_USER_DATA: data });

      // the script removes `switching` as it ends, done or undone
      const ended = await until(() => !existsSync(path.join(staging, "switching")), 200);
      expect(ended, "the switch script ended").toBe(true);
      const result = path.join(data, "update-result.json");
      // a switch that failed puts rc.8 back and leaves its result: nothing would take it
      const failure = existsSync(result) ? readFileSync(result, "utf8") : "";
      // rc.9's script ends with GPUI Grace in place only once that Grace wrote `started`
      expect(existsSync(path.join(install, "resources", "jre")), failure).toBe(true);
      expect(existsSync(path.join(data, "backups", "1.0.0-rc.8", "backup.json"))).toBe(true);
      // GPUI Grace takes the result once its last project is reopened
      const taken = await until(() => !existsSync(result), 60);
      expect(taken, existsSync(result) ? readFileSync(result, "utf8") : "").toBe(true);
      // and, once the script has ended, removes what it left: rc.8 in .old and the staging folder (R10.8)
      const cleared = await until(() => !existsSync(`${install}.old`) && !existsSync(staging), 60);
      expect(cleared, "GPUI Grace removed rc.9's leftovers").toBe(true);
    },
  );
});
