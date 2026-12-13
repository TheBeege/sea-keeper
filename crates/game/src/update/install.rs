//! Installing a downloaded, checked update, the way that fits how the game was installed.
//!
//! - **Windows installer (MSI):** a copy of the game in the temp folder waits for the game to
//!   close, runs the new MSI (`msiexec /passive`, which shows progress and asks Windows for
//!   permission), then starts the updated game. The MSI replaces the old install in place.
//! - **macOS app (DMG):** the new app is copied out of the disk image next to the old one,
//!   checked with `codesign --verify`, and swapped in. Then the game restarts.
//! - **Linux packages:** `pkexec` asks for the password and runs `apt-get`, `dnf`, `zypper` or
//!   `rpm`. Without `pkexec`, the player gets the command to run.
//! - **Archives:** the new archive is unpacked next to the game, and its files are swapped in
//!   (the old ones move to a hidden folder, removed on the next start). Then the game restarts.
//!
//! Anything that can't be done automatically (a read-only folder, an app run straight from
//! the disk image) becomes a [`Manual`] step the player finishes by hand.

use super::manifest::InstallKind;
use bevy::log::warn;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Hidden folders next to an archive install.
const STAGING: &str = ".sea-keeper-update";
const OLD: &str = ".sea-keeper-old";
/// Prefix of the helper copy in the temp folder (Windows installer updates).
const HELPER_PREFIX: &str = "sea-keeper-update-helper-";
/// First argument that runs the helper instead of the game.
pub const HELPER_ARG: &str = "--finish-update";

/// What to do after installing.
#[derive(Debug)]
pub enum Outcome {
    /// Installed. Start this and close the game.
    Restart(PathBuf, Vec<OsString>),
    /// The installer runs once the game closes. Close the game.
    CloseForInstaller,
    /// The player has to finish by hand.
    Manual(Manual),
}

/// A step the player finishes by hand.
#[derive(Debug, Clone, PartialEq)]
pub enum Manual {
    /// Open the disk image and drag the app to Applications.
    OpenDmg(PathBuf),
    /// Run this command in a terminal. The file is in the folder.
    Command(String, PathBuf),
}

/// Install `file`. `exe` is the game's executable, taken before anything changes on disk.
pub fn install(kind: InstallKind, file: &Path, exe: &Path) -> Result<Outcome, String> {
    match kind {
        InstallKind::Msi => install_msi(file, exe),
        InstallKind::Dmg => install_dmg(file, exe),
        InstallKind::Deb | InstallKind::Rpm => install_package(kind, file, exe),
        InstallKind::Archive => install_archive(file, exe),
        InstallKind::Store | InstallKind::Unknown => Err("this copy can't update itself".into()),
    }
}

/// The game's executable, with symlinks resolved.
pub fn current_exe() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    Some(std::fs::canonicalize(&exe).unwrap_or(exe))
}

/// Start `program` without waiting for it.
pub fn spawn(program: &Path, args: &[OsString]) -> std::io::Result<()> {
    Command::new(program).args(args).spawn().map(|_| ())
}

/// Open a web page, file or folder with the system's default app.
pub fn open(target: &str) {
    let r = if cfg!(target_os = "windows") {
        Command::new("explorer").arg(target).spawn()
    } else if cfg!(target_os = "macos") {
        Command::new("open").arg(target).spawn()
    } else {
        Command::new("xdg-open").arg(target).spawn()
    };
    if let Err(e) = r {
        warn!("Could not open {target}: {e}");
    }
}

/// Can we create files in `dir`?
fn writable(dir: &Path) -> bool {
    let probe = dir.join(format!(".sea-keeper-write-test-{}", std::process::id()));
    match std::fs::write(&probe, b"") {
        Ok(()) => {
            let _ = std::fs::remove_file(probe);
            true
        }
        Err(_) => false,
    }
}

