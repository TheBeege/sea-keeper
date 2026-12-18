//! Steam, for builds with the `steam` Cargo feature (see docs/steam.md).
//!
//! - [`boot`] runs before the app starts. A release build with an app id compiled in that was
//!   started outside Steam asks Steam to start it again and quits. Then it connects to the
//!   Steam client. If Steam isn't running, or this is a build without the feature, the game
//!   carries on without Steam.
//! - [`SteamPlugin`] runs Steam's callbacks every frame and mirrors achievements to Steam with
//!   the same ids as `assets/data/achievements.ron`. The local file stays the source of truth:
//!   on start-up every earned achievement is pushed again, so Steam catches up.
//! - The Steam overlay (Shift+Tab) pauses the game while it is open, if the game was running.
//! - [`language`] is the game language chosen in Steam, when the game speaks it.
//!
//! The app id comes from `SEA_KEEPER_STEAM_APP_ID` at build time; the same variable at run time
//! overrides it. Without one, Steam reads `steam_appid.txt` from the working directory (for
//! testing) or the id Steam passed when it launched the game.

use bevy::prelude::*;

/// The Steam app id, if this build knows it: `SEA_KEEPER_STEAM_APP_ID` at run time, else at
/// build time.
#[cfg_attr(not(feature = "steam"), allow(dead_code))]
pub fn app_id() -> Option<u32> {
    crate::appenv::var("STEAM_APP_ID")
        .ok()
        .or_else(|| option_env!("SEA_KEEPER_STEAM_APP_ID").map(str::to_string))
        .and_then(|s| s.trim().parse().ok())
        .filter(|&id| id != 0)
}

/// Steam's name for a game language, as our language code. Only the languages the game has.
/// <https://partner.steamgames.com/doc/store/localization/languages>
#[cfg_attr(not(feature = "steam"), allow(dead_code))]
pub fn lang_code(steam: &str) -> Option<&'static str> {
    Some(match steam {
        "english" => "en",
        "koreana" => "ko",
        "schinese" => "zh-CN",
        "spanish" | "latam" => "es",
        "arabic" => "ar",
        "brazilian" => "pt-BR",
        "greek" => "el",
        "french" => "fr",
        "russian" => "ru",
        "indonesian" => "id",
        // Steam has no Hindi, Bengali, or Urdu; the game falls back to the system language.
        _ => return None,
    })
}

#[cfg(feature = "steam")]
mod imp {
    use super::*;
    use crate::achievements::{AchievementMirror, Achievements};
    use std::sync::OnceLock;
    use steamworks::{AppId, Client, GameOverlayActivated};

    static CLIENT: OnceLock<Client> = OnceLock::new();
    /// What [`boot`] found, logged once Bevy's logging is up (it isn't yet during boot).
    static STATUS: OnceLock<String> = OnceLock::new();

    pub fn boot() {
        let id = app_id();
        // Only release builds relaunch: a debug build run from a terminal should just run.
        if let Some(id) = id
            && !cfg!(debug_assertions)
            && steamworks::restart_app_if_necessary(AppId(id))
        {
            eprintln!("started outside Steam: asking Steam to start Sea Keeper (app {id})");
            std::process::exit(0);
        }
        let client = match id {
            Some(id) => Client::init_app(id),
            None => Client::init(),
        };
        match client {
            Ok(client) => {
                let _ = STATUS.set(format!(
                    "Steam connected (app {}, language {})",
                    client.utils().app_id().0,
                    client.apps().current_game_language()
                ));
                let _ = CLIENT.set(client);
            }
            // Not fatal: the game runs without achievements syncing, and the local record
            // catches Steam up next time.
            Err(e) => {
                let _ = STATUS.set(format!("Steam is not available, playing without it: {e}"));
            }
        }
    }

