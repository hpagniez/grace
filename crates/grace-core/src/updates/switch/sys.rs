//! Windows' side of `switch`: its one `unsafe` call.
use std::os::windows::io::AsRawHandle;
use std::process::Child;
use std::time::Duration;

use windows::Win32::Foundation::{HANDLE, WAIT_OBJECT_0};
use windows::Win32::System::Threading::WaitForSingleObject;

/// Waits up to `limit` (below 49 days) for the child to end, in one wait; true when it has.
pub(super) fn ended(child: &Child, limit: Duration) -> bool {
    let ms = u32::try_from(limit.as_millis()).unwrap_or(u32::MAX - 1);
    // SAFETY: the child's handle is open while `child` lives.
    unsafe { WaitForSingleObject(HANDLE(child.as_raw_handle()), ms) == WAIT_OBJECT_0 }
}