fn run(cmd: &mut Command) -> Result<(), String> {
    let out = cmd.output().map_err(|e| format!("{cmd:?}: {e}"))?;
    if out.status.success() {
        Ok(())
    } else {
        Err(format!(
            "{:?} failed ({}): {}",
            cmd.get_program(),
            out.status,
            String::from_utf8_lossy(&out.stderr).trim()
        ))
    }
}

/// Find a program on PATH.
fn which(name: &str) -> Option<PathBuf> {
    let path = std::env::var_os("PATH")?;
    std::env::split_paths(&path)
        .map(|d| d.join(name))
        .find(|p| p.is_file())
}

// ---------------------------------------------------------------------------------------
// Archives
// ---------------------------------------------------------------------------------------

fn install_archive(archive: &Path, exe: &Path) -> Result<Outcome, String> {
    let dir = exe.parent().ok_or("no install folder")?;
    let exe_name = exe.file_name().ok_or("no executable name")?;
    if !writable(dir) {
        return Err(format!("can't write to {}", dir.display()));
    }
    let staging = dir.join(STAGING);
    let _ = std::fs::remove_dir_all(&staging);
    std::fs::create_dir_all(&staging).map_err(|e| e.to_string())?;
    // tar reads .tar.gz everywhere, and zip too on Windows 10 and later (bsdtar).
    run(Command::new("tar")
        .arg("-xf")
        .arg(archive)
        .arg("-C")
        .arg(&staging))?;
    let top = single_folder(&staging).ok_or("the archive has an unexpected layout")?;
    if !top.join(exe_name).is_file() || !top.join("assets/data/species.mvp.ron").is_file() {
        let _ = std::fs::remove_dir_all(&staging);
        return Err("the archive is missing the game or its assets".into());
    }
    let r = swap_in(&top, dir);
    let _ = std::fs::remove_dir_all(&staging);
    r?;
    Ok(Outcome::Restart(exe.to_path_buf(), Vec::new()))
}

/// The one folder inside `dir`, as archives hold `sea-keeper-<version>-<target>/`.
fn single_folder(dir: &Path) -> Option<PathBuf> {
    let mut entries = std::fs::read_dir(dir).ok()?.flatten();
    let first = entries.next()?.path();
    (entries.next().is_none() && first.is_dir()).then_some(first)
}

/// Move everything in `new` into `dir`. What it replaces goes to `dir/.sea-keeper-old`
/// (removed on the next start). On any failure everything moves back.
fn swap_in(new: &Path, dir: &Path) -> Result<(), String> {
    let old = dir.join(OLD);
    let _ = std::fs::remove_dir_all(&old);
    std::fs::create_dir_all(&old).map_err(|e| e.to_string())?;
    let mut retired: Vec<OsString> = Vec::new();
    let mut placed: Vec<OsString> = Vec::new();
    let names: Vec<OsString> = std::fs::read_dir(new)
        .map_err(|e| e.to_string())?
        .flatten()
        .map(|e| e.file_name())
        .collect();
    let mut result = Ok(());
    for name in &names {
        let target = dir.join(name);
        if target.exists() {
            if let Err(e) = std::fs::rename(&target, old.join(name)) {
                result = Err(format!("couldn't move {}: {e}", target.display()));
                break;
            }
            retired.push(name.clone());
        }
        if let Err(e) = std::fs::rename(new.join(name), &target) {
            result = Err(format!("couldn't place {}: {e}", target.display()));
            break;
        }
        placed.push(name.clone());
    }
    if result.is_err() {
        for name in placed.iter().rev() {
            let _ = std::fs::rename(dir.join(name), new.join(name));
        }
        for name in retired.iter().rev() {
            let _ = std::fs::rename(old.join(name), dir.join(name));
        }
    }
    result
}

// ---------------------------------------------------------------------------------------
// macOS disk image
// ---------------------------------------------------------------------------------------

