//! The updater's HTTP client on WinHTTP (P5 plan, Redesigns, `updates` (HTTP)): the automatic proxy, Windows'
//! certificate store, redirects followed (never from https to http), `User-Agent: Grace`. Synchronous calls; a call
//! blocked in WinHTTP is stopped by closing the request's handle from another thread, as WinHTTP allows. Nothing
//! lives between calls: no thread, no handle (ADR 0030). Every byte read is untrusted: the caller bounds the body.
//! Every `unsafe` call is in `sys`.
use std::io;
use std::sync::{Arc, Mutex, MutexGuard, mpsc};
use std::thread;
use std::time::Duration;

mod sys;

/// Why a call failed.
#[derive(Debug)]
pub enum Error {
    /// The limit passed before the whole answer came, or WinHTTP's own wait for the server ran out.
    Timeout,
    /// `Cancel::cancel` was called.
    Cancelled,
    /// The server answered with this status, not a 2xx. The body is not read.
    Status(u16),
    /// `get`'s body went past its cap.
    TooBig,
    /// The URL, the connection, the TLS or a body cut short; or the stream's callback failed.
    Failed(io::Error),
}

impl From<io::Error> for Error {
    fn from(e: io::Error) -> Error {
        match e.raw_os_error() {
            Some(sys::TIMEOUT) => Error::Timeout,
            _ => Error::Failed(e),
        }
    }
}

#[derive(Clone, Copy)]
enum Why {
    Cancelled,
    Timeout,
}

#[derive(Default)]
struct State {
    /// The open request; taken out to close it, so it is closed once.
    request: Option<sys::Internet>,
    why: Option<Why>,
}

/// Stops a `stream` from another thread. One per call.
#[derive(Clone, Default)]
pub struct Cancel(Arc<Mutex<State>>);

impl Cancel {
    /// Stops the call: a WinHTTP call blocked on its request returns, and no call after it is made.
    pub fn cancel(&self) {
        self.stop(Why::Cancelled);
    }

    fn lock(&self) -> MutexGuard<'_, State> {
        self.0.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn stop(&self, why: Why) {
        let mut s = self.lock();
        s.why.get_or_insert(why);
        // closed under the lock: the worker, back from its call, waits for the close before it closes the connection
        // and the session, so the request always closes first
        drop(s.request.take());
    }

    fn stopped(&self) -> Option<Error> {
        self.lock().why.map(|w| match w {
            Why::Cancelled => Error::Cancelled,
            Why::Timeout => Error::Timeout,
        })
    }

    /// Keeps the request so `stop` can close it; refused, and closed, when the call was stopped before it was open.
    fn hold(&self, request: sys::Internet) -> Result<(), Error> {
        let mut s = self.lock();
        match s.why {
            Some(_) => {
                drop(s);
                drop(request);
                Err(self.stopped().unwrap_or(Error::Cancelled))
            }
            None => {
                s.request = Some(request);
                Ok(())
            }
        }
    }

    /// The request to make the next call on, or why the call was stopped.
    fn request(&self) -> Result<sys::Raw, Error> {
        let s = self.lock();
        match &s.request {
            Some(r) if s.why.is_none() => Ok(r.raw()),
            _ => {
                drop(s);
                Err(self.stopped().unwrap_or(Error::Cancelled))
            }
        }
    }
}

/// How much one read asks for.
const CHUNK: usize = 64 * 1024;

/// GETs `url` and gives each piece of a 2xx answer's body to `on`, until the body ends, `on` fails or `cancel` is
/// called. `headers`: more header lines, `\r\n` between them, or none. No overall limit: a slow download must not
/// fail; WinHTTP's own waits end a server that stops answering. Calls wait for each other: a check made during a
/// download waits for it, and `get`'s limit counts the wait.
pub fn stream(
    url: &str,
    headers: &str,
    cancel: &Cancel,
    mut on: impl FnMut(&[u8]) -> Result<(), Error>,
) -> Result<(), Error> {
    // One request at a time in Grace: a cancel may close the request just after the worker took its handle for a
    // call, which then runs on a closed handle and fails; but were another handle opened meanwhile, WinHTTP could
    // give it the same value, and the call would act on that one. With one request at a time, none is.
    static ONE: Mutex<()> = Mutex::new(());
    let _one = ONE.lock().unwrap_or_else(|e| e.into_inner());
    let r = (|| {
        let url = sys::Url::parse(url)?;
        let session = sys::session()?;
        let connect = sys::connect(&session, &url)?;
        cancel.hold(sys::open_request(&connect, &url)?)?;
        let r = read(headers, cancel, &mut on);
        // the request closes before its connection and session; once, here or in `stop`, whoever takes it first
        drop(cancel.lock().request.take());
        r
    })();
    // a call that failed because the request was closed under it failed because of the stop
    match (r, cancel.stopped()) {
        (Err(Error::Failed(_) | Error::Timeout), Some(why)) => Err(why),
        (r, _) => r,
    }
}

/// `stream`'s calls on its open request.
fn read(headers: &str, cancel: &Cancel, on: &mut impl FnMut(&[u8]) -> Result<(), Error>) -> Result<(), Error> {
    sys::send(cancel.request()?, headers)?;
    sys::receive(cancel.request()?)?;
    let status = sys::status(cancel.request()?)?;
    if !(200..300).contains(&status) {
        return Err(Error::Status(status));
    }
    // WinHTTP ends a body cut short as if it were whole: its length tells
    let length = sys::length(cancel.request()?)?;
    let mut got = 0u64;
    let mut buf = vec![0u8; CHUNK];
    loop {
        let ready = sys::available(cancel.request()?)?.min(CHUNK);
        let n = match ready {
            0 => 0,
            _ => sys::read(cancel.request()?, &mut buf[..ready])?,
        };
        if n == 0 {
            break;
        }
        got += n as u64;
        if length.is_some_and(|l| got > l) {
            break;
        }
        on(&buf[..n])?;
    }
    match length {
        Some(l) if got != l => Err(Error::Failed(io::Error::new(
            io::ErrorKind::UnexpectedEof,
            format!("the answer's body is {got} bytes, not the {l} it said"),
        ))),
        _ => Ok(()),
    }
}

/// GETs `url` whole within `limit`, body included, at most `max` bytes. The call runs on a thread of its own that
/// ends with it; at the limit this returns at once and closes the request, which ends that thread.
pub fn get(url: &str, headers: &str, limit: Duration, max: usize) -> Result<Vec<u8>, Error> {
    let cancel = Cancel::default();
    let (tx, rx) = mpsc::channel();
    let worker = cancel.clone();
    let (url, headers) = (url.to_owned(), headers.to_owned());
    thread::Builder::new()
        .name("grace-http".into())
        .spawn(move || {
            let mut body = Vec::new();
            let r = stream(&url, &headers, &worker, |chunk| {
                if body.len() + chunk.len() > max {
                    return Err(Error::TooBig);
                }
                body.extend_from_slice(chunk);
                Ok(())
            });
            let _ = tx.send(r.map(|()| body));
        })
        .map_err(Error::Failed)?;
    match rx.recv_timeout(limit) {
        Ok(r) => r,
        Err(mpsc::RecvTimeoutError::Timeout) => {
            cancel.stop(Why::Timeout);
            Err(Error::Timeout)
        }
        Err(mpsc::RecvTimeoutError::Disconnected) => {
            Err(Error::Failed(io::Error::other("the request's thread failed")))
        }
    }
}

#[cfg(test)]
mod tests;
