//! `src/main/updates/startup.ts`: what `switch.ps1` leaves behind and what Grace does with it at the next start (app
//! updates R9.5, R10.6 to R10.9, R12).
//!
//! The leftovers wait on the script's process, never a poll (P5 plan, Redesigns, `updates` (waits)); their removal
//! deletes only what `plan.json` proves a switch of this install made, never through a link, each folder moved whole
//! into the staging folder first.
use std::fs;
use std::io;
use std::path::Path;
use std::thread;
use std::time::{Duration, Instant, SystemTime};

use serde_json::{Map, Value};

use super::preflight::{beside, is_grace_folder, own_staging};
use crate::model::js;
use crate::model::updates::{Backup, UpdateSettings};
use crate::model::version::parse_version;
use crate::settings::{parse_update_settings, same_folder};

#[cfg(windows)]
mod sys;

/// `update-result.json`, as the script writes it (R10.5). `from` and `to` are valid versions, kept as the script wrote
/// them, as the notices name them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SwitchResult {
    pub from: String,
    pub to: String,
    pub rollback: bool,
    pub ok: bool,
    pub reverted: bool,
    pub error: Option<String>,
    pub updates: Option<UpdateSettings>,
}

/// How long the leftovers wait for a running script before leaving them for the next start.
pub const LEFTOVERS_WAIT: Duration = Duration::from_secs(3 * 60);

// The script writes `switching` non-atomically, so an empty one, or one that names no id, counts for 30 s; one that cannot be read counts for nothing, as in `startup.ts`. One older than 30 min is
// never a running script (its longest run is far shorter): a killed script's id may since belong to another process.
const EMPTY_FILE: Duration = Duration::from_secs(30);
const STALE_FILE: Duration = Duration::from_secs(30 * 60);

/// `rm`'s `maxRetries` and `retryDelay` of `startup.ts`: `remove_dir_all` does not retry.
const TRIES: u32 = 5;
const TRY_DELAY: Duration = Duration::from_millis(200);

/// A JSON file's object, or `None` when it is missing, unreadable or not an object. Decoded as `TextDecoder` decodes:
/// a bad byte is U+FFFD and a leading byte order mark is dropped.
fn read_object(file: &Path) -> Option<Map<String, Value>> {
    let bytes = fs::read(file).ok()?;
    let text = String::from_utf8_lossy(&bytes);
    match serde_json::from_str(text.strip_prefix('\u{feff}').unwrap_or(&text)) {
        Ok(Value::Object(o)) => Some(o),
        _ => None,
    }
}

/// The version the switch in `<install>.update\plan.json` installs, when the plan names one as text.
fn plan_to(install: &Path) -> Option<String> {
    let mut plan = read_object(&beside(install, ".update").join("plan.json"))?;
    match plan.remove("to")? {
        Value::String(to) => Some(to),
        _ => None,
    }
}

/// Whether the process `pid` runs. One the system will not let Grace open runs, as `startup.ts` counts `EPERM`.
#[cfg(windows)]
fn alive(pid: u32) -> bool {
    sys::alive(pid)
}

/// `process.kill(pid, 0)`. Linux has no updater (guide R5.3): this keeps the module's rules testable there.
#[cfg(unix)]
fn alive(pid: u32) -> bool {
    let Ok(pid) = libc::pid_t::try_from(pid) else {
        return false;
    };
    // SAFETY: signal 0 sends nothing: `kill` only checks that the process exists and may be signalled.
    let sent = unsafe { libc::kill(pid, 0) == 0 };
    sent || io::Error::last_os_error().raw_os_error() == Some(libc::EPERM)
}

/// Waits up to `limit` for the process `pid` to end. Windows waits on its handle; elsewhere, and for a process Grace
/// may not open, one timed wait.
fn wait_for(pid: u32, limit: Duration) {
    #[cfg(windows)]
    if sys::wait_for_exit(pid, limit) {
        return;
    }
    let _ = pid;
    thread::sleep(limit);
}

