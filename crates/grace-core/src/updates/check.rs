//! `src/main/updates/check.ts`: where releases come from, and reading them (app updates R2.5, R13.2).
use std::fs::File;
use std::io::Read;
use std::path::Path;
use std::time::Duration;

use serde_json::Value;

use crate::model::updates::{RELEASES_API, Release, parse_releases};

/// The check's limit for the whole answer, body included.
pub const LIMIT: Duration = Duration::from_secs(15);

/// The most of an answer read (P5 plan, Redesigns, `updates` (HTTP)): GitHub's list of 100 releases is about half a
/// MB; past this the answer is not a releases list.
pub const MAX: usize = 8 << 20;

const UNREACHABLE: &str = "GitHub could not be reached";
const UNREADABLE: &str = "GitHub's answer could not be read";

/// Where releases come from: `GRACE_UPDATE_FEED` (`var`) in an unpackaged build (R13.2), else the GitHub API.
/// A path from a root, as Node's `isAbsolute` takes it, or a server on `127.0.0.1`.
pub fn update_feed(var: Option<&str>, packaged: bool) -> String {
    match var {
        Some(f) if !packaged && (Path::new(f).has_root() || f.starts_with("http://127.0.0.1:")) => f.to_owned(),
        _ => RELEASES_API.to_owned(),
    }
}

/// A feed file's bytes, at most `MAX`.
fn read_file(feed: &str) -> Result<Vec<u8>, String> {
    let mut bytes = Vec::new();
    File::open(feed)
        .and_then(|f| f.take(MAX as u64 + 1).read_to_end(&mut bytes))
        .map_err(|_| UNREACHABLE.to_owned())?;
    if bytes.len() > MAX {
        return Err(UNREADABLE.into());
    }
    Ok(bytes)
}

/// The installable releases of a feed (a URL or a file), or the R2.5 reason. `fetch` reads a URL; the app passes
/// `get`, over WinHTTP.
pub fn fetch_releases(feed: &str, fetch: impl FnOnce(&str) -> Result<Vec<u8>, String>) -> Result<Vec<Release>, String> {
    let bytes = if feed.starts_with("http://") || feed.starts_with("https://") {
        fetch(feed)?
    } else {
        read_file(feed)?
    };
    // an object is an error answer ({"message": …}), not "no releases" (R2.5)
    // decoded as `readFile(…, "utf8")` and `res.text()` decode: a bad byte is U+FFFD
    match serde_json::from_str::<Value>(&String::from_utf8_lossy(&bytes)) {
        Ok(json @ Value::Array(_)) => Ok(parse_releases(&json)),
        _ => Err(UNREADABLE.into()),
    }
}

/// GETs `url` for the check: GitHub's `Accept`, `limit` for the whole answer, at most `MAX`; fails with the R2.5
/// reason.
#[cfg(windows)]
pub fn get(url: &str, limit: Duration) -> Result<Vec<u8>, String> {
    super::http::get(url, "Accept: application/vnd.github+json", limit, MAX).map_err(reason)
}

/// The R2.5 reason for a failed GET.
#[cfg(windows)]
fn reason(e: super::http::Error) -> String {
    use super::http::Error;
    match e {
        Error::Timeout => "GitHub did not answer in time".into(),
        Error::Status(s) => format!("GitHub answered {s}"),
        Error::TooBig => UNREADABLE.into(),
        Error::Cancelled | Error::Failed(_) => UNREACHABLE.into(),
    }
}

#[cfg(test)]
mod tests;
