//! Olympus drops by: gods visit a patch of the sea, and Poseidon's creatures prank them.
//!
//! A visit starts when something a god cares about happens (a storm for Zeus, a whale fall for
//! Hades, summer for Helios...). While the god hovers over a patch, any settled species with a
//! gag for that god that lives nearby starts scheming. Nothing happens until the player gives
//! the okay ([`Sim::approve_prank`]); then the prank plays, pays a little Glory and the god
//! storms off. Ignored, the creature gives up when the visit ends.

use crate::Sim;
use crate::defs::{Role, Season};
use crate::engine::{MoonPhase, Power, SimEvent, SpeciesState};
use crate::world::SLOTS;
use rand::Rng;
use serde::{Deserialize, Serialize};

/// What brings a god down to the sea.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Trigger {
    /// Zeus's storms break out (placed at the storm).
    Storm,
    /// A marine heat wave this summer.
    HeatWave,
    /// The first tick of a season.
    Season(Season),
    /// The first tick of a full moon.
    FullMoon,
    /// A whale carcass reaches the seafloor (placed at the carcass).
    WhaleFall,
    /// A vent dies (placed at the vent).
    VentDied,
    /// A vent opens or a seep wakes (placed there).
    VentOpened,
    /// The player uses a power (placed where it was used).
    Power(Power),
}

/// Where a god hovers when the trigger doesn't say.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum Place {
    /// Where the triggering event happened; falls back to `Pranksters`.
    Event,
    /// The warmest surface water.
    Warmest,
    /// The biggest garden: most producer biomass.
    Garden,
    /// Where the creatures with a gag for this god are most plentiful.
    Pranksters,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GodDef {
    pub id: String,
    pub when: Vec<Trigger>,
    pub place: Place,
    /// Chance a trigger brings the god down.
    pub chance: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PrankDef {
    pub id: String,
    pub species: String,
    pub god: String,
    /// Glory the first time; repeats pay `repeat_share` of it.
    pub glory: f64,
}

/// `gods.ron`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GodsFile {
    /// How long a visit lasts.
    pub visit_ticks: u32,
    /// Quiet ticks after a visit before the next god can come.
    pub gap_ticks: u32,
    /// Zones around the god where a prankster can be.
    pub radius: i32,
    /// Biomass a prankster needs in one zone to be seen scheming.
    pub min_biomass: f64,
    pub repeat_share: f64,
    pub gods: Vec<GodDef>,
    pub pranks: Vec<PrankDef>,
}

impl Default for GodsFile {
    fn default() -> Self {
        GodsFile {
            visit_ticks: 13,
            gap_ticks: 13,
            radius: 2,
            min_biomass: 0.5,
            repeat_share: 0.5,
            gods: Vec::new(),
            pranks: Vec::new(),
        }
    }
}

/// A god hovering over the sea.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Visit {
    /// Index into `data.gods.gods`.
    pub god: usize,
    pub col: usize,
    pub ticks_left: u32,
    /// A prank that is ready, waiting for the player's okay: (prank, prankster's zone).
    pub ready: Option<(usize, usize)>,
}

/// The gods' side of the save.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Olympus {
    pub visit: Option<Visit>,
    /// Ticks until another god may come.
    pub quiet: u32,
    /// Times each prank has been played this game, by index into `data.gods.pranks`.
    pub pranks_done: Vec<u32>,
}

impl Sim {
    pub fn god_index(&self, id: &str) -> Option<usize> {
        self.data.gods.gods.iter().position(|g| g.id == id)
    }

