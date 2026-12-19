//! The world grid: columns, depth slots, per-cell environment and populations.

use crate::defs::{Band, WorldConfig};
use rand::Rng;
use rand_chacha::ChaCha8Rng;
use serde::{Deserialize, Serialize};

/// Number of depth slots per column (4 water bands + seafloor).
pub const SLOTS: usize = 5;
/// Slot index of the seafloor cell.
pub const SEAFLOOR: usize = 4;

/// Per-column state.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Column {
    /// Seafloor depth in meters.
    pub depth: f64,
    /// Horizontal current in the sunlit band, cells per tick scale.
    pub current: (f64, f64),
    /// Upwelling bonus from the Stir power.
    pub stir_bonus: f64,
    pub stir_ticks: u32,
    /// Storm effect from Zeus.
    pub storm_ticks: u32,
    /// Halcyon days: no storms here while this counts down.
    #[serde(default)]
    pub calm_ticks: u32,
    /// Spring tide mixing bonus and how long it lasts.
    #[serde(default)]
    pub tide_bonus: f64,
    #[serde(default)]
    pub tide_ticks: u32,
    /// Triton's conch is playing reef song here: founders find the place faster.
    #[serde(default)]
    pub song_ticks: u32,
    /// Poseidon has worked this zone lately: new life only settles where he has tended the
    /// sea (see `WorldConfig::tend_seasons`). Counts down each tick.
    #[serde(default)]
    pub tended_ticks: u32,
    /// A dead zone: rotting bloom has used up the oxygen below the surface. Mixing the water
    /// (Stir, Spring tide, a storm) clears it.
    #[serde(default)]
    pub stale_ticks: u32,
    /// Surface warming (or chill, if negative) from a god, and how long it lasts.
    #[serde(default)]
    pub heat_bonus: f64,
    #[serde(default)]
    pub heat_ticks: u32,
    /// Current upwelling (computed each tick).
    pub upwelling: f64,
    /// Water clarity, 0 to 1 (computed each tick).
    pub clarity: f64,
    /// Sea ice covers this zone (computed each tick; only ever true in the polar sea).
    #[serde(default)]
    pub ice: bool,
}

/// Environment of one cell.
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq)]
pub struct CellEnv {
    pub exists: bool,
    pub nitrate: f64,
    pub iron: f64,
    pub silica: f64,
    pub sulfide: f64,
    #[serde(default)]
    pub methane: f64,
    pub detritus: f64,
    pub temperature: f64,
    pub light: f64,
}

/// A hydrothermal vent on a seafloor cell.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Vent {
    pub col: usize,
    /// Current output, 0 to 1.
    pub output: f64,
    /// Age in ticks.
    pub age: u32,
    /// Total lifespan in ticks.
    pub lifespan: u32,
    pub active: bool,
    /// Set once the waning warning has been sent.
    pub warned: bool,
    /// A serpentine vent (like Lost City): cooler, weaker, and it never dies.
    #[serde(default)]
    pub serpentine: bool,
}

impl Vent {
    pub fn remaining_ticks(&self) -> u32 {
        self.lifespan.saturating_sub(self.age)
    }
}

/// The whole grid.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct World {
    pub width: usize,
    pub height: usize,
    pub n_species: usize,
    pub columns: Vec<Column>,
    /// Indexed `col * SLOTS + slot`.
    pub cells: Vec<CellEnv>,
    /// Indexed `cell * n_species + species`.
    pub pop: Vec<f64>,
    pub vents: Vec<Vent>,
    /// Columns with a cold seep on the seafloor (fixed at map generation).
    #[serde(default)]
    pub seeps: Vec<usize>,
    /// Which seeps are leaking. Dormant seeps wake when Poseidon shakes the slope.
    #[serde(default)]
    pub seep_active: Vec<bool>,
    /// Chebyshev distance from each column to the nearest active vent (u32::MAX if none).
    pub vent_distance: Vec<u32>,
    /// Whale carcasses on the seafloor, feeding or long since bare bone.
    #[serde(default)]
    pub carcasses: Vec<crate::endgame::Carcass>,
    /// Chebyshev distance from each column to the nearest feeding whale fall (u32::MAX if none).
    #[serde(default)]
    pub fall_distance: Vec<u32>,
    /// Groups of animals travelling between zones (see `wander.rs`). Their biomass counts in
    /// [`World::totals`].
    #[serde(default)]
    pub journeys: Vec<crate::wander::Journey>,
}

