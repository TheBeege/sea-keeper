//! Arrival and establishment (checked continuously), and season-end rules: Glory and events.
//! See the technical design, section 6.

use crate::defs::*;
use crate::diag::Cause;
use crate::engine::{Food, Power, Sim, SimEvent, SpeciesState};

/// What a scouting species is waiting on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Wait {
    /// Its food grows only in water nobody has tended.
    Tending,
    /// Tended water holds this share of the food it wants.
    Food(f64),
    /// It has what it needs and is on its way.
    Coming,
}

/// A species scouting for a home: see [`Sim::waiting`].
#[derive(Clone, Copy, Debug)]
pub struct Waiting {
    pub species: usize,
    /// Where it would settle, or where to tend for it.
    pub col: usize,
    pub wait: Wait,
    /// Share of the scouting done, 0 to 1.
    pub progress: f64,
    /// The power that helps it most.
    pub power: Power,
}
use crate::world::{SEAFLOOR, SLOTS, World};

/// Zones along each side of a storm's block.
pub(crate) const STORM_BLOCK: usize = 12;

impl Sim {
    /// Food per season a candidate species could find in each column, or `None` for
    /// sunlight producers, which are never short of light.
    fn food_density(&self, s: usize) -> Option<Vec<f64>> {
        let def = &self.data.species[s];
        if def.role == Role::Producer && def.energy == Some(Energy::Light) {
            return None;
        }
        let n = self.data.species.len();
        let cols = self.world.columns.len();
        let lh = &self.local;
        if lh.sulfide[1].len() != cols {
            return Some(vec![0.0; cols]);
        }
        // Food over the last two seasons: this season so far, all of last season, and the
        // part of the season before that this season hasn't replaced yet. Checked every few
        // ticks, so it has to slide rather than jump when a season ends.
        let tps = self.data.world.ticks_per_season.max(1) as f64;
        let older = 1.0 - (self.tick % self.ticks_per_season()) as f64 / tps;
        let avg = |h: &[Vec<f64>; 2], now: &[f64], i: usize| {
            let cur = now.get(i).copied().unwrap_or(0.0);
            ((h[0][i] * older + h[1][i] + cur) * 0.5).max(0.0)
        };
        let st = &self.stats;
        let mut density = vec![0.0; cols];
        for (c, d) in density.iter_mut().enumerate() {
            *d = match def.role {
                Role::Producer | Role::SymbiontHost if def.energy == Some(Energy::Methane) => {
                    lh.methane[1]
                        .get(c)
                        .map_or(0.0, |_| avg(&lh.methane, &st.col_methane, c))
                        * def.efficiency
                }
                Role::Producer | Role::SymbiontHost => {
                    avg(&lh.sulfide, &st.col_sulfide, c) * def.efficiency
                }
                Role::Consumer => self.diets[s]
                    .iter()
                    .map(|&(f, p)| match f {
                        Food::Species(j) => {
                            if self.rules[j].state == SpeciesState::Established {
                                p * avg(&lh.production, &st.col_production, c * n + j)
                            } else {
                                0.0
                            }
                        }
                        Food::Detritus => p * avg(&lh.detritus, &st.col_detritus, c) * 0.05,
                        Food::Sulfide => p * avg(&lh.sulfide, &st.col_sulfide, c),
                    })
                    .sum(),
            };
        }
        Some(density)
    }

    /// Food a candidate species could count on per season in the best patch of the map
    /// (a square of `attraction_radius` around one column), and that patch's center column.
    /// Founders need a dense patch, so a well-tended corner beats a thin global average.
    pub fn food_supply_at(&self, s: usize) -> (f64, usize) {
        self.food_patch(s, self.data.world.tend_seasons > 0)
    }

