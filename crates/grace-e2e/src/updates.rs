//! Release feeds in the GitHub releases API's shape, for `GRACE_UPDATE_FEED` (`e2e/feed.ts`; app updates R13.2): a
//! file, or a server on `127.0.0.1` that counts the requests. Nothing here reaches GitHub.
use std::io::{Read, Write};
use std::net::TcpListener;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::thread::JoinHandle;

use serde_json::{Value, json};

/// The API's JSON for these releases, `(version, prerelease)`, each installable (R1.4); the digest is not of a real zip.
pub fn feed_json(releases: &[(&str, bool)]) -> String {
    let entries: Vec<Value> = releases
        .iter()
        .map(|(version, prerelease)| {
            json!({
                "tag_name": format!("v{version}"),
                "draft": false,
                "prerelease": prerelease,
                "published_at": "2026-10-29T10:00:00Z",
                "assets": [{
                    "name": format!("Grace-win32-x64-{version}.zip"),
                    "size": 218_557_130,
                    "digest": format!("sha256:{}", "a".repeat(64)),
                    "browser_download_url": format!(
                        "https://github.com/hpagniez/grace/releases/download/v{version}/Grace-win32-x64-{version}.zip"
                    ),
                }],
            })
        })
        .collect();
    Value::Array(entries).to_string()
}

/// Writes the feed under a folder of its own (UTF-8, no byte order mark) and gives the file; the caller removes the
/// folder, or leaves it to the temp folder.
pub fn feed_file(releases: &[(&str, bool)]) -> PathBuf {
    let dir = crate::fresh_data_dir().expect("a temp folder");
    let file = dir.join("releases.json");
    std::fs::write(&file, feed_json(releases)).expect("the feed is written");
    file
}

/// Serves the feed on `http://127.0.0.1:<port>/` and counts the requests, until it is dropped.
pub struct FeedServer {
    pub url: String,
    requests: Arc<AtomicUsize>,
    stop: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

impl FeedServer {
    pub fn start(releases: &[(&str, bool)]) -> FeedServer {
        let listener = TcpListener::bind("127.0.0.1:0").expect("a port on 127.0.0.1");
        let url = format!("http://{}/", listener.local_addr().unwrap());
        let body = feed_json(releases);
        let (requests, stop) = (Arc::new(AtomicUsize::new(0)), Arc::new(AtomicBool::new(false)));
        let (count, done) = (Arc::clone(&requests), Arc::clone(&stop));
        let thread = std::thread::spawn(move || {
            for stream in listener.incoming() {
                if done.load(Ordering::SeqCst) {
                    return;
                }
                let Ok(mut stream) = stream else { continue };
                let mut head = [0u8; 2048];
                let _ = stream.read(&mut head);
                count.fetch_add(1, Ordering::SeqCst);
                let reply = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                    body.len()
                );
                let _ = stream.write_all(reply.as_bytes());
            }
        });
        FeedServer {
            url,
            requests,
            stop,
            thread: Some(thread),
        }
    }

    /// The requests answered so far.
    pub fn requests(&self) -> usize {
        self.requests.load(Ordering::SeqCst)
    }
}

impl Drop for FeedServer {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        // wakes the accept loop, which then sees the flag
        let _ = std::net::TcpStream::connect(self.url.trim_start_matches("http://").trim_end_matches('/'));
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_feed_is_the_apis_shape_and_the_server_counts_what_it_answers() {
        let json: Value = serde_json::from_str(&feed_json(&[("1.0.0-rc.99", true)])).unwrap();
        assert_eq!(json[0]["tag_name"], "v1.0.0-rc.99");
        assert_eq!(json[0]["assets"][0]["name"], "Grace-win32-x64-1.0.0-rc.99.zip");
        let server = FeedServer::start(&[("1.0.0-rc.99", true)]);
        assert_eq!(server.requests(), 0);
        let mut reply = String::new();
        let host = server
            .url
            .trim_start_matches("http://")
            .trim_end_matches('/')
            .to_owned();
        let mut s = std::net::TcpStream::connect(host).unwrap();
        s.write_all(b"GET / HTTP/1.1\r\nHost: x\r\n\r\n").unwrap();
        s.read_to_string(&mut reply).unwrap();
        assert!(
            reply.starts_with("HTTP/1.1 200") && reply.contains("v1.0.0-rc.99"),
            "{reply}"
        );
        assert_eq!(server.requests(), 1);
    }
}
