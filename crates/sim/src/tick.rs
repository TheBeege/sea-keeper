//! The per-tick pipeline. See the technical design, section 5.

use crate::defs::*;
use crate::engine::{Food, Sim, SimEvent};
use crate::world::{SEAFLOOR, SLOTS, World};

impl Sim {
    /// Season, light, temperature, vents, sulfide.
    pub(crate) fn environment_step(&mut self) {
        let season = self.season().index();
        let seasons = self.data.seasons.clone();
        let wc = self.data.world.clone();
        let ev = self.data.events.clone();
        let tps = wc.ticks_per_season;

        // Columns: upwelling and clarity.
        let width = self.world.width;
        let wind = self.wind;
        if let Some(w) = &mut self.wind {
            w.ticks = w.ticks.saturating_sub(1);
            if w.ticks == 0 {
                self.wind = None;
            }
        }
        let polar_w: Vec<f64> = (0..self.world.columns.len())
            .map(|c| polar_weight(&wc, &self.world, c))
            .collect();
        let freezing = season == Season::Autumn.index() || season == Season::Winter.index();
        self.flow
            .fit(self.world.cells.len(), self.world.columns.len());
        for (i, col) in self.world.columns.iter_mut().enumerate() {
            let mut up = wc.upwelling_base + seasons.mixing[season];
            let normal = up;
            // As sea ice forms it squeezes out salty brine, which sinks and stirs the water.
            if freezing && let Some(p) = &wc.polar {
                up += p.freeze_mixing * polar_w[i];
            }
            if col.stir_ticks > 0 {
                up += col.stir_bonus;
                col.stir_ticks -= 1;
            }
            if col.tide_ticks > 0 {
                up += col.tide_bonus;
                col.tide_ticks -= 1;
            }
            // Wind along a coast pushes surface water offshore and deep water rises to
            // replace it (Ekman transport); the far side gets the opposite.
            if let Some(w) = wind {
                let west = i % width < width / 2;
                up += if west == w.west {
                    w.strength
                } else {
                    -0.5 * w.strength
                };
            }
            col.song_ticks = col.song_ticks.saturating_sub(1);
            // Mixing brings oxygen down and clears a dead zone.
            if col.stir_ticks > 0 || col.tide_ticks > 0 || col.storm_ticks > 0 {
                col.stale_ticks = 0;
            }
            col.stale_ticks = col.stale_ticks.saturating_sub(1);
            col.tended_ticks = col.tended_ticks.saturating_sub(1);
            if col.heat_ticks > 0 {
                col.heat_ticks -= 1;
                if col.heat_ticks == 0 {
                    col.heat_bonus = 0.0;
                }
            }
            if col.calm_ticks > 0 {
                col.calm_ticks -= 1;
                col.storm_ticks = 0;
            }
            col.clarity = 1.0;
            if col.storm_ticks > 0 {
                up += ev.storm_mixing;
                col.clarity = ev.storm_clarity;
                col.storm_ticks -= 1;
            }
            col.upwelling = up.clamp(0.0, 2.0);
            // Sinking water shows as negative flow (the far side of a wind).
            self.flow.vertical[i] = if up < 0.0 {
                up.max(-2.0)
            } else {
                col.upwelling
            };
            let brine = if freezing && let Some(p) = &wc.polar {
                p.freeze_mixing * polar_w[i]
            } else {
                0.0
            };
            self.flow.extra_up[i] = col.upwelling - normal - brine;
        }

        // Vents age and wane.
        let mut changed = false;
        for v in self
            .world
            .vents
            .iter_mut()
            .filter(|v| v.active && !v.serpentine)
        {
            v.age += 1;
            let left = v.remaining_ticks();
            let wane = wc.vent_wane_seasons * tps;
            if left == 0 {
                v.active = false;
                v.output = 0.0;
                changed = true;
                self.events.push(SimEvent::VentDied { col: v.col });
            } else if left <= wane {
                v.output = left as f64 / wane as f64;
                if !v.warned {
                    v.warned = true;
                    self.events.push(SimEvent::VentWaning { col: v.col });
                }
            }
        }
        if changed {
            self.world.recompute_vent_distance();
        }

        // Temperature and light per cell.
        let heat = if self.heatwave { ev.heatwave_temp } else { 0.0 };
        let (north, south) = wc.latitude_temp;
        let h = self.world.height.max(2) as f64;
        let lat: Vec<f64> = (0..self.world.columns.len())
            .map(|c| {
                let y = (c / self.world.width) as f64 / (h - 1.0);
                north + (south - north) * y
            })
            .collect();
        let mean_off = seasons.surface_temp_offset.iter().sum::<f64>() / 4.0;
        #[allow(clippy::needless_range_loop)]
        for col in 0..self.world.columns.len() {
            let clarity = self.world.columns[col].clarity;
            let deepest = self.world.deepest_water_slot(col).unwrap_or(0);
            for slot in 0..SLOTS {
                let cell = World::cell_index(col, slot);
                if !self.world.cells[cell].exists {
                    continue;
                }
                let base_slot = if slot == SEAFLOOR { deepest } else { slot };
                let mut t = wc.band_temperature[base_slot];
                if base_slot == 0 {
                    let k = &self.world.columns[col];
                    // Cold water rising from below: Poseidon's stirring cools the surface.
                    let lifted = if k.stir_ticks > 0 { k.stir_bonus } else { 0.0 }
                        + if k.tide_ticks > 0 { k.tide_bonus } else { 0.0 };
                    t += seasons.surface_temp_offset[season] + heat + lat[col] + k.heat_bonus
                        - ev.upwelling_cooling * lifted;
                } else if base_slot == 1 {
                    t += lat[col] * 0.5;
                }
                // Warm or cold water brought by currents (sunlit and twilight bands only).
                if slot < 2 {
                    t += self.flow.heat[cell];
                }
                // The polar sea: cold, buffered by ice, dark in winter.
                let w = polar_w[col];
                if w > 0.0
                    && let Some(p) = &wc.polar
                {
                    // Ice and meltwater soak up warm water arriving on the current.
                    if slot < 2 {
                        self.flow.heat[cell] *= 1.0 - w;
                    }
                    if base_slot == 0 {
                        let cold = p.surface_temp
                            + (seasons.surface_temp_offset[season] - mean_off) * p.season_swing
                            + self.world.columns[col].heat_bonus;
                        t = t + (cold - t) * w;
                        t = t.max(SEAWATER_FREEZING);
                    } else if base_slot == 1 {
                        t += (p.twilight_temp - t) * w;
                    }
                }
                let env = &mut self.world.cells[cell];
                env.temperature = t;
                env.light = if slot == 0 {
                    seasons.light[season] * clarity
                } else {
                    0.0
                };
            }
            if let Some(p) = &wc.polar {
                let surface = World::cell_index(col, 0);
                let w = polar_w[col];
                let ice = w > 0.0
                    && self.world.cells[surface].exists
                    && self.world.cells[surface].temperature <= p.ice_temp;
                self.world.columns[col].ice = ice;
                let env = &mut self.world.cells[surface];
                if season == Season::Winter.index() {
                    env.light *= 1.0 - p.polar_night * w;
                }
                if ice {
                    env.light *= p.ice_light;
                }
            }
        }

        // Vent heat, sulfide and iron.
        let vents: Vec<(usize, f64)> = self
            .world
            .vents
            .iter()
            .filter(|v| v.active)
            .map(|v| (v.col, v.output))
            .collect();
        // Heat doesn't stack: the scalding water stays within a few metres of each chimney,
        // so a zone takes the hottest single vent's heat. Sulfide does add up, which makes a
        // cluster of vents richer than one alone (as in real vent fields).
        let mut heat_at: Vec<(usize, f64)> = Vec::new();
        for (vcol, out) in vents {
            for (c, d) in self.world.within(vcol, 1) {
                let floor = World::cell_index(c, SEAFLOOR);
                let (heat, share) = if d == 0 {
                    (wc.vent_heat_center, 1.0)
                } else {
                    (wc.vent_heat_neighbor, wc.sulfide_neighbor_share)
                };
                match heat_at.iter_mut().find(|h| h.0 == floor) {
                    Some(h) => h.1 = h.1.max(heat * out),
                    None => heat_at.push((floor, heat * out)),
                }
                let env = &mut self.world.cells[floor];
                let added = wc.sulfide_per_output * out * share;
                env.sulfide += added;
                self.stats.sulfide_produced += added;
                self.stats.col_sulfide[floor / SLOTS] += added;
                if d == 0 {
                    env.iron += wc.vent_iron * out;
                }
            }
            if let Some(slot) = self.world.deepest_water_slot(vcol) {
                let cell = World::cell_index(vcol, slot);
                self.world.cells[cell].sulfide += wc.sulfide_per_output * out * wc.plume_share;
                self.world.cells[cell].iron += wc.vent_iron * out * wc.plume_share;
            }
        }
        for (floor, heat) in heat_at {
            self.world.cells[floor].temperature += heat;
        }
        // Cold seeps: a slow, steady leak of methane that never runs out.
        for i in 0..self.world.seeps.len() {
            if !self.world.seep_active[i] {
                continue;
            }
            let scol = self.world.seeps[i];
            for (c, d) in self.world.within(scol, 1) {
                let floor = World::cell_index(c, SEAFLOOR);
                let added = wc.seep_methane * if d == 0 { 1.0 } else { 1.0 / 3.0 };
                self.world.cells[floor].methane += added;
                self.stats.col_methane[c] += added;
            }
        }
        self.carcass_step();
        for env in &mut self.world.cells {
            env.sulfide *= 1.0 - wc.sulfide_decay;
            env.methane *= 1.0 - wc.methane_decay;
        }
        self.rebuild_suitability();
    }

