// check.test.ts test for test: the file feeds and the given fetch on both systems, the HTTP feeds on Windows against
// the local server (test_server.rs). Then what the TypeScript did not test: a redirect, the headers sent, a body that
// stalls or is cut short, an answer past the cap.
use super::*;
use std::fs;
use std::path::PathBuf;

const RELEASES: &[u8] = include_bytes!("../../../../../test/fixtures/updates/releases.json");

/// The saved answer's installable versions, rc.9 down to rc.4 (slice 1's fixture).
const VERSIONS: [&str; 6] = [
    "1.0.0-rc.9",
    "1.0.0-rc.8",
    "1.0.0-rc.7",
    "1.0.0-rc.6",
    "1.0.0-rc.5",
    "1.0.0-rc.4",
];

fn versions(rs: &[Release]) -> Vec<String> {
    rs.iter().map(|r| r.version.to_string()).collect()
}

fn tmp() -> tempfile::TempDir {
    tempfile::Builder::new().prefix("grace-feed-").tempdir().unwrap()
}

fn file(dir: &tempfile::TempDir, name: &str, bytes: &[u8]) -> String {
    let f: PathBuf = dir.path().join(name);
    fs::write(&f, bytes).unwrap();
    f.to_str().unwrap().to_owned()
}

/// A fetch that must not be called: the feed is a file.
fn no_fetch(_: &str) -> Result<Vec<u8>, String> {
    panic!("a file feed fetched")
}

#[cfg(windows)]
mod http {
    use super::super::*;
    use crate::updates::test_server::{base, serial};

    pub(super) fn fetch(path: &str) -> Result<Vec<Release>, String> {
        fetch_limited(path, LIMIT)
    }

    pub(super) fn fetch_limited(path: &str, limit: Duration) -> Result<Vec<Release>, String> {
        let _one = serial();
        fetch_releases(&format!("{}{path}", base()), |u| get(u, limit))
    }
}

#[test]
fn reads_releases_from_a_url_and_from_a_file() {
    let dir = tmp();
    let from_file = fetch_releases(&file(&dir, "feed.json", RELEASES), no_fetch).unwrap();
    assert_eq!(versions(&from_file), VERSIONS);
    #[cfg(windows)]
    assert_eq!(http::fetch("/ok").unwrap(), from_file);
}

