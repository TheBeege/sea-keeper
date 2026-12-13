//! Draws the sim: seafloor pillars, water, vents, plankton haze, animals and overlays.
//! Nothing here changes the sim.

use crate::camera::MainCamera;
use crate::{AppState, sim_plugin::SimRes};
use bevy::prelude::*;
use sim::{Band, Energy, Movement, Role, SEAFLOOR, SLOTS, World};
use std::collections::HashMap;

/// Mesh, material and scale for one species.
type Look = (Handle<Mesh>, Handle<StandardMaterial>, f32);

/// World units per column.
pub const COL: f32 = 10.0;
/// World units per meter of depth (vertical exaggeration x5 relative to a 3 km column).
pub const DEPTH_SCALE: f32 = 1.0 / 60.0;
/// Bottom of every seafloor pillar.
const BASE_Y: f32 = -95.0;

pub fn depth_to_y(depth: f64) -> f32 {
    -(depth as f32) * DEPTH_SCALE
}

pub fn col_center(world: &World, col: usize) -> Vec3 {
    let (x, y) = world.col_xy(col);
    Vec3::new(
        (x as f32 - world.width as f32 / 2.0 + 0.5) * COL,
        0.0,
        (y as f32 - world.height as f32 / 2.0 + 0.5) * COL,
    )
}

/// Vertical range (top, bottom) of a slot in a column, in world units.
pub fn slot_y_range(world: &World, col: usize, slot: usize) -> (f32, f32) {
    let floor = depth_to_y(world.columns[col].depth);
    if slot == SEAFLOOR {
        return (floor + 2.0, floor);
    }
    let (top, bottom) = Band::from_index(slot).depth_range();
    let t = depth_to_y(top);
    let b = depth_to_y(bottom).max(floor);
    (t, b)
}

/// The column under the cursor, if any.
#[derive(Resource, Default)]
pub struct Pointer {
    pub hovered_col: Option<usize>,
}

/// Hide bands shallower than this slot (0 shows everything).
#[derive(Resource, Default)]
pub struct DepthSlice(pub usize);

/// What the overlay tiles show.
#[derive(Resource, Default, Clone, Copy, PartialEq, Eq, Debug)]
pub enum Overlay {
    #[default]
    None,
    Nitrate,
    Iron,
    Silica,
    Sulfide,
    Temperature,
    Species,
}

impl Overlay {
    pub fn next(self) -> Overlay {
        use Overlay::*;
        match self {
            None => Nitrate,
            Nitrate => Iron,
            Iron => Silica,
            Silica => Sulfide,
            Sulfide => Temperature,
            Temperature => Species,
            Species => None,
        }
    }
    pub fn label(self) -> String {
        crate::i18n::t(match self {
            Overlay::None => "overlay-off",
            Overlay::Nitrate => "overlay-nitrate",
            Overlay::Iron => "overlay-iron",
            Overlay::Silica => "overlay-silica",
            Overlay::Sulfide => "overlay-sulfide",
            Overlay::Temperature => "overlay-temperature",
            Overlay::Species => "overlay-species",
        })
    }
}

/// Currently selected column and species.
#[derive(Resource, Default)]
pub struct Selection {
    pub col: Option<usize>,
    pub species: Option<usize>,
}

#[derive(Component)]
struct Pillar(usize);
#[derive(Component)]
struct Haze(usize);
#[derive(Component)]
struct OverlayTile(usize);
#[derive(Component)]
struct WaterSurface;
#[derive(Component)]
struct VentVisual(usize);
/// A cold seep: a pale mound of methane ice with a thin stream of bubbles.
#[derive(Component)]
struct SeepVisual(usize);
#[derive(Component)]
struct SeepBubble {
    phase: f32,
}
#[derive(Component)]
struct PlumePuff {
    phase: f32,
}

/// An animal or microbe instance.
#[derive(Component)]
struct Critter {
    base: Vec3,
    phase: f32,
    amp: f32,
    slot: usize,
}

