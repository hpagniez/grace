//! WinHTTP's side of the client: every `unsafe` call of it. Synchronous: each call blocks its thread. A handle is an
//! `Internet`, closed once when dropped; the request's is kept in `super::Cancel`, whose `stop` may drop it while
//! another thread is blocked in a call on it, which WinHTTP documents as the way to stop a synchronous request
//! (`WinHttpCloseHandle`: "An application can terminate an in-progress synchronous or asynchronous request by closing
//! the HINTERNET request handle").
use std::ffi::c_void;
use std::io;

use windows::Win32::Networking::WinHttp::{
    ERROR_WINHTTP_HEADER_NOT_FOUND, ERROR_WINHTTP_TIMEOUT, ICU_REJECT_USERPWD, URL_COMPONENTS,
    WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, WINHTTP_FLAG_SECURE, WINHTTP_INTERNET_SCHEME_HTTP,
    WINHTTP_INTERNET_SCHEME_HTTPS, WINHTTP_OPEN_REQUEST_FLAGS, WINHTTP_QUERY_CONTENT_LENGTH, WINHTTP_QUERY_FLAG_NUMBER,
    WINHTTP_QUERY_FLAG_NUMBER64, WINHTTP_QUERY_STATUS_CODE, WinHttpCloseHandle, WinHttpConnect, WinHttpCrackUrl,
    WinHttpOpen, WinHttpOpenRequest, WinHttpQueryDataAvailable, WinHttpQueryHeaders, WinHttpReadData,
    WinHttpReceiveResponse, WinHttpSendRequest, WinHttpSetTimeouts,
};
use windows::core::{PCWSTR, w};

/// WinHTTP's own timeout, as `io::Error::raw_os_error` gives it.
pub(super) const TIMEOUT: i32 = ERROR_WINHTTP_TIMEOUT as i32;

/// WinHTTP's waits, in ms: its defaults for connecting, sending and receiving (a server that sends nothing for 30 s
/// fails the call), and a name lookup bounded too (its default waits forever), so a thread `get` left behind ends.
const RESOLVE: i32 = 30_000;
const CONNECT: i32 = 60_000;
const SEND: i32 = 30_000;
const RECEIVE: i32 = 30_000;

/// A WinHTTP error as `io::Error` with its Win32 code (`windows` gives the HRESULT that wraps it).
fn os(e: windows::core::Error) -> io::Error {
    let code = e.code().0 as u32;
    if code & 0xFFFF_0000 == 0x8007_0000 {
        io::Error::from_raw_os_error((code & 0xFFFF) as i32)
    } else {
        e.into()
    }
}

/// An open WinHTTP handle, closed when dropped.
pub(super) struct Internet(*mut c_void);

// SAFETY: WinHTTP handles may be used and closed from any thread; an `Internet` is closed once, by its owner's drop.
unsafe impl Send for Internet {}

impl Internet {
    fn new(h: *mut c_void) -> io::Result<Internet> {
        if h.is_null() {
            return Err(io::Error::last_os_error());
        }
        #[cfg(test)]
        count::opened();
        Ok(Internet(h))
    }

    /// The handle for a call. The `Internet` may be dropped on another thread while the call runs: the call then
    /// fails, and the caller looks at why before it makes another.
    pub(super) fn raw(&self) -> Raw {
        Raw(self.0)
    }
}

impl Drop for Internet {
    fn drop(&mut self) {
        // SAFETY: the handle was opened by this module, is owned by this `Internet` alone and is closed once, here.
        let r = unsafe { WinHttpCloseHandle(self.0) };
        debug_assert!(r.is_ok(), "a WinHTTP handle closed twice: {r:?}");
        #[cfg(test)]
        count::closed();
    }
}

/// A request's handle as a call takes it.
#[derive(Clone, Copy)]
pub(super) struct Raw(*mut c_void);

/// A URL cracked by WinHTTP, its parts NUL-terminated.
pub(super) struct Url {
    https: bool,
    host: Vec<u16>,
    port: u16,
    /// The path and the query.
    path: Vec<u16>,
}

