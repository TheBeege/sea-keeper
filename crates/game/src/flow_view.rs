//! The flow layers: small arrows that drift with the water.
//!
//! - Currents: arrows glide sideways through the viewed band, over tiles showing water that is
//!   warmer or colder than usual (heat the current brought).
//! - Up/down: flecks rise or sink inside each zone, over tiles showing how fast.
//! - 3D flow: arrows travel through the whole water column, sideways in the top two bands and
//!   up or down everywhere, coloured by the water's temperature.
//!
//! Speeds are sped up so the slow sea reads at a glance; arrows keep moving while the game is
//! paused. With reduced motion on they stand still on a grid, one per zone.
//! Nothing here changes the sim.

use crate::camera::OrbitCam;
use crate::view::{COL, DepthSlice, Overlay, depth_to_y, slot_y_range};
use crate::{AppState, sim_plugin::SimRes};
use bevy::prelude::*;
use sim::{SEAFLOOR, Sim, World};

/// Heat anomaly (degrees C) that reaches the ends of the Currents layer's ramp.
pub const HEAT_SCALE: f64 = 1.5;
/// Vertical flow that reaches the ends of the Up/down layer's ramp.
pub const VERTICAL_SCALE: f64 = 1.0;
/// How many arrows the layers draw at most.
const POOL: usize = 1200;
/// World units per second for a current of one zone per tick (so the fastest sim current,
/// 0.05 zones a tick, glides about 8 units, most of a zone, each second).
const SIDE_SPEED: f32 = COL * 16.0;
/// World units per second per unit of vertical flow.
const UP_SPEED: f32 = 2.5;

pub struct FlowViewPlugin;

impl Plugin for FlowViewPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Streaks>()
            .add_systems(OnEnter(AppState::Playing), spawn_pool)
            .add_systems(OnExit(AppState::Playing), clear_pool)
            .add_systems(
                Update,
                (recolor, animate)
                    .chain()
                    .run_if(in_state(AppState::Playing)),
            );
    }
}

#[derive(Clone, Copy, Default)]
struct Streak {
    pos: Vec3,
    age: f32,
    life: f32,
    /// Which material the arrow wears now (index into `Streaks::mats`).
    mat: usize,
    alive: bool,
}

#[derive(Resource, Default)]
struct Streaks {
    list: Vec<Streak>,
    /// Arrow body and head entities, per streak.
    bodies: Vec<Entity>,
    heads: Vec<Entity>,
    roots: Vec<Entity>,
    /// 0 = plain light arrows; 1.. = temperature steps of the forecast ramp.
    mats: Vec<Handle<StandardMaterial>>,
    rng: u64,
    /// What the arrows were laid out for, so a change of layer, band or calm reseeds them.
    shown: Option<(Overlay, usize, bool)>,
    /// Where the camera looked when the calm grid was laid out.
    grid_at: Option<(i64, i64, i64)>,
}

impl Streaks {
    fn rand(&mut self) -> f32 {
        // xorshift64*: plenty for scattering arrows.
        let mut x = self.rng.max(1);
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.rng = x;
        ((x.wrapping_mul(0x2545_f491_4f6c_dd1d) >> 40) as f32) / (1u64 << 24) as f32
    }
}

#[derive(Component)]
struct FlowArrow;

fn arrow_material(materials: &mut Assets<StandardMaterial>, c: Color) -> Handle<StandardMaterial> {
    materials.add(StandardMaterial {
        base_color: c,
        unlit: true,
        fog_enabled: false,
        alpha_mode: AlphaMode::Blend,
        ..default()
    })
}

fn temp_color(i: usize) -> Color {
    crate::light::step_color(i).with_alpha(0.95)
}

/// Dark ink, so arrows read over every step of the pale two-sided ramp.
const LIGHT_ARROW: Color = Color::srgba(0.04, 0.09, 0.18, 0.88);