impl World {
    pub fn col_index(&self, x: usize, y: usize) -> usize {
        y * self.width + x
    }
    /// The next zone on the way from `col` to `to`: one step along each axis that differs,
    /// so diagonal first, then straight.
    pub fn step_toward(&self, col: usize, to: usize) -> usize {
        let w = self.width as i64;
        let (x, y) = (col as i64 % w, col as i64 / w);
        let (tx, ty) = (to as i64 % w, to as i64 / w);
        ((y + (ty - y).signum()) * w + x + (tx - x).signum()) as usize
    }
    pub fn col_xy(&self, col: usize) -> (usize, usize) {
        (col % self.width, col / self.width)
    }
    pub fn cell_index(col: usize, slot: usize) -> usize {
        col * SLOTS + slot
    }
    pub fn n_cells(&self) -> usize {
        self.cells.len()
    }
    pub fn pop(&self, cell: usize, species: usize) -> f64 {
        self.pop[cell * self.n_species + species]
    }
    pub fn pop_mut(&mut self, cell: usize, species: usize) -> &mut f64 {
        &mut self.pop[cell * self.n_species + species]
    }
    /// Total biomass of one species across the map.
    pub fn total(&self, species: usize) -> f64 {
        (0..self.cells.len()).map(|c| self.pop(c, species)).sum()
    }

    /// Total biomass of every species, in one pass over the map.
    pub fn totals(&self) -> Vec<f64> {
        let n = self.n_species;
        let mut out = vec![0.0; n];
        for row in self.pop.chunks_exact(n.max(1)) {
            for (t, v) in out.iter_mut().zip(row) {
                *t += v;
            }
        }
        for j in &self.journeys {
            if let Some(t) = out.get_mut(j.species) {
                *t += j.biomass;
            }
        }
        out
    }

    /// Does water band `band` exist in a column of this depth?
    pub fn band_exists(depth: f64, band: Band) -> bool {
        match band {
            Band::Seafloor => true,
            b => depth > b.depth_range().0,
        }
    }

    /// The deepest water slot in a column, if any.
    pub fn deepest_water_slot(&self, col: usize) -> Option<usize> {
        (0..SEAFLOOR)
            .rev()
            .find(|&s| self.cells[Self::cell_index(col, s)].exists)
    }

    /// The slot below a water slot: the next water band, or the seafloor.
    pub fn slot_below(&self, col: usize, slot: usize) -> usize {
        ((slot + 1)..SLOTS)
            .find(|&s| self.cells[Self::cell_index(col, s)].exists)
            .unwrap_or(SEAFLOOR)
    }