    /// The best patch for a species' food; with `gate`, only patches Poseidon has tended.
    fn food_patch(&self, s: usize, gate: bool) -> (f64, usize) {
        let Some(density) = self.food_density(s) else {
            if !gate {
                return (f64::INFINITY, 0);
            }
            // Seaweeds and plankton drift in anywhere, but only take hold where Poseidon
            // has been working the sea.
            return self
                .world
                .columns
                .iter()
                .enumerate()
                .filter(|(_, c)| c.tended_ticks > 0)
                .max_by_key(|(_, c)| c.tended_ticks)
                .map_or((0.0, 0), |(i, _)| (f64::INFINITY, i));
        };
        let cols = self.world.columns.len();
        let r = self.data.world.attraction_radius;
        let mut best = (0.0, 0);
        let (w, h) = (self.world.width as i64, self.world.height as i64);
        let r = r as i64;
        for c in 0..cols {
            // Same order as `World::within`, without allocating for every column.
            let (x, y) = ((c % self.world.width) as i64, (c / self.world.width) as i64);
            let mut sum = 0.0;
            let mut tended = !gate;
            for ny in (y - r).max(0)..=(y + r).min(h - 1) {
                for nx in (x - r).max(0)..=(x + r).min(w - 1) {
                    let k = (ny * w + nx) as usize;
                    sum += density[k];
                    tended |= self.world.columns[k].tended_ticks > 0;
                }
            }
            if tended && sum > best.0 {
                best = (sum, c);
            }
        }
        best
    }

    /// Every species scouting the sea for a home, with what it waits on and where.
    /// Sorted with the nearest to arriving first.
    pub fn waiting(&self) -> Vec<Waiting> {
        let gate = self.data.world.tend_seasons > 0;
        let mut out = Vec::new();
        for s in 0..self.data.species.len() {
            if self.rules[s].state != SpeciesState::Eligible {
                continue;
            }
            let (supply, col) = self.food_supply_at(s);
            let progress =
                (self.rules[s].attraction / self.attraction_needed(s).max(1) as f64).min(1.0);
            let (col, wait) = if self.light_fed(s) {
                if gate && supply == 0.0 {
                    // Nothing tended yet: drifting spores need Poseidon's hand anywhere.
                    (self.home_col(), Wait::Tending)
                } else {
                    (col, Wait::Coming)
                }
            } else {
                let want = self.attraction_threshold(s).max(1e-12);
                let ratio = supply / want;
                if ratio >= 1.0 {
                    (col, Wait::Coming)
                } else {
                    // Richer food in water nobody tends? Then tending there is the answer.
                    let (wild, best) = if gate {
                        self.food_patch(s, false)
                    } else {
                        (0.0, col)
                    };
                    if wild > supply * 1.5 && wild > 0.0 {
                        (best, Wait::Tending)
                    } else if supply > 0.0 {
                        (col, Wait::Food(ratio))
                    } else {
                        continue; // No food anywhere yet: nothing to ask of the player.
                    }
                }
            };
            out.push(Waiting {
                species: s,
                col: self.livable_near(s, col),
                wait,
                progress,
                power: self.helping_power(s),
            });
        }
        out.sort_by(|a, b| {
            let key = |w: &Waiting| match w.wait {
                Wait::Coming => 2.0 + w.progress,
                Wait::Food(r) => 1.0 + r,
                Wait::Tending => 0.0,
            };
            key(b).total_cmp(&key(a))
        });
        out
    }

    /// The column nearest `col` within the attraction patch where species `s` can live in
    /// some band, so a bubble for twilight fish doesn't sit over a shallow shelf. `col` itself
    /// if nothing in the patch fits right now.
    fn livable_near(&self, s: usize, col: usize) -> usize {
        let fits = |c: usize| {
            (0..crate::world::SLOTS).any(|k| {
                let cell = World::cell_index(c, k);
                self.world.cells[cell].exists && self.suitable(cell, s)
            })
        };
        if fits(col) {
            return col;
        }
        let r = self.data.world.attraction_radius;
        self.world
            .within(col, r)
            .into_iter()
            .filter(|&(c, _)| fits(c))
            .min_by_key(|&(_, d)| d)
            .map_or(col, |(c, _)| c)
    }

    fn light_fed(&self, s: usize) -> bool {
        let def = &self.data.species[s];
        def.role == Role::Producer && def.energy == Some(Energy::Light)
    }