fn spawn_pool(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut streaks: ResMut<Streaks>,
) {
    let body = meshes.add(Cuboid::new(1.0, 1.0, 1.0));
    // A cone pointing along +X.
    let head = meshes.add(
        Cone {
            radius: 0.5,
            height: 1.0,
        }
        .mesh()
        .resolution(8)
        .build()
        .rotated_by(Quat::from_rotation_z(-std::f32::consts::FRAC_PI_2)),
    );
    let mut mats = vec![arrow_material(&mut materials, LIGHT_ARROW)];
    for i in 0..crate::light::STEPS {
        mats.push(arrow_material(&mut materials, temp_color(i)));
    }
    let mut s = Streaks {
        rng: 0x9e37_79b9_7f4a_7c15,
        mats,
        ..default()
    };
    for _ in 0..POOL {
        let mut b = Entity::PLACEHOLDER;
        let mut h = Entity::PLACEHOLDER;
        let root = commands
            .spawn((FlowArrow, Transform::default(), Visibility::Hidden))
            .with_children(|p| {
                b = p
                    .spawn((
                        Mesh3d(body.clone()),
                        MeshMaterial3d(s.mats[0].clone()),
                        Transform::default(),
                    ))
                    .id();
                h = p
                    .spawn((
                        Mesh3d(head.clone()),
                        MeshMaterial3d(s.mats[0].clone()),
                        Transform::default(),
                    ))
                    .id();
            })
            .id();
        s.roots.push(root);
        s.bodies.push(b);
        s.heads.push(h);
        s.list.push(Streak::default());
    }
    *streaks = s;
}

fn clear_pool(
    mut commands: Commands,
    q: Query<Entity, With<FlowArrow>>,
    mut streaks: ResMut<Streaks>,
) {
    for e in &q {
        commands.entity(e).despawn();
    }
    *streaks = Streaks::default();
}

/// Repaint the temperature arrows when the colour palette changes in the settings.
fn recolor(
    streaks: Res<Streaks>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut last: Local<Option<crate::access::Palette>>,
) {
    let now = crate::access::palette();
    if *last == Some(now) || streaks.mats.is_empty() {
        return;
    }
    *last = Some(now);
    for (i, h) in streaks.mats.iter().enumerate().skip(1) {
        if let Some(mut m) = materials.get_mut(h) {
            m.base_color = temp_color(i - 1);
        }
    }
}

/// Map position to the zone under it.
fn col_at(world: &World, p: Vec3) -> Option<usize> {
    let x = (p.x / COL + world.width as f32 / 2.0).floor();
    let z = (p.z / COL + world.height as f32 / 2.0).floor();
    if x < 0.0 || z < 0.0 || x >= world.width as f32 || z >= world.height as f32 {
        return None;
    }
    Some(z as usize * world.width + x as usize)
}

/// The band (water slot) at height `y` in a column, if there is water there.
fn slot_at(world: &World, col: usize, y: f32) -> Option<usize> {
    (0..SEAFLOOR).find(|&s| {
        if !world.cells[World::cell_index(col, s)].exists {
            return false;
        }
        let (top, bottom) = slot_y_range(world, col, s);
        y <= top && y >= bottom
    })
}

/// Sideways current at a point, blended between the four nearest zones so arrows turn smoothly.
fn side_current(sim: &Sim, p: Vec3, slot: usize) -> Vec3 {
    let w = &sim.world;
    let fx = p.x / COL + w.width as f32 / 2.0 - 0.5;
    let fz = p.z / COL + w.height as f32 / 2.0 - 0.5;
    let (x0, z0) = (fx.floor(), fz.floor());
    let (tx, tz) = (fx - x0, fz - z0);
    let mut v = Vec3::ZERO;
    for (dx, dz, k) in [
        (0.0, 0.0, (1.0 - tx) * (1.0 - tz)),
        (1.0, 0.0, tx * (1.0 - tz)),
        (0.0, 1.0, (1.0 - tx) * tz),
        (1.0, 1.0, tx * tz),
    ] {
        let x = (x0 + dx).clamp(0.0, w.width as f32 - 1.0) as usize;
        let z = (z0 + dz).clamp(0.0, w.height as f32 - 1.0) as usize;
        let (cx, cy) = sim.current_at(z * w.width + x, slot);
        v += Vec3::new(cx as f32, 0.0, cy as f32) * k;
    }
    v * SIDE_SPEED
}