#[derive(Resource)]
struct Palette {
    sand: Handle<StandardMaterial>,
    rock: Handle<StandardMaterial>,
    basalt: Handle<StandardMaterial>,
    haze: Vec<Handle<StandardMaterial>>,
    ramp: Vec<Handle<StandardMaterial>>,
    chimney: Handle<StandardMaterial>,
    glow: Handle<StandardMaterial>,
    plume: Handle<StandardMaterial>,
    plume_mesh: Handle<Mesh>,
    chimney_mesh: Handle<Mesh>,
    glow_mesh: Handle<Mesh>,
    looks: Vec<Option<Look>>,
}

#[derive(Resource, Default)]
struct LifeVisuals {
    entities: HashMap<(usize, usize), Vec<Entity>>,
    timer: f32,
}

pub struct ViewPlugin;

impl Plugin for ViewPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Pointer>()
            .init_resource::<DepthSlice>()
            .init_resource::<Overlay>()
            .init_resource::<Selection>()
            .init_resource::<LifeVisuals>()
            .add_systems(OnEnter(AppState::Playing), build_scene)
            .add_systems(
                Update,
                (
                    sync_terrain,
                    sync_haze,
                    sync_vents,
                    animate_plumes,
                    animate_seeps,
                    sync_life,
                    animate_critters,
                    sync_overlay,
                    view_keys,
                    pick_column,
                    draw_highlights,
                )
                    .run_if(in_state(AppState::Playing)),
            );
    }
}

fn mat(
    materials: &mut Assets<StandardMaterial>,
    color: Color,
    unlit: bool,
) -> Handle<StandardMaterial> {
    let alpha = color.alpha() < 1.0;
    materials.add(StandardMaterial {
        base_color: color,
        unlit,
        alpha_mode: if alpha {
            AlphaMode::Blend
        } else {
            AlphaMode::Opaque
        },
        perceptual_roughness: 0.9,
        ..default()
    })
}

