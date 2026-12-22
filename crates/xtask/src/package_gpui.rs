//! `cargo xtask package-gpui [--no-build] [--no-zip]` (`npm run package:gpui`): builds GPUI Grace (ADR 0031) in
//! release and lays it out as the zip of ADR 0019, the layout Electron Grace's zip has: `Grace.exe` at the root, and
//! in `resources\` the JRE, Karate jar, debug listener and licences, `app-files.json` (the folder's top-level names,
//! the updater's mark of a Grace folder) and an empty `app.asar`, which released Electron Grace's updater requires
//! before it switches to a release (ADR 0034). Windows only, after `npm run vendor`. Writes
//! `out/gpui/Grace-win32-x64/` and `out/gpui/make/Grace-win32-x64-<version>.zip`.
use crate::rules::root;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;

/// The updater's list of the folder's top-level names (`src/shared/updates.ts` `APP_FILES`).
pub const APP_FILES: &str = "app-files.json";

/// What Grace embeds besides the JRE and Karate, with the licence each ships under: `forge.config.mts`
/// `NPM_LICENSES`.
pub const LICENSES: [(&str, &str); 3] = [
    ("lucide-LICENSE.txt", "node_modules/lucide/LICENSE"),
    (
        "ibm-plex-sans-LICENSE.txt",
        "node_modules/@fontsource-variable/ibm-plex-sans/LICENSE",
    ),
    (
        "ibm-plex-mono-LICENSE.txt",
        "node_modules/@fontsource/ibm-plex-mono/LICENSE",
    ),
];

/// The zip's name (`src/shared/updates.ts` `zipName`): part of the updater's contract.
pub fn zip_name(version: &str) -> String {
    format!("Grace-win32-x64-{version}.zip")
}

/// The `version` of a `package.json`.
// shortcut: reads the file as npm writes it, the top-level "version" key on its own line before any nested one;
// upgrade to a JSON parser if package.json is ever formatted otherwise
pub fn version(package_json: &str) -> Option<&str> {
    let line = package_json
        .lines()
        .map(str::trim)
        .find(|l| l.starts_with("\"version\":"))?;
    let value = line["\"version\":".len()..].trim().trim_end_matches(',');
    value.strip_prefix('"')?.strip_suffix('"')
}

/// The names of a folder's entries, sorted.
fn names(dir: &Path) -> io::Result<Vec<String>> {
    let mut names = fs::read_dir(dir)?
        .map(|e| e.map(|e| e.file_name().to_string_lossy().into_owned()))
        .collect::<io::Result<Vec<_>>>()?;
    names.sort();
    Ok(names)
}

/// `names` as a JSON array of strings, as `JSON.stringify` writes it.
fn json_array(names: &[String]) -> String {
    let quoted: Vec<String> = names
        .iter()
        .map(|n| format!("\"{}\"", n.replace('\\', "\\\\").replace('"', "\\\"")))
        .collect();
    format!("[{}]", quoted.join(","))
}

fn copy_dir(from: &Path, to: &Path) -> io::Result<()> {
    fs::create_dir_all(to)?;
    for entry in fs::read_dir(from)? {
        let entry = entry?;
        let target = to.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            copy_dir(&entry.path(), &target)?;
        } else {
            fs::copy(entry.path(), target)?;
        }
    }
    Ok(())
}

