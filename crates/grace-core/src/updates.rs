//! The updater (docs/specs/2026-10-28-app-updates.md, ADR 0019), ported from `src/main/updates` in phase P5
//! (docs/plans/2026-12-04-gpui-p5-updates-release.md). Windows only as shipped; the parts that need no Windows call
//! build and are tested on both systems (P5 plan, porting rule 4).
pub mod check;
pub mod fetch_zip;
#[cfg(windows)]
pub mod http;
pub mod preflight;
pub mod startup;
pub mod switch;
mod updater;
pub use updater::{Abort, Config, Deps, SettingsPatch, Updater};

#[cfg(all(test, windows))]
mod test_server;