#[test]
fn fails_on_json_that_is_not_a_releases_list() {
    let dir = tmp();
    let f = file(&dir, "object.json", br#"{"message":"Not Found"}"#);
    assert_eq!(
        fetch_releases(&f, no_fetch).unwrap_err(),
        "GitHub's answer could not be read"
    );
    #[cfg(windows)]
    assert_eq!(http::fetch("/object").unwrap_err(), "GitHub's answer could not be read");
}

#[test]
fn gives_no_releases_and_no_error_for_an_empty_list() {
    let rs = fetch_releases("https://example.test/releases", |_| Ok(b"[]".to_vec()));
    assert_eq!(rs, Ok(vec![]));
}

#[cfg(windows)]
#[test]
fn fails_with_the_status_on_http_errors() {
    assert_eq!(http::fetch("/403").unwrap_err(), "GitHub answered 403");
    assert_eq!(http::fetch("/missing").unwrap_err(), "GitHub answered 404");
}

#[test]
fn fails_on_an_unreadable_answer() {
    #[cfg(windows)]
    assert_eq!(http::fetch("/html").unwrap_err(), "GitHub's answer could not be read");
    let dir = tmp();
    let f = file(&dir, "bad.json", b"not json");
    assert_eq!(
        fetch_releases(&f, no_fetch).unwrap_err(),
        "GitHub's answer could not be read"
    );
}

#[cfg(windows)]
#[test]
fn times_out() {
    let limit = Duration::from_millis(200);
    assert_eq!(
        http::fetch_limited("/hang", limit).unwrap_err(),
        "GitHub did not answer in time"
    );
}

#[cfg(windows)]
#[test]
fn fails_offline() {
    let port = crate::updates::test_server::closed_port();
    let url = format!("http://127.0.0.1:{port}/");
    let _one = crate::updates::test_server::serial();
    assert_eq!(
        fetch_releases(&url, |u| get(u, LIMIT)).unwrap_err(),
        "GitHub could not be reached"
    );
}

#[test]
fn fetches_with_the_function_it_is_given_the_app_passes_winhttp() {
    let mut calls = vec![];
    let rs = fetch_releases("https://example.test/releases", |u| {
        calls.push(u.to_owned());
        Ok(RELEASES.to_vec())
    })
    .unwrap();
    assert_eq!(calls, ["https://example.test/releases"]);
    assert_eq!(versions(&rs), VERSIONS);
}

#[test]
fn fails_when_the_feed_file_is_missing() {
    let dir = tmp();
    let missing = dir.path().join("missing.json");
    let r = fetch_releases(missing.to_str().unwrap(), no_fetch);
    assert_eq!(r.unwrap_err(), "GitHub could not be reached");
}

mod update_feed {
    use super::super::*;

    #[test]
    fn honours_grace_update_feed_only_when_not_packaged() {
        let url = "http://127.0.0.1:5000/r";
        assert_eq!(update_feed(Some(url), false), url);
        assert_eq!(update_feed(Some(url), true), RELEASES_API);
        assert_eq!(update_feed(Some("https://evil.example/r"), false), RELEASES_API);
    }

    #[test]
    fn accepts_an_absolute_file_path_and_nothing_else_local() {
        let abs = std::env::temp_dir().join("feed.json");
        let abs = abs.to_str().unwrap();
        assert_eq!(update_feed(Some(abs), false), abs);
        assert_eq!(update_feed(Some("feed.json"), false), RELEASES_API);
        assert_eq!(update_feed(Some("http://localhost:5000/r"), false), RELEASES_API);
        assert_eq!(update_feed(Some(""), false), RELEASES_API);
        assert_eq!(update_feed(None, false), RELEASES_API);
    }

    /// Node's `isAbsolute` takes a path from the drive's root on Windows, and not one relative to a drive's folder.
    #[cfg(windows)]
    #[test]
    fn takes_paths_as_nodes_is_absolute_does() {
        assert_eq!(update_feed(Some(r"\feeds\r.json"), false), r"\feeds\r.json");
        assert_eq!(
            update_feed(Some(r"\\server\share\r.json"), false),
            r"\\server\share\r.json"
        );
        assert_eq!(update_feed(Some("C:r.json"), false), RELEASES_API);
    }
}

// What the TypeScript did not test.

#[cfg(windows)]
#[test]
fn follows_a_redirect() {
    assert_eq!(versions(&http::fetch("/redirect").unwrap()), VERSIONS);
}

#[cfg(windows)]
#[test]
fn sends_the_user_agent_and_githubs_accept() {
    let _one = crate::updates::test_server::serial();
    let echo = get(&format!("{}/echo", crate::updates::test_server::base()), LIMIT).unwrap();
    let head = String::from_utf8(echo).unwrap();
    assert!(head.starts_with("GET /echo HTTP/1.1\r\n"), "{head}");
    assert!(head.contains("\r\nUser-Agent: Grace\r\n"), "{head}");
    assert!(head.contains("\r\nAccept: application/vnd.github+json\r\n"), "{head}");
}

/// The limit covers the body, as `AbortSignal.timeout` did.
#[cfg(windows)]
#[test]
fn times_out_on_a_body_that_stops_coming() {
    let limit = Duration::from_millis(300);
    assert_eq!(
        http::fetch_limited("/stall", limit).unwrap_err(),
        "GitHub did not answer in time"
    );
}

#[cfg(windows)]
#[test]
fn fails_on_a_body_cut_short() {
    assert_eq!(http::fetch("/cut").unwrap_err(), "GitHub could not be reached");
}

/// An answer past `MAX` is not read whole: a wrong server cannot fill the memory.
#[test]
fn refuses_an_answer_past_the_cap() {
    let dir = tmp();
    let f = file(&dir, "big.json", &vec![b' '; MAX + 1]);
    assert_eq!(
        fetch_releases(&f, no_fetch).unwrap_err(),
        "GitHub's answer could not be read"
    );
    let mut fits = vec![b' '; MAX - 2];
    fits.extend_from_slice(b"[]");
    assert_eq!(fetch_releases(&file(&dir, "fits.json", &fits), no_fetch), Ok(vec![]));
}

/// The client's errors as R2.5's reasons; an answer past `MAX` (the client's `TooBig`, `http::tests::get_stops_past_
/// its_cap`) cannot be read.
#[cfg(windows)]
#[test]
fn gives_the_r2_5_reason_for_each_of_the_clients_errors() {
    use super::super::http::Error;
    assert_eq!(reason(Error::TooBig), "GitHub's answer could not be read");
    assert_eq!(reason(Error::Timeout), "GitHub did not answer in time");
    assert_eq!(reason(Error::Status(500)), "GitHub answered 500");
    assert_eq!(reason(Error::Cancelled), "GitHub could not be reached");
    assert_eq!(
        reason(Error::Failed(std::io::Error::other("x"))),
        "GitHub could not be reached"
    );
}

/// A bad byte decodes to U+FFFD, as `readFile(…, "utf8")` decodes it: the list still reads.
#[test]
fn reads_a_feed_with_a_byte_that_is_not_utf_8() {
    let dir = tmp();
    let f = file(&dir, "bad-byte.json", b"[{\"tag_name\":\"v\xff\"}]");
    assert_eq!(fetch_releases(&f, no_fetch), Ok(vec![]));
}