/// Where a layer's arrow lives: (velocity in world units per second, material index), or None
/// when the point has left the water the layer shows.
fn sample(sim: &Sim, mode: Overlay, slice: usize, p: Vec3) -> Option<(Vec3, usize)> {
    let world = &sim.world;
    let col = col_at(world, p)?;
    match mode {
        Overlay::Currents => {
            if !world.cells[World::cell_index(col, slice)].exists {
                return None;
            }
            Some((side_current(sim, p, slice), 0))
        }
        Overlay::UpDown => {
            let up = sim.vertical_flow(col) as f32 * UP_SPEED;
            Some((Vec3::Y * up, 0))
        }
        Overlay::Flow3d => {
            let slot = slot_at(world, col, p.y)?;
            if slot < slice {
                return None;
            }
            let v = side_current(sim, p, slot) + Vec3::Y * sim.vertical_flow(col) as f32 * UP_SPEED;
            let t = world.cells[World::cell_index(col, slot)].temperature;
            Some((v, 1 + crate::light::step_of(t / 35.0)))
        }
        _ => None,
    }
}

/// The y range an arrow may use in a column: the viewed band for the flat layers, everything
/// from the viewed band down to the seafloor for the 3D one. None if there is no such water.
fn y_range(world: &World, mode: Overlay, slice: usize, col: usize) -> Option<(f32, f32)> {
    if !world.cells[World::cell_index(col, slice)].exists {
        return None;
    }
    let (top, bottom) = slot_y_range(world, col, slice);
    match mode {
        // Just above the layer's tiles, which sit 0.4 above the band's top.
        Overlay::Currents => Some((top + 1.2, top + 1.2)),
        Overlay::UpDown => Some((top - 0.3, bottom + 0.3)),
        _ => Some((top - 0.3, depth_to_y(world.columns[col].depth) + 0.5)),
    }
}

/// Place an arrow at a random spot near the camera's focus (or on zone `grid` when calm).
#[allow(clippy::too_many_arguments)]
fn place(
    s: &mut Streaks,
    i: usize,
    sim: &Sim,
    mode: Overlay,
    slice: usize,
    centre: Vec3,
    radius: f32,
    grid: Option<usize>,
) {
    let world = &sim.world;
    for _ in 0..6 {
        let (p, col) = if let Some(col) = grid {
            let c = crate::view::col_center(world, col);
            (c, col)
        } else {
            let a = s.rand() * std::f32::consts::TAU;
            let r = radius * s.rand().sqrt();
            let p = centre + Vec3::new(a.cos() * r, 0.0, a.sin() * r);
            match col_at(world, p) {
                Some(col) => (p, col),
                None => continue,
            }
        };
        let Some((top, bottom)) = y_range(world, mode, slice, col) else {
            if grid.is_some() {
                break;
            }
            continue;
        };
        let y = if grid.is_some() {
            (top + bottom) * 0.5
        } else {
            bottom + (top - bottom) * s.rand()
        };
        let life = 2.5 + 2.5 * s.rand();
        s.list[i] = Streak {
            pos: Vec3::new(p.x, y, p.z),
            age: if grid.is_some() { 0.0 } else { -0.3 * s.rand() },
            life,
            mat: s.list[i].mat,
            alive: true,
        };
        return;
    }
    s.list[i].alive = false;
}