    /// The pranks a god can fall for, by index.
    pub fn pranks_on(&self, god: usize) -> impl Iterator<Item = usize> + '_ {
        let id = &self.data.gods.gods[god].id;
        (0..self.data.gods.pranks.len()).filter(move |&p| &self.data.gods.pranks[p].god == id)
    }

    /// Check what happened since `from` in the event list (and the sky) for a reason to visit,
    /// count down the current visit and look for pranksters. Runs after every tick and every
    /// power used on the click.
    pub(crate) fn olympus_step(&mut self, from: usize, ticked: bool) {
        let n = self.data.gods.pranks.len();
        if self.olympus.pranks_done.len() != n {
            self.olympus.pranks_done.resize(n, 0);
        }
        if ticked {
            self.olympus.quiet = self.olympus.quiet.saturating_sub(1);
            if let Some(v) = &mut self.olympus.visit {
                v.ticks_left = v.ticks_left.saturating_sub(1);
                if v.ticks_left == 0 {
                    let god = v.god;
                    self.olympus.visit = None;
                    self.olympus.quiet = self.data.gods.gap_ticks;
                    self.events.push(SimEvent::GodLeft { god });
                }
            }
        }
        if self.olympus.visit.is_none() && self.olympus.quiet == 0 {
            self.maybe_visit(from, ticked);
        }
        self.find_prankster();
    }

    fn maybe_visit(&mut self, from: usize, ticked: bool) {
        let tps = self.ticks_per_season();
        let season_start = ticked && self.tick.is_multiple_of(tps);
        let full_moon_start = ticked && self.moon_phase() == MoonPhase::Full && {
            let l = self.data.world.lunar_ticks.max(1) as u64;
            (self.tick % l) * 4 / l == 2 && ((self.tick.saturating_sub(1)) % l) * 4 / l != 2
        };
        let events: Vec<SimEvent> = self.events[from.min(self.events.len())..].to_vec();
        for g in 0..self.data.gods.gods.len() {
            let def = self.data.gods.gods[g].clone();
            let mut hit: Option<Option<usize>> = None;
            for t in &def.when {
                let found = match t {
                    Trigger::Season(s) => (season_start && self.season() == *s).then_some(None),
                    Trigger::FullMoon => full_moon_start.then_some(None),
                    Trigger::HeatWave => events
                        .iter()
                        .any(|e| matches!(e, SimEvent::HeatWave))
                        .then_some(None),
                    _ => events.iter().find_map(|e| match (t, e) {
                        (Trigger::Storm, SimEvent::Storm { col }) => Some(Some(*col)),
                        (Trigger::WhaleFall, SimEvent::WhaleFall { col }) => Some(Some(*col)),
                        (Trigger::VentDied, SimEvent::VentDied { col }) => Some(Some(*col)),
                        (Trigger::VentOpened, SimEvent::VentOpened { col })
                        | (Trigger::VentOpened, SimEvent::SeepWoken { col }) => Some(Some(*col)),
                        (Trigger::Power(p), SimEvent::PowerUsed { power, col }) if p == power => {
                            Some(Some(*col))
                        }
                        _ => None,
                    }),
                };
                if found.is_some() {
                    hit = found;
                    break;
                }
            }
            let Some(at) = hit else { continue };
            if !self.rng.random_bool(def.chance.clamp(0.0, 1.0)) {
                continue;
            }
            let col = match (def.place, at) {
                (Place::Event, Some(c)) => c,
                (Place::Warmest, _) => self.warmest_col(),
                (Place::Garden, _) => self.garden_col(),
                _ => self.prankster_col(g),
            };
            self.olympus.visit = Some(Visit {
                god: g,
                col,
                ticks_left: self.data.gods.visit_ticks,
                ready: None,
            });
            self.events.push(SimEvent::GodVisits { god: g, col });
            return;
        }
    }

    fn warmest_col(&self) -> usize {
        let w = &self.world;
        let mut best = (f64::MIN, 0);
        for col in 0..w.columns.len() {
            if let Some(slot) =
                (0..SLOTS).find(|&s| w.cells[crate::World::cell_index(col, s)].exists)
            {
                let t = w.cells[crate::World::cell_index(col, slot)].temperature;
                if t > best.0 {
                    best = (t, col);
                }
            }
        }
        best.1
    }

    fn col_biomass(&self, col: usize, species: impl Fn(usize) -> bool) -> f64 {
        let w = &self.world;
        (0..SLOTS)
            .map(|slot| {
                let cell = crate::World::cell_index(col, slot);
                (0..w.n_species)
                    .filter(|&s| species(s))
                    .map(|s| w.pop(cell, s))
                    .sum::<f64>()
            })
            .sum()
    }

    fn best_col(&self, species: impl Fn(usize) -> bool + Copy) -> Option<usize> {
        let mut best = (0.0, None);
        for col in 0..self.world.columns.len() {
            let b = self.col_biomass(col, species);
            if b > best.0 {
                best = (b, Some(col));
            }
        }
        best.1
    }

    fn garden_col(&self) -> usize {
        let producers = |s: usize| self.data.species[s].role == Role::Producer;
        self.best_col(producers)
            .unwrap_or_else(|| self.warmest_col())
    }

    /// Where this god's pranksters are most plentiful, else where the most life is.
    fn prankster_col(&self, god: usize) -> usize {
        let ids: Vec<usize> = self
            .pranks_on(god)
            .filter_map(|p| self.species_index(&self.data.gods.pranks[p].species))
            .collect();
        self.best_col(|s| ids.contains(&s))
            .or_else(|| self.best_col(|_| true))
            .unwrap_or_else(|| {
                self.world
                    .col_index(self.world.width / 2, self.world.height / 2)
            })
    }

    /// While a god is here and no prank is ready, look for a settled prankster nearby. Pranks
    /// not yet played this game go first.
    fn find_prankster(&mut self) {
        let Some(v) = &self.olympus.visit else { return };
        if v.ready.is_some() {
            return;
        }
        let (god, center) = (v.god, v.col);
        let near = self.world.within(center, self.data.gods.radius);
        let mut best: Option<(u32, f64, usize, usize)> = None;
        for p in self.pranks_on(god).collect::<Vec<_>>() {
            let Some(s) = self.species_index(&self.data.gods.pranks[p].species) else {
                continue;
            };
            if self.rules[s].state != SpeciesState::Established {
                continue;
            }
            for &(col, _) in &near {
                let b = self.col_biomass(col, |x| x == s);
                if b < self.data.gods.min_biomass {
                    continue;
                }
                let done = self.olympus.pranks_done.get(p).copied().unwrap_or(0);
                let better = match best {
                    None => true,
                    Some((d, bb, _, _)) => done < d || (done == d && b > bb),
                };
                if better {
                    best = Some((done, b, p, col));
                }
            }
        }
        if let Some((_, _, prank, col)) = best {
            if let Some(v) = &mut self.olympus.visit {
                v.ready = Some((prank, col));
            }
            self.events.push(SimEvent::PrankReady { prank, col });
        }
    }

    /// Bring a god down at a zone now and look for pranksters (screenshots and tools only).
    #[doc(hidden)]
    pub fn stage_visit(&mut self, god: usize, col: usize) {
        let n = self.data.gods.pranks.len();
        self.olympus.pranks_done.resize(n, 0);
        self.olympus.visit = Some(Visit {
            god,
            col,
            ticks_left: self.data.gods.visit_ticks,
            ready: None,
        });
        self.find_prankster();
    }

    /// The prank that is scheming right now, if any: (prank, prankster's zone, god's zone).
    pub fn ready_prank(&self) -> Option<(usize, usize, usize)> {
        let v = self.olympus.visit.as_ref()?;
        v.ready.map(|(p, col)| (p, col, v.col))
    }

    /// The player gives the okay: the prank plays, pays its Glory, and the god storms off.
    /// Returns false if nothing was scheming.
    pub fn approve_prank(&mut self) -> bool {
        let Some((prank, col, _)) = self.ready_prank() else {
            return false;
        };
        let god = self.olympus.visit.as_ref().map(|v| v.god).unwrap_or(0);
        let n = self.data.gods.pranks.len();
        if self.olympus.pranks_done.len() != n {
            self.olympus.pranks_done.resize(n, 0);
        }
        let first = self.olympus.pranks_done[prank] == 0;
        self.olympus.pranks_done[prank] += 1;
        let def = &self.data.gods.pranks[prank];
        let glory = if first {
            def.glory
        } else {
            def.glory * self.data.gods.repeat_share
        };
        self.glory += glory;
        self.olympus.visit = None;
        self.olympus.quiet = self.data.gods.gap_ticks;
        self.events.push(SimEvent::Prank {
            prank,
            god,
            col,
            first,
            glory,
        });
        self.check_goals();
        true
    }

    /// Gods Proteus can see coming next season.
    pub(crate) fn foretold_visitors(&self) -> Vec<usize> {
        let next = Season::from_index(self.season().index() + 1);
        let weather = self.forecast.clone().unwrap_or_default();
        let storms = weather.storms.iter().any(|&s| s);
        let soon = 2 * self.data.world.ticks_per_season;
        let dying = self
            .world
            .vents
            .iter()
            .any(|v| v.active && !v.serpentine && v.remaining_ticks() <= soon);
        (0..self.data.gods.gods.len())
            .filter(|&g| {
                self.data.gods.gods[g].when.iter().any(|t| match t {
                    Trigger::Season(s) => *s == next,
                    Trigger::Storm => storms,
                    Trigger::HeatWave => weather.heatwave,
                    Trigger::VentDied => dying,
                    _ => false,
                })
            })
            .collect()
    }
}
