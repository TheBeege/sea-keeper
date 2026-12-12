//! Season-end rules: arrival, establishment, Glory and events.
//! See the technical design, section 6.

use crate::defs::*;
use crate::engine::{Food, Sim, SimEvent, SpeciesState};
use crate::world::{SEAFLOOR, SLOTS, World};
use rand::Rng;

impl Sim {
    /// Food a candidate species could count on per season, from established food sources.
    pub fn food_supply(&self, s: usize) -> f64 {
        let def = &self.data.species[s];
        match def.role {
            Role::Producer => match def.energy {
                Some(Energy::Light) => f64::INFINITY,
                _ => self.stats.sulfide_produced * def.efficiency,
            },
            Role::SymbiontHost => self.stats.sulfide_produced * def.efficiency,
            Role::Consumer => self.diets[s]
                .iter()
                .map(|&(f, p)| match f {
                    Food::Species(j) => {
                        if self.rules[j].state == SpeciesState::Established {
                            p * self.surplus(j)
                        } else {
                            0.0
                        }
                    }
                    Food::Detritus => p * self.stats.detritus_produced * 0.05,
                    Food::Sulfide => p * self.stats.sulfide_produced,
                })
                .sum::<f64>()
                .max(0.0),
        }
    }

    /// Average seasonal surplus of a species over the last two seasons.
    pub fn surplus(&self, s: usize) -> f64 {
        let h = self.rules[s].surplus_history;
        ((h[0] + h[1]) / 2.0).max(0.0)
    }

    /// What founders need to survive one season.
    pub fn founder_needs(&self, s: usize) -> f64 {
        let def = &self.data.species[s];
        let tps = self.data.world.ticks_per_season as f64;
        let mut needs = def.founder_biomass * def.mortality / def.efficiency.max(1e-9) * tps;
        if self.rules[s].recolonizing {
            needs *= 0.5;
        }
        needs
    }

    fn any_suitable_cell(&self, s: usize) -> bool {
        (0..self.world.n_cells()).any(|c| self.suitable(c, s))
    }

    fn eligible(&self, s: usize) -> bool {
        let def = &self.data.species[s];
        let food_ok = match def.role {
            Role::Producer => match def.energy {
                Some(Energy::Light) => true,
                _ => self.world.vents.iter().any(|v| v.active),
            },
            Role::SymbiontHost => self.world.vents.iter().any(|v| v.active),
            Role::Consumer => self.diets[s].iter().any(|&(f, _)| match f {
                Food::Species(j) => self.rules[j].state == SpeciesState::Established,
                Food::Detritus => self.data.species.iter().enumerate().any(|(j, o)| {
                    o.branch == def.branch && self.rules[j].state == SpeciesState::Established
                }),
                Food::Sulfide => self.world.vents.iter().any(|v| v.active),
            }),
        };
        food_ok && self.any_suitable_cell(s)
    }

    /// Put `amount` of species `s` into its best cells (up to 4), by food score.
    pub(crate) fn place_founders(&mut self, s: usize, amount: f64) -> Option<usize> {
        let def = self.data.species[s].clone();
        let mut cands: Vec<(usize, f64)> = (0..self.world.n_cells())
            .filter(|&c| self.suitable(c, s))
            .map(|c| {
                let env = &self.world.cells[c];
                let score = match (def.role, def.energy) {
                    (Role::Producer, Some(Energy::Light)) => env.nitrate + env.silica * 0.1,
                    (Role::Producer, _) | (Role::SymbiontHost, _) => env.sulfide,
                    _ => self.food_score(c, s, self.world.pop(c, s)),
                };
                (c, score)
            })
            .collect();
        if cands.is_empty() {
            return None;
        }
        cands.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
        cands.truncate(4);
        let share = amount / cands.len() as f64;
        for (c, _) in &cands {
            *self.world.pop_mut(*c, s) += share;
        }
        Some(cands[0].0 / SLOTS)
    }

