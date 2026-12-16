//! Sunlight under water, for the light layer and the zone drawer, and the
//! forecast-style colour ramp every map layer uses.
//!
//! The sim only needs to know whether a cell is sunlit. For the player we show how
//! much light actually reaches each band, using Beer–Lambert attenuation:
//! `I(z) = I0 · e^(−K·z)`. `I0` is the season's surface light (1.0 = clear midsummer
//! sun) and `K` grows as storms cloud the water. In the clearest ocean water
//! K ≈ 0.035 per metre, which leaves about 1% of the surface light at ~130 m and
//! about 0.1% at 200 m, where the twilight zone starts.

use bevy::prelude::*;
use sim::{Band, SEAFLOOR, Sim, World};

/// Diffuse attenuation of clear open-ocean water, per metre.
pub const K_CLEAR: f64 = 0.035;

/// The darkest light the layer tells apart, as a share of full surface sun.
/// Anything dimmer is drawn as the bottom of the scale.
pub const FLOOR: f64 = 1e-6;

/// Attenuation for water of the given clarity (1 = clear, lower = stirred up).
pub fn attenuation(clarity: f64) -> f64 {
    K_CLEAR / clarity.clamp(0.2, 1.0)
}

/// Mean light between two depths, for surface light `i0` and attenuation `k`.
pub fn mean_between(i0: f64, k: f64, top: f64, bottom: f64) -> f64 {
    if bottom <= top {
        return i0 * (-k * top).exp();
    }
    i0 * ((-k * top).exp() - (-k * bottom).exp()) / (k * (bottom - top))
}

/// Share of full surface sunlight reaching a cell, 0 to 1. Water bands give their
/// mean over the part of the band above the seafloor; the seafloor gives the light
/// on the bottom itself.
pub fn cell_light(sim: &Sim, col: usize, slot: usize) -> f64 {
    let w = &sim.world;
    if !w.cells[World::cell_index(col, slot)].exists {
        return 0.0;
    }
    let column = &w.columns[col];
    let i0 = sim.data.seasons.light[sim.season().index()];
    let k = attenuation(column.clarity);
    if slot == SEAFLOOR {
        return i0 * (-k * column.depth).exp();
    }
    let (top, bottom) = Band::from_index(slot).depth_range();
    mean_between(i0, k, top, bottom.min(column.depth))
}

/// Light on a 0 to 1 log scale: 0 at `FLOOR` or darker, 1 at full sun. Light spans
/// many powers of ten, so a straight scale would show everything below the top few
/// metres as black.
pub fn log_scale(light: f64) -> f64 {
    if light <= FLOOR {
        return 0.0;
    }
    ((light.log10() - FLOOR.log10()) / -FLOOR.log10()).clamp(0.0, 1.0)
}

/// Light as a short percentage string for the drawer, or None when it is too dim to
/// be worth a number.
pub fn percent_text(light: f64) -> Option<String> {
    let p = light * 100.0;
    if p >= 9.95 {
        Some(format!("{p:.0}"))
    } else if p >= 0.995 {
        Some(format!("{p:.1}"))
    } else if p >= 0.01 {
        Some(format!("{p:.2}"))
    } else {
        None
    }
}

/// Number of discrete steps the map tiles use.
pub const STEPS: usize = 10;

/// Weather-forecast stops: blue, cyan, green, yellow, orange, red (red = most).
/// Lightness rises to yellow and falls again, and the hues are spaced so the ends
/// stay apart for common colour blindness (blue vs. red/orange never meet).
const STOPS: [(f32, [f32; 3]); 6] = [
    (0.0, [0.20, 0.33, 0.86]),
    (0.2, [0.16, 0.72, 0.93]),
    (0.4, [0.30, 0.80, 0.42]),
    (0.6, [0.98, 0.87, 0.26]),
    (0.8, [0.97, 0.54, 0.16]),
    (1.0, [0.86, 0.16, 0.16]),
];

/// Colour for a value on the 0 to 1 scale.
/// In the colour-blind-safe palette this is a viridis ramp instead.
pub fn forecast_color(t: f32) -> Color {
    let stops = if crate::access::colour_safe() {
        &crate::access::VIRIDIS
    } else {
        &STOPS
    };
    ramp_color(stops, t)
}

fn ramp_color(stops: &[(f32, [f32; 3]); 6], t: f32) -> Color {
    let t = t.clamp(0.0, 1.0);
    let i = stops
        .iter()
        .rposition(|s| s.0 <= t)
        .unwrap_or(0)
        .min(stops.len() - 2);
    let (t0, a) = stops[i];
    let (t1, b) = stops[i + 1];
    let f = (t - t0) / (t1 - t0);
    Color::srgb(
        a[0] + (b[0] - a[0]) * f,
        a[1] + (b[1] - a[1]) * f,
        a[2] + (b[2] - a[2]) * f,
    )
}