    pub fn client() -> Option<&'static Client> {
        CLIENT.get()
    }

    /// Unlocks go straight to Steam; `store` uploads them (and shows Steam's pop-up).
    struct SteamAchievements(Client);

    impl AchievementMirror for SteamAchievements {
        fn unlock(&mut self, id: &str) {
            let stats = self.0.user_stats();
            let ach = stats.achievement(id);
            if ach.get() == Ok(true) {
                return;
            }
            if ach.set().is_err() {
                warn!("Steam doesn't know the achievement {id:?}; add it in Steamworks");
            }
        }

        fn store(&mut self) {
            if self.0.user_stats().store_stats().is_err() {
                warn!("could not store Steam stats");
            }
        }
    }

    /// The overlay opened or closed, from Steam's callback thread to the app.
    #[derive(Resource, Default)]
    struct OverlayFlag(std::sync::Arc<std::sync::Mutex<Option<bool>>>);

    #[derive(Resource)]
    #[allow(dead_code)]
    struct OverlayCallback(steamworks::CallbackHandle);

    /// Whether the overlay paused the game, so closing it only resumes what it paused.
    #[derive(Resource, Default)]
    struct OverlayPaused(bool);

    pub fn build(app: &mut App) {
        app.add_systems(Startup, || {
            if let Some(status) = STATUS.get() {
                info!("{status}");
            }
        });
        let Some(client) = client() else { return };
        let flag = OverlayFlag::default();
        let shared = flag.0.clone();
        let handle = client.register_callback(move |ev: GameOverlayActivated| {
            if let Ok(mut f) = shared.lock() {
                *f = Some(ev.active);
            }
        });
        app.insert_resource(flag)
            .insert_resource(OverlayCallback(handle))
            .init_resource::<OverlayPaused>()
            .add_systems(Startup, mirror_achievements)
            .add_systems(PreUpdate, run_callbacks)
            .add_systems(
                Update,
                overlay_pause.run_if(in_state(crate::AppState::Playing)),
            );
    }

    fn mirror_achievements(mut ach: ResMut<Achievements>) {
        if let Some(client) = client() {
            ach.add_mirror(Box::new(SteamAchievements(client.clone())));
        }
    }

    fn run_callbacks() {
        if let Some(client) = client() {
            client.run_callbacks();
        }
    }

    fn overlay_pause(
        flag: Res<OverlayFlag>,
        mut paused_by_us: ResMut<OverlayPaused>,
        mut speed: ResMut<crate::sim_plugin::Speed>,
    ) {
        let Some(active) = flag.0.lock().ok().and_then(|mut f| f.take()) else {
            return;
        };
        if active && speed.multiplier > 0.0 {
            speed.toggle_pause();
            paused_by_us.0 = true;
        } else if !active && paused_by_us.0 {
            if speed.multiplier == 0.0 {
                speed.toggle_pause();
            }
            paused_by_us.0 = false;
        }
    }

    pub fn language() -> Option<&'static str> {
        client().and_then(|c| lang_code(&c.apps().current_game_language()))
    }
}

/// Connect to Steam before the app starts. Does nothing without the `steam` feature.
pub fn boot() {
    #[cfg(feature = "steam")]
    imp::boot();
}

/// The game language picked in Steam's properties for the game, if the game has it.
pub fn language() -> Option<&'static str> {
    #[cfg(feature = "steam")]
    return imp::language();
    #[cfg(not(feature = "steam"))]
    None
}

/// Steam's callbacks, achievements and overlay pause. Adds nothing when Steam isn't connected.
pub struct SteamPlugin;

impl Plugin for SteamPlugin {
    fn build(&self, _app: &mut App) {
        #[cfg(feature = "steam")]
        imp::build(_app);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn steam_languages_map_to_game_languages() {
        for steam in [
            "english",
            "koreana",
            "schinese",
            "spanish",
            "latam",
            "arabic",
            "brazilian",
            "greek",
        ] {
            let code = lang_code(steam).unwrap();
            assert!(
                crate::i18n::Lang::from_code(code).is_some(),
                "{steam} -> {code}"
            );
        }
        assert_eq!(lang_code("klingon"), None);
    }
}
