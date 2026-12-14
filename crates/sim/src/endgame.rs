//! Endgames and whale falls.
//!
//! Each route (deep, open water, coastal) ends in its own endgame, won by having a set of apex
//! animals settled at the same time, plus an orca capstone that needs every route running.
//! Winning one never ends the game.
//!
//! Whale falls: when settled whales die naturally, some carcasses sink to the seafloor and feed
//! it in real stages (scavengers, then bone and sediment colonizers, then sulfide-fed mats and
//! mussels, then a bare bone reef). A feeding carcass acts as a small, temporary vent.

use crate::defs::{Route, SpeciesDef};
use crate::engine::{Sim, SimEvent, SpeciesState};
use crate::world::{SEAFLOOR, World};
use serde::{Deserialize, Serialize};

/// One endgame from `endgames.ron`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EndgameDef {
    pub id: String,
    pub title: String,
    pub text: String,
    /// What Zeus says when Olympus concedes.
    pub done_line: String,
    /// The route it crowns, or none for the capstone.
    #[serde(default)]
    pub route: Option<Route>,
    /// Every group must have at least one species settled (a group lists alternatives).
    pub needs: Vec<Vec<String>>,
    /// Also needs, in every route, a settled species of at least this tier that is not named in
    /// `needs` (the orca capstone uses it).
    #[serde(default)]
    pub every_route_tier: Option<u8>,
    pub reward: f64,
}

/// Whale fall tuning.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WhaleFallConfig {
    /// Species whose natural deaths can sink as whale falls. Ids not in the game are ignored.
    pub carcass_species: Vec<String>,
    /// Biomass of a carcass species that must die naturally, map-wide, per carcass that sinks.
    pub biomass_per_carcass: f64,
    /// At most this many carcasses on the seafloor at once; the oldest bare reef goes first.
    pub max_carcasses: usize,
    /// Stage lengths in seasons for a carcass of size 1: scavengers, enrichment, sulfide.
    pub stage_seasons: (u32, u32, u32),
    /// Seasons a bare bone reef stays visible before it is buried.
    pub reef_seasons: u32,
    /// Detritus a carcass adds to its seafloor cell per tick while scavengers feed.
    pub detritus: f64,
    /// Sulfide a carcass adds per tick at the height of its sulfide stage.
    pub sulfide: f64,
    /// Share of detritus and sulfide its neighbors get.
    pub neighbor_share: f64,
    /// Size of the carcass a whale fall game starts with (stretches every stage).
    pub start_size: f64,
}

impl Default for WhaleFallConfig {
    fn default() -> Self {
        WhaleFallConfig {
            carcass_species: Vec::new(),
            biomass_per_carcass: 1.0,
            max_carcasses: 0,
            stage_seasons: (1, 1, 1),
            reef_seasons: 0,
            detritus: 0.0,
            sulfide: 0.0,
            neighbor_share: 0.0,
            start_size: 1.0,
        }
    }
}

/// File layout of `endgames.ron`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct EndgamesFile {
    pub endgames: Vec<EndgameDef>,
    pub whale_fall: WhaleFallConfig,
    /// Starting Glory each laurel (an endgame won in any earlier game) adds to a new game.
    pub laurel_glory: f64,
}

/// The stages of a whale fall, in order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FallStage {
    /// Hagfish, sleeper sharks, crabs and amphipods strip the soft tissue.
    Scavengers,
    /// Bone-eating worms and snails work the bones and the enriched mud around them.
    Enrichment,
    /// Bacteria break down bone fat and release sulfide: a tiny vent.
    Sulfide,
    /// Bare bones, a reef for filter feeders. No longer feeds the seafloor.
    Reef,
}

/// A whale carcass on the seafloor.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Carcass {
    pub col: usize,
    /// Ticks since it landed.
    pub age: u32,
    /// Stretches every stage: 1 for a natural fall, bigger for the whale fall start.
    pub size: f64,
}

impl Carcass {
    fn stage_ticks(&self, cfg: &WhaleFallConfig, tps: u32) -> [u32; 3] {
        let (a, b, c) = cfg.stage_seasons;
        [a, b, c].map(|s| (s as f64 * self.size * tps as f64).round() as u32)
    }

    /// Current stage and how far through it (0 to 1).
    pub fn stage(&self, cfg: &WhaleFallConfig, tps: u32) -> (FallStage, f64) {
        let [a, b, c] = self.stage_ticks(cfg, tps);
        let age = self.age;
        if age < a {
            (FallStage::Scavengers, age as f64 / a.max(1) as f64)
        } else if age < a + b {
            (FallStage::Enrichment, (age - a) as f64 / b.max(1) as f64)
        } else if age < a + b + c {
            (FallStage::Sulfide, (age - a - b) as f64 / c.max(1) as f64)
        } else {
            let r = (cfg.reef_seasons * tps).max(1);
            (
                FallStage::Reef,
                ((age - a - b - c) as f64 / r as f64).min(1.0),
            )
        }
    }

