//! Achievements on this computer, saved as `achievements.ron` next to the settings. Kept apart
//! from world saves and from `profile.ron`: achievements belong to the player, not to a world.
//!
//! The rules live in `sim::achievements`. This module owns the record, saves it, and tells any
//! [`AchievementMirror`] (a store front such as Steam, later) about every unlock. On start-up
//! every earned achievement is pushed to the mirrors again, so a store front that missed some
//! (offline, or added later) catches up. The local file stays the source of truth.

use bevy::prelude::*;
use sim::achievements::{AchievementDef, AchievementRecord};
use sim::{Sim, SimEvent};
use std::path::PathBuf;

/// Something that mirrors unlocks elsewhere, such as Steam achievements.
/// Calls are fire-and-forget: a mirror that fails should log and carry on.
pub trait AchievementMirror: Send + Sync + 'static {
    /// The achievement with this stable id was earned.
    fn unlock(&mut self, id: &str);
    /// Progress toward a counting achievement (for store fronts that show stats).
    fn progress(&mut self, _id: &str, _have: u32, _need: u32) {}
    /// Flush anything queued (Steam's `StoreStats`).
    fn store(&mut self) {}
}

/// Achievements earned and where they go.
#[derive(Resource, Default)]
pub struct Achievements {
    pub defs: Vec<AchievementDef>,
    pub record: AchievementRecord,
    mirrors: Vec<Box<dyn AchievementMirror>>,
}

impl Achievements {
    pub fn path() -> PathBuf {
        crate::settings::settings_path().with_file_name("achievements.ron")
    }

    pub fn load_record() -> AchievementRecord {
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
        let text = ron::ser::to_string_pretty(&self.record, ron::ser::PrettyConfig::default())
            .unwrap_or_default();
        if let Err(e) = std::fs::write(&path, text) {
            warn!("could not save achievements to {}: {e}", path.display());
        }
    }

    /// Add a mirror and bring it up to date with everything already earned.
    #[allow(dead_code)]
    pub fn add_mirror(&mut self, mut mirror: Box<dyn AchievementMirror>) {
        for id in self.record.unlocked.keys() {
            mirror.unlock(id);
        }
        mirror.store();
        self.mirrors.push(mirror);
    }

    /// Feed in one event (or none, to look at the game's state). Saves and tells the mirrors
    /// about anything newly earned, and returns it.
    pub fn observe(&mut self, sim: &Sim, ev: Option<&SimEvent>) -> Vec<usize> {
        let before = (
            self.record.species_settled.len(),
            self.record.endgames_won.len(),
        );
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        let new = self.record.observe(&self.defs, sim, ev, now);
        let after = (
            self.record.species_settled.len(),
            self.record.endgames_won.len(),
        );
        if new.is_empty() && before == after {
            return new;
        }
        for &i in &new {
            let id = &self.defs[i].id;
            for m in &mut self.mirrors {
                m.unlock(id);
            }
        }
        if before != after {
            for def in &self.defs {
                if let Some((have, need)) = self.record.progress(def, &sim.data, Some(sim)) {
                    for m in &mut self.mirrors {
                        m.progress(&def.id, have as u32, need as u32);
                    }
                }
            }
        }
        for m in &mut self.mirrors {
            m.store();
        }
        self.save();
        new
    }
}

pub struct AchievementsPlugin;

impl Plugin for AchievementsPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(Achievements {
            record: Achievements::load_record(),
            ..default()
        })
        .add_systems(Startup, load_defs);
    }
}

fn load_defs(data: Option<Res<crate::sim_plugin::DataRes>>, mut ach: ResMut<Achievements>) {
    if let Some(data) = data {
        ach.defs = data.0.achievements.clone();
    }
}
