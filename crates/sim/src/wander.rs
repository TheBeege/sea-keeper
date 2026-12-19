//! Animals on the move: when a patch gets too hungry, too crowded or too dangerous, part of a
//! swimming species leaves as one group and heads for better water nearby. The group loses
//! members every tick it spends in water with nothing to eat, so a chain of good water between
//! two places (a corridor) is what lets life cross the sea.
//!
//! Real basis: many fish and other mobile animals leave a patch when food per head drops, when
//! it gets crowded, or when predators get thick (density- and predation-driven dispersal).

use crate::defs::{Movement, Role};
use crate::diag::Cause;
use crate::engine::{Food, Sim, SimEvent, SpeciesState};
use crate::world::{SLOTS, World};
use serde::{Deserialize, Serialize};

/// Tuning for groups on the move (world.ron `wander`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct WanderConfig {
    /// Farthest a group looks for better water, in zones. 0 turns wandering off.
    pub radius: i32,
    /// A patch is a zone and its neighbours within this many zones.
    pub patch: i32,
    /// Share of the patch that leaves at full pressure.
    pub share: f64,
    /// Below this pressure (0-1) nobody leaves.
    pub min_pressure: f64,
    /// Crowding counts as pressure once it causes more than this share of the losses.
    pub crowd_trigger: f64,
    /// A patch must hold at least this many founder groups' worth before a group splits off.
    pub min_founders: f64,
    /// Smallest group that sets out, in founder groups.
    pub min_group: f64,
    /// The destination must offer this many times the food per head of home.
    pub gain: f64,
    /// Share of a group lost per tick in water with food along the way.
    pub fed_loss: f64,
    /// Share lost per tick in water with nothing to eat.
    pub hungry_loss: f64,
    /// Food per head that counts as fed on the way.
    pub fed_score: f64,
    /// Most groups travelling at once.
    pub max_groups: usize,
}

impl Default for WanderConfig {
    fn default() -> Self {
        Self {
            radius: 0,
            patch: 2,
            share: 0.3,
            min_pressure: 0.15,
            crowd_trigger: 0.4,
            min_founders: 0.5,
            min_group: 0.1,
            gain: 1.5,
            fed_loss: 0.01,
            hungry_loss: 0.06,
            fed_score: 0.5,
            max_groups: 24,
        }
    }
}

/// Why a group left home.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Push {
    /// Not enough to eat for so many.
    Hunger,
    /// Packed too tight.
    Crowding,
    /// Eaten faster than it grows, mostly by this species.
    Hunted(usize),
}

impl Push {
    pub fn cause(self) -> Cause {
        match self {
            Push::Hunger => Cause::Hunger,
            Push::Crowding => Cause::Crowding,
            Push::Hunted(p) => Cause::Eaten(p),
        }
    }
}

/// A group of one species travelling from one zone to another.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Journey {
    pub species: usize,
    /// Water band slot the group swims in.
    pub slot: usize,
    pub from: usize,
    pub to: usize,
    /// The zone the group is in now.
    pub at: usize,
    pub biomass: f64,
    pub start_biomass: f64,
    pub why: Push,
    /// Ticks since the last zone the group crossed was one with food (0 = fed this tick).
    pub hungry_ticks: u32,
}

/// Season sums per (zone, swimming species), for judging the pressure on each patch.
#[derive(Debug, Clone, Default)]
pub(crate) struct Press {
    /// Species index -> row in `acc`, or `usize::MAX` for species that never wander.
    pub idx: Vec<usize>,
    pub k: usize,
    /// `col * k + row`: biomass-ticks, food gained, eaten by predators, lost to crowding.
    pub acc: Vec<[f32; 4]>,
}

impl Press {
    #[inline]
    pub fn slot(&mut self, col: usize, s: usize) -> Option<&mut [f32; 4]> {
        let r = *self.idx.get(s)?;
        if r == usize::MAX {
            return None;
        }
        self.acc.get_mut(col * self.k + r)
    }
}

impl Sim {
    /// Species that can wander: swimming and diving animals.
    fn wanders(&self, s: usize) -> bool {
        let d = &self.data.species[s];
        d.role == Role::Consumer && matches!(d.movement, Movement::Swimmer | Movement::Diver)
    }

    /// Size the season sums for this map and species list.
    pub(crate) fn press_ensure(&mut self) {
        let n = self.data.species.len();
        let cols = self.world.columns.len();
        if self.press.idx.len() == n && self.press.acc.len() == cols * self.press.k {
            return;
        }
        let mut k = 0;
        let mut idx = vec![usize::MAX; n];
        if self.data.world.wander.radius > 0 {
            for (s, slot) in idx.iter_mut().enumerate() {
                if self.wanders(s) {
                    *slot = k;
                    k += 1;
                }
            }
        }
        self.press = Press {
            idx,
            k,
            acc: vec![[0.0; 4]; cols * k],
        };
    }

