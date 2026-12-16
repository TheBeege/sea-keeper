//! Olympus drops by: gods visit a patch of the sea, and Poseidon's creatures prank them.
//!
//! A visit starts when something a god cares about happens (a storm for Zeus, a whale fall for
//! Hades, summer for Helios...). While the god hovers over a patch, any settled species with a
//! gag for that god that lives nearby starts scheming. Nothing happens until the player gives
//! the okay ([`Sim::approve_prank`]); then the prank plays, pays a little Glory and the god
//! storms off. Ignored, the creature gives up when the visit ends.
//!
//! Gods hold grudges. Each prank fills the victim's grudge meter, which drains slowly. A full
//! meter means the god plots a meddle: it is announced (and Proteus can see it) a season
//! ahead, then lands on the patch where the pranksters live. Meddles are harmless and often
//! backfire (Zeus's lightning fixes nitrogen). An offering of Glory calms a god and calls off
//! its meddle.

use crate::Sim;
use crate::World;
use crate::defs::{Role, Season};
use crate::engine::{MoonPhase, Power, SimEvent, SpeciesState};
use crate::world::{SEAFLOOR, SLOTS};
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
    /// This species settles (or settles again after dying out).
    Settled(String),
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
    /// What the god does when its grudge meter fills.
    #[serde(default)]
    pub meddle: Option<Meddle>,
    /// Only comes when one of its pranksters has settled somewhere, so a god nobody can prank
    /// yet doesn't use up a visit.
    #[serde(default)]
    pub picky: bool,
}

/// A god's revenge. Each one hits the zones within `meddle_radius` of the pranksters' home.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Meddle {
    /// Zeus throws lightning and a storm. Lightning turns air nitrogen into nitrate, so the
    /// surface gets a dose of fertilizer.
    Thunder { nitrate: f64, storm_ticks: u32 },
    /// Hades drags a share of the drifting detritus down to the seafloor, where scavengers
    /// feast.
    Gloom { share: f64 },
    /// Surface water warmed (or chilled, if negative) by this many degrees for a while.
    Heat { temp: f64, ticks: u32 },
    /// Selene pulls a spring tide: extra mixing for a while.
    Tide { bonus: f64, ticks: u32 },
    /// Hephaestus slams his hammer down: the seabed lifts and a vent opens, unless one
    /// is already there.
    Hammer,
    /// The winds are tied up in a bag: no storms for a while. Storms mix nutrients up, so
    /// still water goes hungry.
    Calm { ticks: u32 },
    /// A strong wind stirs the currents (like Stir the currents): upwelling for a while.
    Gust { bonus: f64, ticks: u32 },
    /// Desert dust falls on the sunlit water: iron and silica, which plankton love.
    Dust { iron: f64, silica: f64 },
    /// The shelf mud slides downslope (or, with no slope, sinks to the seafloor): a share of
    /// the detritus feeds the deep. Unlike Shrug the shelf, nothing living gets buried.
    Slide { share: f64 },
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
    /// Grudge a prank adds to its victim's meter.
    #[serde(default = "one")]
    pub grudge_per_prank: f64,
    /// A meter this full means a meddle.
    #[serde(default = "two")]
    pub grudge_max: f64,
    /// Chance a prank makes its victim swear revenge on the spot (fills the meter).
    #[serde(default)]
    pub revenge_chance: f64,
    /// Grudge forgotten per season.
    #[serde(default = "tenth")]
    pub grudge_drain: f64,
    /// Ticks of warning before a meddle lands.
    #[serde(default = "thirteen")]
    pub warn_ticks: u32,
    /// Zones around the target a meddle reaches.
    #[serde(default = "one_i")]
    pub meddle_radius: i32,
    /// Glory an offering costs.
    #[serde(default = "offering")]
    pub offering_cost: f64,
    /// Gods drift up to this many zones from where they'd hover toward the most life.
    #[serde(default = "three_i")]
    pub pull_radius: i32,
    /// Animal biomass (within one zone) that counts as company. With less than this anywhere
    /// in `pull_radius`, the god goes to the liveliest patch of the whole sea instead.
    #[serde(default = "one")]
    pub min_life: f64,
    /// A god's own pranksters count this many times over when picking a spot.
    #[serde(default = "three")]
    pub prankster_weight: f64,
    /// Settled species at which the sea draws visits at the listed `chance` and `gap_ticks`.
    /// An emptier sea draws fewer, a busier one more.
    #[serde(default = "sixteen")]
    pub crowd_full: f64,
    /// Bounds on how much the crowd scales visit chances (and divides the gap between
    /// visits).
    #[serde(default = "crowd_min")]
    pub crowd_min: f64,
    #[serde(default = "crowd_max")]
    pub crowd_max: f64,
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
            grudge_per_prank: one(),
            grudge_max: two(),
            grudge_drain: tenth(),
            revenge_chance: 0.0,
            warn_ticks: thirteen(),
            meddle_radius: one_i(),
            offering_cost: offering(),
            pull_radius: three_i(),
            min_life: one(),
            prankster_weight: three(),
            crowd_full: sixteen(),
            crowd_min: crowd_min(),
            crowd_max: crowd_max(),
            gods: Vec::new(),
            pranks: Vec::new(),
        }
    }
}