    /// The power that most helps a species' food: earth-shake for vent and seep life,
    /// stirring (which feeds plankton and the grazers above them) for everything else.
    pub fn helping_power(&self, s: usize) -> Power {
        let def = &self.data.species[s];
        let chemo = matches!(def.energy, Some(Energy::Sulfide | Energy::Methane))
            || def.role == Role::Consumer
                && self.diets[s].iter().any(|&(f, _)| match f {
                    Food::Sulfide => true,
                    Food::Species(j) => matches!(
                        self.data.species[j].energy,
                        Some(Energy::Sulfide | Energy::Methane)
                    ),
                    Food::Detritus => false,
                });
        if chemo {
            Power::EarthShake
        } else {
            Power::StirCurrents
        }
    }

    /// Food supply in the best patch (see [`Sim::food_supply_at`]).
    pub fn food_supply(&self, s: usize) -> f64 {
        self.food_supply_at(s).0
    }

    /// Average seasonal surplus of a species over the last two seasons.
    pub fn surplus(&self, s: usize) -> f64 {
        let h = self.rules[s].surplus_history;
        ((h[0] + h[1]) / 2.0).max(0.0)
    }

    /// Seasons of good food a species needs before founders arrive.
    pub fn attraction_needed(&self, s: usize) -> u32 {
        let wc = &self.data.world;
        let tier = (self.data.species[s].tier as usize).min(TIERS - 1);
        match wc.tier_attraction_seasons[tier] {
            0 => wc.attraction_seasons,
            n => n,
        }
    }

    /// How much food this species wants before it comes, relative to the usual threshold.
    /// From the species data, or a fixed per-species value between 0.7 and 1.4.
    pub fn species_attraction(&self, s: usize) -> f64 {
        let def = &self.data.species[s];
        def.attraction
            .unwrap_or_else(|| 0.7 + 0.7 * (id_hash(&def.id) % 1000) as f64 / 999.0)
    }

    /// Food in the best patch that draws founders of this species (per season).
    pub fn attraction_threshold(&self, s: usize) -> f64 {
        let wc = &self.data.world;
        let tier = (self.data.species[s].tier as usize).min(TIERS - 1);
        wc.attraction_multiple
            * wc.tier_attraction_multiple[tier]
            * self.species_attraction(s)
            * self.founder_needs(s)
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
        let seeps = self.world.any_seep_active();
        // Sulfide comes from active vents, feeding whale falls, or from seeps once methane-eaters are turning
        // methane into sulfide there.
        let cfg = &self.data.endgames.whale_fall;
        let tps = self.data.world.ticks_per_season;
        let sulfide = self.world.vents.iter().any(|v| v.active)
            || self.world.carcasses.iter().any(|c| c.feeding(cfg, tps))
            || (seeps
                && self.data.species.iter().enumerate().any(|(j, o)| {
                    o.energy == Some(Energy::Methane)
                        && o.role == Role::Producer
                        && self.rules[j].state == SpeciesState::Established
                }));
        let food_ok = match (def.role, def.energy) {
            (Role::Producer, Some(Energy::Light)) => true,
            (Role::Producer | Role::SymbiontHost, Some(Energy::Methane)) => seeps,
            (Role::Producer | Role::SymbiontHost, _) => sulfide,
            (Role::Consumer, _) => self.diets[s].iter().any(|&(f, _)| match f {
                Food::Species(j) => self.rules[j].state == SpeciesState::Established,
                Food::Detritus => self.data.species.iter().enumerate().any(|(j, o)| {
                    o.branch == def.branch && self.rules[j].state == SpeciesState::Established
                }),
                Food::Sulfide => sulfide,
            }),
        };
        food_ok && self.tier_gate_open(s) && self.any_suitable_cell(s)
    }

