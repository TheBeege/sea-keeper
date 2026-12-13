//! Phone and tablet setup, run before the app starts.
//!
//! The game reads its data (`assets/data`) and translations (`assets/locales`) with plain file
//! reads, and keeps settings and saves in the user's config and data folders. On desktop those
//! are real folders. On Android the assets sit inside the APK, where only Bevy's asset server
//! can reach them, and the working directory is read-only. So on Android the data and
//! translations are copied out of the APK into the app's private storage at each launch, and
//! the `SEA_KEEPER_*_DIR` switches point the game there. Sounds, fonts and icons still load
//! through Bevy's asset server, which reads the APK directly.

/// Prepare folders for this platform. Does nothing on desktop.
pub fn prepare() {
    #[cfg(target_os = "android")]
    android::prepare();
    #[cfg(target_os = "ios")]
    ios::prepare();
}

/// Point a `SEA_KEEPER_<name>` switch at `dir`.
#[cfg(any(target_os = "android", target_os = "ios"))]
fn set_dir(name: &str, dir: &std::path::Path) {
    // SAFETY: called from `main` before the app starts any thread.
    unsafe { std::env::set_var(format!("SEA_KEEPER_{name}"), dir) };
}

#[cfg(target_os = "android")]
mod android {
    use crate::i18n::Lang;
    use std::ffi::CString;
    use std::path::{Path, PathBuf};

    // Bevy's logger isn't running yet, so these go to stderr, which Android's log shows under
    // the RustStdoutStderr tag.
    macro_rules! info {
        ($($t:tt)*) => { eprintln!("sea_keeper::mobile: {}", format!($($t)*)) };
    }
    use info as error;

    pub fn prepare() {
        let Some(app) = bevy::android::ANDROID_APP.get() else {
            error!("No Android app handle; game data will not be found");
            return;
        };
        let base = app
            .internal_data_path()
            .unwrap_or_else(|| PathBuf::from("/data/local/tmp/sea-keeper"));
        let assets = base.join("assets");
        let manager = app.asset_manager();
        let mut copied = copy_dir(&manager, "data", &assets.join("data"));
        for lang in Lang::ALL {
            let sub = format!("locales/{}", lang.code());
            copied += copy_dir(&manager, &sub, &assets.join(&sub));
        }
        info!("Copied {copied} data files to {}", assets.display());
        super::set_dir("ASSETS_DIR", &assets);
        super::set_dir("CONFIG_DIR", &base.join("config"));
        super::set_dir("SAVE_DIR", &base.join("saves"));
    }

    /// Copy the files of one APK asset folder (not its subfolders). Returns how many.
    fn copy_dir(manager: &ndk::asset::AssetManager, from: &str, to: &Path) -> usize {
        let Ok(c_from) = CString::new(from) else {
            return 0;
        };
        let Some(dir) = manager.open_dir(&c_from) else {
            error!("APK has no {from} folder");
            return 0;
        };
        if let Err(e) = std::fs::create_dir_all(to) {
            error!("Could not create {}: {e}", to.display());
            return 0;
        }
        let mut n = 0;
        for name in dir {
            let name = name.to_string_lossy().into_owned();
            let Ok(path) = CString::new(format!("{from}/{name}")) else {
                continue;
            };
            let Some(mut asset) = manager.open(&path) else {
                continue;
            };
            match asset.buffer() {
                Ok(bytes) => match std::fs::write(to.join(&name), bytes) {
                    Ok(()) => n += 1,
                    Err(e) => error!("Could not write {from}/{name}: {e}"),
                },
                Err(e) => error!("Could not read {from}/{name} from the APK: {e}"),
            }
        }
        n
    }
}

#[cfg(target_os = "ios")]
mod ios {
    use std::path::PathBuf;

    /// The app bundle holds `assets/` next to the executable, which the desktop search already
    /// finds. Settings and saves go to the app's Application Support folder.
    pub fn prepare() {
        let Some(home) = std::env::var_os("HOME").map(PathBuf::from) else {
            return;
        };
        let support = home.join("Library/Application Support/sea-keeper");
        super::set_dir("CONFIG_DIR", &support);
        super::set_dir("SAVE_DIR", &support.join("saves"));
    }
}