fn three_i() -> i32 {
    3
}
fn three() -> f64 {
    3.0
}
fn sixteen() -> f64 {
    16.0
}
fn crowd_min() -> f64 {
    0.1
}
fn crowd_max() -> f64 {
    1.5
}
fn one() -> f64 {
    1.0
}
fn two() -> f64 {
    2.0
}
fn tenth() -> f64 {
    0.1
}
fn thirteen() -> u32 {
    13
}
fn one_i() -> i32 {
    1
}
fn offering() -> f64 {
    25.0
}

/// A meddle on its way.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Plot {
    pub god: usize,
    pub col: usize,
    pub ticks_left: u32,
}

/// Why an offering was refused.
#[derive(Debug, Clone, PartialEq)]
pub enum OfferError {
    /// The god holds no grudge and plots nothing.
    NotAngry,
    NotEnoughGlory {
        have: f64,
        need: f64,
    },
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
    /// Grudge meter per god, by index into `data.gods.gods`.
    pub grudges: Vec<f64>,
    /// Where each god was last pranked: where its meddle will land.
    pub home: Vec<Option<usize>>,
    /// A meddle on its way.
    pub plot: Option<Plot>,
    /// Offerings made and meddles suffered this game.
    pub offerings: u32,
    pub meddles: u32,
}