/// Pick a mesh, color and size for each species.
fn species_look(
    id: &str,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) -> Option<(Handle<Mesh>, Handle<StandardMaterial>, f32)> {
    let sphere = || Sphere::new(0.5);
    let (mesh, color, size): (Mesh, Color, f32) = match id {
        "sulfur_bacteria" => (
            Cylinder::new(0.9, 0.08).into(),
            Color::srgb(0.95, 0.95, 0.9),
            1.0,
        ),
        "vent_archaea" => (
            Cylinder::new(0.7, 0.08).into(),
            Color::srgb(0.95, 0.6, 0.2),
            1.0,
        ),
        "giant_tubeworm" => (
            Cylinder::new(0.12, 2.2).into(),
            Color::srgb(0.85, 0.15, 0.15),
            1.0,
        ),
        "vent_mussel" => (sphere().into(), Color::srgb(0.35, 0.3, 0.25), 0.5),
        "vent_shrimp" => (
            Capsule3d::new(0.12, 0.4).into(),
            Color::srgb(0.95, 0.85, 0.8),
            1.0,
        ),
        "pompeii_worm" => (
            Cylinder::new(0.08, 0.8).into(),
            Color::srgb(0.7, 0.7, 0.65),
            1.0,
        ),
        "vent_limpet" => (
            Cone {
                radius: 0.25,
                height: 0.2,
            }
            .into(),
            Color::srgb(0.75, 0.7, 0.55),
            1.0,
        ),
        "yeti_crab" => (
            Cuboid::new(0.6, 0.25, 0.4).into(),
            Color::srgb(0.98, 0.98, 0.95),
            1.0,
        ),
        "vent_crab" => (
            Cuboid::new(0.8, 0.25, 0.6).into(),
            Color::srgb(0.92, 0.9, 0.85),
            1.0,
        ),
        "vent_eelpout" => (
            Capsule3d::new(0.15, 1.2).into(),
            Color::srgb(0.85, 0.65, 0.65),
            1.0,
        ),
        "vent_octopus" => (sphere().into(), Color::srgb(0.9, 0.85, 0.9), 0.7),
        "squat_lobster" => (
            Cuboid::new(0.5, 0.2, 0.3).into(),
            Color::srgb(0.95, 0.55, 0.3),
            1.0,
        ),
        "copepods" => (sphere().into(), Color::srgb(0.95, 0.55, 0.2), 0.25),
        "krill" => (
            Capsule3d::new(0.1, 0.35).into(),
            Color::srgb(1.0, 0.45, 0.5),
            1.0,
        ),
        "salps" => (
            Capsule3d::new(0.25, 0.8).into(),
            Color::srgba(0.8, 0.9, 1.0, 0.45),
            1.0,
        ),
        "anchovy" => (
            Capsule3d::new(0.15, 0.8).into(),
            Color::srgb(0.75, 0.8, 0.85),
            1.0,
        ),
        "sardine" => (
            Capsule3d::new(0.18, 0.9).into(),
            Color::srgb(0.6, 0.7, 0.8),
            1.0,
        ),
        "lanternfish" => (
            Capsule3d::new(0.15, 0.6).into(),
            Color::srgb(0.25, 0.3, 0.45),
            1.0,
        ),
        "moon_jelly" => (sphere().into(), Color::srgba(0.85, 0.85, 1.0, 0.5), 1.1),
        "reef_coral" => (
            Cone {
                radius: 0.6,
                height: 0.7,
            }
            .into(),
            Color::srgb(0.95, 0.55, 0.45),
            1.0,
        ),
        "parrotfish" => (
            Capsule3d::new(0.25, 0.6).into(),
            Color::srgb(0.2, 0.75, 0.65),
            1.0,
        ),
        "crown_of_thorns" => (
            Cylinder::new(0.6, 0.15).into(),
            Color::srgb(0.55, 0.2, 0.35),
            0.7,
        ),
        "sea_cucumber" => (
            Capsule3d::new(0.15, 0.6).into(),
            Color::srgb(0.35, 0.25, 0.2),
            0.6,
        ),
        "giant_triton" => (
            Cone {
                radius: 0.3,
                height: 0.9,
            }
            .into(),
            Color::srgb(0.9, 0.8, 0.6),
            0.8,
        ),
        "humphead_wrasse" => (
            Capsule3d::new(0.45, 1.0).into(),
            Color::srgb(0.25, 0.55, 0.5),
            1.6,
        ),
        "methane_archaea" => (
            Cylinder::new(0.8, 0.08).into(),
            Color::srgb(0.85, 0.75, 0.9),
            1.0,
        ),
        "seep_tubeworm" => (
            Cylinder::new(0.08, 2.6).into(),
            Color::srgb(0.85, 0.75, 0.55),
            1.0,
        ),
        "seep_mussel" => (sphere().into(), Color::srgb(0.3, 0.25, 0.2), 0.5),
        "seep_clam" => (sphere().into(), Color::srgb(0.95, 0.93, 0.88), 0.6),
        "ice_worm" => (
            Capsule3d::new(0.06, 0.3).into(),
            Color::srgb(0.95, 0.6, 0.65),
            1.0,
        ),
        "hagfish" => (
            Capsule3d::new(0.12, 1.4).into(),
            Color::srgb(0.75, 0.55, 0.6),
            1.0,
        ),
        "seep_sea_star" => (
            Cylinder::new(0.5, 0.1).into(),
            Color::srgb(0.95, 0.45, 0.25),
            1.0,
        ),
        "reef_shark" => (
            Capsule3d::new(0.3, 1.6).into(),
            Color::srgb(0.6, 0.6, 0.62),
            1.8,
        ),
        "giant_kelp" => (
            Cylinder::new(0.12, 3.0).into(),
            Color::srgb(0.45, 0.4, 0.12),
            1.4,
        ),
        "purple_urchin" => (sphere().into(), Color::srgb(0.4, 0.15, 0.45), 0.45),
        "red_abalone" => (
            Cylinder::new(0.5, 0.2).into(),
            Color::srgb(0.6, 0.3, 0.25),
            0.6,
        ),
        "sea_otter" => (
            Capsule3d::new(0.3, 1.0).into(),
            Color::srgb(0.4, 0.28, 0.18),
            1.5,
        ),
        "sheephead" => (
            Capsule3d::new(0.25, 0.8).into(),
            Color::srgb(0.75, 0.3, 0.3),
            1.2,
        ),
        "harbor_seal" => (
            Capsule3d::new(0.4, 1.3).into(),
            Color::srgb(0.55, 0.55, 0.5),
            1.8,
        ),
        "humboldt_squid" => (
            Cone {
                radius: 0.3,
                height: 1.4,
            }
            .into(),
            Color::srgb(0.8, 0.25, 0.25),
            1.6,
        ),
        "bluefin_tuna" => (
            Capsule3d::new(0.35, 1.4).into(),
            Color::srgb(0.2, 0.3, 0.55),
            2.0,
        ),
        "leatherback" => (
            Cylinder::new(0.8, 0.3).into(),
            Color::srgb(0.2, 0.22, 0.25),
            2.2,
        ),
        "grenadier" => (
            Cone {
                radius: 0.25,
                height: 1.6,
            }
            .into(),
            Color::srgb(0.6, 0.55, 0.5),
            1.6,
        ),
        _ => return None, // phytoplankton are drawn as haze
    };
    Some((meshes.add(mesh), mat(materials, color, false), size))
}