    /// Deep relaxation, upwelling, detritus sinking and advection by currents.
    pub(crate) fn water_step(&mut self) {
        let wc = self.data.world.clone();
        let n = self.world.n_species;
        let w = &mut self.world;

        for col in 0..w.columns.len() {
            // Deep water and seafloor relax toward the deep baseline.
            for slot in 1..SLOTS {
                let env = &mut w.cells[World::cell_index(col, slot)];
                if !env.exists {
                    continue;
                }
                env.nitrate += wc.deep_relax_rate * (wc.deep_nitrate - env.nitrate);
                env.iron += wc.deep_relax_rate * (wc.deep_iron - env.iron);
                env.silica += wc.deep_relax_rate * (wc.deep_silica - env.silica);
            }
            // Upwelling lifts nutrients one water band at a time.
            let up = w.columns[col].upwelling;
            // On the shelf there is no deep band below the surface: the upwelled water comes
            // from offshore deep water instead (coastal upwelling, as off California and Peru).
            let surface = World::cell_index(col, 0);
            if w.cells[surface].exists && !w.cells[World::cell_index(col, 1)].exists {
                let k = up * wc.upwelling_flux * wc.coastal_upwelling;
                let e = &mut w.cells[surface];
                e.nitrate += (k * (wc.deep_nitrate - e.nitrate)).max(0.0);
                e.iron += (k * (wc.deep_iron - e.iron)).max(0.0);
                e.silica += (k * (wc.deep_silica - e.silica)).max(0.0);
            }
            for slot in (0..SEAFLOOR - 1).rev() {
                let (a, b) = (
                    World::cell_index(col, slot),
                    World::cell_index(col, slot + 1),
                );
                if !w.cells[a].exists || !w.cells[b].exists {
                    continue;
                }
                let k = up * wc.upwelling_flux;
                let (lo, hi) = (w.cells[a], w.cells[b]);
                let fx = |l: f64, h: f64| (k * (h - l)).max(0.0);
                let (dn, di, ds) = (
                    fx(lo.nitrate, hi.nitrate),
                    fx(lo.iron, hi.iron),
                    fx(lo.silica, hi.silica),
                );
                w.cells[a].nitrate += dn;
                w.cells[a].iron += di;
                w.cells[a].silica += ds;
                w.cells[b].nitrate -= dn;
                w.cells[b].iron -= di;
                w.cells[b].silica -= ds;
            }
            // Detritus sinks, processed bottom-up so nothing moves twice.
            for slot in (0..SEAFLOOR).rev() {
                let a = World::cell_index(col, slot);
                if !w.cells[a].exists {
                    continue;
                }
                let below = World::cell_index(col, w.slot_below(col, slot));
                let moved = w.cells[a].detritus * wc.detritus_sink;
                w.cells[a].detritus -= moved;
                w.cells[below].detritus += moved;
            }
        }

        // Advection in the sunlit band (full speed) and twilight band (half speed).
        let drifters: Vec<usize> = (0..n)
            .filter(|&s| self.data.species[s].movement == Movement::Drifter)
            .collect();
        for (slot, speed) in [(0usize, 1.0f64), (1, 0.5)] {
            let mut d_env = vec![(0.0f64, 0.0f64, 0.0f64, 0.0f64); w.columns.len()];
            let mut d_pop = vec![0.0f64; w.columns.len() * n];
            for col in 0..w.columns.len() {
                let cell = World::cell_index(col, slot);
                if !w.cells[cell].exists {
                    continue;
                }
                let (cx, cy) = w.columns[col].current;
                let (x, y) = w.col_xy(col);
                let targets = [
                    (cx.signum() as i64, 0i64, cx.abs()),
                    (0i64, cy.signum() as i64, cy.abs()),
                ];
                for (dx, dy, mag) in targets {
                    let f = wc.current_speed * speed * mag;
                    if f <= 0.0 {
                        continue;
                    }
                    let (nx, ny) = (x as i64 + dx, y as i64 + dy);
                    if nx < 0 || ny < 0 || nx >= w.width as i64 || ny >= w.height as i64 {
                        continue;
                    }
                    let ncol = (ny as usize) * w.width + nx as usize;
                    if !w.cells[World::cell_index(ncol, slot)].exists {
                        continue;
                    }
                    let e = w.cells[cell];
                    let mv = (e.nitrate * f, e.iron * f, e.silica * f, e.detritus * f);
                    d_env[col].0 -= mv.0;
                    d_env[col].1 -= mv.1;
                    d_env[col].2 -= mv.2;
                    d_env[col].3 -= mv.3;
                    d_env[ncol].0 += mv.0;
                    d_env[ncol].1 += mv.1;
                    d_env[ncol].2 += mv.2;
                    d_env[ncol].3 += mv.3;
                    for &s in &drifters {
                        let m = w.pop[cell * n + s] * f;
                        d_pop[col * n + s] -= m;
                        d_pop[ncol * n + s] += m;
                    }
                }
            }
            for col in 0..w.columns.len() {
                let cell = World::cell_index(col, slot);
                if !w.cells[cell].exists {
                    continue;
                }
                let e = &mut w.cells[cell];
                e.nitrate += d_env[col].0;
                e.iron += d_env[col].1;
                e.silica += d_env[col].2;
                e.detritus += d_env[col].3;
                for &s in &drifters {
                    w.pop[cell * n + s] += d_pop[col * n + s];
                }
            }
        }
    }

