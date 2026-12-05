//! `src/main/updates/switch.ts`: the hand-over to `switch.ps1` (app updates R8.5, R10.1), which swaps the install
//! folder once Grace quits. The script is Electron Grace's own file, embedded and written as it is (P5 plan, porting
//! rule 5), and the plan is written as `JSON.stringify` writes it: released Electron versions read and write both.
#[cfg(any(windows, test))]
use std::fs;
#[cfg(any(windows, test))]
use std::io;
use std::path::PathBuf;

use serde::Serialize;

use crate::model::updates::UpdateSettings;

/// `switch.ps1`, ASCII: Windows PowerShell 5.1 reads a script without a byte order mark in the ANSI code page.
pub const SCRIPT: &str = include_str!("../../../../src/main/updates/switch.ps1");

/// What the switch script does (R10.1), written to `<staging_dir>\plan.json` next to it. Its fields in this order:
/// `JSON.stringify` writes a `SwitchPlan` in its declaration's order.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SwitchPlan {
    pub pid: u32,
    pub from: String,
    pub to: String,
    pub rollback: bool,
    pub restore: bool,
    pub install_dir: PathBuf,
    pub staging_dir: PathBuf,
    pub data_dir: PathBuf,
    pub updates: UpdateSettings,
    pub exit_timeout_sec: u64,
    pub start_timeout_sec: u64,
    pub keep_backups: u32,
}

/// `updater.ts`'s values: how long the script waits for Grace to quit and for the new version to start (R10.2,
/// R10.6), and how many saved copies of the data it keeps (R9.5).
pub const EXIT_TIMEOUT_SEC: u64 = 60;
pub const START_TIMEOUT_SEC: u64 = 120;
pub const KEEP_BACKUPS: u32 = 3;

/// `JSON.stringify(plan)`: compact, no character escaped past what JSON needs. A path that is not Unicode fails.
#[cfg(any(windows, test))]
fn plan_json(plan: &SwitchPlan) -> io::Result<String> {
    serde_json::to_string(plan).map_err(io::Error::other)
}

/// The files of the hand-over, in the staging folder.
#[cfg(any(windows, test))]
fn write_files(plan: &SwitchPlan) -> io::Result<()> {
    let dir = &plan.staging_dir;
    // files left by an earlier try would pass for this one running (R10.9) or the new version starting (R10.6)
    for file in ["switching", "started"] {
        match fs::remove_file(dir.join(file)) {
            Err(e) if e.kind() != io::ErrorKind::NotFound => return Err(e),
            _ => {}
        }
    }
    fs::write(dir.join("plan.json"), plan_json(plan)?)?;
    fs::write(dir.join("switch.ps1"), SCRIPT)
}

/// R8.5: writes the plan and the switch script into the staging folder and starts the script, hidden. Returns once
/// the script runs on its own, so Grace can quit; the error is the message to show. `env` is the whole environment
/// the script, and the Grace it starts, inherit.
///
/// The PowerShell started here exits once the copy of itself it starts has written its id to `switching` (R10.9).
/// It leaves the job Grace runs in, when that job allows it, so the script outlives what ends with Grace.
#[cfg(windows)]
pub fn start_switch(
    plan: &SwitchPlan,
    env: impl IntoIterator<Item = (std::ffi::OsString, std::ffi::OsString)>,
) -> Result<(), String> {
    use std::os::windows::process::CommandExt;
    use std::process::{Command, Stdio};
    use std::time::Duration;
    use windows::Win32::Foundation::ERROR_ACCESS_DENIED;
    use windows::Win32::System::Threading::{CREATE_BREAKAWAY_FROM_JOB, CREATE_NO_WINDOW};

    const NOT_STARTED: &str = "The switch script did not start";
    write_files(plan).map_err(|e| e.to_string())?;
    let mut cmd = Command::new(crate::karate::process::powershell());
    cmd.args([
        "-NoProfile",
        "-NonInteractive",
        "-ExecutionPolicy",
        "Bypass",
        "-WindowStyle",
        "Hidden",
        "-File",
    ])
    .arg(plan.staging_dir.join("switch.ps1"))
    // a process whose current folder is inside the install folder stops it being renamed, and Grace started from
    // Explorer runs in its install folder
    .current_dir(&plan.staging_dir)
    .env_clear()
    .envs(env)
    .stdin(Stdio::null())
    .stdout(Stdio::null())
    .stderr(Stdio::null());
    // Never `DETACHED_PROCESS`: a PowerShell without a console exits without running anything (`switch.ts`).
    let mut child = match cmd
        .creation_flags((CREATE_NO_WINDOW | CREATE_BREAKAWAY_FROM_JOB).0)
        .spawn()
    {
        // the job Grace runs in forbids leaving it (some terminals, CI): the script's own copy is all there is then
        Err(e) if e.raw_os_error() == Some(ERROR_ACCESS_DENIED.0 as i32) => {
            cmd.creation_flags(CREATE_NO_WINDOW.0).spawn()
        }
        r => r,
    }
    .map_err(|_| NOT_STARTED.to_owned())?;
    // spawnSync's 60 s: the script exits once its copy runs, or after 10 s without one
    if !sys::ended(&child, Duration::from_secs(60)) {
        let _ = child.kill();
        let _ = child.wait();
        return Err(NOT_STARTED.into());
    }
    let ok = child.wait().is_ok_and(|s| s.success()) && plan.staging_dir.join("switching").exists();
    if ok { Ok(()) } else { Err(NOT_STARTED.into()) }
}

#[cfg(windows)]
mod sys;
#[cfg(test)]
mod tests;