#[allow(clippy::type_complexity)]
fn build_scene(
    mut commands: Commands,
    sim: Res<SimRes>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    old: Query<
        Entity,
        Or<(
            With<Pillar>,
            With<Haze>,
            With<OverlayTile>,
            With<WaterSurface>,
            With<VentVisual>,
            With<SeepVisual>,
            With<Critter>,
        )>,
    >,
    mut life: ResMut<LifeVisuals>,
) {
    for e in &old {
        commands.entity(e).despawn();
    }
    life.entities.clear();
    let world = &sim.0.world;
    let haze: Vec<_> = (0..8)
        .map(|i| {
            let a = 0.04 + 0.05 * i as f32;
            mat(&mut materials, Color::srgba(0.3, 0.85, 0.45, a), true)
        })
        .collect();
    let ramp: Vec<_> = (0..8)
        .map(|i| {
            let t = i as f32 / 7.0;
            mat(
                &mut materials,
                Color::srgba(0.1 + 0.9 * t, 0.2 + 0.6 * t, 0.8 - 0.7 * t, 0.75),
                true,
            )
        })
        .collect();
    let looks = sim
        .0
        .data
        .species
        .iter()
        .map(|s| species_look(&s.id, &mut meshes, &mut materials))
        .collect();
    let palette = Palette {
        sand: mat(&mut materials, Color::srgb(0.76, 0.68, 0.5), false),
        rock: mat(&mut materials, Color::srgb(0.38, 0.33, 0.3), false),
        basalt: mat(&mut materials, Color::srgb(0.18, 0.17, 0.18), false),
        haze,
        ramp,
        chimney: mat(&mut materials, Color::srgb(0.1, 0.08, 0.07), false),
        glow: materials.add(StandardMaterial {
            base_color: Color::srgb(1.0, 0.5, 0.1),
            emissive: LinearRgba::rgb(8.0, 3.0, 0.5),
            ..default()
        }),
        plume: mat(&mut materials, Color::srgba(0.05, 0.05, 0.05, 0.35), true),
        plume_mesh: meshes.add(Sphere::new(1.0)),
        chimney_mesh: meshes.add(Cone {
            radius: 1.6,
            height: 5.0,
        }),
        glow_mesh: meshes.add(Sphere::new(0.7)),
        looks,
    };

    // Cold seeps never move or die, so spawn them once.
    let mound_mesh = meshes.add(Sphere::new(1.0));
    let mound_mat = mat(&mut materials, Color::srgb(0.93, 0.93, 0.85), false);
    let bubble_mesh = meshes.add(Sphere::new(0.25));
    let bubble_mat = mat(&mut materials, Color::srgba(0.85, 0.95, 1.0, 0.6), true);
    for &col in &world.seeps {
        let c = col_center(world, col);
        let y = depth_to_y(world.columns[col].depth);
        commands
            .spawn((
                SeepVisual(col),
                Transform::from_translation(Vec3::new(c.x - 1.5, y, c.z - 1.5)),
                Visibility::Visible,
            ))
            .with_children(|p| {
                p.spawn((
                    Mesh3d(mound_mesh.clone()),
                    MeshMaterial3d(mound_mat.clone()),
                    Transform::from_scale(Vec3::new(1.8, 0.6, 1.4)),
                ));
                for i in 0..5 {
                    p.spawn((
                        SeepBubble {
                            phase: i as f32 / 5.0,
                        },
                        Mesh3d(bubble_mesh.clone()),
                        MeshMaterial3d(bubble_mat.clone()),
                        Transform::from_xyz(0.0, 1.0, 0.0),
                    ));
                }
            });
    }

    let unit_cube = meshes.add(Cuboid::new(1.0, 1.0, 1.0));
    for col in 0..world.columns.len() {
        let c = col_center(world, col);
        commands.spawn((
            Pillar(col),
            Mesh3d(unit_cube.clone()),
            MeshMaterial3d(palette.rock.clone()),
            Transform::from_translation(c),
        ));
        if world.cells[World::cell_index(col, 0)].exists {
            commands.spawn((
                Haze(col),
                Mesh3d(unit_cube.clone()),
                MeshMaterial3d(palette.haze[0].clone()),
                Transform::from_translation(c + Vec3::Y * -1.7).with_scale(Vec3::new(
                    COL * 0.98,
                    3.2,
                    COL * 0.98,
                )),
                Visibility::Hidden,
            ));
        }
        commands.spawn((
            OverlayTile(col),
            Mesh3d(unit_cube.clone()),
            MeshMaterial3d(palette.ramp[0].clone()),
            Transform::from_translation(c).with_scale(Vec3::new(COL * 0.96, 0.3, COL * 0.96)),
            Visibility::Hidden,
        ));
    }
    let size = Vec2::new(world.width as f32 * COL, world.height as f32 * COL);
    commands.spawn((
        WaterSurface,
        Mesh3d(meshes.add(Plane3d::default().mesh().size(size.x, size.y))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgba(0.2, 0.45, 0.7, 0.25),
            alpha_mode: AlphaMode::Blend,
            cull_mode: None,
            perceptual_roughness: 0.2,
            ..default()
        })),
        Transform::from_xyz(0.0, 0.05, 0.0),
    ));
    commands.insert_resource(palette);
}

