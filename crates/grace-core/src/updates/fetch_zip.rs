//! `src/main/updates/fetchZip.ts`: the release zip downloaded, checked and unpacked (app updates R8.2 to R8.4). The
//! zip comes from the network: no byte past the release's size is written, and what is in it is `tar.exe`'s to
//! refuse and the layout check's to accept.
use std::fs::File;
use std::io::{self, Read};
use std::path::Path;

use sha2::{Digest, Sha256};

#[cfg(windows)]
use super::http;
#[cfg(windows)]
use crate::model::updates::APP_FILES;

/// R8.2: streams `url` (redirects followed) to `dest`, and stops before writing past `max_bytes`, so a wrong answer
/// cannot fill the disk. The exact size and the hash are `verify`'s job. Any failure or cancel leaves no file at
/// `dest` (#119). Blocks until it ends; the error is the message to show.
#[cfg(windows)]
pub fn download(
    url: &str,
    dest: &Path,
    max_bytes: u64,
    cancel: &http::Cancel,
    mut on_progress: impl FnMut(u64),
) -> Result<(), String> {
    if let Some(dir) = dest.parent() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    let mut out = File::create(dest).map_err(|e| e.to_string())?;
    let mut received = 0u64;
    let r = http::stream(url, "", cancel, |chunk| {
        received += chunk.len() as u64;
        if received > max_bytes {
            return Err(http::Error::TooBig);
        }
        io::Write::write_all(&mut out, chunk).map_err(http::Error::Failed)?;
        on_progress(received);
        Ok(())
    });
    // closed before it is removed
    drop(out);
    r.map_err(|e| {
        // best effort: the download's own failure is the one to show
        let _ = std::fs::remove_file(dest);
        match e {
            http::Error::Status(status) => format!("The download answered {status}"),
            http::Error::TooBig => "The download is bigger than the release says".into(),
            http::Error::Cancelled => "The download was cancelled".into(),
            http::Error::Timeout => "The download timed out".into(),
            http::Error::Failed(e) => e.to_string(),
        }
    })
}

/// R8.3: the file's size and SHA-256 (hex, either case) match. Streamed: the zip is hundreds of MB.
pub fn verify(file: &Path, size: u64, sha256: &str) -> io::Result<bool> {
    let mut file = File::open(file)?;
    let mut hash = Sha256::new();
    let mut bytes = 0u64;
    let mut buf = vec![0u8; 64 * 1024];
    loop {
        let n = match file.read(&mut buf) {
            Ok(0) => break,
            Ok(n) => n,
            Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
            Err(e) => return Err(e),
        };
        hash.update(&buf[..n]);
        bytes += n as u64;
    }
    let hex: String = hash.finalize().iter().map(|b| format!("{b:02x}")).collect();
    Ok(bytes == size && hex.eq_ignore_ascii_case(sha256))
}

/// R8.4: unpacks `zip` into `dir`. Fails unless the app's two key files are there: never `resources\app.asar`,
/// which only Electron Grace's updater asks for (ADR 0034).
///
/// Without `-P`, bsdtar refuses `..` entries and strips the drive or leading slash of an absolute one, which then
/// lands inside `dir`: nothing lands outside it. tar reads its arguments in the ANSI code page, so no path goes on
/// its command line (#238): it runs in `dir` and reads the zip from a file handle on its input, which, unlike a
/// pipe, it can seek.
#[cfg(windows)]
pub fn unpack(zip: &Path, dir: &Path) -> Result<(), String> {
    use std::os::windows::process::CommandExt;
    use std::process::{Command, Stdio};
    use windows::Win32::System::Threading::CREATE_NO_WINDOW;

    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let failed = |why: String| format!("Unpacking failed: {why}");
    let input = File::open(zip).map_err(|e| failed(e.to_string()))?;
    let out = Command::new(crate::karate::process::tar())
        .args(["-xf", "-"])
        .current_dir(dir)
        .stdin(input)
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .creation_flags(CREATE_NO_WINDOW.0)
        .output()
        .map_err(|e| failed(e.to_string()))?;
    if !out.status.success() {
        let stderr = String::from_utf8_lossy(&out.stderr);
        return Err(failed(match stderr.trim() {
            "" => match out.status.code() {
                Some(code) => format!("tar exited with code {code}"),
                None => "tar was ended".into(),
            },
            why => why.to_owned(),
        }));
    }
    for file in [Path::new("Grace.exe"), &Path::new("resources").join(APP_FILES)] {
        if !dir.join(file).exists() {
            return Err(format!("The unpacked update has no {}", file.display()));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests;
