//! Why each species is growing or shrinking, for the player.
//!
//! The tick steps add up, per species and season, what it gained and what it lost (and to
//! what), and how well each of its needs was met, weighted by biomass. Display only: none of
//! it feeds back into the sim, and none of it is saved (a loaded game shows it again after a
//! tick).

use crate::defs::*;
use crate::engine::{Food, Sim, SpeciesState};
use crate::world::SLOTS;
use serde::{Deserialize, Serialize};

/// The main reason a species is shrinking or crashed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Cause {
    /// Eaten faster than it grows, mostly by this species.
    Eaten(usize),
    /// An animal not finding enough to eat.
    Hunger,
    /// A producer short of this nutrient.
    Nutrient(Nutrient),
    /// A producer short of its energy: sunlight, or vent or seep chemicals.
    Energy(Energy),
    Cold,
    Heat,
    /// Living where it can't: wrong depth, or too far from its vent, seep, or carcass.
    Habitat,
    /// Packed too tight.
    Crowding,
    /// Choked in a dead zone: rotting bloom used up the oxygen.
    Suffocated,
    /// Out of its breeding season.
    OffSeason,
}

/// One need, for the meters.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Need {
    Energy(Energy),
    Nutrient(Nutrient),
    Food,
    Warmth,
    Room,
    Safety,
    Breeding,
}

/// Running sums for one species over one season.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SpeciesDiag {
    pub ticks: u32,
    /// Biomass made by growing or eating.
    pub gained: f64,
    /// Biomass eaten, by predator species.
    pub eaten_by: Vec<f64>,
    pub old_age: f64,
    pub crowding: f64,
    /// Deaths from living outside its range, split by why.
    pub cold: f64,
    pub heat: f64,
    pub habitat: f64,
    /// Deaths in a dead zone.
    pub suffocated: f64,
    /// Biomass-weighted sums. `weight` is the sum of weights for everything below but the
    /// producer factors, which use `grow_weight` (biomass in cells where it can grow).
    pub weight: f64,
    pub warmth: f64,
    pub temp: f64,
    pub grow_weight: f64,
    pub energy: f64,
    pub nutrients: [f64; 3],
    /// Animals: biomass gained by eating, and the biomass old age took (the upkeep).
    pub food_gain: f64,
    pub upkeep: f64,
}

impl SpeciesDiag {
    pub fn eaten(&self) -> f64 {
        self.eaten_by.iter().sum()
    }
    pub fn lost(&self) -> f64 {
        self.eaten()
            + self.old_age
            + self.crowding
            + self.cold
            + self.heat
            + self.habitat
            + self.suffocated
    }
    /// The predator that ate the most, and how much.
    pub fn top_eater(&self) -> Option<(usize, f64)> {
        self.eaten_by
            .iter()
            .copied()
            .enumerate()
            .filter(|&(_, v)| v > 0.0)
            .max_by(|a, b| a.1.total_cmp(&b.1))
    }
    fn avg(&self, v: f64) -> f64 {
        if self.weight > 0.0 {
            v / self.weight
        } else {
            0.0
        }
    }
    fn grow_avg(&self, v: f64) -> f64 {
        if self.grow_weight > 0.0 {
            v / self.grow_weight
        } else {
            0.0
        }
    }
}

/// This season's sums and last season's, per species.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Diag {
    pub now: Vec<SpeciesDiag>,
    pub last: Vec<SpeciesDiag>,
    /// Already warned that this species is shrinking toward a crash.
    pub warned: Vec<bool>,
}

impl Diag {
    pub(crate) fn ensure(&mut self, n: usize) {
        if self.now.len() != n {
            self.now = vec![SpeciesDiag::default(); n];
            self.last = vec![SpeciesDiag::default(); n];
            self.warned = vec![false; n];
        }
        for d in &mut self.now {
            if d.eaten_by.len() != n {
                d.eaten_by = vec![0.0; n];
            }
        }
    }
    /// Start a new season: this season's sums become last season's.
    pub(crate) fn roll(&mut self) {
        let n = self.now.len();
        self.last = std::mem::replace(&mut self.now, vec![SpeciesDiag::default(); n]);
        self.ensure(n);
    }
}