/// What `<install>.update\switching` says: `None` when no script runs; else the live script's id, when the file
/// names one, and how much longer the file counts by its age. Never fails.
fn switching(install: &Path) -> Option<(Option<u32>, Duration)> {
    let file = beside(install, ".update").join("switching");
    let modified = fs::metadata(&file).ok()?.modified().ok()?;
    // a file stamped in the future is new
    let age = SystemTime::now().duration_since(modified).unwrap_or_default();
    if age > STALE_FILE {
        return None;
    }
    let bytes = fs::read(&file).ok()?;
    let text = String::from_utf8_lossy(&bytes);
    let text = js::trim(&text);
    // `/^\d+$/` and `Number(text) > 0`: an id past `u32` names no process
    if !text.is_empty() && text.bytes().all(|b| b.is_ascii_digit()) && text.bytes().any(|b| b != b'0') {
        let pid = text.parse::<u32>().ok()?;
        return alive(pid).then(|| (Some(pid), STALE_FILE - age));
    }
    (age < EMPTY_FILE).then(|| (None, EMPTY_FILE - age))
}

/// True when `<install>.update\switching` names a live process, whatever version runs. Never fails.
pub fn switch_running(install: &Path) -> bool {
    switching(install).is_some()
}

/// R10.9: the switch script runs and `running` is not the version it installs, so this Grace must quit. The new
/// version is exempt: the script waits for it to start (R10.6). Never fails.
pub fn switch_in_progress(install: &Path, running: &str) -> bool {
    switch_running(install) && plan_to(install).as_deref() != Some(running)
}

/// R10.6: tells the script the new version started, once its window has shown.
pub fn mark_started(install: &Path, running: &str) {
    if plan_to(install).as_deref() == Some(running) {
        // a failure leaves the script to switch back, which is all that can be done
        let _ = fs::write(beside(install, ".update").join("started"), "");
    }
}

/// R10.7: reads and deletes `<data_dir>\update-result.json`. `None` when it is missing or malformed.
pub fn take_result(data_dir: &Path) -> Option<SwitchResult> {
    let file = data_dir.join("update-result.json");
    let o = read_object(&file);
    // held open for a moment: the notice then shows once more at the next start
    let _ = fs::remove_file(&file);
    let o = o?;
    let version = |key: &str| {
        o.get(key)
            .and_then(Value::as_str)
            .filter(|v| parse_version(v).is_some())
            .map(String::from)
    };
    let boolean = |key: &str| o.get(key).and_then(Value::as_bool);
    Some(SwitchResult {
        from: version("from")?,
        to: version("to")?,
        rollback: boolean("rollback")?,
        ok: boolean("ok")?,
        // R10.5 does not list `reverted`: a script that leaves it out did not switch back
        reverted: match o.get("reverted") {
            None => false,
            Some(r) => r.as_bool()?,
        },
        error: match o.get("error")? {
            Value::Null => None,
            Value::String(e) => Some(e.clone()),
            _ => return None,
        },
        updates: o.get("updates").filter(|u| u.is_object()).map(parse_update_settings),
    })
}

/// R10.7: the notice for a result. `running` tells a failure that left the old version in place from one that left
/// the new version installed, after a failed undo.
pub fn result_notice(r: &SwitchResult, running: &str) -> String {
    if r.ok {
        let done = if r.rollback { "Rolled back" } else { "Updated" };
        return format!("{done} to {}.", r.to);
    }
    let why = r.error.as_deref().unwrap_or("an unknown error");
    if running == r.to {
        format!("Couldn't switch to {} cleanly: {why}. You are on {}.", r.to, r.to)
    } else {
        format!("Couldn't switch to {}: {why}. You are still on {}.", r.to, r.from)
    }
}

/// R10.6, R10.7: the update settings to save after a result. A success takes the carried settings, since a restore
/// replaced the saved ones; a rollback also turns auto-update off and skips `from`, so it holds. A failure keeps
/// `current`, and a switch that went back remembers `to` as failed.
pub fn settings_after(r: &SwitchResult, current: &UpdateSettings) -> UpdateSettings {
    if !r.ok {
        let failed = if r.reverted {
            parse_version(&r.to)
        } else {
            current.failed
        };
        return UpdateSettings {
            failed,
            ..current.clone()
        };
    }
    let s = r.updates.clone().unwrap_or_else(|| current.clone());
    if r.rollback {
        UpdateSettings {
            auto_update: false,
            skipped: parse_version(&r.from),
            ..s
        }
    } else {
        s
    }
}