fn install_dmg(dmg: &Path, exe: &Path) -> Result<Outcome, String> {
    let manual = || Ok(Outcome::Manual(Manual::OpenDmg(dmg.to_path_buf())));
    let Some(bundle) = exe
        .ancestors()
        .find(|p| p.extension().is_some_and(|e| e == "app"))
    else {
        return manual();
    };
    let shown = bundle.to_string_lossy();
    // Run from the disk image itself, or from Downloads without moving it (macOS then runs
    // it from a random read-only copy): the player drags the new one over.
    if shown.contains("/AppTranslocation/") || shown.starts_with("/Volumes/") {
        return manual();
    }
    let Some(parent) = bundle.parent().filter(|p| writable(p)) else {
        return manual();
    };
    let name = bundle.file_name().ok_or("no app name")?.to_string_lossy();
    let mount = std::env::temp_dir().join(format!("sea-keeper-update-{}", std::process::id()));
    let _ = std::fs::create_dir_all(&mount);
    run(Command::new("hdiutil")
        .args([
            "attach",
            "-nobrowse",
            "-readonly",
            "-noautoopen",
            "-mountpoint",
        ])
        .arg(&mount)
        .arg(dmg))?;
    let new = parent.join(format!(".{name}.new"));
    let copied = (|| {
        let src = std::fs::read_dir(&mount)
            .map_err(|e| e.to_string())?
            .flatten()
            .map(|e| e.path())
            .find(|p| p.extension().is_some_and(|e| e == "app"))
            .ok_or("no app in the disk image")?;
        let _ = std::fs::remove_dir_all(&new);
        run(Command::new("ditto").arg(&src).arg(&new))
    })();
    let _ = run(Command::new("hdiutil")
        .arg("detach")
        .arg(&mount)
        .arg("-force"));
    let _ = std::fs::remove_dir(&mount);
    copied?;
    if let Err(e) = run(Command::new("codesign")
        .args(["--verify", "--deep", "--strict"])
        .arg(&new))
    {
        let _ = std::fs::remove_dir_all(&new);
        return Err(e);
    }
    let old = parent.join(format!(".{name}.old"));
    let _ = std::fs::remove_dir_all(&old);
    std::fs::rename(bundle, &old).map_err(|e| e.to_string())?;
    if let Err(e) = std::fs::rename(&new, bundle) {
        let _ = std::fs::rename(&old, bundle);
        return Err(e.to_string());
    }
    Ok(Outcome::Restart(
        PathBuf::from("/usr/bin/open"),
        vec!["-n".into(), bundle.as_os_str().to_owned()],
    ))
}

// ---------------------------------------------------------------------------------------
// Linux packages
// ---------------------------------------------------------------------------------------

/// The package command for `file`, without `sudo`/`pkexec`.
fn package_command(kind: InstallKind, file: &Path) -> Vec<OsString> {
    let f = file.as_os_str().to_owned();
    let mut cmd: Vec<OsString> = match kind {
        InstallKind::Deb if which("apt-get").is_some() => {
            vec!["apt-get".into(), "install".into(), "-y".into()]
        }
        InstallKind::Deb => vec!["dpkg".into(), "-i".into()],
        _ if which("dnf").is_some() => vec!["dnf".into(), "install".into(), "-y".into()],
        _ if which("zypper").is_some() => vec![
            "zypper".into(),
            "--non-interactive".into(),
            "install".into(),
            "--allow-unsigned-rpm".into(),
        ],
        _ => vec!["rpm".into(), "-U".into()],
    };
    cmd.push(f);
    cmd
}

fn shell_quote(s: &str) -> String {
    if s.chars()
        .all(|c| c.is_ascii_alphanumeric() || "/._-+=:".contains(c))
    {
        s.to_string()
    } else {
        format!("'{}'", s.replace('\'', r"'\''"))
    }
}

fn install_package(kind: InstallKind, file: &Path, exe: &Path) -> Result<Outcome, String> {
    let cmd = package_command(kind, file);
    let shown = std::iter::once("sudo".to_string())
        .chain(cmd.iter().map(|a| shell_quote(&a.to_string_lossy())))
        .collect::<Vec<_>>()
        .join(" ");
    let folder = file.parent().unwrap_or(Path::new(".")).to_path_buf();
    let manual = Outcome::Manual(Manual::Command(shown, folder));
    let Some(pkexec) = which("pkexec") else {
        return Ok(manual);
    };
    // pkexec shows the system's password dialog. 126: dismissed, 127: not allowed.
    let status = Command::new(pkexec)
        .args(&cmd)
        .status()
        .map_err(|e| e.to_string())?;
    if status.success() {
        Ok(Outcome::Restart(exe.to_path_buf(), Vec::new()))
    } else {
        Ok(manual)
    }
}