    fn season_factor(&self, s: usize) -> f64 {
        let def = &self.data.species[s];
        if def.breeding_seasons.contains(&self.season()) {
            1.0
        } else {
            def.off_season_factor
        }
    }

    /// Producer and symbiont-host growth, sharing nutrients and sulfide fairly.
    pub(crate) fn producer_step(&mut self) {
        let n = self.world.n_species;
        let growers: Vec<usize> = (0..n)
            .filter(|&s| {
                matches!(
                    self.data.species[s].role,
                    Role::Producer | Role::SymbiontHost
                )
            })
            .collect();
        let factors: Vec<f64> = (0..n).map(|s| self.season_factor(s)).collect();
        let mut growth = vec![0.0f64; n];
        // Per grower in this cell: (biomass, energy factor) where it can grow, for the meters.
        let mut seen = vec![(0.0f64, 0.0f64); n];
        for cell in 0..self.world.n_cells() {
            let env = self.world.cells[cell];
            if !env.exists {
                continue;
            }
            let mut demand = [0.0f64; 5]; // nitrate, iron, silica, sulfide, methane
            for &s in &growers {
                growth[s] = 0.0;
                seen[s] = (0.0, 0.0);
                let b = self.world.pop(cell, s);
                if b <= 0.0 || !self.suitable(cell, s) {
                    continue;
                }
                let def = &self.data.species[s];
                let energy = match (def.role, def.energy) {
                    (_, Some(Energy::Methane)) => env.methane,
                    (Role::SymbiontHost, _) | (_, Some(Energy::Sulfide)) => env.sulfide,
                    _ => env.light,
                };
                let f_e = energy / (energy + def.k_energy.max(1e-9));
                seen[s] = (b, f_e);
                let f_n = def
                    .needs
                    .iter()
                    .map(|need| {
                        let a = nutrient(&env, need.nutrient);
                        a / (a + need.k)
                    })
                    .fold(1.0f64, f64::min);
                let f_t = crate::diag::temp_factor(def, env.temperature);
                let crowd = (1.0 - b / def.space_cap).max(0.0);
                let g = def.mu * f_e * f_n * f_t * crowd * b * factors[s];
                growth[s] = g.max(0.0);
                for need in &def.needs {
                    demand[nut_idx(need.nutrient)] += growth[s] * need.stoich;
                }
                if let Some(k) = chem_idx(def) {
                    demand[k] += growth[s] / def.efficiency.max(1e-9);
                }
            }
            let avail = [env.nitrate, env.iron, env.silica, env.sulfide, env.methane];
            let ratio: Vec<f64> = (0..5)
                .map(|r| {
                    if demand[r] > avail[r] {
                        avail[r] / demand[r]
                    } else {
                        1.0
                    }
                })
                .collect();
            for &s in &growers {
                let (b, f_e) = seen[s];
                if b > 0.0 {
                    let def = &self.data.species[s];
                    let d = &mut self.diag.now[s];
                    d.grow_weight += b;
                    d.energy += b * f_e * chem_idx(def).map_or(1.0, |k| ratio[k]);
                    for need in &def.needs {
                        let a = nutrient(&env, need.nutrient);
                        d.nutrients[crate::diag::nut_index(need.nutrient)] +=
                            b * a / (a + need.k) * ratio[nut_idx(need.nutrient)];
                    }
                }
                if growth[s] <= 0.0 {
                    continue;
                }
                let def = &self.data.species[s];
                let mut r = 1.0f64;
                for need in &def.needs {
                    r = r.min(ratio[nut_idx(need.nutrient)]);
                }
                if let Some(k) = chem_idx(def) {
                    r = r.min(ratio[k]);
                }
                let g = growth[s] * r;
                let e = &mut self.world.cells[cell];
                for need in &def.needs {
                    *nutrient_mut(e, need.nutrient) -= g * need.stoich;
                }
                match chem_idx(def) {
                    Some(3) => e.sulfide -= g / def.efficiency.max(1e-9),
                    Some(_) => {
                        let used = g / def.efficiency.max(1e-9);
                        e.methane -= used;
                        e.sulfide += used * self.data.world.methane_to_sulfide;
                    }
                    None => {}
                }
                *self.world.pop_mut(cell, s) += g;
                self.diag.now[s].gained += g;
                self.stats.production[s] += g;
                self.stats.col_production[(cell / SLOTS) * self.data.species.len() + s] += g;
            }
            let e = &mut self.world.cells[cell];
            e.nitrate = e.nitrate.max(0.0);
            e.iron = e.iron.max(0.0);
            e.silica = e.silica.max(0.0);
            e.sulfide = e.sulfide.max(0.0);
            e.methane = e.methane.max(0.0);
        }
    }

