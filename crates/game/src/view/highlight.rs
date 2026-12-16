//! Shows the picked species in the sea: while its card is open (or its map layer is on), its
//! creatures glow softly, every other creature dims, and a ring marks each nearby zone where
//! it lives, at the depth it is most common.
//!
//! The dimming is a change in brightness, not hue, so it reads with any colour vision; the
//! glow is the interface's teal, and the colour-safe palette swaps it for Okabe-Ito sky blue. With reduced motion the glow
//! holds steady instead of breathing, and high contrast dims the rest of the sea further.
//! Photo mode turns it all off so pictures show the sea as it is.

use super::{Overlay, Palette, Selection, col_at, col_center, depth_to_y, slot_y_range};
use crate::AppState;
use crate::sim_plugin::SimRes;
use crate::ui::{DrawerTab, UiState};
use bevy::prelude::*;
use sim::{SEAFLOOR, SLOTS, World};

/// The species shown in the sea right now, if any.
#[derive(Resource, Default, PartialEq, Clone, Copy)]
pub struct Highlighted(pub Option<usize>);

pub struct HighlightPlugin;

impl Plugin for HighlightPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Highlighted>()
            .add_systems(
                Update,
                (pick_highlight, tint_species, mark_zones)
                    .chain()
                    .run_if(in_state(AppState::Playing)),
            )
            .add_systems(OnExit(AppState::Playing), |mut h: ResMut<Highlighted>| {
                h.0 = None;
            });
    }
}

/// The glow and ring colour for the current palette.
fn glow_color() -> Color {
    if crate::access::colour_safe() {
        // Okabe-Ito sky blue.
        Color::srgb(0.34, 0.71, 0.91)
    } else {
        // The interface's teal "picked" accent, bright against both sand and deep water.
        Color::srgb(0.31, 0.88, 0.8)
    }
}

/// How bright the creatures of other species stay (1 = untouched).
fn dim_level() -> f32 {
    if crate::access::high_contrast() {
        0.12
    } else {
        0.22
    }
}

/// A species is on show while its card is open in the drawer, or while a map layer about it
/// is on. Closing the card puts the sea back as it was.
fn pick_highlight(
    selection: Res<Selection>,
    ui: Option<Res<UiState>>,
    overlay: Res<Overlay>,
    photo: Option<Res<crate::photo::PhotoMode>>,
    mut shown: ResMut<Highlighted>,
) {
    let card_open = ui
        .as_ref()
        .is_some_and(|ui| ui.drawer_open && ui.drawer_tab == DrawerTab::Species);
    let photo = photo.is_some_and(|p| p.on);
    let want = selection
        .species
        .filter(|_| (card_open || overlay.needs_species()) && !photo);
    if shown.0 != want {
        shown.0 = want;
    }
}

/// What the tints were last set for: picked species, colour-safe, high contrast, calm.
type TintState = (Option<usize>, bool, bool, bool);

/// Glow on the picked species' material, dimmed materials for the rest. Every species has a
/// material of its own, so this touches only those, and only when something changes (plus the
/// picked one's slow breathing glow).
#[allow(clippy::too_many_arguments)]
fn tint_species(
    time: Res<Time>,
    shown: Res<Highlighted>,
    palette: Option<Res<Palette>>,
    mut materials: ResMut<Assets<crate::art::SeaMaterial>>,
    mut last: Local<Option<TintState>>,
) {
    let Some(palette) = palette else { return };
    let calm = crate::access::reduce_motion();
    let now = (
        shown.0,
        crate::access::colour_safe(),
        crate::access::high_contrast(),
        calm,
    );
    let changed = *last != Some(now) || palette.is_changed();
    // The glow breathes, so the picked material changes every frame unless motion is reduced.
    let breathing = shown.0.is_some() && !calm;
    if !changed && !breathing {
        return;
    }
    let glow = glow_color().to_linear();
    let strength = match shown.0 {
        Some(_) if calm => 1.4,
        Some(_) => 1.0 + 0.8 * (0.5 + 0.5 * (time.elapsed_secs() * 2.4).sin()),
        None => 0.0,
    };
    for (sp, look) in palette.looks.iter().enumerate() {
        let Some(look) = look else { continue };
        let picked = shown.0 == Some(sp);
        if !changed && !picked {
            continue;
        }
        let Some(mut m) = materials.get_mut(&look.material) else {
            continue;
        };
        let alpha = m.base.base_color.alpha();
        let level = match shown.0 {
            Some(p) if p != sp => dim_level(),
            _ => 1.0,
        };
        m.base.base_color = Color::linear_rgba(level, level, level, alpha);
        m.extension.params.mark = if picked {
            Vec4::new(glow.red, glow.green, glow.blue, strength)
        } else {
            Vec4::ZERO
        };
    }
    *last = Some(now);
}

/// A ring in each nearby zone where the picked species lives, at the band it is most common
/// in, fainter where it is scarce. Farther out the Species map layer shows where it is.
fn mark_zones(
    shown: Res<Highlighted>,
    sim: Res<SimRes>,
    cam: Res<crate::camera::OrbitCam>,
    settings: Res<crate::settings::Settings>,
    mut gizmos: Gizmos,
) {
    let Some(sp) = shown.0 else { return };
    let world = &sim.0.world;
    if sp >= world.n_species {
        return;
    }
    let color = glow_color();
    let (near, _) = settings.graphics.creature_rings();
    let (fx, fz) = col_at(world, cam.focus);
    let (w, h) = (world.width as i64, world.height as i64);
    for z in (fz - near).max(0)..=(fz + near).min(h - 1) {
        for x in (fx - near).max(0)..=(fx + near).min(w - 1) {
            let col = (z * w + x) as usize;
            let Some((slot, pop)) = most_common(world, col, sp) else {
                continue;
            };
            let c = col_center(world, col);
            let floor = depth_to_y(world.columns[col].depth);
            let y = if slot == SEAFLOOR {
                floor + 0.15
            } else {
                let (top, bottom) = slot_y_range(world, col, slot);
                (bottom.max(floor) + 0.15).min(top)
            };
            // Scarce: faint; plentiful: bold.
            let alpha = (0.35 + 0.2 * (1.0 + pop * 4.0).log2()).min(0.95) as f32;
            gizmos.circle(
                Isometry3d::new(
                    Vec3::new(c.x, y, c.z),
                    Quat::from_rotation_x(std::f32::consts::FRAC_PI_2),
                ),
                super::COL * 0.44,
                color.with_alpha(alpha),
            );
        }
    }
}

/// The band where a species is most plentiful in a zone, and how plentiful.
fn most_common(world: &World, col: usize, sp: usize) -> Option<(usize, f64)> {
    let mut best: Option<(usize, f64)> = None;
    for slot in 0..SLOTS {
        let cell = World::cell_index(col, slot);
        if !world.cells[cell].exists {
            continue;
        }
        let b = world.pop(cell, sp);
        if b > 0.05 && best.is_none_or(|(_, p)| b > p) {
            best = Some((slot, b));
        }
    }
    best
}