    /// Tell the player, once, when a settled species is on course to crash within a few
    /// seasons. Called before this season's total joins the record.
    fn warn_if_shrinking(&mut self, s: usize, total: f64) {
        // Blooms rise and fall with the seasons, so only a species smaller than it was this
        // time last year is in real trouble.
        let h = &self.rules[s].history;
        if h.len() < 4 {
            return;
        }
        let (prev, year_ago) = (h[h.len() - 1], h[h.len() - 4]);
        if prev <= 0.0 || year_ago <= 0.0 {
            return;
        }
        let trend = total / prev - 1.0;
        let yearly = total / year_ago - 1.0;
        if yearly >= 0.0 {
            self.diag.warned[s] = false;
            return;
        }
        const WARN_SEASONS: u32 = 4;
        if self.diag.warned[s] || trend > -0.1 || yearly > -0.25 {
            return;
        }
        if let Some(seasons) = self.seasons_left(s, total, trend)
            && seasons <= WARN_SEASONS
        {
            let cause = self.cause_from(s, &self.diag.last[s]);
            // Dying back from overcrowding, or out of season, sorts itself out.
            if matches!(cause, Some(Cause::Crowding | Cause::OffSeason)) {
                return;
            }
            self.diag.warned[s] = true;
            self.events.push(SimEvent::Shrinking {
                species: s,
                cause,
                seasons,
            });
        }
    }

    /// Big animals only come to a sea that already has the tier below them: a species of
    /// tier `WorldConfig::tier_gate` or higher needs some species one tier down, on its own
    /// route, settled first. Without this, whales would turn up as soon as there was enough
    /// krill, and a walrus in the far north would open the way for sea lions down the coast.
    pub fn tier_gate_open(&self, s: usize) -> bool {
        let gate = self.data.world.tier_gate;
        let tier = self.data.species[s].tier;
        let route = self.data.species[s].branch.route();
        if gate == 0 || tier < gate {
            return true;
        }
        self.data.species.iter().enumerate().any(|(j, o)| {
            o.tier + 1 == tier
                && o.branch.route() == route
                && self.rules[j].state == SpeciesState::Established
        })
    }

    /// Spots of local habitat a species is tied to: active vents for vent species, active
    /// seeps for seep species, and feeding whale falls for whale-fall species.
    fn habitat_spots(&self, def: &SpeciesDef) -> Vec<usize> {
        let mut spots = Vec::new();
        if def.needs_vent_within.is_some() {
            spots.extend(self.world.vents.iter().filter(|v| v.active).map(|v| v.col));
        }
        if def.needs_seep_within.is_some() {
            spots.extend(
                self.world
                    .seeps
                    .iter()
                    .zip(&self.world.seep_active)
                    .filter(|(_, on)| **on)
                    .map(|(&c, _)| c),
            );
        }
        if def.needs_fall_within.is_some() {
            let cfg = &self.data.endgames.whale_fall;
            let tps = self.data.world.ticks_per_season;
            spots.extend(
                self.world
                    .carcasses
                    .iter()
                    .filter(|c| c.feeding(cfg, tps))
                    .map(|c| c.col),
            );
        }
        spots.sort_unstable();
        spots.dedup();
        spots
    }