    /// Multi-prey saturating feeding: every predator asks of the same starting state, then
    /// asks on over-hunted prey are scaled down so no prey loses more than the cap.
    pub(crate) fn feeding_step(&mut self) {
        let n = self.world.n_species;
        let ncells = self.world.n_cells();
        let wc = &self.data.world;
        let consumers: Vec<usize> = (0..n)
            .filter(|&s| self.data.species[s].role == Role::Consumer)
            .collect();

        // Pass 1: demand on each (cell, prey) and on detritus. Nothing changes in this pass,
        // so `pop` and `cells` are the snapshot. The demand buffers persist between ticks and
        // are all zero here; only the entries this tick touches are reset afterwards.
        let mut demand = std::mem::take(&mut self.feed.demand);
        demand.resize(ncells * n, 0.0);
        let mut det_demand = std::mem::take(&mut self.feed.det_demand);
        det_demand.resize(ncells, 0.0);
        // (predator cell, predator, food, source cell, amount)
        let mut asks = std::mem::take(&mut self.feed.asks);
        asks.clear();
        let pop = &self.world.pop;
        // Predators in a cell only eat in that cell, the one above it, or (divers) the ones
        // below it, all in the same column. So blocks of whole columns are independent and run in parallel; each block
        // keeps its asks in cell order and the blocks are joined in order, so the result is
        // the same as a serial pass.
        const BLOCK_COLS: usize = 32;
        let det_stride = BLOCK_COLS * SLOTS;
        let this = &*self;
        let refuge: Vec<f64> = (0..n)
            .map(|j| wc.prey_refuge * this.data.species[j].space_cap)
            .collect();
        let reach = |cell: usize, j: usize| (pop[cell * n + j] - refuge[j]).max(0.0);
        let parts: Vec<Vec<crate::engine::Ask>> = {
            use rayon::prelude::*;
            demand
                .par_chunks_mut(det_stride * n)
                .zip(det_demand.par_chunks_mut(det_stride))
                .enumerate()
                .map(|(block, (demand, det_demand))| {
                    let base = block * det_stride;
                    let mut asks = Vec::new();
                    let mut sources: Vec<(Food, usize, f64, f64)> = Vec::with_capacity(16); // food, cell, avail, pref
                    for cell in base..(base + det_stride).min(ncells) {
                        if !this.world.cells[cell].exists {
                            continue;
                        }
                        let above = if cell % SLOTS > 0 && cell % SLOTS < SEAFLOOR {
                            Some(cell - 1)
                        } else {
                            None
                        };
                        for &i in &consumers {
                            let b_i = pop[cell * n + i];
                            if b_i <= 0.0 {
                                continue;
                            }
                            let def = &this.data.species[i];
                            let migr = def.movement == Movement::Migrator;
                            let diver = def.movement == Movement::Diver;
                            let col_top = cell - cell % SLOTS;
                            sources.clear();
                            for &(food, pref) in &this.diets[i] {
                                match food {
                                    Food::Species(j) => {
                                        sources.push((food, cell, reach(cell, j), pref));
                                        if migr
                                            && let Some(a) = above
                                            && this.world.cells[a].exists
                                        {
                                            sources.push((
                                                food,
                                                a,
                                                reach(a, j) * wc.migrator_reach,
                                                pref,
                                            ));
                                        }
                                        if diver {
                                            // Every deeper cell of the same column.
                                            for d in (cell + 1)..(col_top + SLOTS) {
                                                if this.world.cells[d].exists {
                                                    sources.push((
                                                        food,
                                                        d,
                                                        reach(d, j) * wc.diver_reach,
                                                        pref,
                                                    ));
                                                }
                                            }
                                        }
                                    }
                                    Food::Detritus => sources.push((
                                        food,
                                        cell,
                                        this.world.cells[cell].detritus,
                                        pref,
                                    )),
                                    Food::Sulfide => {}
                                }
                            }
                            let denom = 1.0
                                + def.handling
                                    * sources
                                        .iter()
                                        .map(|(_, _, a, p)| def.attack * p * a)
                                        .sum::<f64>();
                            for &(food, src, avail, pref) in &sources {
                                let eaten = def.attack * pref * avail / denom * b_i;
                                if eaten <= 0.0 {
                                    continue;
                                }
                                match food {
                                    Food::Species(j) => demand[(src - base) * n + j] += eaten,
                                    Food::Detritus => det_demand[src - base] += eaten,
                                    Food::Sulfide => {}
                                }
                                asks.push((cell, i, food, src, eaten));
                            }
                        }
                    }
                    asks
                })
                .collect()
        };
        for p in parts {
            asks.extend(p);
        }

        // Turn each touched demand into the share of it that is granted, still from the
        // untouched state. A granted share is stored negated, which marks it as converted.
        let cap = wc.max_eaten_share;
        let share = |d: &mut f64, have: f64| {
            if d.is_sign_negative() {
                return;
            }
            let limit = have * cap;
            *d = -(if *d > limit { limit / *d } else { 1.0 });
        };
        for &(_, _, food, src, _) in &asks {
            match food {
                Food::Species(j) => share(
                    &mut demand[src * n + j],
                    (pop[src * n + j] - refuge[j]).max(0.0),
                ),
                Food::Detritus => share(&mut det_demand[src], self.world.cells[src].detritus),
                Food::Sulfide => {}
            }
        }

        // Pass 2: apply.
        let detritus_share = wc.detritus_from_feeding;
        let factors: Vec<f64> = (0..n).map(|s| self.season_factor(s)).collect();
        let n_all = self.data.species.len();
        for &(cell, i, food, src, eaten) in &asks {
            let scale = match food {
                Food::Species(j) => -demand[src * n + j],
                Food::Detritus => -det_demand[src],
                Food::Sulfide => 0.0,
            };
            let got = eaten * scale;
            match food {
                Food::Species(j) => {
                    self.world.pop[src * n + j] -= got;
                    self.diag.now[j].eaten_by[i] += got;
                    if let Some(a) = self.press.slot(src / SLOTS, j) {
                        a[2] += got as f32;
                    }
                }
                Food::Detritus => self.world.cells[src].detritus -= got,
                Food::Sulfide => {}
            }
            let def = &self.data.species[i];
            let gain = got * def.efficiency * factors[i];
            let d = &mut self.diag.now[i];
            d.gained += gain;
            d.food_gain += gain;
            self.world.pop[cell * n + i] += gain;
            if let Some(a) = self.press.slot(cell / SLOTS, i) {
                a[1] += gain as f32;
            }
            self.stats.production[i] += gain;
            self.stats.col_production[(cell / SLOTS) * n_all + i] += gain;
            let waste = got * detritus_share;
            self.world.cells[cell].detritus += waste;
            self.stats.detritus_produced += waste;
            self.stats.col_detritus[cell / SLOTS] += waste;
            if cell % SLOTS == 0 {
                self.stats.col_bloom[cell / SLOTS] += waste;
            }
        }
        // Only eaten entries can have gone below zero; clamp them and reset the buffers.
        for &(_, _, food, src, _) in &asks {
            match food {
                Food::Species(j) => {
                    let v = &mut self.world.pop[src * n + j];
                    *v = v.max(0.0);
                    demand[src * n + j] = 0.0;
                }
                Food::Detritus => {
                    let d = &mut self.world.cells[src].detritus;
                    *d = d.max(0.0);
                    det_demand[src] = 0.0;
                }
                Food::Sulfide => {}
            }
        }
        self.feed.demand = demand;
        self.feed.det_demand = det_demand;
        self.feed.asks = asks;
    }