impl Url {
    /// An `http` or `https` URL with a host and no user name or password: a user name would make
    /// `http://127.0.0.1:5000@evil.example/` a request to another host.
    pub(super) fn parse(url: &str) -> io::Result<Url> {
        // a NUL would cut the host or the path WinHTTP is given short of what was cracked
        if url.chars().any(char::is_control) {
            return Err(io::Error::other("a URL with a control character"));
        }
        // NUL-terminated as well as measured: WinHTTP reads a length of 0 as "up to the NUL", so the empty URL would
        // send it past the buffer
        let wide: Vec<u16> = url.encode_utf16().chain([0]).collect();
        let wide = &wide[..wide.len() - 1];
        let mut c = URL_COMPONENTS {
            dwStructSize: size_of::<URL_COMPONENTS>() as u32,
            // u32::MAX: give each part as a pointer into `wide` and its length
            dwSchemeLength: u32::MAX,
            dwHostNameLength: u32::MAX,
            dwUrlPathLength: u32::MAX,
            dwExtraInfoLength: u32::MAX,
            ..Default::default()
        };
        // SAFETY: `wide` outlives the call and is followed by a NUL; `c` is a valid `URL_COMPONENTS` with its size set.
        unsafe { WinHttpCrackUrl(wide, ICU_REJECT_USERPWD.0, &mut c) }.map_err(os)?;
        let part = |p: windows::core::PWSTR, len: u32| -> io::Result<Vec<u16>> {
            if len == 0 {
                return Ok(vec![0]);
            }
            let start = (p.0 as usize)
                .checked_sub(wide.as_ptr() as usize)
                .map(|bytes| bytes / 2)
                .filter(|s| s.checked_add(len as usize).is_some_and(|end| end <= wide.len()))
                .ok_or_else(|| io::Error::other("WinHTTP gave a part of the URL outside it"))?;
            Ok(wide[start..start + len as usize].iter().copied().chain([0]).collect())
        };
        let https = match c.nScheme {
            WINHTTP_INTERNET_SCHEME_HTTPS => true,
            WINHTTP_INTERNET_SCHEME_HTTP => false,
            _ => return Err(io::Error::other("not an http or https URL")),
        };
        let host = part(c.lpszHostName, c.dwHostNameLength)?;
        if host.len() < 2 {
            return Err(io::Error::other("a URL with no host"));
        }
        let mut path = part(c.lpszUrlPath, c.dwUrlPathLength)?;
        path.pop();
        path.extend(part(c.lpszExtraInfo, c.dwExtraInfoLength)?);
        Ok(Url {
            https,
            host,
            port: c.nPort,
            path,
        })
    }
}

/// A session: the automatic proxy (the per-user settings and PAC that `net.fetch` honoured), `User-Agent: Grace`.
pub(super) fn session() -> io::Result<Internet> {
    // SAFETY: the agent is a static NUL-terminated string; no proxy names, as the automatic proxy takes none.
    let s = Internet::new(unsafe {
        WinHttpOpen(
            w!("Grace"),
            WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
            PCWSTR::null(),
            PCWSTR::null(),
            0,
        )
    })?;
    // SAFETY: `s` is an open session handle.
    unsafe { WinHttpSetTimeouts(s.0, RESOLVE, CONNECT, SEND, RECEIVE) }.map_err(os)?;
    Ok(s)
}

pub(super) fn connect(session: &Internet, url: &Url) -> io::Result<Internet> {
    // SAFETY: `session` is open and `url.host` is NUL-terminated; both outlive the call.
    Internet::new(unsafe { WinHttpConnect(session.0, PCWSTR(url.host.as_ptr()), url.port, 0) })
}

/// A GET request; WinHTTP follows its redirects, never from https to http (its default policy).
pub(super) fn open_request(connect: &Internet, url: &Url) -> io::Result<Internet> {
    let flags = if url.https {
        WINHTTP_FLAG_SECURE
    } else {
        WINHTTP_OPEN_REQUEST_FLAGS(0)
    };
    // SAFETY: `connect` is open and `url.path` is NUL-terminated; both outlive the call. Null version, referrer and
    // accept types are WinHTTP's defaults.
    Internet::new(unsafe {
        WinHttpOpenRequest(
            connect.0,
            w!("GET"),
            PCWSTR(url.path.as_ptr()),
            PCWSTR::null(),
            PCWSTR::null(),
            std::ptr::null(),
            flags,
        )
    })
}