/// Colour of step `i` of `STEPS`.
pub fn step_color(i: usize) -> Color {
    forecast_color(i as f32 / (STEPS - 1) as f32)
}

/// Which step a 0 to 1 value falls in.
pub fn step_of(v: f64) -> usize {
    (v.clamp(0.0, 1.0) * (STEPS - 1) as f64).round() as usize
}

/// Steps of the two-sided ramp: an odd number, so "usual" has a step of its own.
pub const STEPS2: usize = 9;

/// Two-sided stops: blue (colder than usual, or rising), pale grey (usual), orange (warmer,
/// or sinking). Blue against orange stays apart for every common colour blindness, so the
/// colour-safe palette uses the same ramp.
const STOPS2: [(f32, [f32; 3]); 5] = [
    (0.0, [0.16, 0.36, 0.86]),
    (0.25, [0.45, 0.70, 0.96]),
    (0.5, [0.86, 0.88, 0.90]),
    (0.75, [0.98, 0.70, 0.36]),
    (1.0, [0.85, 0.33, 0.06]),
];

/// Colour of step `i` of `STEPS2`.
pub fn step2_color(i: usize) -> Color {
    let t = i as f32 / (STEPS2 - 1) as f32;
    let i = STOPS2
        .iter()
        .rposition(|s| s.0 <= t)
        .unwrap_or(0)
        .min(STOPS2.len() - 2);
    let (t0, a) = STOPS2[i];
    let (t1, b) = STOPS2[i + 1];
    let f = (t - t0) / (t1 - t0);
    let c = |k: usize| a[k] + (b[k] - a[k]) * f;
    Color::srgb(c(0), c(1), c(2))
}

/// Which two-sided step a 0 to 1 value (0.5 = usual) falls in.
pub fn step2_of(v: f64) -> usize {
    (v.clamp(0.0, 1.0) * (STEPS2 - 1) as f64).round() as usize
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn about_one_percent_at_130_m_in_clear_water() {
        let at = |z: f64| (-K_CLEAR * z).exp();
        assert!((0.008..0.013).contains(&at(130.0)));
        assert!(at(200.0) < 0.002);
    }

    #[test]
    fn murky_water_is_darker_below() {
        assert!(attenuation(0.5) > attenuation(1.0));
        assert!(
            mean_between(1.0, attenuation(0.5), 0.0, 200.0)
                < mean_between(1.0, K_CLEAR, 0.0, 200.0)
        );
    }

    #[test]
    fn bands_get_darker_with_depth() {
        let k = K_CLEAR;
        let sunlit = mean_between(1.0, k, 0.0, 200.0);
        let twilight = mean_between(1.0, k, 200.0, 1000.0);
        let midnight = mean_between(1.0, k, 1000.0, 4000.0);
        assert!(sunlit > 0.1 && sunlit < 0.2);
        assert!(twilight < 1e-4 && twilight > 1e-6);
        assert!(midnight < FLOOR);
        // A shallow column's sunlit water is brighter on average than a deep one's.
        assert!(mean_between(1.0, k, 0.0, 30.0) > sunlit * 4.0);
    }

    #[test]
    fn log_scale_ends() {
        assert_eq!(log_scale(0.0), 0.0);
        assert_eq!(log_scale(1.0), 1.0);
        assert!((log_scale(0.01) - 2.0 / 3.0).abs() < 1e-9);
    }

    #[test]
    fn ramp_runs_blue_to_red() {
        let lo = forecast_color(0.0).to_srgba();
        let hi = forecast_color(1.0).to_srgba();
        assert!(lo.blue > lo.red);
        assert!(hi.red > hi.blue && hi.red > hi.green);
        let mid = forecast_color(0.6).to_srgba();
        assert!(
            mid.red > 0.9 && mid.green > 0.8,
            "yellow sits in the upper middle"
        );
        assert_eq!(step_of(1.0), STEPS - 1);
    }

    #[test]
    fn percent_text_rounds_sensibly() {
        assert_eq!(percent_text(0.14).as_deref(), Some("14"));
        assert_eq!(percent_text(0.034).as_deref(), Some("3.4"));
        assert_eq!(percent_text(0.0005).as_deref(), Some("0.05"));
        assert_eq!(percent_text(1e-6), None);
    }
}
