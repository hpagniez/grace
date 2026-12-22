//! The bench's probe (migration guide R7.2): with `GRACE_PROBE` set, Grace prints `PROBE <name> <unix ms>` lines on
//! stderr for `bench/gpui.mjs`. Off, it costs one look at the environment at start. It is in the release build,
//! since that is the build the bench measures.
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

static ON: AtomicBool = AtomicBool::new(false);

/// Reads `GRACE_PROBE`, once, before the window opens.
pub fn init() {
    ON.store(std::env::var_os("GRACE_PROBE").is_some(), Ordering::Relaxed);
}

#[cfg(not(test))]
pub fn on() -> bool {
    ON.load(Ordering::Relaxed)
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

// Tests run in parallel and `ON` is the process's: a view's test turns the probe on for its own thread only, and reads
// back the marks that thread printed.
#[cfg(test)]
pub fn on() -> bool {
    testing::ON.with(|on| on.get())
}

#[cfg(test)]
pub mod testing {
    use std::cell::{Cell, RefCell};

    thread_local! {
        pub(super) static ON: Cell<bool> = const { Cell::new(false) };
        pub(super) static MARKS: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
    }

    /// Turns the probe on or off for this thread, as `GRACE_PROBE` does for the process, and forgets its marks.
    pub fn set_on(on: bool) {
        ON.with(|o| o.set(on));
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