// ---------------------------------------------------------------------------------------
// Windows installer
// ---------------------------------------------------------------------------------------

fn install_msi(msi: &Path, exe: &Path) -> Result<Outcome, String> {
    let dir = exe.parent().ok_or("no install folder")?;
    // The MSI replaces the game's own files, so the work happens in a copy of the game
    // that runs from the temp folder after this one closes.
    let helper = std::env::temp_dir().join(format!(
        "{HELPER_PREFIX}{}{}",
        std::process::id(),
        std::env::consts::EXE_SUFFIX
    ));
    std::fs::copy(exe, &helper).map_err(|e| e.to_string())?;
    Command::new(&helper)
        .arg(HELPER_ARG)
        .arg("msi")
        .arg(msi)
        .arg(dir)
        .arg(exe)
        .spawn()
        .map_err(|e| e.to_string())?;
    Ok(Outcome::CloseForInstaller)
}

/// The helper: `sea-keeper --finish-update msi <file.msi> <install folder> <game exe>`.
/// Waits for the game to close, runs the installer, starts the game again.
pub fn run_helper(args: &[OsString]) -> i32 {
    match args {
        [kind, msi, dir, exe] if kind == "msi" => {
            let exe = Path::new(exe);
            wait_for_exit(exe);
            let ok = run_msi(Path::new(msi), Path::new(dir));
            // Start the game whether or not the install went through: either way a working
            // copy is there (the MSI rolls back on failure or cancel).
            let _ = Command::new(exe).spawn();
            if ok { 0 } else { 1 }
        }
        _ => 2,
    }
}

/// Wait (up to a minute) until the game's executable is free, which on Windows means the
/// game has closed.
fn wait_for_exit(exe: &Path) {
    for _ in 0..240 {
        if std::fs::OpenOptions::new().append(true).open(exe).is_ok() {
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(250));
    }
}

#[cfg(windows)]
fn run_msi(msi: &Path, dir: &Path) -> bool {
    use std::os::windows::process::CommandExt;
    // Install into the same folder, even if the player chose a custom one. msiexec parses
    // its own command line, so the property goes in raw with its quotes.
    let dir = dir.to_string_lossy();
    let dir = dir.trim_end_matches('\\');
    Command::new("msiexec")
        .arg("/i")
        .arg(msi)
        .arg("/passive")
        .arg("/norestart")
        .raw_arg(format!("INSTALLFOLDER=\"{dir}\""))
        .status()
        // 3010: installed, a reboot would finish it.
        .map(|s| matches!(s.code(), Some(0) | Some(3010)))
        .unwrap_or(false)
}

#[cfg(not(windows))]
fn run_msi(_msi: &Path, _dir: &Path) -> bool {
    false
}

// ---------------------------------------------------------------------------------------
// Tidying up after an update
// ---------------------------------------------------------------------------------------