/// How a species is doing, ready for the drawer.
#[derive(Debug, Clone, PartialEq)]
pub struct Report {
    /// Whether the numbers are last season's (true) or this season's so far.
    pub full_season: bool,
    /// Change in total biomass over the last season, as a fraction (-0.18 = shrank 18%).
    pub trend: Option<f64>,
    /// Seasons until it drops below the number it needs, at this rate.
    pub seasons_left: Option<u32>,
    pub gained: f64,
    /// Losses, biggest first: (cause, amount). Old age is `None`.
    pub losses: Vec<(Option<Cause>, f64)>,
    /// Each need and how well it is met, 0 (not at all) to 1 (fully).
    pub needs: Vec<(Need, f64)>,
    /// Average water temperature where it lives.
    pub temp: f64,
    /// The main thing holding it back, if anything is.
    pub cause: Option<Cause>,
}

impl Sim {
    /// The season's sums for display: last season's once there is one, else this season's.
    fn diag_for(&self, s: usize) -> Option<(&SpeciesDiag, bool)> {
        let last = self.diag.last.get(s)?;
        if last.ticks > 0 && last.weight > 0.0 {
            return Some((last, true));
        }
        let now = self.diag.now.get(s)?;
        (now.ticks > 0).then_some((now, false))
    }

    /// Season-on-season change in total biomass, from the population record.
    pub fn trend(&self, s: usize) -> Option<f64> {
        let h = &self.rules[s].history;
        let (a, b) = (h.len().checked_sub(2).map(|i| h[i])?, *h.last()?);
        (a > 0.0).then(|| b / a - 1.0)
    }

    /// Seasons until the species falls below its minimum, if it keeps shrinking at `trend`.
    pub(crate) fn seasons_left(&self, s: usize, total: f64, trend: f64) -> Option<u32> {
        let mvp = self.data.species[s].mvp;
        if trend >= -0.02 || total <= mvp {
            return None;
        }
        let k = (mvp / total).ln() / (1.0 + trend).ln();
        Some(k.ceil().max(1.0) as u32)
    }

    /// Every need of a species and how well it is met.
    pub fn needs(&self, s: usize) -> Vec<(Need, f64)> {
        let def = &self.data.species[s];
        let Some((d, _)) = self.diag_for(s) else {
            return Vec::new();
        };
        let mut out = Vec::new();
        match def.role {
            Role::Consumer => {
                // Food that just covers old age reads as half full.
                let r = if d.upkeep > 0.0 {
                    d.food_gain / d.upkeep
                } else {
                    0.0
                };
                out.push((Need::Food, (r / 2.0).clamp(0.0, 1.0)));
            }
            Role::Producer | Role::SymbiontHost => {
                let e = def.energy.unwrap_or(Energy::Light);
                let e = if def.role == Role::SymbiontHost && e == Energy::Light {
                    Energy::Sulfide
                } else {
                    e
                };
                out.push((Need::Energy(e), d.grow_avg(d.energy).clamp(0.0, 1.0)));
                for need in &def.needs {
                    let i = nut_index(need.nutrient);
                    out.push((
                        Need::Nutrient(need.nutrient),
                        d.grow_avg(d.nutrients[i]).clamp(0.0, 1.0),
                    ));
                }
            }
        }
        out.push((Need::Warmth, d.avg(d.warmth).clamp(0.0, 1.0)));
        // Room: how much of its natural dying is plain old age rather than crowding. Even
        // shares read as half full.
        let room = if d.old_age + d.crowding > 0.0 {
            d.old_age / (d.old_age + d.crowding)
        } else {
            1.0
        };
        out.push((Need::Room, room.clamp(0.0, 1.0)));
        let eaten = d.eaten();
        let safety = if eaten <= 0.0 {
            1.0
        } else if d.gained > 0.0 {
            1.0 - (eaten / d.gained).min(1.0)
        } else {
            0.0
        };
        out.push((Need::Safety, safety));
        let breeding = if def.breeding_seasons.contains(&self.season()) {
            1.0
        } else {
            def.off_season_factor.clamp(0.0, 1.0)
        };
        out.push((Need::Breeding, breeding));
        out
    }

