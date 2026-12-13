//! What carries over between games: the whale fall start (unlocked by the first settled whale)
//! and laurels (endgames won in any game). Saved next to the settings as `profile.ron`.

use bevy::prelude::*;
use serde::{Deserialize, Serialize};
use sim::{Sim, SimEvent};
use std::path::PathBuf;

#[derive(Resource, Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Profile {
    /// A whale has settled in some game: whale fall is open as a start.
    #[serde(default)]
    pub whale_fall: bool,
    /// Ids of endgames won in any game, each worth a laurel.
    #[serde(default)]
    pub laurels: Vec<String>,
    /// Ids of pranks pulled in any game: the Book of Pranks.
    #[serde(default)]
    pub pranks: Vec<String>,
}

/// An endgame just won, waiting to be celebrated on screen.
#[derive(Resource, Debug, Default)]
pub struct Celebration(pub Option<usize>);

impl Profile {
    pub fn path() -> PathBuf {
        crate::settings::settings_path().with_file_name("profile.ron")
    }

    pub fn load() -> Profile {
        std::fs::read_to_string(Self::path())
            .ok()
            .and_then(|s| ron::from_str(&s).ok())
            .unwrap_or_default()
    }

    pub fn save(&self) {
        let path = Self::path();
        if let Some(dir) = path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let text =
            ron::ser::to_string_pretty(self, ron::ser::PrettyConfig::default()).unwrap_or_default();
        if let Err(e) = std::fs::write(&path, text) {
            warn!("could not save profile to {}: {e}", path.display());
        }
    }

    /// Note what an event means for future games. Returns true if anything changed.
    pub fn note(&mut self, sim: &Sim, ev: &SimEvent) -> bool {
        match ev {
            SimEvent::Established { species } if !self.whale_fall && sim.is_whale(*species) => {
                self.whale_fall = true;
                true
            }
            SimEvent::EndgameWon { endgame } => {
                let id = &sim.data.endgames.endgames[*endgame].id;
                if self.laurels.contains(id) {
                    return false;
                }
                self.laurels.push(id.clone());
                true
            }
            SimEvent::Prank { prank, .. } => {
                let id = &sim.data.gods.pranks[*prank].id;
                if self.pranks.contains(id) {
                    return false;
                }
                self.pranks.push(id.clone());
                true
            }
            _ => false,
        }
    }
}

pub struct ProfilePlugin;

impl Plugin for ProfilePlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(Profile::load())
            .init_resource::<Celebration>();
    }
}