    /// At a season's end: from the worst-off patch of each wandering species, send a group
    /// to better water nearby.
    pub(crate) fn wander_launch(&mut self) {
        let wc = self.data.world.wander.clone();
        if wc.radius <= 0 || self.press.k == 0 {
            return;
        }
        let n = self.world.n_species;
        let ticks = self.ticks_per_season().max(1) as f64;
        let cols = self.world.columns.len();
        for s in 0..n {
            if self.world.journeys.len() >= wc.max_groups {
                break;
            }
            let r = self.press.idx[s];
            if r == usize::MAX || self.rules[s].state != SpeciesState::Established {
                continue;
            }
            if self.world.journeys.iter().any(|j| j.species == s) {
                continue;
            }
            let def = &self.data.species[s];
            let (founder, mortality) = (def.founder_biomass.max(1e-9), def.mortality);
            // The patch (a zone and its neighbours within `patch` zones) under the most
            // pressure, weighted by how many live there.
            let k = self.press.k;
            let mut best: Option<(f64, usize, f64, Push)> = None;
            for col in 0..cols {
                if self.press.acc[col * k + r][0] <= 0.0 {
                    continue;
                }
                let mut a = [0.0f64; 4];
                for (c, _) in self.world.within(col, wc.patch) {
                    for (t, v) in a.iter_mut().zip(self.press.acc[c * k + r]) {
                        *t += v as f64;
                    }
                }
                let bsum = a[0];
                let mean = bsum / ticks;
                if mean < founder * wc.min_founders {
                    continue;
                }
                let (gain, eaten, crowd) = (a[1], a[2], a[3]);
                let loss = mortality * bsum + eaten + crowd;
                if loss <= 0.0 {
                    continue;
                }
                let shrink = (1.0 - gain / loss).max(0.0);
                let crowded =
                    ((crowd / loss - wc.crowd_trigger) / (1.0 - wc.crowd_trigger)).clamp(0.0, 1.0);
                let p = shrink.max(crowded).min(1.0);
                if p < wc.min_pressure {
                    continue;
                }
                let why = if crowded >= shrink {
                    Push::Crowding
                } else if eaten > 0.5 * loss {
                    Push::Hunted(self.top_hunter(col, s).unwrap_or(s))
                } else {
                    Push::Hunger
                };
                let w = p * mean;
                if best.is_none_or(|b| w > b.0) {
                    best = Some((w, col, p, why));
                }
            }
            let Some((_, col, p, why)) = best else {
                continue;
            };
            // The band it lives in most here.
            let Some(slot) = (0..SLOTS)
                .filter(|&k| self.world.cells[World::cell_index(col, k)].exists)
                .max_by(|&a, &b| {
                    let pa = self.world.pop(World::cell_index(col, a), s);
                    let pb = self.world.pop(World::cell_index(col, b), s);
                    pa.total_cmp(&pb)
                })
            else {
                continue;
            };
            let home_cell = World::cell_index(col, slot);
            let patch = self.world.within(col, wc.patch);
            let total: f64 = patch
                .iter()
                .flat_map(|&(c, _)| (0..SLOTS).map(move |k| World::cell_index(c, k)))
                .map(|cell| self.world.pop(cell, s))
                .sum();
            let group = total * wc.share * p;
            if group < founder * wc.min_group {
                continue;
            }
            let here = self.food_score(home_cell, s, self.world.pop(home_cell, s));
            let Some(to) = self.wander_target(col, slot, s, here * wc.gain, wc.radius) else {
                continue;
            };
            let keep = 1.0 - group / total;
            for &(c, _) in &patch {
                for k in 0..SLOTS {
                    *self.world.pop_mut(World::cell_index(c, k), s) *= keep;
                }
            }
            self.world.journeys.push(Journey {
                species: s,
                slot,
                from: col,
                to,
                at: col,
                biomass: group,
                start_biomass: group,
                why,
                hungry_ticks: 0,
            });
            self.events.push(SimEvent::Wandering {
                species: s,
                from: col,
                to,
                why,
            });
        }
        for a in &mut self.press.acc {
            *a = [0.0; 4];
        }
    }

    /// The predator eating the most of species `s` in a zone, roughly: biomass x attack x
    /// preference.
    fn top_hunter(&self, col: usize, s: usize) -> Option<usize> {
        let n = self.world.n_species;
        let mut best: Option<(f64, usize)> = None;
        for p in 0..n {
            let Some(pref) = self.diets[p]
                .iter()
                .find(|(f, _)| *f == Food::Species(s))
                .map(|(_, pr)| *pr)
            else {
                continue;
            };
            let b: f64 = (0..SLOTS)
                .map(|k| self.world.pop(World::cell_index(col, k), p))
                .sum();
            let w = b * pref * self.data.species[p].attack;
            if w > 0.0 && best.is_none_or(|x| w > x.0) {
                best = Some((w, p));
            }
        }
        best.map(|b| b.1)
    }