/// A folder itself: never a file, nor a link or junction to one, which Grace must not follow out.
fn real_dir(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok_and(|m| m.file_type().is_dir())
}

/// Removes `path`, a folder with all it holds or anything else, tried `TRIES` times `TRY_DELAY` apart. A link is
/// removed, never what it points to (`remove_dir_all` does not follow one). Done when nothing is there.
pub(super) fn remove(path: &Path) -> io::Result<()> {
    let mut tries = 0;
    loop {
        let r = match fs::symlink_metadata(path) {
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(()),
            Err(e) => Err(e),
            Ok(m) if m.file_type().is_dir() => fs::remove_dir_all(path),
            // a file, or a link: a link to a folder is removed as a folder on Windows
            Ok(_) => fs::remove_file(path).or_else(|_| fs::remove_dir(path)),
        };
        tries += 1;
        match r {
            Err(e) if e.kind() != io::ErrorKind::NotFound && tries < TRIES => thread::sleep(TRY_DELAY),
            Err(e) if e.kind() != io::ErrorKind::NotFound => return Err(e),
            _ => return Ok(()),
        }
    }
}

/// R10.8: once the script has ended, removes what a switch leaves beside the install folder: only the folders a
/// switch of this install made, never someone's own `Grace.old` or `C:\Tools.old`. A script still alive after `wait`
/// leaves them for the next start. Never fails; runs on a thread of its own, which it ends.
pub fn remove_leftovers(install: &Path, wait: Duration) {
    let deadline = Instant::now() + wait;
    while let Some((pid, counts_for)) = switching(install) {
        let left = deadline.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return;
        }
        // until the script ends, the file goes stale, or the wait is over: then look again
        let limit = left.min(counts_for);
        match pid {
            Some(pid) => wait_for(pid, limit),
            None => thread::sleep(limit),
        }
    }
    let staging = beside(install, ".update");
    if !real_dir(&staging) || !own_staging(&staging) {
        return;
    }
    // the plan proves a switch of this install made `.old` and `.failed`
    let planned = read_object(&staging.join("plan.json"))
        .and_then(|plan| plan.get("installDir")?.as_str().map(String::from))
        .is_some_and(|planned| same_folder(&planned, &install.to_string_lossy()));
    let mut kept = false;
    if planned {
        for name in ["old", "failed"] {
            let from = beside(install, &format!(".{name}"));
            if !real_dir(&from) || !is_grace_folder(&from) {
                continue;
            }
            // moved in whole first: a removal cut short never leaves half a Grace folder outside; a copy the script
            // moved in but could not delete would block the move, and is Grace's to remove
            let into = staging.join(name);
            if remove(&into).and_then(|()| fs::rename(&from, &into)).is_err() {
                kept = true;
            }
        }
    }
    // the plan stays while a folder could not be moved, so the next start tries again; the script may hold its folder
    // for a few ms after it deleted `switching`
    if !kept {
        let _ = remove(&staging);
    }
}

/// R9: the saved copies of the data, newest first. A folder without a valid `backup.json` is not a copy.
pub fn list_backups(data_dir: &Path) -> Vec<Backup> {
    let Ok(entries) = fs::read_dir(data_dir.join("backups")) else {
        return Vec::new();
    };
    let mut found = Vec::new();
    for e in entries.flatten() {
        if !e.file_type().is_ok_and(|t| t.is_dir()) {
            continue;
        }
        let Some(name) = e.file_name().to_str().map(String::from) else {
            continue; // a name that is not Unicode is no version
        };
        let Some(meta) = read_object(&e.path().join("backup.json")) else {
            continue;
        };
        let saved = meta.get("savedAt").and_then(Value::as_str);
        let at = saved.and_then(|s| chrono::DateTime::parse_from_rfc3339(s).ok());
        if meta.get("version").and_then(Value::as_str) == Some(name.as_str())
            && parse_version(&name).is_some()
            && let (Some(saved), Some(at)) = (saved, at)
        {
            found.push((
                at,
                Backup {
                    version: name,
                    saved_at: saved.into(),
                },
            ));
        }
    }
    found.sort_by_key(|(at, _)| std::cmp::Reverse(*at));
    found.into_iter().map(|(_, b)| b).collect()
}

#[cfg(test)]
mod tests;