    /// Settled species that live only around vents, seeps or whale falls reach new, empty
    /// ones. In the real sea, microbes coat a new vent within weeks and animal larvae ride
    /// deep currents to it within a year or two, even from hundreds of kilometres away.
    /// Without this a species settled at one vent would never reach a vent Poseidon opens
    /// across the map: microbes don't swim, and larvae only reach a few columns.
    ///
    /// For each empty spot, a species counts seasons with enough food there (the same test
    /// as founders use) and comes after `spread_seasons` of them, plus a delay for distance
    /// for animals. A lean season costs one.
    pub(crate) fn spread_to_new_spots(&mut self) {
        let wc = self.data.world.clone();
        let n = self.data.species.len();
        let width = self.world.width;
        let mut alive_spots: Vec<(usize, usize)> = Vec::new();
        for s in 0..n {
            if self.rules[s].state != SpeciesState::Established {
                continue;
            }
            let def = self.data.species[s].clone();
            let reach = [
                def.needs_vent_within,
                def.needs_seep_within,
                def.needs_fall_within,
            ]
            .into_iter()
            .flatten()
            .max();
            let Some(reach) = reach else { continue };
            let spots = self.habitat_spots(&def);
            if spots.is_empty() {
                continue;
            }
            let Some(density) = self.food_density(s) else {
                continue;
            };
            // A spot counts as taken when the species lives anywhere within its reach of it.
            let near = reach as i32 + 1;
            let mut lives = self.columns_with(s);
            let tier = (def.tier as usize).min(TIERS - 1);
            let need_food =
                wc.attraction_multiple * wc.tier_attraction_multiple[tier] * self.founder_needs(s);
            for spot in spots {
                let around = self.world.within(spot, near);
                if around.iter().any(|&(c, _)| lives[c]) {
                    continue;
                }
                if !around
                    .iter()
                    .any(|&(c, _)| (0..SLOTS).any(|k| self.suitable(World::cell_index(c, k), s)))
                {
                    continue;
                }
                alive_spots.push((spot, s));
                let food: f64 = self
                    .world
                    .within(spot, wc.attraction_radius)
                    .iter()
                    .map(|&(c, _)| density[c])
                    .sum();
                let i = match self.spreading.iter().position(|e| e.0 == spot && e.1 == s) {
                    Some(i) => i,
                    None => {
                        self.spreading.push((spot, s, 0));
                        self.spreading.len() - 1
                    }
                };
                let count = &mut self.spreading[i].2;
                *count = if food >= need_food {
                    *count + 1
                } else {
                    count.saturating_sub(1)
                };
                let mut wait = wc.spread_seasons[tier].max(1);
                if def.tier >= 2 && wc.spread_zones_per_season > 0 {
                    let (x, y) = (spot % width, spot / width);
                    let dist = lives
                        .iter()
                        .enumerate()
                        .filter(|(_, l)| **l)
                        .map(|(c, _)| x.abs_diff(c % width).max(y.abs_diff(c / width)))
                        .min()
                        .unwrap_or(0) as u32;
                    wait += (dist / wc.spread_zones_per_season).min(wc.spread_max_distance_seasons);
                }
                if *count >= wait
                    && let Some(col) = self.place_founders(s, def.founder_biomass, Some(spot))
                {
                    self.spreading.swap_remove(i);
                    alive_spots.retain(|e| *e != (spot, s));
                    self.events.push(SimEvent::Spread { species: s, col });
                    // Founders may cover the next spot in a cluster too.
                    lives = self.columns_with(s);
                }
            }
        }
        // Forget spots that closed, filled up or went cold.
        self.spreading
            .retain(|&(spot, s, _)| alive_spots.contains(&(spot, s)));
    }

    /// Which columns hold any of species `s`.
    fn columns_with(&self, s: usize) -> Vec<bool> {
        (0..self.world.columns.len())
            .map(|c| (0..SLOTS).any(|k| self.world.pop(World::cell_index(c, k), s) > 0.0))
            .collect()
    }