    /// (detritus, sulfide) it adds to its own seafloor cell per tick.
    fn output(&self, cfg: &WhaleFallConfig, tps: u32) -> (f64, f64) {
        match self.stage(cfg, tps) {
            // Rotting flesh already turns the mud around it sulfidic.
            (FallStage::Scavengers, _) => (cfg.detritus, cfg.sulfide * 0.3),
            (FallStage::Enrichment, f) => (cfg.detritus * 0.5, cfg.sulfide * (0.4 + 0.6 * f)),
            (FallStage::Sulfide, f) => (0.0, cfg.sulfide * (1.0 - 0.8 * f)),
            (FallStage::Reef, _) => (0.0, 0.0),
        }
    }

    pub fn feeding(&self, cfg: &WhaleFallConfig, tps: u32) -> bool {
        self.stage(cfg, tps).0 != FallStage::Reef
    }

    fn buried(&self, cfg: &WhaleFallConfig, tps: u32) -> bool {
        let [a, b, c] = self.stage_ticks(cfg, tps);
        self.age >= a + b + c + cfg.reef_seasons * tps
    }
}

impl Sim {
    pub fn whale_fall_config(&self) -> &WhaleFallConfig {
        &self.data.endgames.whale_fall
    }

    /// Is this species one whose carcasses make whale falls (a whale)?
    pub fn is_whale(&self, s: usize) -> bool {
        let id = &self.data.species[s].id;
        self.data
            .endgames
            .whale_fall
            .carcass_species
            .iter()
            .any(|w| w == id)
    }

    /// Is any whale settled right now? The first one unlocks the whale fall start for good.
    pub fn whale_settled(&self) -> bool {
        (0..self.data.species.len())
            .any(|s| self.is_whale(s) && self.rules[s].state == SpeciesState::Established)
    }

    /// Drop a carcass on a column's seafloor.
    pub(crate) fn sink_carcass(&mut self, col: usize, size: f64) {
        let cfg = self.data.endgames.whale_fall.clone();
        let tps = self.data.world.ticks_per_season;
        if cfg.max_carcasses == 0 {
            return;
        }
        while self.world.carcasses.len() >= cfg.max_carcasses {
            // Bury the oldest bare reef, or failing that the oldest carcass.
            let i = self
                .world
                .carcasses
                .iter()
                .position(|c| !c.feeding(&cfg, tps))
                .unwrap_or(0);
            self.world.carcasses.remove(i);
        }
        self.world.carcasses.push(Carcass { col, age: 0, size });
        self.world.recompute_fall_distance(&cfg, tps);
        self.events.push(SimEvent::WhaleFall { col });
    }

    /// Drop a carcass (tests and tools only).
    #[doc(hidden)]
    pub fn sink_carcass_for_test(&mut self, col: usize, size: f64) {
        self.sink_carcass(col, size);
    }

    /// Carcasses age and feed the seafloor. Part of the environment step, after vents.
    pub(crate) fn carcass_step(&mut self) {
        if self.world.carcasses.is_empty() {
            return;
        }
        let cfg = &self.data.endgames.whale_fall;
        let tps = self.data.world.ticks_per_season;
        let mut changed = false;
        for i in 0..self.world.carcasses.len() {
            let c = &mut self.world.carcasses[i];
            let was = c.feeding(cfg, tps);
            c.age += 1;
            if was != c.feeding(cfg, tps) {
                changed = true;
            }
            let (det, sul) = c.output(cfg, tps);
            let col = c.col;
            if det == 0.0 && sul == 0.0 {
                continue;
            }
            for (cc, d) in self.world.within(col, 1) {
                let share = if d == 0 { 1.0 } else { cfg.neighbor_share };
                let env = &mut self.world.cells[World::cell_index(cc, SEAFLOOR)];
                env.detritus += det * share;
                env.sulfide += sul * share;
                self.stats.sulfide_produced += sul * share;
                self.stats.col_sulfide[cc] += sul * share;
                self.stats.col_detritus[cc] += det * share;
            }
        }
        let before = self.world.carcasses.len();
        self.world.carcasses.retain(|c| !c.buried(cfg, tps));
        if changed || before != self.world.carcasses.len() {
            let cfg = cfg.clone();
            self.world.recompute_fall_distance(&cfg, tps);
        }
    }