fn sync_terrain(
    sim: Res<SimRes>,
    palette: Res<Palette>,
    mut q: Query<(
        &Pillar,
        &mut Transform,
        &mut MeshMaterial3d<StandardMaterial>,
    )>,
) {
    let world = &sim.0.world;
    for (p, mut t, mut m) in &mut q {
        let depth = world.columns[p.0].depth;
        let top = depth_to_y(depth);
        let c = col_center(world, p.0);
        t.translation = Vec3::new(c.x, (top + BASE_Y) / 2.0, c.z);
        t.scale = Vec3::new(COL, top - BASE_Y, COL);
        let want = if depth < 250.0 {
            &palette.sand
        } else if world.vent_distance[p.0] <= 1 || depth < 3000.0 {
            &palette.basalt
        } else {
            &palette.rock
        };
        if m.0 != *want {
            m.0 = want.clone();
        }
    }
}

fn sync_haze(
    sim: Res<SimRes>,
    palette: Res<Palette>,
    slice: Res<DepthSlice>,
    mut q: Query<(
        &Haze,
        &mut MeshMaterial3d<StandardMaterial>,
        &mut Visibility,
    )>,
) {
    let s = &sim.0;
    let producers: Vec<usize> = (0..s.data.species.len())
        .filter(|&i| {
            s.data.species[i].role == Role::Producer
                && s.data.species[i].energy == Some(Energy::Light)
                && s.data.species[i].id != "giant_kelp" // drawn as stalks instead
                && s.data.species[i].id != "reef_coral" // drawn as coral heads
        })
        .collect();
    for (h, mut m, mut vis) in &mut q {
        let cell = World::cell_index(h.0, 0);
        let total: f64 = producers.iter().map(|&p| s.world.pop(cell, p)).sum();
        let level = ((total / 6.0).sqrt() * 2.0).min(7.0) as usize;
        let show = slice.0 == 0 && total > 0.5;
        *vis = if show {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
        if m.0 != palette.haze[level] {
            m.0 = palette.haze[level].clone();
        }
    }
}

fn sync_vents(
    mut commands: Commands,
    sim: Res<SimRes>,
    palette: Res<Palette>,
    q: Query<(Entity, &VentVisual)>,
) {
    let world = &sim.0.world;
    let active: Vec<usize> = world
        .vents
        .iter()
        .filter(|v| v.active)
        .map(|v| v.col)
        .collect();
    let mut shown: Vec<usize> = Vec::new();
    for (e, v) in &q {
        if active.contains(&v.0) {
            shown.push(v.0);
        } else {
            commands.entity(e).despawn();
        }
    }
    for col in active {
        if shown.contains(&col) {
            continue;
        }
        let c = col_center(world, col);
        let y = depth_to_y(world.columns[col].depth);
        commands
            .spawn((
                VentVisual(col),
                Transform::from_translation(Vec3::new(c.x + 2.0, y, c.z + 1.5)),
                Visibility::Visible,
            ))
            .with_children(|p| {
                p.spawn((
                    Mesh3d(palette.chimney_mesh.clone()),
                    MeshMaterial3d(palette.chimney.clone()),
                    Transform::from_xyz(0.0, 2.5, 0.0),
                ));
                p.spawn((
                    Mesh3d(palette.glow_mesh.clone()),
                    MeshMaterial3d(palette.glow.clone()),
                    Transform::from_xyz(0.0, 5.0, 0.0),
                ));
                for i in 0..6 {
                    p.spawn((
                        PlumePuff {
                            phase: i as f32 / 6.0,
                        },
                        Mesh3d(palette.plume_mesh.clone()),
                        MeshMaterial3d(palette.plume.clone()),
                        Transform::from_xyz(0.0, 6.0, 0.0),
                    ));
                }
            });
    }
}

fn animate_plumes(
    time: Res<Time>,
    sim: Res<SimRes>,
    vents: Query<(&VentVisual, &Children)>,
    mut puffs: Query<(&PlumePuff, &mut Transform)>,
) {
    let t = time.elapsed_secs() * 0.25;
    for (v, children) in &vents {
        let output = sim
            .0
            .world
            .vents
            .iter()
            .find(|x| x.col == v.0 && x.active)
            .map(|x| x.output as f32)
            .unwrap_or(0.0);
        for child in children.iter() {
            if let Ok((p, mut tr)) = puffs.get_mut(child) {
                let f = (t + p.phase).fract();
                tr.translation = Vec3::new(
                    (f * 9.0).sin() * 0.6,
                    6.0 + f * 14.0 * output.max(0.1),
                    (f * 7.0).cos() * 0.6,
                );
                tr.scale = Vec3::splat((0.6 + f * 2.2) * output.max(0.15));
            }
        }
    }
}

/// Bubbles drift up from each seep; the seep follows the seabed if Poseidon raises it.
fn animate_seeps(
    time: Res<Time>,
    sim: Res<SimRes>,
    mut seeps: Query<(&SeepVisual, &Children, &mut Transform), Without<SeepBubble>>,
    mut bubbles: Query<(&SeepBubble, &mut Transform, &mut Visibility), Without<SeepVisual>>,
) {
    let t = time.elapsed_secs() * 0.4;
    for (sv, children, mut tr) in &mut seeps {
        let world = &sim.0.world;
        tr.translation.y = depth_to_y(world.columns[sv.0].depth);
        let leaking = world
            .seeps
            .iter()
            .position(|&c| c == sv.0)
            .is_some_and(|i| world.seep_active[i]);
        for child in children.iter() {
            if let Ok((b, mut bt, mut vis)) = bubbles.get_mut(child) {
                *vis = if leaking {
                    Visibility::Inherited
                } else {
                    Visibility::Hidden
                };
                let f = (t + b.phase).fract();
                bt.translation = Vec3::new((f * 11.0).sin() * 0.3, 0.8 + f * 10.0, 0.0);
                bt.scale = Vec3::splat(0.6 + f);
            }
        }
    }
}

/// Cheap deterministic hash to scatter instances.
fn hash(a: usize, b: usize, i: usize) -> f32 {
    let mut x = (a as u64).wrapping_mul(0x9E3779B97F4A7C15)
        ^ (b as u64).wrapping_mul(0xC2B2AE3D27D4EB4F)
        ^ (i as u64).wrapping_mul(0x165667B19E3779F9);
    x ^= x >> 29;
    x = x.wrapping_mul(0xBF58476D1CE4E5B9);
    x ^= x >> 32;
    (x % 10_000) as f32 / 10_000.0
}

fn sync_life(
    mut commands: Commands,
    time: Res<Time>,
    sim: Res<SimRes>,
    palette: Res<Palette>,
    mut life: ResMut<LifeVisuals>,
) {
    life.timer -= time.delta_secs();
    if life.timer > 0.0 {
        return;
    }
    life.timer = 0.5;
    let s = &sim.0;
    let world = &s.world;
    let n = world.n_species;
    for cell in 0..world.n_cells() {
        if !world.cells[cell].exists {
            continue;
        }
        let col = cell / SLOTS;
        let slot = cell % SLOTS;
        for sp in 0..n {
            let Some((mesh, material, size)) = &palette.looks[sp] else {
                continue;
            };
            let b = world.pop(cell, sp);
            let want = if b > 0.05 {
                (1.0 + (1.0 + b * 4.0).log2()).min(8.0) as usize
            } else {
                0
            };
            let list = life.entities.entry((cell, sp)).or_default();
            while list.len() > want {
                if let Some(e) = list.pop() {
                    commands.entity(e).despawn();
                }
            }
            if list.len() < want {
                let c = col_center(world, col);
                let (top, bottom) = slot_y_range(world, col, slot);
                let sessile = slot == SEAFLOOR
                    || matches!(s.data.species[sp].movement, Movement::Sessile { .. });
                for i in list.len()..want {
                    let hx = hash(cell, sp, i * 3) - 0.5;
                    let hz = hash(cell, sp, i * 3 + 1) - 0.5;
                    let hy = hash(cell, sp, i * 3 + 2);
                    let y = if sessile {
                        bottom + 0.1 + size * 0.3
                    } else {
                        top + (bottom - top) * (0.1 + 0.8 * hy)
                    };
                    let base = Vec3::new(c.x + hx * COL * 0.85, y, c.z + hz * COL * 0.85);
                    let e = commands
                        .spawn((
                            Critter {
                                base,
                                phase: hy * std::f32::consts::TAU,
                                amp: if sessile { 0.05 } else { 0.8 },
                                slot,
                            },
                            Mesh3d(mesh.clone()),
                            MeshMaterial3d(material.clone()),
                            Transform::from_translation(base).with_scale(Vec3::splat(*size)),
                        ))
                        .id();
                    list.push(e);
                }
            }
        }
    }
}

fn animate_critters(
    time: Res<Time>,
    slice: Res<DepthSlice>,
    mut q: Query<(&Critter, &mut Transform, &mut Visibility)>,
) {
    let t = time.elapsed_secs();
    for (c, mut tr, mut vis) in &mut q {
        let hidden = c.slot < slice.0 && c.slot != SEAFLOOR;
        *vis = if hidden {
            Visibility::Hidden
        } else {
            Visibility::Visible
        };
        if c.amp > 0.1 {
            let a = t * 0.6 + c.phase;
            tr.translation = c.base
                + Vec3::new(
                    a.cos() * c.amp * 2.0,
                    (a * 1.7).sin() * c.amp * 0.3,
                    a.sin() * c.amp * 2.0,
                );
            tr.rotation =
                Quat::from_rotation_y(-a) * Quat::from_rotation_z(std::f32::consts::FRAC_PI_2);
        }
    }
}

fn sync_overlay(
    sim: Res<SimRes>,
    overlay: Res<Overlay>,
    slice: Res<DepthSlice>,
    selection: Res<Selection>,
    palette: Res<Palette>,
    mut q: Query<(
        &OverlayTile,
        &mut Transform,
        &mut MeshMaterial3d<StandardMaterial>,
        &mut Visibility,
    )>,
) {
    let world = &sim.0.world;
    for (tile, mut tr, mut m, mut vis) in &mut q {
        if *overlay == Overlay::None
            || (*overlay == Overlay::Species && selection.species.is_none())
        {
            *vis = Visibility::Hidden;
            continue;
        }
        // Show the band at the depth slice, or the seafloor if that band doesn't exist here.
        let mut slot = slice.0.min(3);
        let mut cell = World::cell_index(tile.0, slot);
        if !world.cells[cell].exists {
            slot = SEAFLOOR;
            cell = World::cell_index(tile.0, slot);
        }
        let env = &world.cells[cell];
        let v = match *overlay {
            Overlay::Nitrate => env.nitrate / 15.0,
            Overlay::Iron => env.iron / 0.6,
            Overlay::Silica => env.silica / 12.0,
            Overlay::Sulfide => env.sulfide / 20.0,
            Overlay::Temperature => env.temperature / 35.0,
            Overlay::Species => {
                let s = selection.species.unwrap_or(0);
                // Show the best slot for that species in this column.
                let best = (0..SLOTS)
                    .map(|sl| world.pop(World::cell_index(tile.0, sl), s))
                    .fold(0.0, f64::max);
                (1.0 + best).log2() / 7.0
            }
            Overlay::None => 0.0,
        };
        let level = (v.clamp(0.0, 1.0) * 7.0).round() as usize;
        if m.0 != palette.ramp[level] {
            m.0 = palette.ramp[level].clone();
        }
        let (top, _) = slot_y_range(world, tile.0, slot);
        let c = col_center(world, tile.0);
        tr.translation = Vec3::new(c.x, top + 0.4, c.z);
        *vis = Visibility::Visible;
    }
}

fn view_keys(
    controls: crate::settings::Controls,
    mut slice: ResMut<DepthSlice>,
    mut overlay: ResMut<Overlay>,
    mut water: Query<&mut Visibility, With<WaterSurface>>,
) {
    if controls.just_pressed(crate::settings::Action::Deeper) {
        slice.0 = (slice.0 + 1).min(3);
    }
    if controls.just_pressed(crate::settings::Action::Shallower) {
        slice.0 = slice.0.saturating_sub(1);
    }
    if controls.just_pressed(crate::settings::Action::Overlay) {
        *overlay = overlay.next();
    }
    for mut v in &mut water {
        *v = if slice.0 == 0 {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }
}

/// March a ray from the cursor until it enters a seafloor pillar.
fn pick_column(
    sim: Res<SimRes>,
    windows: Query<&Window>,
    cams: Query<(&Camera, &GlobalTransform), With<MainCamera>>,
    mut pointer: ResMut<Pointer>,
    ui_scale: Res<UiScale>,
    settings_screen: Res<crate::settings::SettingsScreen>,
) {
    pointer.hovered_col = None;
    if settings_screen.open {
        return;
    }
    let Ok(window) = windows.single() else { return };
    let Some(cursor) = window.cursor_position() else {
        return;
    };
    if crate::ui::cursor_over_ui(cursor, window, ui_scale.0) {
        return;
    }
    let Ok((camera, cam_t)) = cams.single() else {
        return;
    };
    let Ok(ray) = camera.viewport_to_world(cam_t, cursor) else {
        return;
    };
    let world = &sim.0.world;
    let (hw, hh) = (
        world.width as f32 * COL / 2.0,
        world.height as f32 * COL / 2.0,
    );
    let mut t = 0.0;
    while t < 1500.0 {
        let p = ray.origin + *ray.direction * t;
        if p.x.abs() < hw && p.z.abs() < hh {
            let x = ((p.x + hw) / COL) as usize;
            let z = ((p.z + hh) / COL) as usize;
            let col = world.col_index(x.min(world.width - 1), z.min(world.height - 1));
            if p.y <= depth_to_y(world.columns[col].depth) {
                pointer.hovered_col = Some(col);
                return;
            }
        }
        if p.y < BASE_Y {
            return;
        }
        t += 0.5;
    }
}

fn draw_highlights(
    sim: Res<SimRes>,
    pointer: Res<Pointer>,
    selection: Res<Selection>,
    targeting: Res<crate::ui::Targeting>,
    mut gizmos: Gizmos,
) {
    let world = &sim.0.world;
    let mut outline = |col: usize, radius: i32, color: Color| {
        for (c, _) in world.within(col, radius) {
            let center = col_center(world, c);
            let y = depth_to_y(world.columns[c].depth);
            let t = Transform::from_translation(Vec3::new(center.x, y + 0.6, center.z))
                .with_scale(Vec3::new(COL * 0.98, 1.2, COL * 0.98));
            gizmos.cube(t, color);
        }
    };
    if let Some(col) = selection.col {
        outline(col, 0, Color::srgb(1.0, 1.0, 1.0));
    }
    if let Some(col) = pointer.hovered_col {
        match targeting.0 {
            Some(power) => {
                let r = sim.0.power_def(power).radius;
                outline(col, r, Color::srgb(1.0, 0.8, 0.2));
            }
            None => outline(col, 0, Color::srgb(0.6, 0.9, 1.0)),
        }
    }
}
