//! A local HTTP server for the updater's tests (P5 plan, porting rule 1): bound to `127.0.0.1` on a port the system
//! picks, one thread per connection, each answer chosen by the request's path. It lives until the test binary ends.
use std::io::{self, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Mutex, MutexGuard, OnceLock};
use std::thread;

/// The releases API's saved answer (slice 1's fixture).
pub(crate) const RELEASES: &[u8] = include_bytes!("../../../../test/fixtures/updates/releases.json");

/// `http://127.0.0.1:<port>`, the server started on first use.
pub(crate) fn base() -> &'static str {
    static BASE: OnceLock<String> = OnceLock::new();
    BASE.get_or_init(|| {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let base = format!("http://{}", listener.local_addr().unwrap());
        thread::spawn(move || {
            for s in listener.incoming().flatten() {
                thread::spawn(move || answer(s));
            }
        });
        base
    })
}

/// The HTTP tests one at a time, so `http`'s count of open handles is theirs alone.
pub(crate) fn serial() -> MutexGuard<'static, ()> {
    static LOCK: Mutex<()> = Mutex::new(());
    LOCK.lock().unwrap_or_else(|e| e.into_inner())
}

/// A port that was just free: nothing listens on it.
pub(crate) fn closed_port() -> u16 {
    TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port()
}

fn head(s: &mut TcpStream) -> String {
    let mut buf = Vec::new();
    let mut byte = [0u8];
    while !buf.ends_with(b"\r\n\r\n") && buf.len() < 65536 {
        match s.read(&mut byte) {
            Ok(1) => buf.push(byte[0]),
            _ => break,
        }
    }
    String::from_utf8_lossy(&buf).into_owned()
}

fn send(s: &mut TcpStream, status: &str, extra: &str, length: usize, body: &[u8]) {
    let head = format!("HTTP/1.1 {status}\r\nContent-Length: {length}\r\nConnection: close\r\n{extra}\r\n");
    let _ = s.write_all(head.as_bytes()).and_then(|()| s.write_all(body));
}

/// Waits until the client closes the connection: the answer never comes, or never ends.
fn hold(s: &mut TcpStream) {
    let _ = io::copy(s, &mut io::sink());
}

fn answer(mut s: TcpStream) {
    let head = head(&mut s);
    let path = head.split(' ').nth(1).unwrap_or("").to_owned();
    match path.as_str() {
        "/ok" => send(&mut s, "200 OK", "", RELEASES.len(), RELEASES),
        "/object" => send(&mut s, "200 OK", "", 23, br#"{"message":"Not Found"}"#),
        "/403" => send(&mut s, "403 Forbidden", "", 12, b"rate limited"),
        "/html" => send(&mut s, "200 OK", "", 20, b"<html>sign in</html>"),
        "/empty" => send(&mut s, "200 OK", "", 2, b"[]"),
        "/redirect" => send(&mut s, "302 Found", "Location: /ok\r\n", 0, b""),
        "/echo" => send(&mut s, "200 OK", "", head.len(), head.as_bytes()),
        "/big" => send(&mut s, "200 OK", "", 3 << 20, &vec![b' '; 3 << 20]),
        // a body cut short: the length says more than comes before the connection closes
        "/cut" => send(&mut s, "200 OK", "", 1000, b"[1,2,3,4,5"),
        // a body that stops coming
        "/stall" => {
            send(&mut s, "200 OK", "", 1000, b"[1,2,3,4,5");
            hold(&mut s);
        }
        "/hang" => hold(&mut s),
        _ => send(&mut s, "404 Not Found", "", 0, b""),
    }
}