    /// 4-neighbor columns.
    pub fn neighbors4(&self, col: usize) -> impl Iterator<Item = usize> + '_ {
        let (x, y) = self.col_xy(col);
        let (w, h) = (self.width as i64, self.height as i64);
        [(-1i64, 0i64), (1, 0), (0, -1), (0, 1)]
            .into_iter()
            .filter_map(move |(dx, dy)| {
                let (nx, ny) = (x as i64 + dx, y as i64 + dy);
                (nx >= 0 && ny >= 0 && nx < w && ny < h).then(|| (ny * w + nx) as usize)
            })
    }

    /// Columns within Chebyshev radius `r`, with their distance.
    pub fn within(&self, col: usize, r: i32) -> Vec<(usize, u32)> {
        let (x, y) = self.col_xy(col);
        let mut out = Vec::new();
        for dy in -r..=r {
            for dx in -r..=r {
                let (nx, ny) = (x as i64 + dx as i64, y as i64 + dy as i64);
                if nx >= 0 && ny >= 0 && nx < self.width as i64 && ny < self.height as i64 {
                    out.push((
                        (ny as usize) * self.width + nx as usize,
                        dx.unsigned_abs().max(dy.unsigned_abs()),
                    ));
                }
            }
        }
        out
    }

    /// Recompute which bands exist after a depth change.
    pub fn refresh_existence(&mut self, col: usize) {
        let depth = self.columns[col].depth;
        for slot in 0..SLOTS {
            let exists = Self::band_exists(depth, Band::from_index(slot));
            let cell = Self::cell_index(col, slot);
            if self.cells[cell].exists && !exists {
                // Band vanished: its contents drop to the seafloor.
                let moved = self.cells[cell];
                let floor = Self::cell_index(col, SEAFLOOR);
                self.cells[floor].detritus += moved.detritus;
                for s in 0..self.n_species {
                    let b = self.pop(cell, s);
                    self.cells[floor].detritus += b;
                    *self.pop_mut(cell, s) = 0.0;
                }
                self.cells[cell] = CellEnv::default();
            }
            self.cells[cell].exists = exists;
        }
    }

    pub fn recompute_vent_distance(&mut self) {
        let mut dist = vec![u32::MAX; self.columns.len()];
        for vent in self.vents.iter().filter(|v| v.active) {
            for (c, d) in self.within(vent.col, 6) {
                dist[c] = dist[c].min(d);
            }
        }
        self.vent_distance = dist;
    }

    /// Generate a map: a continental shelf in the west, a mid-ocean ridge in the middle,
    /// abyssal plains elsewhere, and a warm reef platform in the south-east.
    ///
    /// Features keep their real size (a ridge is about two zones wide, a reef a few zones
    /// across) and bigger maps get more of them: a meandering coast, a meandering ridge,
    /// islands and seamounts (atolls in the warm south, rocky kelp islands in the cool
    /// north), and more seeps along the slope. At 24 x 24 there is nothing extra, and the
    /// map is the same one earlier versions made.
    pub fn generate(cfg: &WorldConfig, n_species: usize, rng: &mut ChaCha8Rng) -> World {
        let (w, h) = (cfg.width, cfg.height);
        let ridge_phase: f64 = rng.random_range(0.0..std::f64::consts::TAU);
        // How much bigger than the classic 24-zone map this is (0 for it or smaller).
        let grow = (h.max(w) as f64 / 24.0 - 1.0).max(0.0);
        // Slow meanders for the coast and the ridge, drawn from the ridge phase so the
        // classic map's random draws are unchanged.
        let coast_shift = |y: usize| -> usize {
            let y = y as f64;
            let m =
                (y * 0.09 + ridge_phase * 1.7).sin() * 0.6 + (y * 0.23 + ridge_phase).sin() * 0.4;
            ((m * 0.5 + 0.5) * grow.min(3.0) * 1.5).round() as usize
        };
        let mut columns = Vec::with_capacity(w * h);
        for y in 0..h {
            for x in 0..w {
                let ridge_x = w as f64 * 0.55
                    + 1.5 * ((y as f64) * 0.35 + ridge_phase).sin()
                    + grow.min(3.0) * 2.5 * ((y as f64) * 0.05 + ridge_phase * 0.7).sin();
                let dx = x as f64 - ridge_x;
                let mut depth = 4300.0 - 1900.0 * (-(dx / 2.0).powi(2)).exp();
                depth += rng.random_range(-150.0..150.0);
                // Western continental shelf and slope.
                // The first columns of the coast are a shallow rocky shore where kelp can grow.
                let cx = x.saturating_sub(coast_shift(y));
                let shore = x < coast_shift(y);
                depth = match cx {
                    _ if shore => 10.0 + rng.random_range(0.0..20.0),
                    0 => 10.0 + rng.random_range(0.0..20.0),
                    1 => 25.0 + rng.random_range(0.0..25.0),
                    2 => 60.0 + rng.random_range(0.0..60.0),
                    3 => 150.0 + rng.random_range(0.0..40.0),
                    4 => 700.0 + rng.random_range(0.0..200.0),
                    5 => depth.min(2200.0),
                    _ => depth,
                };
                // A warm, shallow reef platform in the south-east.
                let (reef_x, reef_y) = (w as f64 * 0.78, h as f64 * 0.84);
                let reef_r = ((x as f64 - reef_x).powi(2) + (y as f64 - reef_y).powi(2)).sqrt();
                if cx >= 6 && reef_r < 2.6 {
                    depth = 6.0 + reef_r * 10.0 + rng.random_range(0.0..8.0);
                } else if cx >= 6 && reef_r < 3.6 {
                    depth = depth.min(600.0 + rng.random_range(0.0..300.0));
                }
                let (cx, cy) = (w as f64 / 2.0, h as f64 / 2.0);
                let (rx, ry) = (x as f64 - cx, y as f64 - cy);
                let r = (rx * rx + ry * ry).sqrt().max(1.0);
                // A gentle clockwise gyre, stronger toward the edges.
                let strength = (r / cx).min(1.0);
                let current = (ry / r * strength, -rx / r * strength);
                columns.push(Column {
                    depth,
                    current,
                    stir_bonus: 0.0,
                    stir_ticks: 0,
                    storm_ticks: 0,
                    calm_ticks: 0,
                    tide_bonus: 0.0,
                    tide_ticks: 0,
                    heat_bonus: 0.0,
                    heat_ticks: 0,
                    song_ticks: 0,
                    tended_ticks: 0,
                    stale_ticks: 0,
                    upwelling: cfg.upwelling_base,
                    clarity: 1.0,
                    ice: false,
                });
            }
        }
        // Islands and seamounts in open water, about one per 1,600 zones beyond the
        // classic map's 576.
        let extra = (w * h).saturating_sub(576) / 1600;
        let mut peaks: Vec<(f64, f64)> = Vec::new();
        for _ in 0..extra {
            // Find a spot clear of the shelf, the ridge crest and other peaks.
            let mut spot = None;
            for _ in 0..40 {
                let px = rng.random_range((w as f64 * 0.2).max(9.0)..w as f64 - 3.0);
                let py = rng.random_range(3.0..h as f64 - 3.0);
                let clear = peaks
                    .iter()
                    .all(|&(qx, qy)| (px - qx).hypot(py - qy) > 12.0);
                let col = (py as usize) * w + px as usize;
                if clear && columns[col].depth > 3000.0 {
                    spot = Some((px, py));
                    break;
                }
            }
            let Some((px, py)) = spot else { continue };
            peaks.push((px, py));
            // Most peaks break the surface as islands; some stop short as seamounts.
            let island = rng.random_bool(0.7);
            let top = if island {
                6.0
            } else {
                rng.random_range(250.0..700.0)
            };
            let radius = rng.random_range(2.5..4.5);
            // Lobes so no two islands share an outline.
            let (lobes, turn) = (rng.random_range(2..5) as f64, rng.random_range(0.0..6.3));
            for y in (py - radius - 3.0).max(0.0) as usize..((py + radius + 3.0) as usize).min(h) {
                for x in
                    (px - radius - 3.0).max(0.0) as usize..((px + radius + 3.0) as usize).min(w)
                {
                    let (ox, oy) = (x as f64 + 0.5 - px, y as f64 + 0.5 - py);
                    let d = ox.hypot(oy) / (1.0 + 0.3 * (oy.atan2(ox) * lobes + turn).sin());
                    // A flat top, steep flanks, then a skirt down to the plain.
                    let t = ((d - radius * 0.5) / (radius + 2.5)).clamp(0.0, 1.0);
                    let peak = top + (4300.0 - top) * t * t * (3.0 - 2.0 * t);
                    let c = &mut columns[y * w + x];
                    c.depth = c.depth.min(peak + rng.random_range(0.0..12.0));
                }
            }
        }
        // A shallow polar shelf sea in the north-west, like the Chukchi and Barents seas.
        // Shaped without the RNG so the rest of the map doesn't shift.
        if let Some(p) = &cfg.polar {
            let rows = (h as f64 * p.rows * 0.8).max(1.0);
            let reach = (w as f64 * p.shelf_width).max(6.0);
            for y in 0..h {
                let fy = y as f64 / rows;
                if fy >= 1.0 {
                    continue;
                }
                for x in 0..w {
                    let cx = x.saturating_sub(coast_shift(y)) as f64;
                    // Edge of the shelf: wobbly, further out in the far north.
                    let edge = reach
                        * (1.0 - fy * fy)
                        * (1.0 + 0.12 * (y as f64 * 0.7 + ridge_phase).sin());
                    if cx < 4.0 || cx > edge + 2.0 {
                        continue;
                    }
                    let t = ((cx - edge) / 2.0).clamp(0.0, 1.0);
                    let wobble =
                        0.5 + 0.5 * ((x as f64 * 1.3 + y as f64 * 0.9 + ridge_phase).sin());
                    let shelf = p.shelf_depth * (0.6 + 0.8 * wobble);
                    let c = &mut columns[y * w + x];
                    c.depth = c.depth.min(shelf + (c.depth - shelf).max(0.0) * t * t);
                }
            }
        }
        let mut cells = vec![CellEnv::default(); w * h * SLOTS];
        for (col, column) in columns.iter().enumerate() {
            for slot in 0..SLOTS {
                let band = Band::from_index(slot);
                let cell = &mut cells[col * SLOTS + slot];
                cell.exists = World::band_exists(column.depth, band);
                if !cell.exists {
                    continue;
                }
                if band == Band::Sunlit {
                    cell.nitrate = cfg.surface_nitrate;
                    cell.iron = cfg.surface_iron;
                    cell.silica = cfg.surface_silica;
                } else {
                    cell.nitrate = cfg.deep_nitrate;
                    cell.iron = cfg.deep_iron;
                    cell.silica = cfg.deep_silica;
                }
            }
        }
        let mut world = World {
            width: w,
            height: h,
            n_species,
            columns,
            cells,
            pop: vec![0.0; w * h * SLOTS * n_species],
            vents: Vec::new(),
            seeps: Vec::new(),
            seep_active: Vec::new(),
            vent_distance: Vec::new(),
            carcasses: Vec::new(),
            fall_distance: vec![u32::MAX; w * h],
            journeys: Vec::new(),
        };
        // Cold seeps sit on the continental slope, where buried organic matter has turned to
        // methane: three on the classic map, one per eight rows on a bigger one. Placed
        // without the RNG so other map features don't shift.
        let n_seeps = (h / 8).max(3);
        world.seeps = (0..n_seeps)
            .map(|i| {
                let f = 0.2 + 0.6 * i as f64 / (n_seeps - 1) as f64;
                let y = ((h as f64) * f) as usize;
                world.col_index((4 + i % 2 + coast_shift(y)).min(w - 1), y)
            })
            .collect();
        world.seep_active = vec![false; world.seeps.len()];
        world.recompute_vent_distance();
        world
    }

    /// The seep at or next to this column, if any.
    pub fn seep_near(&self, col: usize) -> Option<usize> {
        self.within(col, 1)
            .into_iter()
            .find_map(|(c, _)| self.seeps.iter().position(|&s| s == c))
    }

    pub fn any_seep_active(&self) -> bool {
        self.seep_active.iter().any(|&a| a)
    }

    /// A column on the deepest abyssal plain east of the ridge, mid-map: where the whale fall
    /// start's carcass lands.
    pub fn abyssal_column(&self) -> usize {
        let y = self.height / 2;
        let ridge_x = self.ridge_column() % self.width;
        ((ridge_x + 3).min(self.width - 1)..self.width)
            .chain(0..ridge_x.saturating_sub(3))
            .map(|x| self.col_index(x, y))
            .max_by(|a, b| {
                self.columns[*a]
                    .depth
                    .total_cmp(&self.columns[*b].depth)
                    .then(b.cmp(a))
            })
            .unwrap_or(0)
    }

    /// The column on the ridge crest nearest the map center: the deepest-but-ridge column
    /// is the shallowest column in the middle row east of the shelf.
    pub fn ridge_column(&self) -> usize {
        let y = self.height / 2;
        (6..self.width)
            .map(|x| self.col_index(x, y))
            .min_by(|a, b| self.columns[*a].depth.total_cmp(&self.columns[*b].depth))
            .unwrap_or(0)
    }
}
