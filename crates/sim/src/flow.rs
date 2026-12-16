//! Ocean flow: heat carried by currents, and the flow field the game draws.
//!
//! Each cell's temperature is its baseline (band, latitude, season, gods) plus a heat anomaly.
//! The anomaly is what moving water brings with it: the gyre carries warm southern water north
//! along one side and cold northern water south along the other, and strong upwelling from
//! storms, wind, tides or the Stir power brings cold deep water to the surface. The anomaly
//! fades back toward zero as the water trades heat with the air.

use crate::engine::Sim;
use crate::world::{SLOTS, World};
use serde::{Deserialize, Serialize};

/// Water bands that currents move sideways, with their speed share (sunlit full, twilight half).
pub const CURRENT_BANDS: [(usize, f64); 2] = [(0, 1.0), (1, 0.5)];

/// Flow state kept beside the world.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct Flow {
    /// Heat anomaly per cell in degrees C, added to the baseline temperature. Saved.
    pub heat: Vec<f64>,
    /// Vertical flow per column (computed each tick, not saved): positive rises (upwelling),
    /// negative sinks (downwelling).
    #[serde(skip)]
    pub vertical: Vec<f64>,
    /// Upwelling above the sea's normal seasonal stirring (storms, wind, tides, Stir), which
    /// brings up cold water. Computed each tick, not saved.
    #[serde(skip)]
    pub(crate) extra_up: Vec<f64>,
}

impl Flow {
    pub(crate) fn fit(&mut self, cells: usize, cols: usize) {
        if self.heat.len() != cells {
            self.heat = vec![0.0; cells];
        }
        if self.vertical.len() != cols {
            self.vertical = vec![0.0; cols];
            self.extra_up = vec![0.0; cols];
        }
    }
}

impl Sim {
    /// Horizontal current at a cell in zones per tick (x east, y south). Zero below twilight.
    pub fn current_at(&self, col: usize, slot: usize) -> (f64, f64) {
        let Some(&(_, share)) = CURRENT_BANDS.iter().find(|(s, _)| *s == slot) else {
            return (0.0, 0.0);
        };
        if !self.world.cells[World::cell_index(col, slot)].exists {
            return (0.0, 0.0);
        }
        let (cx, cy) = self.world.columns[col].current;
        let k = self.data.world.current_speed * share;
        (cx * k, cy * k)
    }

    /// Vertical flow in a column: positive rises, negative sinks. Zero before the first tick.
    pub fn vertical_flow(&self, col: usize) -> f64 {
        self.flow.vertical.get(col).copied().unwrap_or(0.0)
    }

    /// How much warmer (or colder, if negative) a cell is than usual, from moving water.
    pub fn heat_anomaly(&self, cell: usize) -> f64 {
        self.flow.heat.get(cell).copied().unwrap_or(0.0)
    }

    /// Carry heat with the current, chill the surface where extra upwelling brings deep water
    /// up, and let the anomaly fade. Runs after the environment step has set temperatures.
    pub(crate) fn heat_step(&mut self) {
        let wc = &self.data.world;
        let w = &self.world;
        let cols = w.columns.len();
        self.flow.fit(w.cells.len(), cols);
        let mut d_heat = vec![0.0f64; w.cells.len()];
        for (slot, share) in CURRENT_BANDS {
            for col in 0..cols {
                let cell = World::cell_index(col, slot);
                if !w.cells[cell].exists {
                    continue;
                }
                let (cx, cy) = w.columns[col].current;
                let (x, y) = w.col_xy(col);
                for (dx, dy, mag) in [
                    (cx.signum() as i64, 0i64, cx.abs()),
                    (0i64, cy.signum() as i64, cy.abs()),
                ] {
                    let f = wc.current_speed * share * mag;
                    if f <= 0.0 {
                        continue;
                    }
                    let (nx, ny) = (x as i64 + dx, y as i64 + dy);
                    if nx < 0 || ny < 0 || nx >= w.width as i64 || ny >= w.height as i64 {
                        continue;
                    }
                    let ncell = World::cell_index((ny as usize) * w.width + nx as usize, slot);
                    if !w.cells[ncell].exists {
                        continue;
                    }
                    // Water from here replaces a share f of the water downstream. Water leaving
                    // the ice keeps little of its chill: meltwater stays at the surface up north.
                    let pw = crate::tick::polar_weight(wc, w, col);
                    let gap = w.cells[cell].temperature - w.cells[ncell].temperature;
                    d_heat[ncell] += f * gap * (1.0 - pw);
                }
            }
        }
        // Extra upwelling swaps warm surface water for cooler water from below.
        for col in 0..cols {
            let extra = self.flow.extra_up[col];
            let surface = World::cell_index(col, 0);
            if extra <= 0.0 || !w.cells[surface].exists {
                continue;
            }
            let below = World::cell_index(col, 1);
            let cold = if w.cells[below].exists {
                w.cells[below].temperature
            } else {
                wc.band_temperature[1]
            };
            let gap = (w.cells[surface].temperature - cold).max(0.0);
            d_heat[surface] -= wc.upwelling_chill * extra * gap;
        }
        let keep = 1.0 - wc.heat_relax;
        for (cell, h) in self.flow.heat.iter_mut().enumerate() {
            if cell % SLOTS > 1 {
                continue;
            }
            *h = ((*h + d_heat[cell]) * keep).clamp(-wc.heat_max, wc.heat_max);
        }
    }
}