/// Lays out the install folder `out`, emptied first: `exe` as `Grace.exe`, and in `resources` the JRE,
/// `karate.jar`, `listener.jar` and `licenses` of `vendor`, the files of `licenses` (name, path) beside them, the
/// empty `app.asar` and `app-files.json`.
pub fn layout(exe: &Path, vendor: &Path, licenses: &[(&str, PathBuf)], out: &Path) -> Result<(), String> {
    let vendored = ["jre", "karate.jar", "listener.jar", "licenses"].map(|f| vendor.join(f));
    if !exe.exists() {
        return Err(format!("{} is missing", exe.display()));
    }
    if let Some(need) = vendored.iter().find(|p| !p.exists()) {
        return Err(format!("{} is missing: run npm run vendor", need.display()));
    }
    let fail = |e: io::Error| format!("laying out {}: {e}", out.display());
    match fs::remove_dir_all(out) {
        Err(e) if e.kind() != io::ErrorKind::NotFound => return Err(fail(e)),
        _ => {}
    }
    let resources = out.join("resources");
    fs::create_dir_all(&resources).map_err(fail)?;
    fs::copy(exe, out.join("Grace.exe")).map_err(fail)?;
    copy_dir(&vendor.join("jre"), &resources.join("jre")).map_err(fail)?;
    for jar in ["karate.jar", "listener.jar"] {
        fs::copy(vendor.join(jar), resources.join(jar)).map_err(fail)?;
    }
    copy_dir(&vendor.join("licenses"), &resources.join("licenses")).map_err(fail)?;
    for (name, from) in licenses {
        fs::copy(from, resources.join("licenses").join(name)).map_err(|e| format!("{}: {e}", from.display()))?;
    }
    // ADR 0034: Electron Grace 1.0.0-rc.6 to rc.9 switch only to a folder that holds it; GPUI Grace never reads it
    fs::write(resources.join("app.asar"), b"").map_err(fail)?;
    let listed = json_array(&names(out).map_err(fail)?);
    fs::write(resources.join(APP_FILES), listed).map_err(fail)
}

/// Windows' own bsdtar, which writes a zip with `-a` and reads one: never one found on PATH (Git's GNU tar cannot).
fn tar() -> PathBuf {
    let system = std::env::var_os("SystemRoot").unwrap_or_else(|| "C:\\Windows".into());
    Path::new(&system).join("System32").join("tar.exe")
}

/// Zips the folder `dir` into `zip`, replaced, the folder's own entries at the zip's root.
pub fn zip(dir: &Path, zip: &Path) -> Result<(), String> {
    if let Some(parent) = zip.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
    }
    match fs::remove_file(zip) {
        Err(e) if e.kind() != io::ErrorKind::NotFound => return Err(format!("{}: {e}", zip.display())),
        _ => {}
    }
    let entries = names(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let mut tar = Command::new(tar());
    tar.args(["-a", "-c", "-f"]).arg(zip).args(&entries).current_dir(dir);
    run(&mut tar)
}

/// Unpacks `zip` into the new folder `dir`.
pub(crate) fn unzip(zip: &Path, dir: &Path) -> Result<(), String> {
    fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    run(Command::new(tar()).arg("-xf").arg(zip).current_dir(dir))
}

pub(crate) fn run(command: &mut Command) -> Result<(), String> {
    let program = command.get_program().to_string_lossy().into_owned();
    match command.status() {
        Ok(s) if s.success() => Ok(()),
        Ok(s) => Err(format!("{program} failed ({s})")),
        Err(e) => Err(format!("{program} could not start: {e}")),
    }
}

fn package(build: bool, make_zip: bool) -> Result<(), String> {
    if !cfg!(windows) {
        return Err("the zip is Windows': run this on Windows".into());
    }
    let root = root();
    if build {
        // the cargo that runs this command, never one found on PATH
        let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
        run(Command::new(cargo)
            .args(["build", "-p", "grace", "--release", "--locked"])
            .current_dir(root))?;
    }
    let out = root.join("out").join("gpui").join("Grace-win32-x64");
    let licenses = LICENSES.map(|(name, from)| (name, root.join(from)));
    layout(
        &root.join("target").join("release").join("Grace.exe"),
        &root.join("vendor"),
        &licenses,
        &out,
    )?;
    println!("laid out {}", out.display());
    if !make_zip {
        return Ok(());
    }
    let text = fs::read_to_string(root.join("package.json")).map_err(|e| format!("package.json: {e}"))?;
    let version = version(&text).ok_or("package.json names no version")?;
    let file = root.join("out").join("gpui").join("make").join(zip_name(version));
    zip(&out, &file)?;
    println!("wrote {}", file.display());
    Ok(())
}

