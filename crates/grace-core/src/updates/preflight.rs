//! `src/main/updates/preflight.ts`: whether an install folder can be updated (app updates R8.1, R8.2, R10.3, R10.6),
//! and which folders beside it are Grace's to delete.
use std::collections::HashSet;
use std::ffi::OsString;
use std::fs;
use std::io;
use std::path::{Component, Path, PathBuf};

use serde_json::Value;

use crate::model::js;
use crate::model::updates::APP_FILES;

/// A folder holding a Grace install: the build's file list is inside.
pub fn is_grace_folder(dir: &Path) -> bool {
    dir.join("resources").join(APP_FILES).exists()
}

/// What Grace puts in its staging folder `<install>.update` (R8.2, R8.5, R10.6, R10.8, R10.9), compared as
/// `preflight.ts`'s `/…/i`, which folds ASCII letters only: no other letter folds to one of these.
fn staging_name(name: &str) -> bool {
    let n = name.to_ascii_lowercase();
    matches!(
        n.as_str(),
        "plan.json" | "switch.ps1" | "switching" | "started" | "app" | "old" | "failed"
    ) || n
        .strip_prefix("grace-win32-x64-")
        .and_then(|rest| rest.strip_suffix(".zip"))
        // `.+`: one character or more, none a line end
        .is_some_and(|v| !v.is_empty() && !v.contains(['\n', '\r', '\u{2028}', '\u{2029}']))
}

/// True when `dir` is missing or holds only what Grace puts in `<install>.update`, so Grace may delete it: never a
/// folder of someone else's that happens to have that name, nor a file.
pub fn own_staging(dir: &Path) -> bool {
    match fs::read_dir(dir) {
        Ok(entries) => entries
            .into_iter()
            .all(|e| e.is_ok_and(|e| staging_name(&e.file_name().to_string_lossy()))),
        Err(e) => e.kind() == io::ErrorKind::NotFound,
    }
}

/// `<dir><suffix>`: `.old`, `.failed`, `.update`.
pub(crate) fn beside(dir: &Path, suffix: &str) -> PathBuf {
    let mut s = OsString::from(dir.as_os_str());
    s.push(suffix);
    s.into()
}

/// Windows adds these to any folder it shows.
const IGNORED: [&str; 2] = ["desktop.ini", "thumbs.db"];

/// The lower-cased names in the folder's list; none when the list is missing or unreadable. The build writes names
/// only: an entry that is not a string names nothing.
fn listed(install: &Path) -> HashSet<String> {
    // decoded as `readFile(…, "utf8")` decodes: a bad byte is U+FFFD
    match fs::read(install.join("resources").join(APP_FILES))
        .map(|b| serde_json::from_str(&String::from_utf8_lossy(&b)))
    {
        Ok(Ok(Value::Array(names))) => names.iter().filter_map(Value::as_str).map(str::to_lowercase).collect(),
        _ => HashSet::new(),
    }
}

/// The drive a folder is on as the message names it: `C`, or `\\server\share`; nothing on Linux.
fn drive(dir: &Path) -> String {
    match dir.components().next() {
        Some(Component::Prefix(p)) => p
            .as_os_str()
            .to_string_lossy()
            .trim_end_matches(['\\', '/', ':'])
            .to_owned(),
        _ => String::new(),
    }
}

/// The free space for this user on `dir`'s drive.
#[cfg(windows)]
pub fn free_space(dir: &Path) -> io::Result<u64> {
    use std::os::windows::ffi::OsStrExt;
    use windows::Win32::Storage::FileSystem::GetDiskFreeSpaceExW;
    use windows::core::PCWSTR;

    let wide: Vec<u16> = dir.as_os_str().encode_wide().chain([0]).collect();
    let mut free = 0u64;
    // SAFETY: `wide` is NUL-terminated and outlives the call; `free` is a `u64` the call writes.
    unsafe { GetDiskFreeSpaceExW(PCWSTR(wide.as_ptr()), Some(&mut free), None, None) }?;
    Ok(free)
}

/// R8.1: `None` when the install folder can be updated, else the message to show. `free_bytes` gives the free space
/// on a folder's drive: `free_space` in the app. Fails when the folder cannot be listed or the space measured.
pub fn preflight(
    install: &Path,
    zip_size: u64,
    free_bytes: impl FnOnce(&Path) -> io::Result<u64>,
) -> io::Result<Option<String>> {
    let known = listed(install);
    let mut other = Vec::new();
    for e in fs::read_dir(install)? {
        let name = e?.file_name().to_string_lossy().into_owned();
        let lower = name.to_lowercase();
        if !known.contains(&lower) && !IGNORED.contains(&lower.as_str()) {
            other.push(name);
        }
    }
    js::sort_utf16(&mut other);
    if !other.is_empty() {
        return Ok(Some(format!(
            "Grace's folder also holds other files ({}). Put Grace's files in a folder of their own to update it.",
            other[..other.len().min(3)].join(", ")
        )));
    }

    // an update removes these: never one of someone else's (R8.2, R10.3, R10.6)
    let leftover = [".old", ".failed"]
        .map(|s| beside(install, s))
        .into_iter()
        .find(|d| d.exists() && !is_grace_folder(d));
    let staging = beside(install, ".update");
    let in_the_way = leftover.or_else(|| (!own_staging(&staging)).then_some(staging));
    if let Some(d) = in_the_way {
        return Ok(Some(format!(
            "Grace can't update itself while {} exists: it is not a folder Grace made. Move or rename it, then try \
             again.",
            d.display()
        )));
    }

    let parent = install.parent().unwrap_or(install);
    let probe = parent.join(format!(".grace-write-test-{}", std::process::id()));
    if fs::create_dir(&probe).and_then(|()| fs::remove_dir(&probe)).is_err() {
        return Ok(Some(format!(
            "Grace can't update itself in {}. Move the Grace folder somewhere you can write to, such as your user \
             folder, or download the new version from the release page.",
            parent.display()
        )));
    }

    // the size comes from the network: saturating, so a huge one asks for more than any drive has
    let need = zip_size.saturating_mul(4);
    if free_bytes(install)? < need {
        return Ok(Some(format!(
            "Not enough free space on {}: Grace needs {} MB to update.",
            drive(install),
            need.div_ceil(1_000_000)
        )));
    }
    Ok(None)
}

#[cfg(test)]
mod tests;
