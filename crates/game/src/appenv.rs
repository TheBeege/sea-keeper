//! The game's name on disk, and its `SEA_KEEPER_*` environment switches.
//!
//! Until 0.3.0 the game was installed as `poseidon`: its switches were `POSEIDON_*` and its
//! settings and saves lived in a `poseidon` folder. The old switch names still work, and the
//! old folder moves to the new name the first time the game looks for it.

use std::env::VarError;
use std::ffi::OsString;
use std::path::{Path, PathBuf};

/// Folder name under the user's config and data folders.
pub const APP_DIR: &str = "sea-keeper";
/// What that folder was called before 0.3.0.
const LEGACY_APP_DIR: &str = "poseidon";

/// `SEA_KEEPER_<name>`, else the old `POSEIDON_<name>`.
pub fn var_os(name: &str) -> Option<OsString> {
    std::env::var_os(format!("SEA_KEEPER_{name}"))
        .or_else(|| std::env::var_os(format!("POSEIDON_{name}")))
}

/// `SEA_KEEPER_<name>`, else the old `POSEIDON_<name>`, as a string.
pub fn var(name: &str) -> Result<String, VarError> {
    match std::env::var(format!("SEA_KEEPER_{name}")) {
        Err(VarError::NotPresent) => std::env::var(format!("POSEIDON_{name}")),
        other => other,
    }
}

/// `<base>/sea-keeper`. If only the old `<base>/poseidon` exists, it is moved there first so
/// settings and saves carry over. If it can't be moved or copied, the old folder is used as is.
pub fn app_dir(base: &Path) -> PathBuf {
    migrate(&base.join(LEGACY_APP_DIR), &base.join(APP_DIR))
}

fn migrate(old: &Path, new: &Path) -> PathBuf {
    if new.exists() || !old.is_dir() {
        return new.to_path_buf();
    }
    if std::fs::rename(old, new).is_ok() {
        return new.to_path_buf();
    }
    // A rename can fail across file systems or with a file held open; copy instead and
    // leave the old folder where it was.
    match copy_dir(old, new) {
        Ok(()) => new.to_path_buf(),
        Err(e) => {
            eprintln!(
                "Could not move {} to {}: {e}. Using the old folder.",
                old.display(),
                new.display()
            );
            let _ = std::fs::remove_dir_all(new);
            old.to_path_buf()
        }
    }
}

fn copy_dir(from: &Path, to: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(to)?;
    for entry in std::fs::read_dir(from)? {
        let entry = entry?;
        let dest = to.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            copy_dir(&entry.path(), &dest)?;
        } else {
            std::fs::copy(entry.path(), dest)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "sea-keeper-appenv-{tag}-{}-{}",
            std::process::id(),
            fastrand::u64(..)
        ));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn old_folder_moves_to_new_name() {
        let base = scratch("move");
        let old = base.join(LEGACY_APP_DIR);
        std::fs::create_dir_all(old.join("saves")).unwrap();
        std::fs::write(old.join("saves/autosave.bin"), b"save").unwrap();
        std::fs::write(old.join("settings.ron"), b"()").unwrap();

        let dir = app_dir(&base);
        assert_eq!(dir, base.join(APP_DIR));
        assert_eq!(
            std::fs::read(dir.join("saves/autosave.bin")).unwrap(),
            b"save"
        );
        assert_eq!(std::fs::read(dir.join("settings.ron")).unwrap(), b"()");
        assert!(!old.exists());
        // Second call (config and data share a folder on Windows and macOS) is a no-op.
        assert_eq!(app_dir(&base), base.join(APP_DIR));
        std::fs::remove_dir_all(&base).unwrap();
    }

    #[test]
    fn new_folder_wins_over_old() {
        let base = scratch("keep");
        std::fs::create_dir_all(base.join(LEGACY_APP_DIR)).unwrap();
        std::fs::create_dir_all(base.join(APP_DIR)).unwrap();
        assert_eq!(app_dir(&base), base.join(APP_DIR));
        assert!(base.join(LEGACY_APP_DIR).exists());
        std::fs::remove_dir_all(&base).unwrap();
    }

    #[test]
    fn copy_fallback_keeps_everything() {
        let base = scratch("copy");
        let old = base.join("a");
        std::fs::create_dir_all(old.join("x/y")).unwrap();
        std::fs::write(old.join("x/y/z"), b"1").unwrap();
        copy_dir(&old, &base.join("b")).unwrap();
        assert_eq!(std::fs::read(base.join("b/x/y/z")).unwrap(), b"1");
        std::fs::remove_dir_all(&base).unwrap();
    }
}
