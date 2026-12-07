# The updater's contract files

The files of [the P5 plan](../../../docs/plans/2026-12-04-gpui-p5-updates-release.md#the-updaters-contract), as the released app, Electron Grace's code and `switch.ps1` write them. `model::updates::tests::fixtures` (`crates/grace-core`) reads each one. `.gitattributes` marks the folder `-text`: no line end is converted. Never edit a fixture by hand: make it again, and change the tests with it.

Made on 2026-12-04, from `develop` at `c791266` (`switch.ps1` last changed in `bd70ffa`).

| File | What it is |
|---|---|
| `releases.json` | GitHub's answer for the releases `v1.0.0-rc.1` to `v1.0.0-rc.9`, as received |
| `app-files.json` | `resources\app-files.json` of the released `Grace-win32-x64-1.0.0-rc.9.zip` (SHA-256 `41fcaece51f631a233fe07cb44c416adf2a136ffb07ba10f72b8c7a6ddfab67e`) |
| `plan.json` | Written by `Updater.install` and `startSwitch`; the script was not started |
| `update-result.json` | Written by `switch.ps1`'s `Write-Result` through `Write-Json`, Windows PowerShell 5.1.26100.9818: a switch to a version that did not start |
| `update-result-ok.json` | The same, for a switch that worked (`Write-Result $true $null $false`) |
| `backup.json` | Written by `switch.ps1`'s own backup statements, same PowerShell |
| `switching` | Written by `switch.ps1`'s own `Write-Utf8 $switching "$PID"`, same PowerShell |

## `releases.json`

In Git Bash (Windows PowerShell would re-encode the redirected text):

```sh
gh api "repos/hpagniez/grace/releases?per_page=100" > test/fixtures/updates/releases.json
```

Once a newer release exists, the answer holds it too: remove nothing by hand, and change the tests.

## `app-files.json`

```sh
gh release download v1.0.0-rc.9 -p Grace-win32-x64-1.0.0-rc.9.zip -D <empty folder>
C:/Windows/System32/tar.exe -xOf <empty folder>/Grace-win32-x64-1.0.0-rc.9.zip resources/app-files.json > test/fixtures/updates/app-files.json
```

## `plan.json`

Save this as `test/gen-plan.test.ts`, run `npx vitest run test/gen-plan.test.ts --project node`, then delete it. The paths are under the temp folder of the machine that ran it (`S:\Temp`), and `pid` is Vitest's: a new run changes both.

```ts
import { copyFileSync, mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import path from "node:path";
import { expect, it, vi } from "vitest";
import { saveUpdateSettings } from "../src/main/settings";
import { Updater } from "../src/main/updates/updater";
import { defaultUpdateSettings, parseReleases } from "../src/shared/updates";

const out = path.resolve("test/fixtures/updates/plan.json");
const root = path.join(tmpdir(), "agent-work", "grace", "p5-slice-1", "plan");

// the switch script must not run: only the PowerShell launch is replaced, and it keeps the plan,
// which the updater removes with the staging folder once the launch fails
vi.mock("node:child_process", async (actual) => ({
  ...(await actual<typeof import("node:child_process")>()),
  spawnSync: (_exe: string, _args: string[], opts: { cwd: string }) => {
    copyFileSync(path.join(opts.cwd, "plan.json"), out);
    return { status: 1 };
  },
}));

it("writes plan.json", async () => {
  rmSync(root, { recursive: true, force: true });
  const installDir = path.join(root, "Grâce Zoë");
  const dataDir = path.join(root, "données");
  mkdirSync(installDir, { recursive: true });
  saveUpdateSettings(dataDir, {
    ...defaultUpdateSettings(),
    autoUpdate: true,
    skipped: "1.0.0-rc.7",
  });
  const releases = parseReleases(
    JSON.parse(readFileSync("test/fixtures/updates/releases.json", "utf8")),
  );
  const updater = new Updater({
    dataDir,
    installDir,
    running: "1.0.0-rc.8",
    packaged: true,
    feed: "",
    isBusy: () => false,
    emit: () => {},
    quit: () => {},
    openExternal: async () => {},
    fetchReleases: async () => releases,
    preflight: async () => null,
    download: async (_url, dest) => {
      mkdirSync(path.dirname(dest), { recursive: true });
      writeFileSync(dest, "zip");
    },
    verify: async () => true,
    unpack: async () => {},
  });
  vi.useFakeTimers({ toFake: ["Date"], now: new Date("2026-12-04T10:00:00.000Z") });
  await updater.check(); // stamps lastChecked
  await updater.install("1.0.0-rc.9", false);
  expect(readFileSync(out, "utf8")).toContain('"channel":null');
});
```

## `update-result.json`, `update-result-ok.json`, `backup.json`, `switching`

Save this as `generate.ps1` in an empty folder outside the checkout, with a copy of `plan.json` beside it. It takes the functions and statements out of the script and never runs the script. Then, from the checkout:

```powershell
& "$env:SystemRoot\System32\WindowsPowerShell\v1.0\powershell.exe" -NoProfile -NonInteractive -ExecutionPolicy Bypass -File <folder>\generate.ps1 -Script "$PWD\src\main\updates\switch.ps1" -Out "$PWD\test\fixtures\updates"
```

`savedAt` is the time of the run and `switching` the id of its process.

```powershell
param([string]$Script, [string]$Out)
$ErrorActionPreference = 'Stop'
Set-StrictMode -Version 2
$ast = [Management.Automation.Language.Parser]::ParseFile($Script, [ref]$null, [ref]$null)
# the script's top level is the switch itself: take only the named functions and statements, never run the file
function Get-Statement($start) {
  $found = @($ast.FindAll({ param($n) ($n -is [Management.Automation.Language.PipelineAst] -or
    $n -is [Management.Automation.Language.AssignmentStatementAst]) -and $n.Extent.Text.StartsWith($start) }, $true))
  if ($found.Count -ne 1) { throw "$($found.Count) statements start with $start" }
  $found[0].Extent.Text
}
foreach ($name in 'Write-Utf8', 'Write-Json', 'Write-Result') {
  $f = $ast.Find({ param($n) $n -is [Management.Automation.Language.FunctionDefinitionAst] -and $n.Name -eq $name }, $true)
  Invoke-Expression $f.Extent.Text
}
# $PSScriptRoot is empty inside Invoke-Expression: name this folder instead
$here = $PSScriptRoot
Invoke-Expression (Get-Statement '$plan = Get-Content').Replace('$PSScriptRoot', '$here')
$data = $Out; $backup = $Out; $switching = Join-Path $Out 'switching'
# a switch that worked, then the failed one as update-result.json
Write-Result $true $null $false
Move-Item -LiteralPath (Join-Path $Out 'update-result.json') (Join-Path $Out 'update-result-ok.json') -Force
Write-Result $false "$($plan.to) didn't start within 2 minutes" $true
Invoke-Expression (Get-Statement '$savedAt = ')
Invoke-Expression (Get-Statement "Write-Json (Join-Path `$backup 'backup.json')")
Invoke-Expression (Get-Statement 'Write-Utf8 $switching')
$PSVersionTable.PSVersion.ToString()
```

## `v1.0.0-rc.9/`

Electron Grace `1.0.0-rc.9`'s own updater: `fetchZip.ts`, `switch.ts` and `switch.ps1` of `src/main/updates/`, copied from the tag, never edited. `test/rc9-updates-to-gpui.test.ts` runs them under Vitest on the GPUI zip ([ADR 0034](../../../docs/decisions/0034-ship-an-empty-app-asar-in-the-gpui-zip.md)); `tsconfig.json` and `.oxlintrc.json` leave them out, as code of another tree. In Git Bash:

```sh
for f in fetchZip.ts switch.ts switch.ps1; do
  git show v1.0.0-rc.9:src/main/updates/$f > test/fixtures/updates/v1.0.0-rc.9/$f
done
```

`git hash-object` of each file equals `git rev-parse v1.0.0-rc.9:src/main/updates/<file>`.