/// Remove what an earlier update left behind: old files next to the game, the helper copy.
pub fn clean_up() {
    let Some(exe) = current_exe() else {
        return;
    };
    if let Some(dir) = exe.parent() {
        for name in [OLD, STAGING] {
            let p = dir.join(name);
            if p.exists() {
                let _ = std::fs::remove_dir_all(p);
            }
        }
    }
    if let Some(bundle) = exe
        .ancestors()
        .find(|p| p.extension().is_some_and(|e| e == "app"))
        && let (Some(parent), Some(name)) = (bundle.parent(), bundle.file_name())
    {
        let name = name.to_string_lossy();
        for suffix in ["old", "new"] {
            let p = parent.join(format!(".{name}.{suffix}"));
            if p.exists() {
                let _ = std::fs::remove_dir_all(p);
            }
        }
    }
    if let Ok(entries) = std::fs::read_dir(std::env::temp_dir()) {
        for e in entries.flatten() {
            if e.file_name().to_string_lossy().starts_with(HELPER_PREFIX) {
                let _ = std::fs::remove_file(e.path());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("sk-install-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn swap_in_replaces_and_keeps_extras() {
        let root = tmp("swap");
        let dir = root.join("game");
        let new = root.join("new");
        std::fs::create_dir_all(dir.join("assets/data")).unwrap();
        std::fs::create_dir_all(new.join("assets/data")).unwrap();
        std::fs::write(dir.join("sea-keeper"), "old").unwrap();
        std::fs::write(dir.join("assets/data/x.ron"), "old").unwrap();
        std::fs::write(dir.join("mine.txt"), "player's file").unwrap();
        std::fs::write(new.join("sea-keeper"), "new").unwrap();
        std::fs::write(new.join("assets/data/x.ron"), "new").unwrap();
        std::fs::write(new.join("CHANGELOG.md"), "new").unwrap();
        swap_in(&new, &dir).unwrap();
        let read = |p: &str| std::fs::read_to_string(dir.join(p)).unwrap();
        assert_eq!(read("sea-keeper"), "new");
        assert_eq!(read("assets/data/x.ron"), "new");
        assert_eq!(read("CHANGELOG.md"), "new");
        assert_eq!(read("mine.txt"), "player's file");
        assert_eq!(read(".sea-keeper-old/sea-keeper"), "old");
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn archive_install_end_to_end() {
        if which("tar").is_none() {
            return;
        }
        let root = tmp("archive");
        // The install: an old game and its assets.
        let dir = root.join("Sea Keeper");
        std::fs::create_dir_all(dir.join("assets/data")).unwrap();
        std::fs::write(dir.join("sea-keeper"), "old").unwrap();
        std::fs::write(dir.join("assets/data/species.mvp.ron"), "old").unwrap();
        // The new release archive, laid out like the release workflow's.
        let pkg = root.join("pkg/sea-keeper-9.9.9-x86_64-unknown-linux-gnu");
        std::fs::create_dir_all(pkg.join("assets/data")).unwrap();
        std::fs::write(pkg.join("sea-keeper"), "new").unwrap();
        std::fs::write(pkg.join("assets/data/species.mvp.ron"), "new").unwrap();
        let archive = root.join("new.tar.gz");
        run(Command::new("tar")
            .arg("-czf")
            .arg(&archive)
            .arg("-C")
            .arg(root.join("pkg"))
            .arg("sea-keeper-9.9.9-x86_64-unknown-linux-gnu"))
        .unwrap();
        let exe = dir.join("sea-keeper");
        match install_archive(&archive, &exe).unwrap() {
            Outcome::Restart(p, _) => assert_eq!(p, exe),
            other => panic!("{other:?}"),
        }
        assert_eq!(std::fs::read_to_string(&exe).unwrap(), "new");
        assert!(!dir.join(STAGING).exists());
        // A broken archive changes nothing.
        let bad = root.join("bad.tar.gz");
        std::fs::create_dir_all(root.join("bad/x")).unwrap();
        run(Command::new("tar")
            .arg("-czf")
            .arg(&bad)
            .arg("-C")
            .arg(root.join("bad"))
            .arg("x"))
        .unwrap();
        assert!(install_archive(&bad, &exe).is_err());
        assert_eq!(std::fs::read_to_string(&exe).unwrap(), "new");
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn package_commands() {
        let f = Path::new("/home/a b/.cache/sea-keeper/updates/sea-keeper_0.4.0-1_amd64.deb");
        let cmd = package_command(InstallKind::Deb, f);
        assert_eq!(cmd.last().unwrap(), f.as_os_str());
        assert_eq!(
            shell_quote("/home/a b/x.deb"),
            "'/home/a b/x.deb'".to_string()
        );
        assert_eq!(shell_quote("/tmp/x.rpm"), "/tmp/x.rpm");
    }
}
