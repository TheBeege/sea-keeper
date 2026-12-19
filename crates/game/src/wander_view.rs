//! Groups of animals on the move (`World::journeys`): a dotted route over the zones still
//! ahead of them, a ring where they are heading, and a little school of chevrons
//! that swims along it. Teal marks water that feeds them on the way, orange water where they
//! go hungry, so a corridor shows as a run of teal.

use crate::AppState;
use crate::sim_plugin::SimRes;
use crate::ui::theme::*;
use crate::view::{COL, col_center};
use bevy::prelude::*;
use std::f32::consts::{FRAC_PI_2, TAU};

pub struct WanderViewPlugin;

impl Plugin for WanderViewPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, draw_journeys.run_if(in_state(AppState::Playing)));
    }
}

/// Height the routes are drawn at: just under the surface, like the power areas.
const Y: f32 = 0.8;

fn draw_journeys(
    time: Res<Time>,
    sim: Res<SimRes>,
    speed: Res<crate::sim_plugin::Speed>,
    mut gizmos: Gizmos,
    photo: Option<Res<crate::photo::PhotoMode>>,
) {
    if photo.as_ref().is_some_and(|p| p.on) {
        return;
    }
    let s = &sim.0;
    if s.world.journeys.is_empty() {
        return;
    }
    let still = crate::access::reduce_motion();
    let now = if still { 0.0 } else { time.elapsed_secs() };
    let frac = speed.tick_fraction();
    let lift = Vec3::Y * Y;
    for j in &s.world.journeys {
        let color = if j.hungry_ticks > 0 { ORANGE } else { TEAL };
        let to = col_center(&s.world, j.to) + lift;
        // The route still ahead, zone by zone: teal dots where the water would feed the
        // group, orange where it would go hungry. A run of teal is a corridor.
        let route = s.route_ahead(j);
        let mut prev: Option<(Vec3, bool)> = None;
        for &(c, fed) in &route {
            let p = col_center(&s.world, c) + lift;
            let dot = if fed { TEAL } else { ORANGE };
            if let Some((q, qfed)) = prev {
                // Two dots between zone centres.
                let mid = if fed && qfed { TEAL } else { ORANGE };
                for t in [1.0 / 3.0, 2.0 / 3.0] {
                    let m = q.lerp(p, t);
                    gizmos.sphere(Isometry3d::from_translation(m), 0.5, mid.with_alpha(0.45));
                }
            }
            gizmos.sphere(Isometry3d::from_translation(p), 0.8, dot.with_alpha(0.6));
            prev = Some((p, fed));
        }
        // Where they are heading.
        let iso = Isometry3d::new(to, Quat::from_rotation_x(FRAC_PI_2));
        gizmos.circle(iso, COL * 0.6, color.with_alpha(0.7));
        // The school, between this zone and the next as the tick runs.
        let here = col_center(&s.world, j.at) + lift;
        let next = route
            .get(1)
            .map_or(here, |&(c, _)| col_center(&s.world, c) + lift);
        let at = here.lerp(next, frac);
        let dir = (next - here).normalize_or((to - here).normalize_or(Vec3::X));
        let side = Vec3::new(-dir.z, 0.0, dir.x);
        // Fewer chevrons as the group thins out.
        let left = (j.biomass / j.start_biomass.max(1e-9)) as f32;
        let n = (2.0 + 4.0 * left).round() as usize;
        for k in 0..n {
            let phase = TAU * k as f32 / n as f32;
            let wobble = (now * 2.0 + phase).sin() * 0.6;
            let c = at - dir * (k / 2) as f32 * 5.0
                + side * ((k % 2) as f32 * 2.0 - 1.0 + wobble) * 2.8;
            let tip = c + dir * 3.6;
            gizmos.line(c - side * 2.2, tip, color);
            gizmos.line(c + side * 2.2, tip, color);
        }
    }
}