    /// The zone within `radius` with the most food per head for species `s` in band `slot`,
    /// if any beats `need`. Farther zones count a little less.
    fn wander_target(
        &self,
        from: usize,
        slot: usize,
        s: usize,
        need: f64,
        radius: i32,
    ) -> Option<usize> {
        let mut best: Option<(f64, usize)> = None;
        for (c, d) in self.world.within(from, radius) {
            if d < 2 {
                continue;
            }
            let cell = World::cell_index(c, slot);
            if !self.world.cells[cell].exists || !self.suitable(cell, s) {
                continue;
            }
            let score = self.food_score(cell, s, self.world.pop(cell, s));
            if score <= need {
                continue;
            }
            let w = score / (1.0 + 0.05 * d as f64);
            if best.is_none_or(|b| w > b.0) {
                best = Some((w, c));
            }
        }
        best.map(|b| b.1)
    }

    /// Send a group of `biomass` of species `s` from zone `from` to zone `to`, in the band it
    /// suits best at `from`. For tests and screenshots; the sim sends its own groups.
    pub fn send_group(&mut self, s: usize, from: usize, to: usize, biomass: f64) -> bool {
        self.rebuild_suitability();
        let Some(slot) = (0..SLOTS).find(|&k| {
            let cell = World::cell_index(from, k);
            self.world.cells[cell].exists && self.suitable(cell, s)
        }) else {
            return false;
        };
        self.world.journeys.push(Journey {
            species: s,
            slot,
            from,
            to,
            at: from,
            biomass,
            start_biomass: biomass,
            why: Push::Hunger,
            hungry_ticks: 0,
        });
        true
    }

    /// The zones a group will still cross, from where it is now to its goal, each with whether
    /// the water there would feed it (for drawing the route).
    pub fn route_ahead(&self, j: &Journey) -> Vec<(usize, bool)> {
        let fed_score = self.data.world.wander.fed_score;
        let mut out = Vec::new();
        let mut at = j.at;
        loop {
            let cell = World::cell_index(at, j.slot);
            let fed = self.world.cells[cell].exists
                && self.suitable(cell, j.species)
                && self.food_score(cell, j.species, j.biomass) >= fed_score;
            out.push((at, fed));
            if at == j.to {
                return out;
            }
            at = self.world.step_toward(at, j.to);
        }
    }

    /// Every tick: groups move one zone toward their goal, lose members where there is
    /// nothing to eat, and join the zone they reach.
    pub(crate) fn wander_travel(&mut self) {
        if self.world.journeys.is_empty() {
            return;
        }
        let wc = self.data.world.wander.clone();
        let mut journeys = std::mem::take(&mut self.world.journeys);
        journeys.retain_mut(|j| {
            j.at = self.world.step_toward(j.at, j.to);
            let cell = World::cell_index(j.at, j.slot);
            let open = self.world.cells[cell].exists && self.suitable(cell, j.species);
            let fed = open && self.food_score(cell, j.species, j.biomass) >= wc.fed_score;
            let loss = if fed {
                wc.fed_loss
            } else if open {
                wc.hungry_loss
            } else {
                2.0 * wc.hungry_loss
            };
            j.hungry_ticks = if fed { 0 } else { j.hungry_ticks + 1 };
            let lost = j.biomass * loss.min(1.0);
            j.biomass -= lost;
            let floor_cell = World::cell_index(j.at, crate::world::SEAFLOOR);
            if self.world.cells[cell].exists {
                self.world.cells[cell].detritus += lost;
            } else if self.world.cells[floor_cell].exists {
                self.world.cells[floor_cell].detritus += lost;
            }
            let founder = self.data.species[j.species].founder_biomass;
            if j.biomass < founder * 0.1 {
                self.events.push(SimEvent::WanderLost {
                    species: j.species,
                    col: j.at,
                });
                return false;
            }
            if j.at == j.to {
                *self.world.pop_mut(cell, j.species) += j.biomass;
                self.events.push(SimEvent::WanderArrived {
                    species: j.species,
                    from: j.from,
                    col: j.to,
                    kept: (j.biomass / j.start_biomass) as f32,
                });
                return false;
            }
            true
        });
        // Groups launched this tick (none during travel) keep their order.
        journeys.append(&mut self.world.journeys);
        self.world.journeys = journeys;
    }
}