    /// The main reason a species is not doing better, or None when nothing holds it back.
    pub fn cause(&self, s: usize) -> Option<Cause> {
        let (d, _) = self.diag_for(s)?;
        self.cause_from(s, d)
    }

    pub(crate) fn cause_from(&self, s: usize, d: &SpeciesDiag) -> Option<Cause> {
        let lost = d.lost();
        let mut big: Vec<(Cause, f64)> = vec![
            (Cause::Crowding, d.crowding),
            (Cause::Cold, d.cold),
            (Cause::Heat, d.heat),
            (Cause::Habitat, d.habitat),
            (Cause::Suffocated, d.suffocated),
        ];
        if let Some((p, v)) = d.top_eater() {
            big.push((Cause::Eaten(p), d.eaten().max(v)));
        }
        big.sort_by(|a, b| b.1.total_cmp(&a.1));
        if let Some(&(c, v)) = big.first()
            && lost > 0.0
            && v >= 0.3 * lost
        {
            return Some(c);
        }
        // No loss stands out: something keeps it from growing. Name the weakest need; a
        // species that is holding up only gets one when that need is badly short. Being out of
        // its breeding season is normal, so it only counts when nothing else is short.
        let shrinking = self.trend(s).is_some_and(|t| t < -0.02);
        let needs = self.needs(s);
        let weakest = needs
            .iter()
            .filter(|(n, _)| !matches!(n, Need::Safety | Need::Room | Need::Breeding))
            .copied()
            .min_by(|a, b| a.1.total_cmp(&b.1));
        let (need, v) = match weakest {
            Some((n, v)) if v < 0.5 || (shrinking && v < 0.8) => (n, v),
            _ if shrinking => *needs.iter().find(|(n, _)| *n == Need::Breeding)?,
            _ => return None,
        };
        if v >= 0.5 && !(shrinking && need != Need::Breeding) {
            return None;
        }
        Some(match need {
            Need::Energy(e) => Cause::Energy(e),
            Need::Nutrient(n) => Cause::Nutrient(n),
            Need::Food => Cause::Hunger,
            Need::Warmth => {
                let def = &self.data.species[s];
                let mid = (def.temp_range.0 + def.temp_range.1) / 2.0;
                if d.avg(d.temp) < mid {
                    Cause::Cold
                } else {
                    Cause::Heat
                }
            }
            Need::Breeding => Cause::OffSeason,
            Need::Room | Need::Safety => return None,
        })
    }

    /// Losses for display and for the crash line: biggest first, `None` for old age.
    fn losses(d: &SpeciesDiag) -> Vec<(Option<Cause>, f64)> {
        let mut v: Vec<(Option<Cause>, f64)> = d
            .eaten_by
            .iter()
            .enumerate()
            .filter(|&(_, &x)| x > 0.0)
            .map(|(p, &x)| (Some(Cause::Eaten(p)), x))
            .collect();
        v.extend([
            (None, d.old_age),
            (Some(Cause::Crowding), d.crowding),
            (Some(Cause::Cold), d.cold),
            (Some(Cause::Heat), d.heat),
            (Some(Cause::Habitat), d.habitat),
            (Some(Cause::Suffocated), d.suffocated),
        ]);
        v.retain(|x| x.1 > 0.0);
        v.sort_by(|a, b| b.1.total_cmp(&a.1));
        v
    }

    /// Everything the drawer shows about how a species is doing.
    pub fn report(&self, s: usize) -> Option<Report> {
        let (d, full_season) = self.diag_for(s)?;
        let total = self.world.total(s);
        let trend = self.trend(s);
        let seasons_left = match self.rules[s].state {
            SpeciesState::Established => trend.and_then(|t| self.seasons_left(s, total, t)),
            _ => None,
        };
        Some(Report {
            full_season,
            trend,
            seasons_left,
            gained: d.gained,
            losses: Self::losses(d),
            needs: self.needs(s),
            temp: d.avg(d.temp),
            cause: self.cause_from(s, d),
        })
    }

