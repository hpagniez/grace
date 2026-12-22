//! `cargo xtask bench-release <version> [bench args]`: the release benchmark (docs/process/release.md) of the GPUI Grace packaged in
//! `out/gpui/` against the released `<version>`, whose zip `gh` downloads and Windows' `tar.exe` unpacks into
//! `out/previous/`, emptied first. Windows only, after `cargo xtask package-gpui`. `perf.yml` rehearses it on a VM. What
//! follows the version goes to `bench/bench.mjs` as it is, such as `--split bench,quiet`.
use crate::package_gpui::{run, unzip, version, zip_name};
use crate::rules::{git, root};
use std::fs;
use std::process::Command;

const PREVIOUS: &str = "out/previous";

fn download_args(previous: &str) -> Vec<String> {
    let tag = format!("v{previous}");
    [
        "release",
        "download",
        &tag,
        "--pattern",
        &zip_name(previous),
        "--dir",
        PREVIOUS,
    ]
    .map(String::from)
    .into()
}

/// The bench's arguments, from the root: A the released build, B the packaged one, version `current` at commit `sha`,
/// then `more`.
fn bench_args(previous: &str, current: &str, sha: &str, more: &[String]) -> Vec<String> {
    let pairs = [
        ("--a", format!("{PREVIOUS}/app/Grace.exe")),
        ("--a-zip", format!("{PREVIOUS}/{}", zip_name(previous))),
        ("--label-a", previous.into()),
        ("--b", "out/gpui/Grace-win32-x64/Grace.exe".into()),
        ("--b-zip", format!("out/gpui/make/{}", zip_name(current))),
        ("--label-b", format!("{current} {sha}")),
    ];
    let mut args = vec!["bench/bench.mjs".to_string(), "--release".into()];
    args.extend(pairs.into_iter().flat_map(|(flag, value)| [flag.to_string(), value]));
    args.extend_from_slice(more);
    args
}

fn bench(previous: &str, more: &[String]) -> Result<(), String> {
    let text = fs::read_to_string(root().join("package.json")).map_err(|e| format!("package.json: {e}"))?;
    let current = version(&text).ok_or("package.json names no version")?;
    let sha = git(root(), &["rev-parse", "--short=7", "HEAD"]).ok_or("git names no commit")?;
    let dir = root().join(PREVIOUS);
    if dir.exists() {
        fs::remove_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    }
    run(Command::new("gh").args(download_args(previous)).current_dir(root()))?;
    unzip(&dir.join(zip_name(previous)), &dir.join("app"))?;
    run(Command::new("node")
        .args(bench_args(previous, current, sha.trim(), more))
        .current_dir(root()))
}

pub fn run_command(args: &[String]) -> u8 {
    let result = args
        .split_first()
        .ok_or_else(|| "name the released version to compare with, such as 1.0.0-rc.9".to_string())
        .and_then(|(previous, more)| bench(previous, more));
    match result {
        Ok(()) => 0,
        Err(e) => {
            eprintln!("cargo xtask bench-release: {e}");
            1
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compares_the_released_build_with_the_packaged_one_each_with_its_zip() {
        assert_eq!(
            bench_args("1.0.0-rc.9", "1.0.0-rc.10", "abc1234", &[]).join(" "),
            "bench/bench.mjs --release \
             --a out/previous/app/Grace.exe --a-zip out/previous/Grace-win32-x64-1.0.0-rc.9.zip --label-a 1.0.0-rc.9 \
             --b out/gpui/Grace-win32-x64/Grace.exe --b-zip out/gpui/make/Grace-win32-x64-1.0.0-rc.10.zip \
             --label-b 1.0.0-rc.10 abc1234"
        );
    }

    #[test]
    fn hands_what_follows_the_version_to_the_bench() {
        let more = ["--split", "bench,quiet"].map(String::from);
        assert!(
            bench_args("1.0.0-rc.9", "1.0.0-rc.10", "abc1234", &more)
                .join(" ")
                .ends_with("--label-b 1.0.0-rc.10 abc1234 --split bench,quiet")
        );
    }

    #[test]
    fn downloads_the_zip_of_the_versions_tag() {
        assert_eq!(
            download_args("1.0.0-rc.9").join(" "),
            "release download v1.0.0-rc.9 --pattern Grace-win32-x64-1.0.0-rc.9.zip --dir out/previous"
        );
    }
}
