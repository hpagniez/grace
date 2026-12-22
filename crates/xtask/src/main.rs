//! Grace's scripts, in Rust: `cargo xtask <command>` (docs/specs/2026-11-12-way-of-working.md, section 5).
//! Each command is a module of pure functions with unit tests; `main` reads the arguments and sets the exit code.
#![forbid(unsafe_code)]

mod audit;
mod bench_release;
mod docs;
mod listener;
mod package_gpui;
mod pr;
mod rules;
mod scope;
mod tidy;

use std::process::ExitCode;

const USAGE: &str = "usage: cargo xtask <command>

commands:
  audit        npm audit at level high, less the advisories listed in crates/xtask/src/audit.rs, each with its reason
  bench-release the release benchmark of the packaged GPUI Grace against a released version, downloaded with gh
               into out/previous/ (Windows, after package-gpui): <version> [<more arguments of bench/bench.mjs>]
  check-rules  the agent rules files stay within their limits, and the docs keep their frontmatter and indexes
  check-pr     the pull request follows the way of working; in CI it reads HEAD_REF, BASE_REF, BASE_SHA, HEAD_SHA,
               EVENT_NAME and PR_BODY, without them it checks the branch in hand against origin/develop
  docs         writes the README.md index of each docs folder from the docs' frontmatter; fails, and
               writes nothing, when a doc lacks a field
  listener     compiles listener/ into vendor/listener.jar with the JDK of JAVA_HOME, for the Linux tests
  package-gpui builds GPUI Grace in release and lays it out as the release zip in out/gpui/ (npm run package:gpui;
               Windows, after npm run vendor): [--no-build] [--no-zip]
  scope        the areas of git diff <base>...HEAD as name=true|false lines for $GITHUB_OUTPUT; every area
               without a base (cargo xtask scope [<base>])
  tidy         what was left behind: branches, worktrees, stashes, links, scratch folders, idle PRs; prints
               nothing when all is clean, changes nothing, never fails";

fn main() -> ExitCode {
    match std::env::args().nth(1).as_deref() {
        Some("audit") => ExitCode::from(audit::run()),
        Some("bench-release") => {
            let args: Vec<String> = std::env::args().skip(2).collect();
            ExitCode::from(bench_release::run_command(&args))
        }
        Some("check-rules") => ExitCode::from(rules::run()),
        Some("check-pr") => ExitCode::from(pr::run()),
        Some("docs") => ExitCode::from(docs::run()),
        Some("listener") => ExitCode::from(listener::run()),
        Some("package-gpui") => {
            let args: Vec<String> = std::env::args().skip(2).collect();
            ExitCode::from(package_gpui::run_command(&args))
        }
        Some("tidy") => ExitCode::from(tidy::run()),
        Some("scope") => ExitCode::from(scope::run(std::env::args().nth(2))),
        _ => {
            eprintln!("{USAGE}");
            ExitCode::from(2)
        }
    }
}