    /// The share of last season's losses a cause made up (0 when it isn't a loss).
    pub fn loss_share(&self, s: usize, cause: Cause) -> f64 {
        let Some(d) = self.diag.last.get(s) else {
            return 0.0;
        };
        let lost = d.lost();
        if lost <= 0.0 {
            return 0.0;
        }
        let v = match cause {
            Cause::Eaten(_) => d.eaten(),
            Cause::Crowding => d.crowding,
            Cause::Cold => d.cold,
            Cause::Heat => d.heat,
            Cause::Habitat => d.habitat,
            Cause::Suffocated => d.suffocated,
            _ => 0.0,
        };
        v / lost
    }

    /// How well one cell suits a species right now, 0 (it can't live here) to 1 (ideal),
    /// ignoring who might eat it there.
    pub fn fit(&self, cell: usize, s: usize) -> f64 {
        if !self.suitable(cell, s) {
            return 0.0;
        }
        let def = &self.data.species[s];
        let env = &self.world.cells[cell];
        let f_t = temp_factor(def, env.temperature);
        match def.role {
            Role::Producer | Role::SymbiontHost => {
                let energy = match (def.role, def.energy) {
                    (_, Some(Energy::Methane)) => env.methane,
                    (Role::SymbiontHost, _) | (_, Some(Energy::Sulfide)) => env.sulfide,
                    _ => env.light,
                };
                let f_e = energy / (energy + def.k_energy.max(1e-9));
                let f_n = def
                    .needs
                    .iter()
                    .map(|need| {
                        let a = nutrient(env, need.nutrient);
                        a / (a + need.k)
                    })
                    .fold(1.0f64, f64::min);
                f_t * f_e * f_n
            }
            Role::Consumer => {
                let n = self.world.n_species;
                let top = cell - cell % SLOTS;
                let diver = def.movement == Movement::Diver;
                let food: f64 = self.diets[s]
                    .iter()
                    .map(|&(f, p)| {
                        p * match f {
                            Food::Species(j) => {
                                let mut a = self.world.pop[cell * n + j];
                                if diver {
                                    for c in (cell + 1)..(top + SLOTS) {
                                        a +=
                                            self.world.pop[c * n + j] * self.data.world.diver_reach;
                                    }
                                }
                                a
                            }
                            Food::Detritus => env.detritus,
                            Food::Sulfide => 0.0,
                        }
                    })
                    .sum();
                // How full its gut gets here: the saturating feeding curve, 0 to 1.
                let h = def.handling * def.attack * food;
                f_t * h / (1.0 + h)
            }
        }
    }

    /// The best cell of a column for a species (see [`Sim::fit`]).
    pub fn column_fit(&self, col: usize, s: usize) -> f64 {
        (0..SLOTS)
            .map(|k| self.fit(col * SLOTS + k, s))
            .fold(0.0, f64::max)
    }
}

pub(crate) fn temp_factor(def: &SpeciesDef, t: f64) -> f64 {
    let (lo, hi) = def.temp_range;
    if t < lo || t > hi {
        return 0.0;
    }
    let mid = (lo + hi) / 2.0;
    let half = ((hi - lo) / 2.0).max(1e-6);
    1.0 - 0.5 * ((t - mid) / half).powi(2)
}

pub(crate) fn nut_index(n: Nutrient) -> usize {
    match n {
        Nutrient::Nitrate => 0,
        Nutrient::Iron => 1,
        Nutrient::Silica => 2,
    }
}

fn nutrient(e: &crate::world::CellEnv, n: Nutrient) -> f64 {
    match n {
        Nutrient::Nitrate => e.nitrate,
        Nutrient::Iron => e.iron,
        Nutrient::Silica => e.silica,
    }
}