#[allow(clippy::too_many_arguments)]
fn animate(
    time: Res<Time>,
    sim: Res<SimRes>,
    overlay: Res<Overlay>,
    slice: Res<DepthSlice>,
    cam: Res<OrbitCam>,
    mut streaks: ResMut<Streaks>,
    mut roots: Query<(&mut Transform, &mut Visibility), With<FlowArrow>>,
    mut parts: Query<(&mut Transform, &mut MeshMaterial3d<StandardMaterial>), Without<FlowArrow>>,
) {
    let s = &mut *streaks;
    if s.list.is_empty() {
        return;
    }
    let mode = *overlay;
    let calm = crate::access::reduce_motion();
    if !mode.is_flow() {
        if s.shown.is_some() {
            s.shown = None;
            for &r in &s.roots {
                if let Ok((_, mut v)) = roots.get_mut(r) {
                    *v = Visibility::Hidden;
                }
            }
        }
        return;
    }
    let sim = &sim.0;
    let world = &sim.world;
    let slice = slice.0.min(3);
    // Arrows cover the view: a wider patch and bigger arrows as the camera pulls back.
    let size = (cam.distance / 110.0).clamp(0.5, 4.0);
    let radius = (cam.distance * 0.9).clamp(40.0, 420.0);
    let centre = cam.focus;
    let key = (mode, slice, calm);
    let fresh = s.shown != Some(key);
    s.shown = Some(key);
    let dt = time.delta_secs().min(0.1);

    if calm {
        // One still arrow per zone around the focus, laid out again when the camera moves on.
        let step = (size.round() as i64).max(1);
        let at = (
            (centre.x / COL / step as f32).round() as i64,
            (centre.z / COL / step as f32).round() as i64,
            step,
        );
        if fresh || s.grid_at != Some(at) {
            s.grid_at = Some(at);
            let reach = ((radius / COL) as i64 / step).max(1);
            let side = (POOL as f64).sqrt() as i64;
            let reach = reach.min(side / 2);
            let mut i = 0;
            for gz in -reach..=reach {
                for gx in -reach..=reach {
                    if i >= POOL {
                        break;
                    }
                    let p = Vec3::new(
                        (at.0 * step + gx * step) as f32 * COL,
                        0.0,
                        (at.1 * step + gz * step) as f32 * COL,
                    );
                    if let Some(col) = col_at(world, p) {
                        place(s, i, sim, mode, slice, centre, radius, Some(col));
                        i += 1;
                    }
                }
            }
            for j in i..POOL {
                s.list[j].alive = false;
            }
        }
    } else {
        s.grid_at = None;
        for i in 0..POOL {
            let st = s.list[i];
            let far = st.pos.xz().distance(centre.xz()) > radius * 1.15;
            if fresh || !st.alive || st.age >= st.life || far {
                place(s, i, sim, mode, slice, centre, radius, None);
                if fresh {
                    // Start part-way through life so they don't all fade in together.
                    let life = s.list[i].life;
                    s.list[i].age = life * s.rand();
                }
            }
        }
    }

    for i in 0..POOL {
        let mut st = s.list[i];
        let root = s.roots[i];
        let Ok((mut tr, mut vis)) = roots.get_mut(root) else {
            continue;
        };
        if !st.alive {
            *vis = Visibility::Hidden;
            continue;
        }
        let Some((vel, mat)) = sample(sim, mode, slice, st.pos) else {
            st.alive = false;
            s.list[i] = st;
            *vis = Visibility::Hidden;
            continue;
        };
        if !calm {
            st.pos += vel * dt;
            st.age += dt;
            // Flecks in the up/down layer wrap around within their band.
            if mode == Overlay::UpDown
                && let Some(col) = col_at(world, st.pos)
                && let Some((top, bottom)) = y_range(world, mode, slice, col)
            {
                if st.pos.y > top {
                    st.pos.y = bottom;
                } else if st.pos.y < bottom {
                    st.pos.y = top;
                }
            }
        }
        let speed = vel.length();
        // Fade in and out by size: the materials are shared, so alpha can't do it.
        let grow = if calm {
            1.0
        } else {
            let a = (st.age / 0.5).clamp(0.0, 1.0);
            let b = ((st.life - st.age) / 0.7).clamp(0.0, 1.0);
            a.min(b)
        };
        let dir = if speed > 1e-4 { vel / speed } else { Vec3::X };
        // Still water shows as a dot; faster water as a longer arrow.
        let len = (speed * 0.6).clamp(0.0, 6.0) * size;
        let thick = 0.32 * size;
        tr.translation = st.pos;
        tr.rotation = Quat::from_rotation_arc(Vec3::X, dir);
        tr.scale = Vec3::splat(grow.max(0.001));
        *vis = Visibility::Visible;
        let slow = speed < 0.15;
        if let Ok((mut bt, mut bm)) = parts.get_mut(s.bodies[i]) {
            bt.translation = Vec3::new(-len * 0.5, 0.0, 0.0);
            bt.scale = Vec3::new(len.max(thick), thick, thick);
            if st.mat != mat || fresh {
                bm.0 = s.mats[mat].clone();
            }
        }
        if let Ok((mut ht, mut hm)) = parts.get_mut(s.heads[i]) {
            // No arrowhead on still water: there's no direction to show.
            let h = if slow { 0.0 } else { 1.0 };
            ht.translation = Vec3::new(0.35 * size, 0.0, 0.0);
            ht.scale =
                Vec3::new(1.1 * size * h, 0.9 * size * h, 0.9 * size * h).max(Vec3::splat(1e-4));
            if st.mat != mat || fresh {
                hm.0 = s.mats[mat].clone();
            }
        }
        st.mat = mat;
        s.list[i] = st;
    }
}