    pub(crate) fn season_end(&mut self) {
        let n = self.data.species.len();
        let wc = self.data.world.clone();

        // Surplus history: gross production is what predators could intercept.
        for s in 0..n {
            let surplus = self.stats.production[s];
            let h = &mut self.rules[s].surplus_history;
            h[0] = h[1];
            h[1] = surplus;
        }

        // Species states.
        for s in 0..n {
            let total = self.world.total(s);
            let def = self.data.species[s].clone();
            let state = self.rules[s].state;
            match state {
                SpeciesState::Locked | SpeciesState::Eligible => {
                    if !self.eligible(s) {
                        self.rules[s].state = SpeciesState::Locked;
                        self.rules[s].attraction_count = 0;
                        continue;
                    }
                    self.rules[s].state = SpeciesState::Eligible;
                    if self.food_supply(s) >= wc.attraction_multiple * self.founder_needs(s) {
                        self.rules[s].attraction_count += 1;
                    } else {
                        self.rules[s].attraction_count = 0;
                    }
                    if self.rules[s].attraction_count >= wc.attraction_seasons
                        && let Some(col) = self.place_founders(s, def.founder_biomass)
                    {
                        self.rules[s].state = SpeciesState::Establishing { seasons_ok: 0 };
                        self.rules[s].attraction_count = 0;
                        self.events.push(SimEvent::Arrived { species: s, col });
                    }
                }
                SpeciesState::Establishing { seasons_ok } => {
                    if total >= def.mvp {
                        let ok = seasons_ok + 1;
                        if ok >= def.establish_seasons {
                            self.rules[s].state = SpeciesState::Established;
                            self.rules[s].recolonizing = false;
                            self.rules[s].collapsed = false;
                            self.events.push(SimEvent::Established { species: s });
                        } else {
                            self.rules[s].state = SpeciesState::Establishing { seasons_ok: ok };
                        }
                    } else {
                        for c in 0..self.world.n_cells() {
                            let b = self.world.pop(c, s);
                            self.world.cells[c].detritus += b;
                            *self.world.pop_mut(c, s) = 0.0;
                        }
                        self.rules[s].state = SpeciesState::Cooldown {
                            seasons_left: wc.failure_cooldown_seasons,
                        };
                        self.events.push(SimEvent::FailedToEstablish { species: s });
                    }
                }
                SpeciesState::Cooldown { seasons_left } => {
                    self.rules[s].state = if seasons_left <= 1 {
                        SpeciesState::Eligible
                    } else {
                        SpeciesState::Cooldown {
                            seasons_left: seasons_left - 1,
                        }
                    };
                }
                SpeciesState::Established => {
                    if total <= 0.0 {
                        self.rules[s].state = SpeciesState::Eligible;
                        self.rules[s].recolonizing = true;
                        self.rules[s].attraction_count = 0;
                        self.events.push(SimEvent::Recolonizing { species: s });
                    } else if total < def.mvp {
                        if !self.rules[s].collapsed {
                            self.rules[s].collapsed = true;
                            let penalty = self.rules[s].last_glory * wc.collapse_penalty;
                            self.glory = (self.glory - penalty).max(0.0);
                            self.events.push(SimEvent::Collapsed { species: s });
                        }
                    } else {
                        self.rules[s].collapsed = false;
                    }
                }
            }
            let hist = &mut self.rules[s].history;
            hist.push(total);
            if hist.len() > 20 {
                hist.remove(0);
            }
        }

        // Glory.
        let mut earned = wc.glory_tithe;
        let mut count = 0.0;
        for s in 0..n {
            if self.rules[s].state != SpeciesState::Established {
                self.rules[s].last_glory = 0.0;
                continue;
            }
            let def = &self.data.species[s];
            let health = (self.world.total(s) / (wc.glory_health_mvp_multiple * def.mvp)).min(1.0);
            let g = def.glory * 2f64.powi(def.tier as i32 - 1) * health;
            self.rules[s].last_glory = g;
            earned += g;
            count += 1.0;
        }
        earned += wc.glory_per_species * count;
        self.glory += earned;

        // Events for the coming season.
        let next = self.season();
        let ev = self.data.events.clone();
        self.heatwave = false;
        if next == Season::Summer && self.rng.random_bool(ev.heatwave_chance) {
            self.heatwave = true;
            self.events.push(SimEvent::HeatWave);
        }
        let (w, h) = (self.world.width, self.world.height);
        for quarter in 0..4 {
            if self.rng.random_bool(ev.storm_chance) {
                let (qx, qy) = (quarter % 2, quarter / 2);
                for y in (qy * h / 2)..((qy + 1) * h / 2) {
                    for x in (qx * w / 2)..((qx + 1) * w / 2) {
                        let col = self.world.col_index(x, y);
                        self.world.columns[col].storm_ticks = ev.storm_ticks;
                    }
                }
                self.events.push(SimEvent::Storm { quarter });
            }
        }

        self.events.push(SimEvent::SeasonStarted {
            season: next,
            year: self.year(),
        });
        self.reset_stats();
    }

    /// Total biomass per depth slot for a species (for charts and tests).
    pub fn total_in_slot(&self, s: usize, slot: usize) -> f64 {
        (0..self.world.columns.len())
            .map(|c| self.world.pop(World::cell_index(c, slot), s))
            .sum()
    }

    /// Number of species currently established.
    pub fn established_count(&self) -> usize {
        self.rules
            .iter()
            .filter(|r| r.state == SpeciesState::Established)
            .count()
    }

    /// Is the column deep seafloor (no sunlit band reaching the floor)?
    pub fn is_deep(&self, col: usize) -> bool {
        self.world.columns[col].depth > 200.0
            && self.world.cells[World::cell_index(col, SEAFLOOR)].exists
    }
}
