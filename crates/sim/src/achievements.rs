//! Achievements: profile-wide milestones that carry over between worlds.
//!
//! The definitions live in `assets/data/achievements.ron`, each with a stable string id that a
//! store front (Steam) can mirror one to one. What the player has earned is an
//! [`AchievementRecord`]; the game saves it on its own, apart from world saves, and feeds it the
//! sim's events with [`AchievementRecord::observe`]. Nothing here touches files or the clock, so
//! it stays deterministic and testable.

use crate::engine::{Power, Sim, SimEvent, SpeciesState, Start};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// What an achievement asks for.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum AchievementKind {
    /// Any species settled.
    Settled,
    /// Any of Olympus's challenges done.
    GoalDone,
    /// Every challenge for the game's start done in one game.
    AllGoals,
    /// Any power used.
    PowerUsed,
    /// Every power unlocked in one game.
    AllPowersUnlocked,
    /// A species of this tier settled.
    Tier(u8),
    /// A species of this tier or higher settled in a game begun on this start.
    StartTier(Start, u8),
    /// This species settled in a game begun on this start.
    StartSpecies(Start, String),
    /// This species settled.
    Species(String),
    /// This many different species settled across all games. 0 means every species.
    SpeciesEver(usize),
    /// This many species settled at once.
    SettledAtOnce(usize),
    /// This year reached in one world.
    Year(u32),
    /// This endgame won.
    Endgame(String),
    /// Every endgame won, across all games.
    AllEndgames,
    /// A whale carcass reached the seafloor.
    WhaleFall,
    /// Earth-shake woke a cold seep.
    SeepWoken,
    /// This many vents open at once.
    ActiveVents(usize),
    /// A species that had died out settled again.
    Comeback,
    /// Proteus told a prophecy.
    Prophecy,
    /// This many different pranks pulled across all games. 0 means every prank.
    PranksEver(usize),
    /// Every god with a prank on it pranked at least once, across all games.
    PrankEveryGod,
    /// A god's meddle landed.
    Meddled,
    /// An offering calmed a god.
    Offering,
}

/// One achievement from `achievements.ron`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AchievementDef {
    /// Stable id. Never rename one that has shipped: saved records and store fronts key on it.
    pub id: String,
    /// English title and text; translations are `ach-<id>-title` and `ach-<id>-text`.
    pub title: String,
    pub text: String,
    pub kind: AchievementKind,
    /// Shown as "???" until earned.
    #[serde(default)]
    pub hidden: bool,
}

/// File layout of `achievements.ron`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct AchievementsFile {
    pub achievements: Vec<AchievementDef>,
}

/// What the player has earned, across every world. Saved by the game as its own file.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct AchievementRecord {
    /// Earned achievement ids, with when (seconds since the Unix epoch).
    #[serde(default)]
    pub unlocked: BTreeMap<String, u64>,
    /// Ids of every species ever settled, in any game.
    #[serde(default)]
    pub species_settled: BTreeSet<String>,
    /// Ids of every endgame ever won.
    #[serde(default)]
    pub endgames_won: BTreeSet<String>,
    /// Ids of every prank ever pulled.
    #[serde(default)]
    pub pranks: BTreeSet<String>,
}

impl AchievementRecord {
    pub fn is_unlocked(&self, id: &str) -> bool {
        self.unlocked.contains_key(id)
    }

    /// Take in one event (or none, to just look at the game's state) and return the indices
    /// of achievements newly earned, which are recorded with time `now`.
    pub fn observe(
        &mut self,
        defs: &[AchievementDef],
        sim: &Sim,
        ev: Option<&SimEvent>,
        now: u64,
    ) -> Vec<usize> {
        match ev {
            Some(SimEvent::Established { species }) => {
                self.species_settled
                    .insert(sim.data.species[*species].id.clone());
            }
            Some(SimEvent::Prank { prank, .. }) => {
                if let Some(p) = sim.data.gods.pranks.get(*prank) {
                    self.pranks.insert(p.id.clone());
                }
            }
            Some(SimEvent::EndgameWon { endgame }) => {
                if let Some(e) = sim.data.endgames.endgames.get(*endgame) {
                    self.endgames_won.insert(e.id.clone());
                }
            }
            _ => {}
        }
        // Settled species may come from a save made before achievements existed.
        for (s, r) in sim.rules.iter().enumerate() {
            if r.state == SpeciesState::Established
                && !self.species_settled.contains(&sim.data.species[s].id)
            {
                self.species_settled.insert(sim.data.species[s].id.clone());
            }
        }
        let mut new = Vec::new();
        for (i, def) in defs.iter().enumerate() {
            if !self.is_unlocked(&def.id) && self.met(&def.kind, sim, ev) {
                self.unlocked.insert(def.id.clone(), now);
                new.push(i);
            }
        }
        new
    }