    /// Put `amount` of species `s` into its best cells (up to 4), by food score.
    pub(crate) fn place_founders(
        &mut self,
        s: usize,
        amount: f64,
        patch: Option<usize>,
    ) -> Option<usize> {
        let def = self.data.species[s].clone();
        let r = self.data.world.attraction_radius + 1;
        let in_patch: Option<Vec<bool>> = patch.map(|center| {
            let mut v = vec![false; self.world.columns.len()];
            for (k, _) in self.world.within(center, r) {
                v[k] = true;
            }
            v
        });
        // Founders avoid surface cells that will be too cold in winter (or too hot in summer,
        // heat waves aside). If nowhere qualifies they take their chances.
        let offs = self.data.seasons.surface_temp_offset;
        let now = offs[self.season().index()];
        let (lo_off, hi_off) = offs
            .iter()
            .fold((f64::MAX, f64::MIN), |(a, b), &o| (a.min(o), b.max(o)));
        let year_round = |c: usize| {
            if !c.is_multiple_of(SLOTS) {
                return true;
            }
            let t = self.world.cells[c].temperature - now;
            // Open water never cools below freezing, however hard winter bites.
            (t + lo_off).max(crate::defs::SEAWATER_FREEZING) >= def.temp_range.0
                && t + hi_off <= def.temp_range.1
        };
        let any_year_round = (0..self.world.n_cells())
            .filter(|&c| in_patch.as_ref().is_none_or(|v| v[c / SLOTS]))
            .any(|c| self.suitable(c, s) && year_round(c));
        let mut cands: Vec<(usize, f64)> = (0..self.world.n_cells())
            .filter(|&c| in_patch.as_ref().is_none_or(|v| v[c / SLOTS]))
            .filter(|&c| self.suitable(c, s))
            .filter(|&c| !any_year_round || year_round(c))
            .map(|c| {
                let env = &self.world.cells[c];
                let score = match (def.role, def.energy) {
                    // Seaweeds and corals settle where the water suits them best all year.
                    (Role::Producer, Some(Energy::Light)) if def.max_depth.is_some() => {
                        // Compare the cell's yearly mean (not this season's) with the middle of
                        // the species' range, so summer peaks don't cook new arrivals.
                        let offs = &self.data.seasons.surface_temp_offset;
                        let mean_off = offs.iter().sum::<f64>() / 4.0;
                        let yearly = env.temperature - offs[self.season().index()] + mean_off;
                        let mid = (def.temp_range.0 + def.temp_range.1) * 0.5;
                        -(yearly - mid).abs()
                    }
                    (Role::Producer, Some(Energy::Light)) => env.nitrate + env.silica * 0.1,
                    (Role::Producer, Some(Energy::Methane))
                    | (Role::SymbiontHost, Some(Energy::Methane)) => env.methane,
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

    #[allow(clippy::needless_range_loop)]
    /// Arrival and settling, judged continuously. Each species is looked at on its own beat
    /// (every `attraction_check_ticks`), and a newcomer is judged a season at a time counted
    /// from its own arrival, so species fed by the same prey don't all turn up together.
    pub(crate) fn arrivals_step(&mut self) {
        let n = self.data.species.len();
        let wc = &self.data.world;
        let stride = wc.attraction_check_ticks.max(1) as u64;
        let tps = self.ticks_per_season();
        let dt = stride as f64 / tps as f64;
        let (rich, radius, cooldown) = (
            wc.attraction_rich_ratio.max(1.01).ln(),
            wc.attraction_radius,
            wc.failure_cooldown_seasons,
        );
        let mut totals: Option<Vec<f64>> = None;
        for s in 0..n {
            match self.rules[s].state {
                SpeciesState::Locked | SpeciesState::Eligible => {
                    let id = id_hash(&self.data.species[s].id);
                    if !(self.tick + (id >> 32)).is_multiple_of(stride) {
                        continue;
                    }
                    if !self.eligible(s) {
                        self.rules[s].state = SpeciesState::Locked;
                        self.rules[s].attraction = 0.0;
                        continue;
                    }
                    self.rules[s].state = SpeciesState::Eligible;
                    let (supply, center) = self.food_supply_at(s);
                    // With tending on, even light-fed producers settle only in tended water.
                    let gate = self.data.world.tend_seasons > 0;
                    let patch = (supply.is_finite() || gate).then_some(center);
                    let pick = self.species_attraction(s);
                    // Seasons this check is worth, per season: three quarters for a patch with
                    // just enough food, up to one and a half for a rich one. Light-fed producers
                    // have no food to wait for and go at their own pace.
                    let ratio = if supply.is_finite() {
                        supply / self.attraction_threshold(s).max(1e-12)
                    } else {
                        f64::INFINITY
                    };
                    let rate = if !supply.is_finite() {
                        1.0 / pick.max(0.1)
                    } else if ratio >= 1.0 {
                        0.75 + 0.75 * (ratio.ln() / rich).min(1.0)
                    } else {
                        // A lean spell sets the scouts back, by up to two seasons per season
                        // when there's no food at all, but does not erase all progress.
                        -2.0 * (1.0 - ratio)
                    };
                    if rate < 0.0 {
                        let r = &mut self.rules[s];
                        r.attraction = (r.attraction + dt * rate).max(0.0);
                    } else {
                        self.rules[s].attraction += dt * rate;
                        // Larvae navigate partly by sound: a singing reef draws them twice as fast.
                        if patch.is_some_and(|c| {
                            self.world
                                .within(c, radius)
                                .iter()
                                .any(|&(k, _)| self.world.columns[k].song_ticks > 0)
                        }) {
                            self.rules[s].attraction += dt * rate;
                        }
                    }
                    let founders = self.data.species[s].founder_biomass;
                    if self.rules[s].attraction >= self.attraction_needed(s) as f64
                        && let Some(col) = self.place_founders(s, founders, patch)
                    {
                        let r = &mut self.rules[s];
                        r.state = SpeciesState::Establishing { seasons_ok: 0 };
                        r.attraction = 0.0;
                        r.arrived_tick = self.tick;
                        self.events.push(SimEvent::Arrived { species: s, col });
                    }
                }
                SpeciesState::Establishing { seasons_ok } => {
                    let since = self.tick.saturating_sub(self.rules[s].arrived_tick);
                    if since == 0 || !since.is_multiple_of(tps) {
                        continue;
                    }
                    let total = totals.get_or_insert_with(|| self.world.totals())[s];
                    let def = &self.data.species[s];
                    if total >= def.mvp {
                        let ok = seasons_ok + 1;
                        if ok >= def.establish_seasons {
                            let r = &mut self.rules[s];
                            let returned = r.recolonizing;
                            r.state = SpeciesState::Established;
                            r.recolonizing = false;
                            r.collapsed = false;
                            self.events.push(SimEvent::Established { species: s });
                            if returned {
                                self.events.push(SimEvent::Returned { species: s });
                            }
                        } else {
                            self.rules[s].state = SpeciesState::Establishing { seasons_ok: ok };
                        }
                    } else {
                        for c in 0..self.world.n_cells() {
                            let b = self.world.pop(c, s);
                            self.world.cells[c].detritus += b;
                            *self.world.pop_mut(c, s) = 0.0;
                        }
                        if let Some(t) = totals.as_mut() {
                            t[s] = 0.0;
                        }
                        self.rules[s].state = SpeciesState::Cooldown {
                            seasons_left: cooldown,
                        };
                        self.events.push(SimEvent::FailedToEstablish { species: s });
                    }
                }
                SpeciesState::Established | SpeciesState::Cooldown { .. } => {}
            }
        }
    }

    #[allow(clippy::needless_range_loop)]
    pub(crate) fn season_end(&mut self) {
        let n = self.data.species.len();
        let wc = self.data.world.clone();
        self.diag.ensure(n);
        self.diag.roll();
        self.whale_deaths();

        // Local history for attraction.
        let lh = &mut self.local;
        for (hist, now) in [
            (&mut lh.production, &self.stats.col_production),
            (&mut lh.detritus, &self.stats.col_detritus),
            (&mut lh.sulfide, &self.stats.col_sulfide),
            (&mut lh.methane, &self.stats.col_methane),
            (&mut lh.bloom, &self.stats.col_bloom),
        ] {
            hist[0] = std::mem::take(&mut hist[1]);
            hist[1] = now.clone();
            if hist[0].len() != hist[1].len() {
                hist[0] = hist[1].clone();
            }
        }
        // Surplus history: gross production is what predators could intercept.
        for s in 0..n {
            let surplus = self.stats.production[s];
            let h = &mut self.rules[s].surplus_history;
            h[0] = h[1];
            h[1] = surplus;
        }

        // Species states. Totals up front in one pass: a species' own changes below don't
        // touch any other species' total.
        let totals = self.world.totals();
        for s in 0..n {
            let total = totals[s];
            let def = &self.data.species[s];
            let state = self.rules[s].state;
            match state {
                // Arrival and settling are judged continuously in `arrivals_step`.
                SpeciesState::Locked
                | SpeciesState::Eligible
                | SpeciesState::Establishing { .. } => {}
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
                        self.rules[s].attraction = 0.0;
                        self.events.push(SimEvent::Recolonizing { species: s });
                    } else if total < def.mvp {
                        if !self.rules[s].collapsed {
                            self.rules[s].collapsed = true;
                            let penalty = self.rules[s].last_glory * wc.collapse_penalty;
                            self.glory = (self.glory - penalty).max(0.0);
                            let cause = self.cause_from(s, &self.diag.last[s]);
                            self.events.push(SimEvent::Collapsed { species: s, cause });
                        }
                        self.diag.warned[s] = false;
                    } else {
                        self.rules[s].collapsed = false;
                        self.warn_if_shrinking(s, total);
                    }
                }
            }
            let hist = &mut self.rules[s].history;
            hist.push(total);
            if hist.len() > 20 {
                hist.remove(0);
            }
        }

        self.spread_to_new_spots();
        self.wander_launch();

        // Glory.
        let totals = self.world.totals();
        let mut earned = wc.glory_tithe;
        let mut count = 0.0;
        for s in 0..n {
            if self.rules[s].state != SpeciesState::Established {
                self.rules[s].last_glory = 0.0;
                continue;
            }
            let def = &self.data.species[s];
            let health = (totals[s] / (wc.glory_health_mvp_multiple * def.mvp)).min(1.0);
            let g = def.glory * 2f64.powi(def.tier as i32 - 1) * health;
            self.rules[s].last_glory = g;
            earned += g;
            count += 1.0;
        }
        earned += wc.glory_per_species * count;
        self.glory += earned;

        // Events for the coming season, rolled a season ahead so Proteus can foresee them.
        let next = self.season();
        let storm_ticks = self.data.events.storm_ticks;
        let weather = match self.forecast.take() {
            Some(w) => w,
            None => self.roll_weather(next),
        };
        let after = Season::from_index(next.index() + 1);
        let coming = self.roll_weather(after);
        // Triton reads the sky a season ahead, so the player has time to answer trouble.
        if coming.heatwave {
            self.events.push(SimEvent::HeatWaveComing);
        }
        if let Some(col) = coming.dead_zone {
            self.events.push(SimEvent::DeadZoneComing { col });
        }
        self.forecast = Some(coming);
        self.heatwave = weather.heatwave;
        if weather.heatwave {
            self.events.push(SimEvent::HeatWave);
        }
        if let Some(col) = weather.dead_zone {
            let ticks = self.data.events.dead_zone_ticks;
            let mut formed = false;
            for (c, _) in self.world.within(col, 1) {
                let k = &mut self.world.columns[c];
                // Water that is being stirred keeps its oxygen.
                if k.stir_ticks == 0 && k.tide_ticks == 0 && k.storm_ticks == 0 {
                    k.stale_ticks = ticks;
                    formed = true;
                }
            }
            if formed {
                self.events.push(SimEvent::DeadZone { col });
            }
        }
        // Storms strike 12 x 12-zone blocks (the quarters of the classic map), each with
        // its own chance, so a bigger map sees more storms but each stays the same size.
        let (w, h) = (self.world.width, self.world.height);
        let (bw, bh) = (w.div_ceil(STORM_BLOCK), h.div_ceil(STORM_BLOCK));
        let mut first_storm = None;
        for block in 0..bw * bh {
            if weather.storms.get(block).copied().unwrap_or(false) {
                let (bx, by) = (block % bw, block / bw);
                let (x0, y0) = (bx * w / bw, by * h / bh);
                let (x1, y1) = ((bx + 1) * w / bw, (by + 1) * h / bh);
                let mut hit = false;
                for y in y0..y1 {
                    for x in x0..x1 {
                        let col = self.world.col_index(x, y);
                        let c = &mut self.world.columns[col];
                        // Halcyon days: Aeolus keeps the wind off these zones.
                        if c.calm_ticks == 0 {
                            c.storm_ticks = storm_ticks;
                            hit = true;
                        }
                    }
                }
                if hit {
                    first_storm.get_or_insert(self.world.col_index((x0 + x1) / 2, (y0 + y1) / 2));
                }
            }
        }
        // One word from Triton per season, however many storms.
        if let Some(col) = first_storm {
            self.events.push(SimEvent::Storm { col });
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

/// A stable hash of a species id (FNV-1a), the same on every platform and run. Gives each
/// species its own appetite and its own beat for arrival checks.
pub(crate) fn id_hash(id: &str) -> u64 {
    id.bytes().fold(0xcbf2_9ce4_8422_2325, |h, b| {
        (h ^ b as u64).wrapping_mul(0x0100_0000_01b3)
    })
}