pub(super) fn send(request: Raw, headers: &str) -> io::Result<()> {
    let wide: Vec<u16> = headers.encode_utf16().collect();
    let headers = (!wide.is_empty()).then_some(wide.as_slice());
    // SAFETY: `request` is a request handle, or one closed meanwhile by `Cancel::stop`, which WinHTTP checks and fails
    // (`http::tests::a_call_on_a_closed_request_fails`); no other handle opens while a request runs (`stream`'s
    // `ONE`), so its value names no other. `headers` outlives the call and its length is passed with it. No body.
    unsafe { WinHttpSendRequest(request.0, headers, None, 0, 0, 0) }.map_err(os)
}

pub(super) fn receive(request: Raw) -> io::Result<()> {
    // SAFETY: as in `send`; the reserved pointer is null.
    unsafe { WinHttpReceiveResponse(request.0, std::ptr::null_mut()) }.map_err(os)
}

/// The answer's status code, of the last answer when redirects were followed.
pub(super) fn status(request: Raw) -> io::Result<u16> {
    let mut code = 0u32;
    let mut len = size_of::<u32>() as u32;
    // SAFETY: as in `send`; WinHTTP writes at most `len` bytes, a `u32` with `WINHTTP_QUERY_FLAG_NUMBER`, into `code`.
    unsafe {
        WinHttpQueryHeaders(
            request.0,
            WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
            PCWSTR::null(),
            Some(&mut code as *mut u32 as *mut c_void),
            &mut len,
            std::ptr::null_mut(),
        )
    }
    .map_err(os)?;
    u16::try_from(code).map_err(|_| io::Error::other("a status out of range"))
}

/// The answer's `Content-Length`, if it has one.
pub(super) fn length(request: Raw) -> io::Result<Option<u64>> {
    let mut length = 0u64;
    let mut len = size_of::<u64>() as u32;
    // SAFETY: as in `send`; WinHTTP writes at most `len` bytes, a `u64` with `WINHTTP_QUERY_FLAG_NUMBER64`, into
    // `length`.
    let r = unsafe {
        WinHttpQueryHeaders(
            request.0,
            WINHTTP_QUERY_CONTENT_LENGTH | WINHTTP_QUERY_FLAG_NUMBER64,
            PCWSTR::null(),
            Some(&mut length as *mut u64 as *mut c_void),
            &mut len,
            std::ptr::null_mut(),
        )
    };
    match r.map_err(os) {
        Ok(()) => Ok(Some(length)),
        Err(e) if e.raw_os_error() == Some(ERROR_WINHTTP_HEADER_NOT_FOUND as i32) => Ok(None),
        Err(e) => Err(e),
    }
}

/// Waits until some of the body has come, and says how much; 0 at its end. A synchronous `WinHttpReadData` waits to
/// fill its whole buffer: it reads only what this gives.
pub(super) fn available(request: Raw) -> io::Result<usize> {
    let mut n = 0u32;
    // SAFETY: as in `send`; `n` is a `u32` the call writes.
    unsafe { WinHttpQueryDataAvailable(request.0, &mut n) }.map_err(os)?;
    Ok(n as usize)
}

/// Reads the body's next bytes into `buf`; 0 at its end.
pub(super) fn read(request: Raw, buf: &mut [u8]) -> io::Result<usize> {
    let mut n = 0u32;
    let len = u32::try_from(buf.len()).unwrap_or(u32::MAX);
    // SAFETY: as in `send`; WinHTTP writes at most `len` bytes into `buf`, which outlives the call.
    unsafe { WinHttpReadData(request.0, buf.as_mut_ptr().cast(), len, &mut n) }.map_err(os)?;
    Ok((n as usize).min(buf.len()))
}

/// The handles open now, so a test sees each closed.
#[cfg(test)]
pub(super) mod count {
    use std::sync::{Condvar, Mutex};
    use std::time::Duration;

    static OPEN: Mutex<usize> = Mutex::new(0);
    static CHANGED: Condvar = Condvar::new();

    fn change(f: impl FnOnce(&mut usize)) {
        f(&mut OPEN.lock().unwrap_or_else(|e| e.into_inner()));
        CHANGED.notify_all();
    }

    pub(in super::super) fn opened() {
        change(|n| *n += 1);
    }

    pub(in super::super) fn closed() {
        change(|n| *n -= 1);
    }

    /// Whether every handle is closed within `limit`.
    pub(in super::super) fn wait_none_open(limit: Duration) -> bool {
        let open = OPEN.lock().unwrap_or_else(|e| e.into_inner());
        let (open, _) = CHANGED
            .wait_timeout_while(open, limit, |n| *n > 0)
            .unwrap_or_else(|e| e.into_inner());
        *open == 0
    }
}