    /// At season end: natural deaths of settled whales sink as carcasses.
    pub(crate) fn whale_deaths(&mut self) {
        let cfg = self.data.endgames.whale_fall.clone();
        if cfg.carcass_species.is_empty() || cfg.biomass_per_carcass <= 0.0 {
            return;
        }
        if self.fall_debt.len() != self.data.species.len() {
            self.fall_debt.resize(self.data.species.len(), 0.0);
        }
        let n = self.world.n_species;
        for s in 0..self.data.species.len() {
            if !self.is_whale(s) || self.rules[s].state != SpeciesState::Established {
                continue;
            }
            self.fall_debt[s] += self.stats.natural_mortality[s];
            while self.fall_debt[s] >= cfg.biomass_per_carcass {
                self.fall_debt[s] -= cfg.biomass_per_carcass;
                // The carcass sinks where the most of this whale lives.
                let col = (0..self.world.columns.len())
                    .max_by(|&a, &b| {
                        let pa: f64 = (0..crate::world::SLOTS)
                            .map(|k| self.world.pop[World::cell_index(a, k) * n + s])
                            .sum();
                        let pb: f64 = (0..crate::world::SLOTS)
                            .map(|k| self.world.pop[World::cell_index(b, k) * n + s])
                            .sum();
                        pa.total_cmp(&pb).then(b.cmp(&a))
                    })
                    .unwrap_or(0);
                self.sink_carcass(col, 1.0);
            }
        }
    }

    fn endgame_met(&self, e: &crate::endgame::EndgameDef) -> bool {
        let est = |id: &str| {
            self.species_index(id)
                .is_some_and(|s| self.rules[s].state == SpeciesState::Established)
        };
        if !e.needs.iter().all(|g| g.iter().any(|id| est(id))) {
            return false;
        }
        if let Some(t) = e.every_route_tier {
            let named = |d: &SpeciesDef| e.needs.iter().flatten().any(|id| *id == d.id);
            return Route::CLASSIC.iter().all(|r| {
                self.data.species.iter().enumerate().any(|(s, d)| {
                    d.tier >= t
                        && d.branch.route() == *r
                        && !named(d)
                        && self.rules[s].state == SpeciesState::Established
                })
            });
        }
        true
    }

    /// How far along an endgame is, as (have, need), for a progress bar.
    pub fn endgame_progress(&self, i: usize) -> (usize, usize) {
        let Some(e) = self.data.endgames.endgames.get(i) else {
            return (0, 1);
        };
        if self.endgames_won.get(i).copied().unwrap_or(false) {
            let n = e.needs.len() + usize::from(e.every_route_tier.is_some()) * 3;
            return (n, n);
        }
        let est = |id: &str| {
            self.species_index(id)
                .is_some_and(|s| self.rules[s].state == SpeciesState::Established)
        };
        let mut have = e
            .needs
            .iter()
            .filter(|g| g.iter().any(|id| est(id)))
            .count();
        let mut need = e.needs.len();
        if let Some(t) = e.every_route_tier {
            need += 3;
            have += Route::CLASSIC
                .iter()
                .filter(|r| {
                    self.data.species.iter().enumerate().any(|(s, d)| {
                        d.tier >= t
                            && d.branch.route() == **r
                            && !e.needs.iter().flatten().any(|id| *id == d.id)
                            && self.rules[s].state == SpeciesState::Established
                    })
                })
                .count();
        }
        (have, need)
    }

    pub fn endgame_won(&self, i: usize) -> bool {
        self.endgames_won.get(i).copied().unwrap_or(false)
    }

    /// Win any endgame whose apex animals are all settled. Called with the goals.
    pub(crate) fn check_endgames(&mut self) {
        let n = self.data.endgames.endgames.len();
        if self.endgames_won.len() != n {
            self.endgames_won.resize(n, false);
        }
        for i in 0..n {
            if self.endgames_won[i] {
                continue;
            }
            if self.endgame_met(&self.data.endgames.endgames[i]) {
                self.endgames_won[i] = true;
                self.glory += self.data.endgames.endgames[i].reward;
                self.events.push(SimEvent::EndgameWon { endgame: i });
            }
        }
    }

    /// Add the starting Glory for laurels won in earlier games. Call once, right after `new`.
    pub fn grant_laurels(&mut self, laurels: usize) {
        self.glory += laurels as f64 * self.data.endgames.laurel_glory;
    }
}

impl World {
    /// Distance from each column to the nearest carcass still feeding the seafloor.
    pub fn recompute_fall_distance(&mut self, cfg: &WhaleFallConfig, tps: u32) {
        let mut dist = vec![u32::MAX; self.columns.len()];
        let cols: Vec<usize> = self
            .carcasses
            .iter()
            .filter(|c| c.feeding(cfg, tps))
            .map(|c| c.col)
            .collect();
        for col in cols {
            for (c, d) in self.within(col, 4) {
                dist[c] = dist[c].min(d);
            }
        }
        self.fall_distance = dist;
    }
}