    /// Natural, crowding and habitat mortality; remineralization.
    pub(crate) fn mortality_step(&mut self) {
        let n = self.world.n_species;
        let wc = self.data.world.clone();
        for d in &mut self.diag.now {
            d.ticks += 1;
        }
        let dead_zone_death = self.data.events.dead_zone_death;
        let stale: Vec<bool> = self
            .world
            .columns
            .iter()
            .map(|c| c.stale_ticks > 0)
            .collect();
        for cell in 0..self.world.n_cells() {
            if !self.world.cells[cell].exists {
                continue;
            }
            for s in 0..n {
                let b = self.world.pop(cell, s);
                if b <= 0.0 {
                    continue;
                }
                let def = &self.data.species[s];
                let (age, crowd) = (def.mortality * b, def.crowding * b * b);
                let natural = (age + crowd).min(b);
                let mut dead = natural;
                let suitable = self.suitable(cell, s);
                let temp = self.world.cells[cell].temperature;
                let d = &mut self.diag.now[s];
                let k = if age + crowd > 0.0 {
                    natural / (age + crowd)
                } else {
                    0.0
                };
                d.old_age += age * k;
                d.upkeep += age * k;
                d.crowding += crowd * k;
                d.weight += b;
                if let Some(a) = self.press.slot(cell / SLOTS, s) {
                    a[0] += b as f32;
                    a[3] += (crowd * k) as f32;
                }
                d.warmth += b * crate::diag::temp_factor(def, temp);
                d.temp += b * temp;
                if !suitable {
                    let extra = (b - natural) * wc.unsuitable_death;
                    dead += extra;
                    if temp < def.temp_range.0 {
                        d.cold += extra;
                    } else if temp > def.temp_range.1 {
                        d.heat += extra;
                    } else {
                        d.habitat += extra;
                    }
                }
                // A dead zone suffocates animals below the sunlit band.
                if stale[cell / SLOTS] && cell % SLOTS != 0 && def.role != Role::Producer {
                    let extra = (b - dead) * dead_zone_death;
                    dead += extra;
                    self.diag.now[s].suffocated += extra;
                }
                *self.world.pop_mut(cell, s) -= dead;
                self.world.cells[cell].detritus += dead;
                self.stats.natural_mortality[s] += natural;
                self.stats.detritus_produced += dead;
                self.stats.col_detritus[cell / SLOTS] += dead;
                if cell % SLOTS == 0 {
                    self.stats.col_bloom[cell / SLOTS] += dead;
                }
            }
            let e = &mut self.world.cells[cell];
            let r = e.detritus * wc.remineralization;
            e.detritus -= r;
            e.nitrate += r * 0.15;
            e.iron += r * 0.005;
            e.silica += r * 0.1;
        }
    }

