//! The bench's probe (migration guide R7.2): with `GRACE_PROBE` set, Grace prints `PROBE <name> <unix ms>` lines on
//! stderr for `bench/gpui.mjs`. Off, it costs one look at the environment at start. It is in the release build,
//! since that is the build the bench measures. `GRACE_PROBE=split` adds the marks that only `bench.mjs --split` reads
//! (`mark_split`): they come several times a frame, and a judged round must not pay for them.
use std::ffi::OsStr;
use std::sync::atomic::{AtomicU8, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Level {
    Off,
    On,
    Split,
}

static LEVEL: AtomicU8 = AtomicU8::new(Level::Off as u8);

fn level(asked: Option<&OsStr>) -> Level {
    match asked {
        None => Level::Off,
        Some(v) if v == "split" => Level::Split,
        Some(_) => Level::On,
    }
}

/// Reads `GRACE_PROBE`, once, before the window opens.
pub fn init() {
    let asked = std::env::var_os("GRACE_PROBE");
    LEVEL.store(level(asked.as_deref()) as u8, Ordering::Relaxed);
}

#[cfg(not(test))]
pub fn on() -> bool {
    LEVEL.load(Ordering::Relaxed) != Level::Off as u8
}

#[cfg(not(test))]
pub fn split() -> bool {
    LEVEL.load(Ordering::Relaxed) == Level::Split as u8
}

/// Prints the probe `name` as `mark` does, when a split asks for it.
pub fn mark_split(name: &str) {
    if split() {
        mark(name);
    }
}

/// Prints the probe `name` with the time now, when the probe is on.
pub fn mark(name: &str) {
    if on() {
        let ms = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_millis())
            .unwrap_or_default();
        #[cfg(test)]
        testing::MARKS.with(|m| m.borrow_mut().push(name.to_owned()));
        eprintln!("{}", line(name, ms));
    }
}

fn line(name: &str, ms: u128) -> String {
    format!("PROBE {name} {ms}")
}

// Tests run in parallel and `LEVEL` is the process's: a view's test turns the probe on for its own thread only, and reads
// back the marks that thread printed.
#[cfg(test)]
pub fn on() -> bool {
    testing::LEVEL.with(|l| l.get()) != Level::Off
}

#[cfg(test)]
pub fn split() -> bool {
    testing::LEVEL.with(|l| l.get()) == Level::Split
}

#[cfg(test)]
pub mod testing {
    use super::Level;
    use std::cell::{Cell, RefCell};

    thread_local! {
        pub(super) static LEVEL: Cell<Level> = const { Cell::new(Level::Off) };
        pub(super) static MARKS: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
    }

    /// Turns the probe on or off for this thread, as `GRACE_PROBE` does for the process, and forgets its marks.
    pub fn set_on(on: bool) {
        set(if on { Level::On } else { Level::Off });
    }

    /// Turns the probe on for this thread as `GRACE_PROBE=split` does, and forgets its marks.
    pub fn set_split() {
        set(Level::Split);
    }

    fn set(level: Level) {
        LEVEL.with(|l| l.set(level));
        MARKS.with(|m| m.borrow_mut().clear());
    }

    /// The names this thread marked since `set_on`, in order.
    pub fn marks() -> Vec<String> {
        MARKS.with(|m| m.borrow().clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prints_what_the_bench_reads() {
        // bench/gpui.mjs: /^PROBE (\S+) (\d+)$/
        assert_eq!(
            line("first_frame", 1_762_640_000_123),
            "PROBE first_frame 1762640000123"
        );
    }

    #[test]
    fn only_a_split_asks_for_its_marks() {
        let level = |v: Option<&str>| level(v.map(OsStr::new));
        assert_eq!(level(None), Level::Off);
        // what `bench/gpui.mjs` sets for the bench, `perf` and the release benchmark
        assert_eq!(level(Some("1")), Level::On);
        assert_eq!(level(Some("split")), Level::Split);
    }

    #[test]
    fn marks_a_splits_only_when_a_split_asks() {
        testing::set_on(true);
        mark_split("draw");
        mark("frame");
        assert_eq!(testing::marks(), ["frame"]);
        testing::set_split();
        mark_split("draw");
        mark("frame");
        assert_eq!(testing::marks(), ["draw", "frame"]);
        testing::set_on(false);
        mark_split("draw");
        assert!(testing::marks().is_empty());
    }

    #[test]
    fn marks_nothing_while_off() {
        testing::set_on(false);
        mark("tree_shown");
        assert!(testing::marks().is_empty());
        testing::set_on(true);
        mark("tree_shown");
        assert_eq!(testing::marks(), ["tree_shown"]);
        testing::set_on(false);
    }
}