impl Sim {
    /// Put news that happened between ticks on the world's history.
    fn history_now(&mut self, mark: crate::history::Mark, gained: f64) {
        let mut h = std::mem::take(&mut self.history);
        h.note_now(self, mark, gained);
        self.history = h;
    }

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
        self.olympus_sizes();
        if ticked {
            self.grudges_step();
            self.olympus.quiet = self.olympus.quiet.saturating_sub(1);
            if let Some(v) = &mut self.olympus.visit {
                v.ticks_left = v.ticks_left.saturating_sub(1);
                if v.ticks_left == 0 {
                    let god = v.god;
                    self.olympus.visit = None;
                    self.olympus.quiet = self.visit_gap();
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
                    Trigger::Settled(id) => {
                        let want = self.species_index(id);
                        events
                            .iter()
                            .any(|e| {
                                matches!(e, SimEvent::Established { species } if Some(*species) == want)
                            })
                            .then_some(None)
                    }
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
            if def.picky && !self.has_prankster(g) {
                continue;
            }
            let chance = (def.chance * self.crowd()).clamp(0.0, 1.0);
            if !self.rng.random_bool(chance) {
                continue;
            }
            let col = match (def.place, at) {
                (Place::Event, Some(c)) => c,
                (Place::Warmest, _) => self.warmest_col(),
                (Place::Garden, _) => self.garden_col(),
                _ => self.prankster_col(g),
            };
            let col = self.lively_col(g, col);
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

    /// How busy the sea is, as a factor on visit chances: settled species over `crowd_full`,
    /// within `crowd_min..=crowd_max`. Gods come to watch a lively sea, not an empty one.
    pub fn crowd(&self) -> f64 {
        let g = &self.data.gods;
        let n = self.established_count() as f64;
        (n / g.crowd_full.max(1.0)).clamp(g.crowd_min, g.crowd_max.max(g.crowd_min))
    }

    /// Quiet ticks before the next visit: `gap_ticks`, shorter in a busy sea and longer in a
    /// quiet one (up to twice as long, at most half as short).
    fn visit_gap(&self) -> u32 {
        let f = self.crowd().clamp(0.5, 2.0);
        (self.data.gods.gap_ticks as f64 / f).round() as u32
    }

    /// Animal (non-producer) biomass in a zone, with this god's pranksters counted
    /// `prankster_weight` times.
    fn col_life(&self, col: usize, pranksters: &[usize]) -> (f64, f64) {
        let animals = |s: usize| self.data.species[s].role != Role::Producer;
        let life = self.col_biomass(col, animals);
        let fun = self.col_biomass(col, |s| pranksters.contains(&s));
        (
            life,
            life + fun * (self.data.gods.prankster_weight - 1.0).max(0.0),
        )
    }

    /// Nudge a god from `col` toward company: the zone within `pull_radius` with the most
    /// animal life around it (pranksters count extra), nearer zones winning ties. If there's
    /// barely any life that close, the liveliest patch of the whole sea.
    fn lively_col(&self, god: usize, col: usize) -> usize {
        let gods = &self.data.gods;
        let pranksters: Vec<usize> = self
            .pranks_on(god)
            .filter_map(|p| self.species_index(&gods.pranks[p].species))
            .filter(|&s| self.rules[s].state == SpeciesState::Established)
            .collect();
        let per_col: Vec<(f64, f64)> = (0..self.world.columns.len())
            .map(|c| self.col_life(c, &pranksters))
            .collect();
        // Life within one zone of `c`: what the god sees around it.
        let around = |c: usize| {
            self.world
                .within(c, 1)
                .iter()
                .map(|&(n, _)| per_col[n])
                .fold((0.0, 0.0), |a, b| (a.0 + b.0, a.1 + b.1))
        };
        let pick = |cands: Vec<(usize, u32)>| {
            let mut best: Option<(f64, f64, usize)> = None;
            for (c, d) in cands {
                let (life, score) = around(c);
                let score = score / (1.0 + 0.25 * d as f64);
                if best.is_none_or(|b| score > b.0) {
                    best = Some((score, life, c));
                }
            }
            best
        };
        let near = pick(self.world.within(col, gods.pull_radius.max(0)));
        match near {
            Some((_, life, c)) if life >= gods.min_life => c,
            _ => {
                let all: Vec<(usize, u32)> =
                    (0..self.world.columns.len()).map(|c| (c, 0)).collect();
                match pick(all) {
                    Some((_, life, c)) if life >= gods.min_life => c,
                    // Nowhere is lively: stay put.
                    _ => col,
                }
            }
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

    /// Has any species with a prank on this god settled?
    fn has_prankster(&self, god: usize) -> bool {
        self.pranks_on(god).any(|p| {
            self.species_index(&self.data.gods.pranks[p].species)
                .is_some_and(|s| self.rules[s].state == SpeciesState::Established)
        })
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

    /// Look at events from `from` on for a reason to visit, without ticking (tests only).
    #[doc(hidden)]
    pub fn olympus_step_for_tests(&mut self, from: usize) {
        self.olympus_step(from, false);
    }

    /// Bring a god down at a zone now and look for pranksters (screenshots and tools only).
    #[doc(hidden)]
    pub fn stage_visit(&mut self, god: usize, col: usize) {
        self.olympus_sizes();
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
        self.olympus_sizes();
        let first = self.olympus.pranks_done[prank] == 0;
        self.olympus.pranks_done[prank] += 1;
        let def = &self.data.gods.pranks[prank];
        let glory = if first {
            def.glory
        } else {
            def.glory * self.data.gods.repeat_share
        };
        self.glory += glory;
        let gods = &self.data.gods;
        let sworn = self.rng.random_bool(gods.revenge_chance.clamp(0.0, 1.0));
        let g = &mut self.olympus.grudges[god];
        *g = if sworn {
            g.max(gods.grudge_max)
        } else {
            *g + gods.grudge_per_prank
        };
        self.olympus.home[god] = Some(col);
        self.olympus.visit = None;
        self.olympus.quiet = self.visit_gap();
        self.events.push(SimEvent::Prank {
            prank,
            god,
            col,
            first,
            glory,
        });
        self.history_now(crate::history::Mark::Prank(prank), glory);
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
            .filter(|&g| !self.data.gods.gods[g].picky || self.has_prankster(g))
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

    /// Keep the per-prank and per-god lists the size of the data (older saves, new data).
    fn olympus_sizes(&mut self) {
        let (np, ng) = (self.data.gods.pranks.len(), self.data.gods.gods.len());
        let o = &mut self.olympus;
        if o.pranks_done.len() != np {
            o.pranks_done.resize(np, 0);
        }
        if o.grudges.len() != ng {
            o.grudges.resize(ng, 0.0);
        }
        if o.home.len() != ng {
            o.home.resize(ng, None);
        }
    }

    /// Grudges fade; a full meter starts a plot; a plot counts down and lands.
    fn grudges_step(&mut self) {
        if let Some(p) = &mut self.olympus.plot {
            p.ticks_left = p.ticks_left.saturating_sub(1);
            if p.ticks_left == 0 {
                let (god, col) = (p.god, p.col);
                self.olympus.plot = None;
                self.meddle(god, col);
            }
        } else {
            let max = self.data.gods.grudge_max;
            let angry = (0..self.olympus.grudges.len()).find(|&g| {
                self.olympus.grudges[g] >= max && self.data.gods.gods[g].meddle.is_some()
            });
            if let Some(god) = angry {
                let col = self.olympus.home[god].unwrap_or_else(|| self.prankster_col(god));
                self.olympus.plot = Some(Plot {
                    god,
                    col,
                    ticks_left: self.data.gods.warn_ticks.max(1),
                });
                self.events.push(SimEvent::MeddleComing { god, col });
            }
        }
        let drain = self.data.gods.grudge_drain / self.ticks_per_season().max(1) as f64;
        let plotting = self.olympus.plot.as_ref().map(|p| p.god);
        for (g, x) in self.olympus.grudges.iter_mut().enumerate() {
            if Some(g) != plotting {
                *x = (*x - drain).max(0.0);
            }
        }
    }

    /// The god's revenge lands now (also used by screenshots and tests).
    #[doc(hidden)]
    pub fn meddle(&mut self, god: usize, col: usize) {
        self.olympus_sizes();
        let Some(m) = self.data.gods.gods[god].meddle.clone() else {
            return;
        };
        let near = self.world.within(col, self.data.gods.meddle_radius);
        match m {
            Meddle::Thunder {
                nitrate,
                storm_ticks,
            } => {
                for &(c, _) in &near {
                    let column = &mut self.world.columns[c];
                    if column.calm_ticks == 0 {
                        column.storm_ticks = column.storm_ticks.max(storm_ticks);
                    }
                    let cell = &mut self.world.cells[World::cell_index(c, 0)];
                    if cell.exists {
                        cell.nitrate += nitrate;
                    }
                }
            }
            Meddle::Gloom { share } => {
                for &(c, _) in &near {
                    let mut moved = 0.0;
                    for slot in 0..SEAFLOOR {
                        let cell = &mut self.world.cells[World::cell_index(c, slot)];
                        let d = cell.detritus * share;
                        cell.detritus -= d;
                        moved += d;
                    }
                    self.world.cells[World::cell_index(c, SEAFLOOR)].detritus += moved;
                }
            }
            Meddle::Heat { temp, ticks } => {
                for &(c, _) in &near {
                    let column = &mut self.world.columns[c];
                    column.heat_bonus = temp;
                    column.heat_ticks = ticks;
                }
            }
            Meddle::Tide { bonus, ticks } => {
                for &(c, _) in &near {
                    let column = &mut self.world.columns[c];
                    column.tide_bonus = column.tide_bonus.max(bonus);
                    column.tide_ticks = column.tide_ticks.max(ticks);
                }
            }
            Meddle::Hammer => {
                // Strikes the nearest spot without a vent already (pranksters often live on one).
                let mut spots = near.clone();
                spots.sort_by_key(|&(_, d)| d);
                let free = spots
                    .iter()
                    .map(|&(c, _)| c)
                    .find(|&c| !self.world.vents.iter().any(|v| v.active && v.col == c));
                if let Some(c) = free {
                    let def = self.power_def(Power::EarthShake).clone();
                    self.lift_and_open_vent(c, def.radius, def.magnitude);
                }
            }
            Meddle::Calm { ticks } => {
                for &(c, _) in &near {
                    let column = &mut self.world.columns[c];
                    column.calm_ticks = column.calm_ticks.max(ticks);
                    column.storm_ticks = 0;
                }
            }
            Meddle::Gust { bonus, ticks } => {
                for &(c, _) in &near {
                    let column = &mut self.world.columns[c];
                    column.stir_bonus = column.stir_bonus.max(bonus);
                    column.stir_ticks = column.stir_ticks.max(ticks);
                }
            }
            Meddle::Dust { iron, silica } => {
                for &(c, _) in &near {
                    let cell = &mut self.world.cells[World::cell_index(c, 0)];
                    if cell.exists {
                        cell.iron += iron;
                        cell.silica += silica;
                    }
                }
            }
            Meddle::Slide { share } => {
                for &(c, _) in &near {
                    let to = self.slope_below(c).unwrap_or(c);
                    let mut moved = 0.0;
                    for slot in 0..SEAFLOOR {
                        let cell = &mut self.world.cells[World::cell_index(c, slot)];
                        let d = cell.detritus * share;
                        cell.detritus -= d;
                        moved += d;
                    }
                    if to != c {
                        let floor = &mut self.world.cells[World::cell_index(c, SEAFLOOR)];
                        let d = floor.detritus * share;
                        floor.detritus -= d;
                        moved += d;
                    }
                    self.world.cells[World::cell_index(to, SEAFLOOR)].detritus += moved;
                }
            }
        }
        self.olympus.grudges[god] = 0.0;
        self.olympus.meddles += 1;
        self.events.push(SimEvent::Meddle { god, col });
    }

    /// Glory an offering costs.
    pub fn offering_cost(&self) -> f64 {
        self.data.gods.offering_cost
    }

    /// Is this god angry enough for an offering to matter?
    pub fn can_offer(&self, god: usize) -> bool {
        self.olympus.grudges.get(god).copied().unwrap_or(0.0) > 0.0
            || self.olympus.plot.as_ref().is_some_and(|p| p.god == god)
    }

    /// A god's grudge as a share of a full meter, 0 to 1.
    pub fn grudge(&self, god: usize) -> f64 {
        let max = self.data.gods.grudge_max.max(1e-9);
        (self.olympus.grudges.get(god).copied().unwrap_or(0.0) / max).clamp(0.0, 1.0)
    }

    /// The meddle on its way, if any: (god, zone, ticks left).
    pub fn plotted_meddle(&self) -> Option<(usize, usize, u32)> {
        self.olympus
            .plot
            .as_ref()
            .map(|p| (p.god, p.col, p.ticks_left))
    }

    /// Spend Glory to calm a god: its grudge is forgiven and its meddle called off.
    pub fn make_offering(&mut self, god: usize) -> Result<(), OfferError> {
        self.olympus_sizes();
        if god >= self.data.gods.gods.len() || !self.can_offer(god) {
            return Err(OfferError::NotAngry);
        }
        let need = self.data.gods.offering_cost;
        if self.glory < need {
            return Err(OfferError::NotEnoughGlory {
                have: self.glory,
                need,
            });
        }
        self.glory -= need;
        self.olympus.grudges[god] = 0.0;
        if self.olympus.plot.as_ref().is_some_and(|p| p.god == god) {
            self.olympus.plot = None;
        }
        self.olympus.offerings += 1;
        self.events.push(SimEvent::Offering { god, glory: need });
        self.history_now(crate::history::Mark::Offering(god), 0.0);
        self.check_goals();
        Ok(())
    }

    /// Fill a god's grudge and land its meddle on the next tick (screenshots and tools only).
    #[doc(hidden)]
    pub fn stage_meddle(&mut self, god: usize, col: usize, ticks: u32) {
        self.olympus_sizes();
        self.olympus.grudges[god] = self.data.gods.grudge_max;
        self.olympus.plot = Some(Plot {
            god,
            col,
            ticks_left: ticks.max(1),
        });
        self.events.push(SimEvent::MeddleComing { god, col });
    }
}
