// The client against the local server (test_server.rs): the limit, the cancel from another thread, the status, a
// redirect, a body cut short, and every handle closed once on each path. The check's own tests (check/tests.rs) prove
// its reasons; these prove the client under them.
use super::*;
use crate::updates::test_server::{RELEASES, base, closed_port, serial};
use std::time::Instant;

const LONG: Duration = Duration::from_secs(10);

fn url(path: &str) -> String {
    format!("{}{path}", base())
}

/// Every handle a call opened is closed: at once for `stream`, and once its worker ends for `get`, which returns at
/// its limit without waiting for it.
fn all_closed() {
    assert!(sys::count::wait_none_open(LONG), "a WinHTTP handle was left open");
}

fn collect(path: &str, cancel: &Cancel) -> Result<Vec<u8>, Error> {
    let mut body = Vec::new();
    stream(&url(path), "", cancel, |c| {
        body.extend_from_slice(c);
        Ok(())
    })
    .map(|()| body)
}

#[test]
fn gets_the_whole_answer() {
    let _one = serial();
    assert_eq!(get(&url("/ok"), "", LONG, 1 << 20).unwrap(), RELEASES);
    all_closed();
}

#[test]
fn streams_the_whole_answer() {
    let _one = serial();
    assert_eq!(collect("/ok", &Cancel::default()).unwrap(), RELEASES);
    all_closed();
}

#[test]
fn follows_a_redirect() {
    let _one = serial();
    assert_eq!(collect("/redirect", &Cancel::default()).unwrap(), RELEASES);
    all_closed();
}

#[test]
fn gives_a_status_that_is_not_2xx_and_reads_no_body() {
    let _one = serial();
    assert!(matches!(collect("/403", &Cancel::default()), Err(Error::Status(403))));
    assert!(matches!(
        get(&url("/missing"), "", LONG, 1 << 20),
        Err(Error::Status(404))
    ));
    all_closed();
}

#[test]
fn fails_on_a_body_cut_short() {
    let _one = serial();
    let r = collect("/cut", &Cancel::default());
    assert!(matches!(r, Err(Error::Failed(_))), "{r:?}");
    all_closed();
}

#[test]
fn fails_when_nothing_listens() {
    let _one = serial();
    let r = get(&format!("http://127.0.0.1:{}/", closed_port()), "", LONG, 1 << 20);
    assert!(matches!(r, Err(Error::Failed(_))), "{r:?}");
    all_closed();
}

#[test]
fn refuses_a_url_with_a_user_name_or_one_it_cannot_read() {
    let _one = serial();
    // passes the feed's `http://127.0.0.1:` test, and would take the request to another host
    let r = get("http://127.0.0.1:5000@evil.example/r", "", LONG, 1 << 20);
    assert!(matches!(r, Err(Error::Failed(_))), "{r:?}");
    // a NUL would cut what WinHTTP is given short of what was cracked
    for bad in [
        "ftp://127.0.0.1/r",
        "not a url",
        "",
        "http://127.0.0.1/r\0x",
        "http://evil.example\0.127.0.0.1/r",
        "http://127.0.0.1/r\nx",
    ] {
        let r = get(bad, "", LONG, 1 << 20);
        assert!(matches!(r, Err(Error::Failed(_))), "{bad}: {r:?}");
    }
    all_closed();
}

#[test]
fn get_stops_past_its_cap() {
    let _one = serial();
    assert!(matches!(get(&url("/big"), "", LONG, 1 << 20), Err(Error::TooBig)));
    all_closed();
}

#[test]
fn get_times_out_on_an_answer_that_never_comes_at_its_limit() {
    let _one = serial();
    let start = Instant::now();
    assert!(matches!(
        get(&url("/hang"), "", Duration::from_millis(200), 1 << 20),
        Err(Error::Timeout)
    ));
    let took = start.elapsed();
    assert!(
        took >= Duration::from_millis(200) && took < Duration::from_secs(5),
        "{took:?}"
    );
    all_closed();
}

#[test]
fn get_times_out_on_a_body_that_stops_coming() {
    let _one = serial();
    assert!(matches!(
        get(&url("/stall"), "", Duration::from_millis(300), 1 << 20),
        Err(Error::Timeout)
    ));
    all_closed();
}

/// A read blocked in WinHTTP returns once another thread cancels: the request's handle is closed under it.
#[test]
fn a_cancel_from_another_thread_stops_a_blocked_read() {
    let _one = serial();
    let cancel = Cancel::default();
    let (first, got_first) = mpsc::channel();
    let start = Instant::now();
    let r = thread::scope(|s| {
        let reader = s.spawn(|| {
            stream(&url("/stall"), "", &cancel, |c| {
                let _ = first.send(c.len());
                Ok(())
            })
        });
        // the first bytes came; the read after them blocks until the cancel
        assert_eq!(got_first.recv_timeout(LONG), Ok(10));
        cancel.cancel();
        reader.join().unwrap()
    });
    assert!(matches!(r, Err(Error::Cancelled)), "{r:?}");
    assert!(start.elapsed() < Duration::from_secs(5));
    all_closed();
}

/// A cancel before the request is open is not lost: the request is closed as soon as it is made.
#[test]
fn a_cancel_before_the_request_stops_it() {
    let _one = serial();
    let cancel = Cancel::default();
    cancel.cancel();
    assert!(matches!(collect("/ok", &cancel), Err(Error::Cancelled)));
    cancel.cancel(); // a second cancel closes nothing twice
    all_closed();
}

#[test]
fn the_callbacks_error_stops_the_stream() {
    let _one = serial();
    let r = stream(&url("/ok"), "", &Cancel::default(), |_| {
        Err(Error::Failed(io::Error::other("disk full")))
    });
    assert!(matches!(r, Err(Error::Failed(e)) if e.to_string() == "disk full"));
    all_closed();
}

/// A cancel can land between two calls, after the worker took the request's handle and before it calls with it: the
/// call then runs on a closed handle, which WinHTTP refuses. Cancels at every point of many reads, none may crash or
/// leak.
#[test]
fn cancels_at_any_moment_close_once_and_never_crash() {
    let _one = serial();
    for i in 0..200u64 {
        let cancel = Cancel::default();
        let r = thread::scope(|s| {
            let reader = s.spawn(|| stream(&url("/big"), "", &cancel, |_| Ok(())));
            // spread the cancels over the request's life: before it opens, while sending, between reads
            let spin = Instant::now();
            while spin.elapsed() < Duration::from_micros(i * 25) {
                std::hint::spin_loop();
            }
            cancel.cancel();
            reader.join().unwrap()
        });
        assert!(matches!(r, Ok(()) | Err(Error::Cancelled)), "{i}: {r:?}");
    }
    all_closed();
}

/// What `Cancel` rests on: WinHTTP checks its handles, so a call on a request closed under it fails, and crashes
/// nothing.
#[test]
fn a_call_on_a_closed_request_fails() {
    let _one = serial();
    let u = sys::Url::parse(&url("/ok")).unwrap();
    let session = sys::session().unwrap();
    let connect = sys::connect(&session, &u).unwrap();
    let request = sys::open_request(&connect, &u).unwrap();
    let raw = request.raw();
    drop(request);
    assert!(sys::send(raw, "").is_err());
    assert!(sys::read(raw, &mut [0u8; 16]).is_err());
    drop((connect, session));
    all_closed();
}