    /// Food available to species `s` per unit of its own biomass in a cell.
    pub(crate) fn food_score(&self, cell: usize, s: usize, own: f64) -> f64 {
        let n = self.world.n_species;
        let env = &self.world.cells[cell];
        let diver = self.data.species[s].movement == Movement::Diver;
        let below = if diver {
            (cell + 1)..(cell - cell % SLOTS + SLOTS)
        } else {
            0..0
        };
        let food: f64 = self.diets[s]
            .iter()
            .map(|&(f, p)| {
                p * match f {
                    Food::Species(j) => {
                        let mut a = self.world.pop[cell * n + j];
                        for d in below.clone() {
                            a += self.world.pop[d * n + j] * self.data.world.diver_reach;
                        }
                        a
                    }
                    Food::Detritus => env.detritus,
                    Food::Sulfide => env.sulfide,
                }
            })
            .sum();
        food / (own + 1.0)
    }

    /// Swimmers and divers move toward food; sessile species release larvae.
    pub(crate) fn movement_step(&mut self) {
        let n = self.world.n_species;
        let ncells = self.world.n_cells();
        let wc = &self.data.world;
        let season = self.season();
        // Walk cell by cell (the layout of `pop`), not species by species: on a big map a
        // species-major walk strides through memory and is several times slower.
        let swimmers: Vec<usize> = (0..n)
            .filter(|&s| {
                matches!(
                    self.data.species[s].movement,
                    Movement::Swimmer | Movement::Diver
                )
            })
            .collect();
        let breeders: Vec<(usize, f64)> = (0..n)
            .filter_map(|s| match self.data.species[s].movement {
                Movement::Sessile { larval_share }
                    if self.data.species[s].breeding_seasons.contains(&season) =>
                {
                    Some((s, larval_share))
                }
                _ => None,
            })
            .collect();
        let r = wc.larval_radius as i64;
        let (w, h) = (self.world.width as i64, self.world.height as i64);
        let mut delta = std::mem::take(&mut self.scratch);
        delta.clear();
        delta.resize(ncells * n, 0.0);
        let mut options: Vec<(usize, f64)> = Vec::with_capacity(4);
        let mut targets: Vec<(usize, f64)> =
            Vec::with_capacity(((2 * r + 1) * (2 * r + 1)) as usize);
        for cell in 0..ncells {
            if !self.world.cells[cell].exists {
                continue;
            }
            let col = cell / SLOTS;
            let slot = cell % SLOTS;
            for &s in &swimmers {
                let b = self.world.pop[cell * n + s];
                if b <= 1e-6 {
                    continue;
                }
                let here = self.food_score(cell, s, b);
                options.clear();
                for nc in self.world.neighbors4(col) {
                    let t = World::cell_index(nc, slot);
                    if self.suitable(t, s) {
                        let sc = self.food_score(t, s, self.world.pop[t * n + s]);
                        if sc > here {
                            options.push((t, sc - here));
                        }
                    }
                }
                let total: f64 = options.iter().map(|o| o.1).sum();
                if total <= 0.0 {
                    continue;
                }
                let moving = b * wc.swim_share;
                delta[cell * n + s] -= moving;
                for &(t, wgt) in &options {
                    delta[t * n + s] += moving * wgt / total;
                }
            }
            if breeders.is_empty() {
                continue;
            }
            let (x, y) = (
                (col % self.world.width) as i64,
                (col / self.world.width) as i64,
            );
            for &(s, larval_share) in &breeders {
                let b = self.world.pop[cell * n + s];
                if b <= 1e-6 {
                    continue;
                }
                targets.clear();
                for dy in -r..=r {
                    for dx in -r..=r {
                        let (nx, ny) = (x + dx, y + dy);
                        if nx < 0 || ny < 0 || nx >= w || ny >= h {
                            continue;
                        }
                        let t = World::cell_index((ny * w + nx) as usize, slot);
                        if self.suitable(t, s) {
                            let d = dx.abs().max(dy.abs()) as f64;
                            targets.push((t, 1.0 / (1.0 + d)));
                        }
                    }
                }
                let total: f64 = targets.iter().map(|t| t.1).sum();
                if total <= 0.0 {
                    continue;
                }
                let larvae = b * larval_share;
                delta[cell * n + s] -= larvae;
                for &(t, wgt) in &targets {
                    delta[t * n + s] += larvae * wgt / total;
                }
            }
        }
        for (p, d) in self.world.pop.iter_mut().zip(&delta) {
            *p = (*p + d).max(0.0);
        }
        self.scratch = delta;
    }