    fn met(&self, kind: &AchievementKind, sim: &Sim, ev: Option<&SimEvent>) -> bool {
        use AchievementKind as K;
        let est = |s: usize| sim.rules[s].state == SpeciesState::Established;
        let n = sim.data.species.len();
        let tier_at_least = |t: u8| (0..n).any(|s| est(s) && sim.data.species[s].tier >= t);
        match kind {
            K::Settled => sim.established_count() > 0,
            K::GoalDone => sim.goals_done.iter().any(|d| *d),
            K::AllGoals => {
                let mut any = false;
                for g in 0..sim.data.goals.len() {
                    if sim.goal_applies(g) {
                        any = true;
                        if !sim.goals_done.get(g).copied().unwrap_or(false) {
                            return false;
                        }
                    }
                }
                any
            }
            K::PowerUsed => sim.powers_used.iter().any(|u| *u),
            K::AllPowersUnlocked => Power::ALL.iter().all(|p| sim.is_unlocked(*p)),
            K::Tier(t) => (0..n).any(|s| est(s) && sim.data.species[s].tier == *t),
            K::StartTier(start, t) => sim.start == *start && tier_at_least(*t),
            K::StartSpecies(start, id) => {
                sim.start == *start && sim.species_index(id).is_some_and(est)
            }
            K::Species(id) => sim.species_index(id).is_some_and(est),
            K::SpeciesEver(k) => {
                let need = if *k == 0 { n } else { *k };
                self.species_settled_known(sim) >= need
            }
            K::SettledAtOnce(k) => sim.established_count() >= *k,
            K::Year(y) => sim.year() >= *y,
            K::Endgame(id) => {
                self.endgames_won.contains(id)
                    || sim
                        .data
                        .endgames
                        .endgames
                        .iter()
                        .zip(&sim.endgames_won)
                        .any(|(e, won)| *won && &e.id == id)
            }
            K::AllEndgames => {
                let all = &sim.data.endgames.endgames;
                !all.is_empty() && all.iter().all(|e| self.endgames_won.contains(&e.id))
            }
            K::WhaleFall => matches!(ev, Some(SimEvent::WhaleFall { .. })),
            K::SeepWoken => matches!(ev, Some(SimEvent::SeepWoken { .. })),
            K::ActiveVents(k) => sim.world.vents.iter().filter(|v| v.active).count() >= *k,
            K::Comeback => matches!(ev, Some(SimEvent::Returned { .. })),
            K::Prophecy => matches!(ev, Some(SimEvent::Prophecy(_))),
            K::PranksEver(k) => {
                let all = &sim.data.gods.pranks;
                let need = if *k == 0 { all.len() } else { *k };
                need > 0 && self.pranks_known(&sim.data) >= need
            }
            K::PrankEveryGod => {
                let gods = &sim.data.gods;
                let victims: BTreeSet<&str> = gods.pranks.iter().map(|p| p.god.as_str()).collect();
                !victims.is_empty()
                    && victims.iter().all(|g| {
                        gods.pranks
                            .iter()
                            .any(|p| p.god == *g && self.pranks.contains(&p.id))
                    })
            }
            K::Meddled => matches!(ev, Some(SimEvent::Meddle { .. })),
            K::Offering => matches!(ev, Some(SimEvent::Offering { .. })),
        }
    }

    /// Settled species that still exist in the game data (ids from old versions don't count).
    fn species_settled_known(&self, sim: &Sim) -> usize {
        sim.data
            .species
            .iter()
            .filter(|s| self.species_settled.contains(&s.id))
            .count()
    }

    /// Pranks pulled that still exist in the game data.
    fn pranks_known(&self, data: &crate::GameData) -> usize {
        data.gods
            .pranks
            .iter()
            .filter(|p| self.pranks.contains(&p.id))
            .count()
    }

    /// Progress toward a counting achievement, as (have, need), for a progress bar.
    /// `sim` is the game in progress, if any. None for yes-or-no achievements.
    pub fn progress(
        &self,
        def: &AchievementDef,
        data: &crate::GameData,
        sim: Option<&Sim>,
    ) -> Option<(usize, usize)> {
        let done = self.is_unlocked(&def.id);
        let (have, need) = match &def.kind {
            AchievementKind::SpeciesEver(k) => {
                let need = if *k == 0 { data.species.len() } else { *k };
                let have = data
                    .species
                    .iter()
                    .filter(|s| self.species_settled.contains(&s.id))
                    .count();
                (have, need)
            }
            AchievementKind::PranksEver(k) => {
                let need = if *k == 0 { data.gods.pranks.len() } else { *k };
                (self.pranks_known(data), need)
            }
            AchievementKind::AllEndgames => (
                data.endgames
                    .endgames
                    .iter()
                    .filter(|e| self.endgames_won.contains(&e.id))
                    .count(),
                data.endgames.endgames.len(),
            ),
            AchievementKind::SettledAtOnce(k) => {
                (sim.map(|s| s.established_count()).unwrap_or(0), *k)
            }
            AchievementKind::Year(y) => (sim.map(|s| s.year() as usize).unwrap_or(0), *y as usize),
            _ => return None,
        };
        Some(if done {
            (need, need)
        } else {
            (have.min(need), need)
        })
    }
}

/// Check achievement data against the rest of the game data.
pub fn validate(data: &crate::GameData) -> Result<(), String> {
    let defs = &data.achievements;
    for (i, a) in defs.iter().enumerate() {
        if defs[..i].iter().any(|o| o.id == a.id) {
            return Err(format!("achievement '{}' appears twice", a.id));
        }
        let species = match &a.kind {
            AchievementKind::Species(id) | AchievementKind::StartSpecies(_, id) => Some(id),
            _ => None,
        };
        if let Some(id) = species
            && !data.species.iter().any(|s| &s.id == id)
        {
            return Err(format!(
                "achievement '{}' names unknown species '{id}'",
                a.id
            ));
        }
        if let AchievementKind::Endgame(id) = &a.kind
            && !data.endgames.endgames.iter().any(|e| &e.id == id)
        {
            return Err(format!(
                "achievement '{}' names unknown endgame '{id}'",
                a.id
            ));
        }
    }
    Ok(())
}