pub fn run_command(args: &[String]) -> u8 {
    let has = |flag: &str| args.iter().any(|a| a == flag);
    match package(!has("--no-build"), !has("--no-zip")) {
        Ok(()) => 0,
        Err(e) => {
            eprintln!("cargo xtask package-gpui: {e}");
            1
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A temp folder of its own, removed when dropped.
    struct Dir(PathBuf);

    impl Drop for Dir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn file(at: &Path, text: &str) {
        fs::create_dir_all(at.parent().unwrap()).unwrap();
        fs::write(at, text).unwrap();
    }

    /// A vendor folder, a built exe and one licence, as the tests lay them out.
    fn setup(name: &str) -> Dir {
        let dir = std::env::temp_dir().join(format!("grace-package-gpui-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let vendor = dir.join("vendor");
        file(&vendor.join("jre").join("bin").join("java.exe"), "x");
        file(&vendor.join("karate.jar"), "x");
        file(&vendor.join("listener.jar"), "x");
        file(&vendor.join("licenses").join("karate-LICENSE.txt"), "x");
        file(&dir.join("Grace-built.exe"), "the app");
        file(&dir.join("lucide"), "ISC");
        Dir(dir)
    }

    fn lay(dir: &Path) -> Result<(), String> {
        layout(
            &dir.join("Grace-built.exe"),
            &dir.join("vendor"),
            &[("lucide-LICENSE.txt", dir.join("lucide"))],
            &dir.join("out"),
        )
    }

    fn listed(dir: &Path) -> Vec<String> {
        names(dir).unwrap()
    }

    #[test]
    fn lays_out_the_folder_as_electron_graces_zip() {
        let dir = setup("layout");
        lay(&dir.0).unwrap();
        let out = dir.0.join("out");
        assert_eq!(listed(&out), ["Grace.exe", "resources"]);
        assert_eq!(fs::read_to_string(out.join("Grace.exe")).unwrap(), "the app");
        let resources = out.join("resources");
        assert_eq!(
            listed(&resources),
            [APP_FILES, "app.asar", "jre", "karate.jar", "licenses", "listener.jar"]
        );
        assert_eq!(listed(&resources.join("jre").join("bin")), ["java.exe"]);
        assert_eq!(
            listed(&resources.join("licenses")),
            ["karate-LICENSE.txt", "lucide-LICENSE.txt"]
        );
    }

    #[test]
    fn writes_the_empty_app_asar_released_electron_grace_requires() {
        let dir = setup("asar");
        lay(&dir.0).unwrap();
        let asar = dir.0.join("out").join("resources").join("app.asar");
        assert_eq!(fs::metadata(asar).unwrap().len(), 0);
    }

    #[test]
    fn lists_the_folders_top_level_names_in_app_files_json() {
        let dir = setup("list");
        lay(&dir.0).unwrap();
        let text = fs::read_to_string(dir.0.join("out").join("resources").join(APP_FILES)).unwrap();
        assert_eq!(text, r#"["Grace.exe","resources"]"#);
    }

    #[test]
    fn empties_a_folder_laid_out_before() {
        let dir = setup("again");
        file(&dir.0.join("out").join("old.dll"), "x");
        lay(&dir.0).unwrap();
        assert_eq!(listed(&dir.0.join("out")), ["Grace.exe", "resources"]);
    }

    #[test]
    fn refuses_without_the_vendored_files_and_says_how_to_get_them() {
        let dir = setup("refuse");
        fs::remove_file(dir.0.join("vendor").join("listener.jar")).unwrap();
        let error = lay(&dir.0).unwrap_err();
        assert!(error.contains("listener.jar is missing: run npm run vendor"), "{error}");
        assert!(!dir.0.join("out").exists(), "nothing laid out");
    }

    #[test]
    fn reads_the_version_npm_writes() {
        let text = "{\n  \"name\": \"grace\",\n  \"version\": \"1.0.0-rc.9\",\n  \"x\": { \"version\": \"2\" }\n}\n";
        assert_eq!(version(text), Some("1.0.0-rc.9"));
        let ours = fs::read_to_string(root().join("package.json")).unwrap();
        assert!(
            version(&ours).is_some_and(|v| v.starts_with("1.")),
            "package.json's own"
        );
    }

    /// The updater's contract (ADR 0019): the names Electron Grace's updater and GPUI Grace's look for.
    #[test]
    fn names_the_list_and_the_zip_as_the_updaters_do() {
        let electron = fs::read_to_string(root().join("src/shared/updates.ts")).unwrap();
        assert!(electron.contains(&format!("export const APP_FILES = \"{APP_FILES}\";")));
        assert!(electron.contains("zipName = (v: string) => `Grace-win32-x64-${v}.zip`;"));
        let gpui = fs::read_to_string(root().join("crates/grace-core/src/model/updates.rs")).unwrap();
        assert!(gpui.contains(&format!("pub const APP_FILES: &str = \"{APP_FILES}\";")));
        assert!(gpui.contains(r#"assert_eq!(zip_name("1.0.0-rc.5"), "Grace-win32-x64-1.0.0-rc.5.zip");"#));
        assert_eq!(zip_name("1.0.0-rc.5"), "Grace-win32-x64-1.0.0-rc.5.zip");
    }

    #[test]
    fn ships_the_licences_electron_grace_ships() {
        let forge = fs::read_to_string(root().join("forge.config.mts")).unwrap();
        let block = forge
            .split_once("NPM_LICENSES = {")
            .unwrap()
            .1
            .split_once('}')
            .unwrap()
            .0;
        let named: Vec<(&str, &str)> = block
            .lines()
            .filter_map(|l| {
                let mut quoted = l.split('"').skip(1).step_by(2);
                Some((quoted.next()?, quoted.next()?))
            })
            .collect();
        assert_eq!(named, LICENSES);
    }

    /// EN-01: GPUI Grace has no locale files, so its zip holds no `locales` folder and no `.pak` file.
    #[cfg(windows)]
    #[test]
    fn the_zip_holds_no_locales_folder_and_no_pak_file() {
        let dir = setup("locales");
        lay(&dir.0).unwrap();
        let file = dir.0.join("make").join(zip_name("1.0.0-rc.9"));
        zip(&dir.0.join("out"), &file).unwrap();
        let output = Command::new(tar()).arg("-tf").arg(&file).output().unwrap();
        assert!(output.status.success());
        let entries = String::from_utf8_lossy(&output.stdout).to_lowercase();
        assert!(entries.lines().any(|e| e == "grace.exe"), "{entries}");
        for entry in entries.lines() {
            assert!(
                !entry.split('/').any(|part| part == "locales" || part.ends_with(".pak")),
                "{entry}"
            );
        }
    }

    /// ADR 0034: the zip itself holds `resources\app.asar`, empty, as Windows' own `tar.exe` unpacks it.
    #[cfg(windows)]
    #[test]
    fn the_zip_holds_the_empty_app_asar_and_the_folder_at_its_root() {
        let dir = setup("zip");
        lay(&dir.0).unwrap();
        let file = dir.0.join("make").join(zip_name("1.0.0-rc.9"));
        zip(&dir.0.join("out"), &file).unwrap();
        let unpacked = dir.0.join("unpacked");
        unzip(&file, &unpacked).unwrap();
        assert_eq!(listed(&unpacked), ["Grace.exe", "resources"]);
        let asar = unpacked.join("resources").join("app.asar");
        assert_eq!(fs::metadata(asar).unwrap().len(), 0);
        let listed_names = fs::read_to_string(unpacked.join("resources").join(APP_FILES)).unwrap();
        assert_eq!(listed_names, r#"["Grace.exe","resources"]"#);
    }
}