    /// Extinction floor and sanity clamps.
    pub(crate) fn cleanup_step(&mut self) {
        let floor = self.data.world.extinction_floor;
        for v in &mut self.world.pop {
            if *v < floor || !v.is_finite() {
                *v = 0.0;
            }
        }
    }
}

/// Which chemical energy pool a species draws on: 3 = sulfide, 4 = methane, None = light.
fn chem_idx(def: &SpeciesDef) -> Option<usize> {
    match (def.role, def.energy) {
        (_, Some(Energy::Methane)) => Some(4),
        (Role::SymbiontHost, _) | (_, Some(Energy::Sulfide)) => Some(3),
        _ => None,
    }
}

fn nut_idx(n: Nutrient) -> usize {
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

fn nutrient_mut(e: &mut crate::world::CellEnv, n: Nutrient) -> &mut f64 {
    match n {
        Nutrient::Nitrate => &mut e.nitrate,
        Nutrient::Iron => &mut e.iron,
        Nutrient::Silica => &mut e.silica,
    }
}

/// How polar a zone is: 1 in the polar core, fading to 0 at the polar sea's edge.
pub fn polar_weight(wc: &WorldConfig, world: &World, col: usize) -> f64 {
    match &wc.polar {
        Some(p) if p.rows > 0.0 => {
            let h = world.height.max(2) as f64;
            let y = (col / world.width) as f64 / (h - 1.0);
            let f = 1.0 - y / p.rows;
            let core = p.core.clamp(0.01, 1.0);
            let s = (f / core).clamp(0.0, 1.0);
            s * s * (3.0 - 2.0 * s)
        }
        _ => 0.0,
    }
}
