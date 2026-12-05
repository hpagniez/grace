//! Windows' side of `startup`: every `unsafe` call of it. A process is opened for `SYNCHRONIZE` only, which a process
//! of the same user always grants, waited on, and closed before the call returns.
use std::time::Duration;

use windows::Win32::Foundation::{CloseHandle, ERROR_ACCESS_DENIED, HANDLE, WAIT_TIMEOUT};
use windows::Win32::System::Threading::{OpenProcess, PROCESS_SYNCHRONIZE, WaitForSingleObject};

/// An open process, closed when dropped.
struct Process(HANDLE);

impl Drop for Process {
    fn drop(&mut self) {
        // SAFETY: the handle came from `OpenProcess` and is closed once, here.
        unsafe {
            let _ = CloseHandle(self.0);
        }
    }
}

fn open(pid: u32) -> windows::core::Result<Process> {
    // SAFETY: no pointer is passed; a failure is an error, never a handle.
    unsafe { OpenProcess(PROCESS_SYNCHRONIZE, false, pid) }.map(Process)
}

/// Waits up to `limit` (whole milliseconds, below `INFINITE`) for the process to end; true when it has.
fn ended(p: &Process, limit: Duration) -> bool {
    let ms = u32::try_from(limit.as_millis())
        .unwrap_or(u32::MAX - 1)
        .min(u32::MAX - 1);
    // SAFETY: the handle is open while `p` lives and has `SYNCHRONIZE`.
    let r = unsafe { WaitForSingleObject(p.0, ms) };
    // a failed wait counts as ended: a handle that cannot be waited on names no script to wait for
    r != WAIT_TIMEOUT
}

/// A process Grace may not open still runs, as `startup.ts` counts `EPERM`; any other failure names none.
pub(super) fn alive_after(e: &windows::core::Error) -> bool {
    e.code() == ERROR_ACCESS_DENIED.to_hresult()
}

/// Whether the process runs: an id whose process has exited, even one whose handle something still holds, does not.
pub(super) fn alive(pid: u32) -> bool {
    match open(pid) {
        Ok(p) => !ended(&p, Duration::ZERO),
        Err(e) => alive_after(&e),
    }
}

/// Waits up to `limit` for the process to end. False when Grace may not open it, so cannot wait on it: the caller
/// then waits out the time.
pub(super) fn wait_for_exit(pid: u32, limit: Duration) -> bool {
    match open(pid) {
        Ok(p) => {
            ended(&p, limit);
            true
        }
        Err(e) => !alive_after(&e),
    }
}
