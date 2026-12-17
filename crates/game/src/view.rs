//! Draws the sim: the sculpted seafloor, water, light, vents and seeps, plankton haze,
//! animals and overlays. All art is procedural (see `crate::art`). Nothing here changes the sim.

use crate::art::{self, Habit, Look, Motion, SeaExt, SeaMaterial, scenery, terrain};
use crate::camera::MainCamera;
use crate::{AppState, sim_plugin::SimRes};
use bevy::prelude::*;
use sim::{Band, Energy, Movement, Role, SEAFLOOR, SLOTS, World};
use std::collections::HashMap;

/// World units per column.
pub const COL: f32 = 10.0;
/// World units per meter of depth (vertical exaggeration x5 relative to a 3 km column).
pub const DEPTH_SCALE: f32 = 1.0 / 60.0;
/// Bottom of the map.
const BASE_Y: f32 = terrain::BASE_Y;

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
    Light,
    Species,
    /// How well the picked species would do in each zone.
    Fit,
    /// Sideways currents in the viewed band, over warmer or colder water than usual.
    Currents,
    /// Water rising (upwelling) or sinking in each zone.
    UpDown,
    /// Currents through the whole water column, coloured by temperature.
    Flow3d,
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
            Temperature => Light,
            Light => Currents,
            Currents => UpDown,
            UpDown => Flow3d,
            Flow3d => Species,
            Species => Fit,
            Fit => None,
        }
    }
    /// Layers that only mean something for a picked species.
    pub fn needs_species(self) -> bool {
        matches!(self, Overlay::Species | Overlay::Fit)
    }
    /// Layers drawn with moving streaks (see `crate::flow_view`).
    pub fn is_flow(self) -> bool {
        matches!(self, Overlay::Currents | Overlay::UpDown | Overlay::Flow3d)
    }
    /// Layers whose tiles use the two-sided ramp (cold/rising blue, warm/sinking orange).
    pub fn two_sided(self) -> bool {
        matches!(self, Overlay::Currents | Overlay::UpDown)
    }
    /// Name for the layers menu and the legend.
    pub fn label_long(self) -> String {
        crate::i18n::t(match self {
            Overlay::None => "layer-off",
            Overlay::Nitrate => "layer-nitrate",
            Overlay::Iron => "layer-iron",
            Overlay::Silica => "layer-silica",
            Overlay::Sulfide => "layer-sulfide",
            Overlay::Temperature => "layer-temperature",
            Overlay::Light => "layer-light",
            Overlay::Species => "layer-species",
            Overlay::Fit => "layer-fit",
            Overlay::Currents => "layer-currents",
            Overlay::UpDown => "layer-updown",
            Overlay::Flow3d => "layer-flow3d",
        })
    }
}

/// Currently selected column and species.
#[derive(Resource, Default)]
pub struct Selection {
    pub col: Option<usize>,
    pub species: Option<usize>,
}

/// A piece of seafloor: a chunk of surface, or (None) the map's cut-away sides.
#[derive(Component)]
struct Seafloor(Option<terrain::ChunkRect>);
#[derive(Component)]
struct Haze(usize);
#[derive(Component)]
struct OverlayTile(usize);
#[derive(Component)]
struct WaterSurface;
/// A floe of sea ice on a polar zone; shown while the sim says the zone is frozen.
#[derive(Component)]
struct SeaIce(usize);
#[derive(Component)]
struct Scenery;
#[derive(Component)]
struct VentVisual(usize);
/// A cold seep: a pale mound of methane ice with a thin stream of bubbles.
#[derive(Component)]
struct SeepVisual(usize);
/// A whale fall: bones, with the soft body as a child that scavengers shrink away.
#[derive(Component)]
struct CarcassVisual(usize, usize);
#[derive(Component)]
struct CarcassFlesh;
#[derive(Component)]
struct SeepBubble {
    phase: f32,
}
#[derive(Component)]
struct PlumePuff {
    phase: f32,
}

/// An animal, plant or microbe colony.
#[derive(Component)]
pub struct Critter {
    base: Vec3,
    phase: f32,
    slot: usize,
    habit: Habit,
    /// Stays on the seafloor as it moves.
    grounded: bool,
    /// Height above the seafloor for grounded swimmers.
    hover: f32,
    /// +1 or -1: which way round it wanders.
    turn: f32,
}

#[derive(Resource)]
pub(crate) struct Palette {
    haze: Vec<Handle<StandardMaterial>>,
    ramp: Vec<Handle<StandardMaterial>>,
    /// The two-sided ramp for the current and up/down layers.
    ramp2: Vec<Handle<StandardMaterial>>,
    /// DIAG: one solid material per stripe variant, and one per column for variant E.
    diag: Vec<Handle<StandardMaterial>>,
    diag_unique: Vec<Handle<StandardMaterial>>,
    chimney: Handle<Mesh>,
    chimney_mat: Handle<SeaMaterial>,
    puff: Handle<Mesh>,
    puff_mat: Handle<SeaMaterial>,
    bones: Handle<Mesh>,
    flesh: Handle<Mesh>,
    bone_mat: Handle<SeaMaterial>,
    pub(crate) looks: Vec<Option<Look>>,
}

/// Depths the seafloor mesh was last built from.
#[derive(Resource, Default)]
struct BuiltDepths(Vec<f64>);

#[derive(Resource, Default)]
struct LifeVisuals {
    entities: HashMap<(usize, usize), Vec<Entity>>,
    timer: f32,
    /// The zone the creature window was last centered on.
    center: (i64, i64),
}

mod highlight;

pub struct ViewPlugin;

impl Plugin for ViewPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((art::ArtPlugin, highlight::HighlightPlugin))
            .init_resource::<Pointer>()
            .init_resource::<DepthSlice>()
            .init_resource::<Overlay>()
            .init_resource::<Selection>()
            .init_resource::<LifeVisuals>()
            .init_resource::<BuiltDepths>()
            .add_systems(
                OnEnter(AppState::Playing),
                (
                    build_scene,
                    spawn_gallery.run_if(|| crate::appenv::var_os("GALLERY").is_some()),
                )
                    .chain(),
            )
            .add_systems(OnExit(AppState::Playing), clear_scene)
            .add_systems(
                Update,
                (
                    sync_terrain,
                    sync_haze,
                    sync_ice,
                    sync_vents,
                    sync_carcasses,
                    animate_plumes,
                    animate_seeps,
                    sync_life,
                    animate_critters,
                    sync_overlay,
                    recolor_ramp,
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

fn still(materials: &mut Assets<SeaMaterial>, alpha: f32, roughness: f32) -> Handle<SeaMaterial> {
    art::material::sea(
        materials,
        art::material::base(alpha, roughness),
        SeaExt::new(Motion::Still),
    )
}

/// Back to the title screen: take the sea down until the next game builds it again.
#[allow(clippy::type_complexity)]
fn clear_scene(
    mut commands: Commands,
    old: Query<
        Entity,
        Or<(
            With<Seafloor>,
            With<Haze>,
            With<OverlayTile>,
            With<WaterSurface>,
            With<SeaIce>,
            With<VentVisual>,
            With<SeepVisual>,
            With<Critter>,
            With<Scenery>,
        )>,
    >,
    mut life: ResMut<LifeVisuals>,
    mut selection: ResMut<Selection>,
) {
    for e in &old {
        commands.entity(e).despawn();
    }
    life.entities.clear();
    *selection = Selection::default();
}

#[allow(clippy::type_complexity, clippy::too_many_arguments)]
fn build_scene(
    mut commands: Commands,
    sim: Res<SimRes>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut sea: ResMut<Assets<SeaMaterial>>,
    old: Query<
        Entity,
        Or<(
            With<Seafloor>,
            With<Haze>,
            With<OverlayTile>,
            With<WaterSurface>,
            With<SeaIce>,
            With<VentVisual>,
            With<SeepVisual>,
            With<Critter>,
            With<Scenery>,
        )>,
    >,
    mut life: ResMut<LifeVisuals>,
    mut built: ResMut<BuiltDepths>,
) {
    for e in &old {
        commands.entity(e).despawn();
    }
    life.entities.clear();
    let world = &sim.0.world;
    let haze: Vec<_> = (0..8)
        .map(|i| {
            let a = 0.03 + 0.035 * i as f32;
            mat(&mut materials, Color::srgba(0.35, 0.8, 0.5, a), true)
        })
        .collect();
    let ramp: Vec<_> = (0..crate::light::STEPS)
        .map(|i| {
            // No `fog_enabled: false`: it draws nothing on some phone graphics chips (Adreno
            // 750). The haze clears while a layer is on instead (`apply_camera_effects`).
            materials.add(StandardMaterial {
                base_color: crate::light::step_color(i).with_alpha(0.82),
                unlit: true,
                alpha_mode: AlphaMode::Blend,
                ..default()
            })
        })
        .collect();
    let ramp2: Vec<_> = (0..crate::light::STEPS2)
        .map(|i| {
            materials.add(StandardMaterial {
                base_color: crate::light::step2_color(i).with_alpha(0.82),
                unlit: true,
                alpha_mode: AlphaMode::Blend,
                ..default()
            })
        })
        .collect();
    let looks = sim
        .0
        .data
        .species
        .iter()
        .map(|s| {
            art::species_look(
                s.looks_like.as_ref().unwrap_or(&s.id),
                &mut meshes,
                &mut sea,
            )
        })
        .collect();
    // DIAG variants, each a solid colour:
    // A red: unlit, fog on, Blend (0.5.2)      B green: unlit, fog on, Opaque
    // C blue: lit, fog on, Blend               D white: unlit, fog off, Blend (0.5.1)
    // E yellow: like A, one material per tile  F magenta: unlit, fog off, Opaque
    let sm = |c: Color, unlit: bool, fog: bool, blend: bool| StandardMaterial {
        base_color: if blend { c.with_alpha(0.82) } else { c },
        unlit,
        fog_enabled: fog,
        alpha_mode: if blend { AlphaMode::Blend } else { AlphaMode::Opaque },
        ..default()
    };
    let red = Color::srgb(1.0, 0.1, 0.1);
    let yellow = Color::srgb(1.0, 0.95, 0.1);
    let diag = vec![
        materials.add(sm(red, true, true, true)),
        materials.add(sm(Color::srgb(0.1, 1.0, 0.2), true, true, false)),
        materials.add(sm(Color::srgb(0.1, 0.3, 1.0), false, true, true)),
        materials.add(sm(Color::WHITE, true, false, true)),
        materials.add(sm(yellow, true, true, true)),
        materials.add(sm(Color::srgb(1.0, 0.1, 1.0), true, false, false)),
    ];
    let diag_unique = (0..world.columns.len())
        .map(|_| materials.add(sm(yellow, true, true, true)))
        .collect();
    let palette = Palette {
        haze,
        ramp,
        ramp2,
        diag,
        diag_unique,
        chimney: meshes.add(scenery::chimney(7)),
        chimney_mat: art::material::sea(
            &mut sea,
            art::material::base(1.0, 0.9),
            SeaExt::new(Motion::Still).with_glow(LinearRgba::rgb(6.0, 2.2, 0.4), 0.3),
        ),
        puff: meshes.add(scenery::smoke_puff()),
        puff_mat: still(&mut sea, 0.99, 1.0),
        bones: meshes.add(scenery::whale_bones(5)),
        flesh: meshes.add(scenery::whale_flesh(6)),
        bone_mat: still(&mut sea, 1.0, 0.7),
        looks,
    };

    // The seafloor.
    let ground_mat = art::material::sea(
        &mut sea,
        StandardMaterial {
            perceptual_roughness: 0.95,
            reflectance: 0.2,
            ..art::material::base(1.0, 0.95)
        },
        SeaExt::new(Motion::Still).with_caustics(0.6),
    );
    for rect in terrain::chunks(world) {
        commands.spawn((
            Seafloor(Some(rect)),
            Mesh3d(meshes.add(terrain::build_chunk(world, rect))),
            MeshMaterial3d(ground_mat.clone()),
            Transform::IDENTITY,
        ));
    }
    commands.spawn((
        Seafloor(None),
        Mesh3d(meshes.add(terrain::build_edges(world))),
        MeshMaterial3d(ground_mat),
        Transform::IDENTITY,
    ));
    built.0 = world.columns.iter().map(|c| c.depth).collect();

    // Cold seeps never move or die, so spawn them once.
    let mound_mesh = meshes.add(scenery::seep_mound(3));
    let mound_mat = still(&mut sea, 1.0, 0.6);
    let bubble_mesh = meshes.add(scenery::bubble());
    let bubble_mat = still(&mut sea, 0.99, 0.1);
    for &col in &world.seeps {
        let c = col_center(world, col);
        let (x, z) = (c.x - 1.5, c.z - 1.5);
        let y = terrain::height_at(world, x, z);
        commands
            .spawn((
                SeepVisual(col),
                Transform::from_translation(Vec3::new(x, y, z)),
                Visibility::Visible,
            ))
            .with_children(|p| {
                p.spawn((
                    Mesh3d(mound_mesh.clone()),
                    MeshMaterial3d(mound_mat.clone()),
                    Transform::default(),
                ));
                for i in 0..6 {
                    p.spawn((
                        SeepBubble {
                            phase: i as f32 / 6.0,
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
    // Pack ice over the polar sea: one field of floes per zone, laid on a grid that runs across
    // the map so neighbouring zones join up into one sheet.
    if let Some(p) = &sim.0.data.world.polar {
        let rows = (p.rows * world.height as f64).ceil() as usize;
        let ice_mat = still(&mut sea, 1.0, 0.55);
        for col in 0..world.columns.len().min(rows * world.width) {
            if !world.cells[World::cell_index(col, 0)].exists {
                continue;
            }
            let (zx, zy) = world.col_xy(col);
            commands.spawn((
                SeaIce(col),
                Mesh3d(meshes.add(scenery::pack_ice(COL, zx, zy))),
                MeshMaterial3d(ice_mat.clone()),
                Transform::from_translation(col_center(world, col)),
                Visibility::Hidden,
            ));
        }
    }
    let size = Vec2::new(world.width as f32 * COL, world.height as f32 * COL);
    let water_mat = art::material::sea(
        &mut sea,
        StandardMaterial {
            perceptual_roughness: 0.15,
            reflectance: 0.5,
            ..art::material::base(0.99, 0.15)
        },
        SeaExt::new(Motion::Still).with_caustics(0.15),
    );
    commands.spawn((
        WaterSurface,
        Mesh3d(meshes.add(scenery::surface(size))),
        MeshMaterial3d(water_mat),
        Transform::from_xyz(0.0, 0.05, 0.0),
    ));

    // Shafts of sunlight hanging from the surface.
    let shaft_mat = art::material::sea(
        &mut sea,
        StandardMaterial {
            base_color: Color::srgba(1.0, 1.0, 1.0, 0.04),
            unlit: true,
            alpha_mode: AlphaMode::Add,
            cull_mode: None,
            double_sided: true,
            ..default()
        },
        SeaExt::new(Motion::Sway {
            amp: 1.2,
            speed: 0.25,
            k: 0.5,
        }),
    );
    let mut rng = art::meshgen::Rng(4242);
    // As many shafts and as much snow per zone as on the classic map, within limits.
    let area = (world.width * world.height) as f32 / 576.0;
    for _ in 0..(14.0 * area).min(80.0) as usize {
        let len = rng.r(12.0, 26.0);
        let mesh = meshes.add(scenery::light_shaft(len, rng.r(2.0, 4.5)));
        let x = rng.r(-size.x * 0.45, size.x * 0.45);
        let z = rng.r(-size.y * 0.45, size.y * 0.45);
        commands.spawn((
            Scenery,
            crate::graphics::LightShaft,
            Mesh3d(mesh),
            MeshMaterial3d(shaft_mat.clone()),
            Transform::from_xyz(x, 0.0, z).with_rotation(
                Quat::from_rotation_z(0.18)
                    * Quat::from_rotation_y(rng.r(0.0, std::f32::consts::TAU)),
            ),
        ));
    }

    // Marine snow drifting down through the whole sea.
    let snow_mat = art::material::sea(
        &mut sea,
        StandardMaterial {
            base_color: Color::srgba(1.0, 1.0, 1.0, 0.6),
            unlit: true,
            alpha_mode: AlphaMode::Blend,
            ..default()
        },
        SeaExt::new(Motion::Snow {
            speed: 0.25,
            height: 70.0,
            drift: 0.4,
        }),
    );
    // In four layers, so the graphics settings can show fewer without rebuilding.
    let flakes = (2500.0 * area).min(20_000.0) as usize;
    for layer in 0..4 {
        commands.spawn((
            Scenery,
            crate::graphics::SnowLayer(layer),
            Mesh3d(meshes.add(scenery::marine_snow(
                size * 0.5,
                70.0,
                flakes / 4,
                layer as u32,
            ))),
            MeshMaterial3d(snow_mat.clone()),
            Transform::IDENTITY,
        ));
    }
    commands.insert_resource(palette);
}

/// Developer aid (`SEA_KEEPER_GALLERY=1`): every species in a grid on a sand patch east of the
/// map, for checking the art up close.
fn spawn_gallery(
    mut commands: Commands,
    sim: Res<SimRes>,
    palette: Res<Palette>,
    mut sea: ResMut<Assets<SeaMaterial>>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    let origin = Vec3::new(400.0, -4.0, 0.0);
    // `SEA_KEEPER_GALLERY=big` shows only tier 5 and 6, spread out to fit whales.
    // `SEA_KEEPER_GALLERY=ids:a,b,c` shows just those species, in one row like `big`.
    let pick: Option<Vec<String>> = crate::appenv::var("GALLERY").ok().and_then(|v| {
        v.strip_prefix("ids:")
            .map(|s| s.split(',').map(String::from).collect())
    });
    let big = pick.is_some() || crate::appenv::var("GALLERY").is_ok_and(|v| v == "big");
    let ground = art::material::sea(
        &mut sea,
        art::material::base(1.0, 0.95),
        SeaExt::new(Motion::Still).with_caustics(0.9),
    );
    commands.spawn((
        Scenery,
        Mesh3d(meshes.add(scenery::sand_patch(if big {
            Vec2::new(240.0, 30.0)
        } else {
            Vec2::new(60.0, 40.0)
        }))),
        MeshMaterial3d(ground),
        Transform::from_translation(origin + if big { Vec3::X * 105.0 } else { Vec3::ZERO }),
    ));
    let mut k = 0;
    for (sp, look) in palette.looks.iter().enumerate() {
        let Some(look) = look else { continue };
        let id = &sim.0.data.species[sp].id;
        match &pick {
            Some(ids) if !ids.contains(id) => continue,
            None if big && sim.0.data.species[sp].tier < 5 => continue,
            _ => {}
        }
        let tris: usize = look
            .variants
            .iter()
            .filter_map(|v| meshes.get(v))
            .map(|m| m.count_vertices() / 3)
            .sum();
        info!(
            "gallery {k}: {} ({} variants, {tris} triangles)",
            sim.0.data.species[sp].id,
            look.variants.len()
        );
        let (gx, gz) = ((k % 9) as f32, (k / 9) as f32);
        let lift = match look.habit {
            Habit::Bottom => 0.0,
            Habit::Swim { speed, .. } if speed < 0.2 => 0.0,
            _ => 0.9,
        };
        // Big animals stand in one long row, 14 apart from x = 400, for close-up shots.
        let pos = if big {
            Vec3::new(400.0 + k as f32 * 14.0, origin.y + 1.8, 0.0)
        } else {
            origin + Vec3::new((gx - 4.0) * 4.5, lift, (gz - 2.0) * 5.0)
        };
        commands.spawn((
            Scenery,
            Mesh3d(look.variants[0].clone()),
            MeshMaterial3d(look.material.clone()),
            Transform::from_translation(pos).with_rotation(Quat::from_rotation_y(0.9)),
        ));
        k += 1;
    }
}

/// Rebuild the seafloor chunks (and the map's sides) a depth change reaches.
fn sync_terrain(
    sim: Res<SimRes>,
    mut built: ResMut<BuiltDepths>,
    mut meshes: ResMut<Assets<Mesh>>,
    q: Query<(&Seafloor, &Mesh3d)>,
) {
    let world = &sim.0.world;
    if built.0.len() != world.columns.len() {
        built.0 = world.columns.iter().map(|c| c.depth).collect();
        return;
    }
    let changed: Vec<(usize, usize)> = built
        .0
        .iter()
        .zip(&world.columns)
        .enumerate()
        .filter(|(_, (a, c))| **a != c.depth)
        .map(|(i, _)| world.col_xy(i))
        .collect();
    if changed.is_empty() {
        return;
    }
    built.0 = world.columns.iter().map(|c| c.depth).collect();
    let (w, h) = (world.width, world.height);
    for (part, m) in &q {
        let mesh = match part.0 {
            Some(rect) => changed
                .iter()
                .any(|&(x, z)| rect.touched_by(x, z))
                .then(|| terrain::build_chunk(world, rect)),
            None => changed
                .iter()
                .any(|&(x, z)| x <= 1 || z <= 1 || x + 2 >= w || z + 2 >= h)
                .then(|| terrain::build_edges(world)),
        };
        if let Some(mesh) = mesh {
            let _ = meshes.insert(&m.0, mesh);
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
    // Nothing to redo unless the sim advanced or the view changed (thousands of tiles on a
    // big map).
    if !(sim.is_changed() || slice.is_changed() || palette.is_changed()) {
        return;
    }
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

/// Sea ice comes and goes with the polar seasons. Hidden while a map layer or a depth slice is
/// showing, like the water surface.
fn sync_ice(
    sim: Res<SimRes>,
    slice: Res<DepthSlice>,
    overlay: Res<Overlay>,
    mut q: Query<(&SeaIce, &mut Visibility)>,
) {
    if !(sim.is_changed() || slice.is_changed() || overlay.is_changed()) {
        return;
    }
    let open = slice.0 == 0 && *overlay == Overlay::None;
    for (ice, mut vis) in &mut q {
        let frozen = sim.0.world.columns.get(ice.0).is_some_and(|c| c.ice);
        let want = if open && frozen {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
        if *vis != want {
            *vis = want;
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
        let (x, z) = (c.x + 2.0, c.z + 1.5);
        let y = terrain::height_at(world, x, z);
        commands
            .spawn((
                VentVisual(col),
                Transform::from_translation(Vec3::new(x, y, z)),
                Visibility::Visible,
            ))
            .with_children(|p| {
                p.spawn((
                    Mesh3d(palette.chimney.clone()),
                    MeshMaterial3d(palette.chimney_mat.clone()),
                    Transform::from_rotation(Quat::from_rotation_y(col as f32))
                        .with_scale(Vec3::splat(1.4)),
                ));
                p.spawn((
                    PointLight {
                        color: Color::srgb(1.0, 0.55, 0.2),
                        intensity: 400_000.0,
                        range: 14.0,
                        shadow_maps_enabled: false,
                        ..default()
                    },
                    Transform::from_xyz(0.0, 7.5, 0.0),
                ));
                for i in 0..12 {
                    p.spawn((
                        PlumePuff {
                            phase: i as f32 / 12.0,
                        },
                        Mesh3d(palette.puff.clone()),
                        MeshMaterial3d(palette.puff_mat.clone()),
                        Transform::from_xyz(0.0, 6.0, 0.0),
                    ));
                }
            });
    }
}

/// Whale falls: one skeleton per carcass, the soft body shrinking through the scavenger stage
/// and gone by the sulfide stage. Bare bones sink into the sediment as the reef stage ends.
fn sync_carcasses(
    mut commands: Commands,
    sim: Res<SimRes>,
    palette: Res<Palette>,
    mut q: Query<(Entity, &CarcassVisual, &mut Transform, &Children), Without<CarcassFlesh>>,
    mut flesh: Query<&mut Transform, With<CarcassFlesh>>,
) {
    use sim::endgame::FallStage;
    let world = &sim.0.world;
    let cfg = sim.0.whale_fall_config();
    let tps = sim.0.data.world.ticks_per_season;
    let mut shown = Vec::new();
    for (e, cv, mut tr, children) in &mut q {
        let Some(c) = world.carcasses.get(cv.0).filter(|c| c.col == cv.1) else {
            commands.entity(e).despawn();
            continue;
        };
        let (stage, f) = c.stage(cfg, tps);
        let body = match stage {
            FallStage::Scavengers => 1.0 - 0.8 * f as f32,
            FallStage::Enrichment => 0.2 * (1.0 - f as f32),
            _ => 0.0,
        };
        let sink = if stage == FallStage::Reef {
            f as f32 * 0.6
        } else {
            0.0
        };
        let base = col_center(world, c.col);
        tr.translation.y = terrain::height_at(world, base.x, base.z) - sink;
        for child in children.iter() {
            if let Ok(mut ft) = flesh.get_mut(child) {
                ft.scale = Vec3::new(body, body.max(0.001), 1.0).max(Vec3::splat(0.001));
            }
        }
        shown.push(cv.0);
    }
    for (i, c) in world.carcasses.iter().enumerate() {
        if shown.contains(&i) {
            continue;
        }
        let base = col_center(world, c.col);
        let y = terrain::height_at(world, base.x, base.z);
        commands
            .spawn((
                CarcassVisual(i, c.col),
                Transform::from_translation(Vec3::new(base.x, y, base.z))
                    .with_rotation(Quat::from_rotation_y(c.col as f32 * 0.7))
                    .with_scale(Vec3::splat(1.3)),
                Visibility::Visible,
            ))
            .with_children(|p| {
                p.spawn((
                    Mesh3d(palette.bones.clone()),
                    MeshMaterial3d(palette.bone_mat.clone()),
                    Transform::default(),
                ));
                p.spawn((
                    CarcassFlesh,
                    Mesh3d(palette.flesh.clone()),
                    MeshMaterial3d(palette.bone_mat.clone()),
                    Transform::default(),
                ));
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
                    (f * 9.0).sin() * 0.6 + f * f * 3.0,
                    7.2 + f * 14.0 * output.max(0.1),
                    (f * 7.0).cos() * 0.6,
                );
                tr.rotation = Quat::from_rotation_y(f * 3.0 + p.phase * 6.0);
                // Grow out of the mouth, then thin away near the top.
                let fade = (1.0 - f).powf(0.7);
                tr.scale = Vec3::splat((0.4 + f * 2.4) * output.max(0.15) * (0.3 + 0.7 * fade));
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
        tr.translation.y = terrain::height_at(world, tr.translation.x, tr.translation.z);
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
                bt.translation = Vec3::new(
                    (f * 11.0 + b.phase * 5.0).sin() * 0.35,
                    0.8 + f * 12.0,
                    (f * 7.0 + b.phase * 3.0).cos() * 0.25,
                );
                bt.scale = Vec3::splat(0.5 + f * 0.9);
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

/// Creatures are only modeled near where the camera looks, so their number (and their
/// triangles) stays the same however big the map is. Within the near ring every zone gets
/// its full crowd; out to the far ring a zone shows one stand-in, its most plentiful
/// creature; beyond that the haze and overlays show where life is. The rings (12 and 24
/// zones at High) and the crowd cap come from the graphics settings.
fn sync_life(
    mut commands: Commands,
    time: Res<Time>,
    sim: Res<SimRes>,
    palette: Res<Palette>,
    cam: Res<crate::camera::OrbitCam>,
    mut life: ResMut<LifeVisuals>,
    settings: Res<crate::settings::Settings>,
) {
    let (life_near, life_far) = settings.graphics.creature_rings();
    let crowd_cap = settings.graphics.crowd_cap();
    life.timer -= time.delta_secs();
    let s = &sim.0;
    let world = &s.world;
    let (fx, fz) = col_at(world, cam.focus);
    // Refresh twice a second, or at once when the camera has moved a few zones.
    let moved = (fx - life.center.0).abs().max((fz - life.center.1).abs()) >= 3;
    if life.timer > 0.0 && !moved && !settings.is_changed() {
        return;
    }
    life.timer = 0.5;
    life.center = (fx, fz);
    let (w, h) = (world.width as i64, world.height as i64);
    // Drop everything outside the far ring.
    life.entities.retain(|&(cell, _), list| {
        let col = (cell / SLOTS) as i64;
        let d = (col % w - fx).abs().max((col / w - fz).abs());
        if d > life_far {
            for e in list.drain(..) {
                commands.entity(e).despawn();
            }
            false
        } else {
            true
        }
    });
    for z in (fz - life_far).max(0)..=(fz + life_far).min(h - 1) {
        for x in (fx - life_far).max(0)..=(fx + life_far).min(w - 1) {
            let col = (z * w + x) as usize;
            let near = (x - fx).abs().max((z - fz).abs()) <= life_near;
            // Out in the far ring a zone shows a single stand-in: its most plentiful
            // creature.
            let stand_in = (!near).then(|| {
                let mut best = (0.05, usize::MAX, usize::MAX);
                for slot in 0..SLOTS {
                    let cell = World::cell_index(col, slot);
                    for sp in 0..world.n_species {
                        let b = world.pop(cell, sp);
                        if b > best.0 && palette.looks[sp].is_some() {
                            best = (b, cell, sp);
                        }
                    }
                }
                (best.1, best.2)
            });
            for slot in 0..SLOTS {
                let cell = World::cell_index(col, slot);
                if world.cells[cell].exists {
                    let only = stand_in.map(|(c, sp)| if c == cell { sp } else { usize::MAX });
                    sync_cell(&mut commands, s, &palette, &mut life, cell, only, crowd_cap);
                }
            }
        }
    }
}

/// The zone (x, z) under a point, clamped to the map.
fn col_at(world: &World, p: Vec3) -> (i64, i64) {
    let x = (p.x / COL + world.width as f32 / 2.0).floor() as i64;
    let z = (p.z / COL + world.height as f32 / 2.0).floor() as i64;
    (
        x.clamp(0, world.width as i64 - 1),
        z.clamp(0, world.height as i64 - 1),
    )
}

/// Spawn or despawn one cell's creatures to match its populations.
fn sync_cell(
    commands: &mut Commands,
    s: &sim::Sim,
    palette: &Palette,
    life: &mut LifeVisuals,
    cell: usize,
    // In the far ring: the one species to show here, as a single model.
    only: Option<usize>,
    // Most models of one species here (graphics setting).
    crowd_cap: usize,
) {
    let world = &s.world;
    let n = world.n_species;
    let col = cell / SLOTS;
    let slot = cell % SLOTS;
    for sp in 0..n {
        {
            let Some(look) = &palette.looks[sp] else {
                continue;
            };
            let b = world.pop(cell, sp);
            let mut want = if b > 0.05 {
                ((1.0 + (1.0 + b * 4.0).log2()).min(8.0) as usize).min(look.crowd.min(crowd_cap))
            } else {
                0
            };
            if let Some(o) = only {
                want = if o == sp { want.min(1) } else { 0 };
            }
            // Only touch the map for cells that have, or had, something to show.
            if want == 0 && !life.entities.contains_key(&(cell, sp)) {
                continue;
            }
            let list = life.entities.entry((cell, sp)).or_default();
            while list.len() > want {
                if let Some(e) = list.pop() {
                    commands.entity(e).despawn();
                }
            }
            if want == 0 {
                life.entities.remove(&(cell, sp));
                continue;
            }
            if list.len() < want {
                let c = col_center(world, col);
                let (top, bottom) = slot_y_range(world, col, slot);
                let floor = depth_to_y(world.columns[col].depth);
                let sessile = slot == SEAFLOOR
                    || matches!(s.data.species[sp].movement, Movement::Sessile { .. });
                // Bottom dwellers in a water band only touch the floor if the band reaches it.
                let on_floor = sessile && bottom <= floor + 0.01;
                for i in list.len()..want {
                    let hx = hash(cell, sp, i * 3) - 0.5;
                    let hz = hash(cell, sp, i * 3 + 1) - 0.5;
                    let hy = hash(cell, sp, i * 3 + 2);
                    let x = c.x + hx * COL * 0.85;
                    let z = c.z + hz * COL * 0.85;
                    let ground = terrain::height_at(world, x, z);
                    let (habit, grounded) = match look.habit {
                        Habit::Swim { .. } if sessile => (look.habit, on_floor),
                        Habit::Bottom | Habit::Swim { .. } => (look.habit, on_floor),
                        h => (h, false),
                    };
                    let y = match habit {
                        Habit::Surface => -0.12,
                        _ if grounded => ground,
                        Habit::Bottom => bottom + 0.1,
                        _ => {
                            let lo = bottom.max(ground + 0.6);
                            let hi = (top - 0.4).max(lo);
                            hi + (lo - hi) * (0.1 + 0.8 * hy)
                        }
                    };
                    let base = Vec3::new(x, y, z);
                    let jitter = 0.85 + 0.3 * hash(cell, sp, i * 3 + 7);
                    let mut scale = Vec3::splat(jitter);
                    if look.height > 0.0 && grounded {
                        let room = (-ground - 0.25).max(0.3);
                        if look.height * jitter > room {
                            scale.y = room / look.height;
                        }
                    }
                    let variant = &look.variants[i % look.variants.len()];
                    let yaw = hy * std::f32::consts::TAU * 7.0;
                    let hover = match habit {
                        Habit::Swim { speed, .. } if speed > 0.2 => 0.5,
                        _ => 0.0,
                    };
                    let e = commands
                        .spawn((
                            Critter {
                                base,
                                phase: hy * std::f32::consts::TAU,
                                slot,
                                habit,
                                grounded,
                                hover,
                                turn: if hash(cell, sp, i + 99) < 0.5 {
                                    1.0
                                } else {
                                    -1.0
                                },
                            },
                            Mesh3d(variant.clone()),
                            MeshMaterial3d(look.material.clone()),
                            Transform::from_translation(base + Vec3::Y * hover)
                                .with_rotation(Quat::from_rotation_y(yaw))
                                .with_scale(scale),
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
    sim: Res<SimRes>,
    slice: Res<DepthSlice>,
    mut q: Query<(&Critter, &mut Transform, &mut Visibility)>,
) {
    let t = time.elapsed_secs();
    let world = &sim.0.world;
    for (c, mut tr, mut vis) in &mut q {
        let hidden = c.slot < slice.0 && c.slot != SEAFLOOR;
        let want = if hidden {
            Visibility::Hidden
        } else {
            Visibility::Visible
        };
        if *vis != want {
            *vis = want;
        }
        match c.habit {
            Habit::Bottom => {}
            Habit::Swim { range, speed } => {
                // Wander a lazy figure-eight, facing the way it goes.
                let a = t * speed / range * c.turn + c.phase;
                let off = Vec3::new(
                    a.cos() * range,
                    (a * 1.7).sin() * 0.15 * range,
                    (2.0 * a).sin() * 0.5 * range,
                );
                let vel = Vec3::new(-a.sin(), 0.0, (2.0 * a).cos()) * c.turn;
                let mut p = c.base + off;
                if c.grounded {
                    p.y = terrain::height_at(world, p.x, p.z) + c.hover;
                }
                tr.translation = p;
                if vel.length_squared() > 1e-6 {
                    tr.rotation = Quat::from_rotation_y(vel.x.atan2(vel.z));
                }
            }
            Habit::Drift => {
                let a = t * 0.3 + c.phase;
                tr.translation =
                    c.base + Vec3::new(a.sin() * 0.4, (a * 1.3).sin() * 0.3, (a * 0.7).cos() * 0.4);
                tr.rotation = Quat::from_rotation_y(a * 0.2 + c.phase * 3.0);
            }
            Habit::Surface => {
                let a = t * 0.2 + c.phase;
                tr.translation = c.base
                    + Vec3::new(
                        a.sin() * 0.8,
                        (t * 1.1 + c.phase).sin() * 0.04,
                        a.cos() * 0.8,
                    );
                tr.rotation = Quat::from_rotation_y(a * 0.5 + c.phase * 3.0);
            }
        }
    }
}

/// Repaint the layer tiles when the colour palette changes in the settings.
fn recolor_ramp(
    palette: Option<Res<Palette>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut last: Local<Option<crate::access::Palette>>,
) {
    let Some(palette) = palette else { return };
    let now = crate::access::palette();
    if *last == Some(now) && !palette.is_changed() {
        return;
    }
    *last = Some(now);
    for (i, h) in palette.ramp.iter().enumerate() {
        if let Some(mut m) = materials.get_mut(h) {
            m.base_color = crate::light::step_color(i).with_alpha(0.82);
        }
    }
    for (i, h) in palette.ramp2.iter().enumerate() {
        if let Some(mut m) = materials.get_mut(h) {
            m.base_color = crate::light::step2_color(i).with_alpha(0.82);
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
    if !(sim.is_changed()
        || overlay.is_changed()
        || slice.is_changed()
        || selection.is_changed()
        || palette.is_changed())
    {
        return;
    }
    let world = &sim.0.world;
    for (tile, mut tr, mut m, mut vis) in &mut q {
        if *overlay == Overlay::None
            || *overlay == Overlay::Flow3d
            || (overlay.needs_species() && selection.species.is_none())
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
            Overlay::Light => {
                crate::light::log_scale(crate::light::cell_light(&sim.0, tile.0, slot))
            }
            Overlay::Species => {
                let s = selection.species.unwrap_or(0);
                // Show the best slot for that species in this column.
                let best = (0..SLOTS)
                    .map(|sl| world.pop(World::cell_index(tile.0, sl), s))
                    .fold(0.0, f64::max);
                (1.0 + best).log2() / 7.0
            }
            // The best slot of the column; 1 is ideal, so it lands on the ramp's top step.
            Overlay::Fit => sim.0.column_fit(tile.0, selection.species.unwrap_or(0)) * 0.999,
            // Two-sided: 0.5 is usual. Colder water (or rising water, which comes up cold) leans
            // to the blue end, warmer (or sinking) water to the orange end.
            Overlay::Currents => {
                0.5 + 0.5 * sim.0.heat_anomaly(cell) / crate::flow_view::HEAT_SCALE
            }
            Overlay::UpDown => {
                0.5 - 0.5 * sim.0.vertical_flow(tile.0) / crate::flow_view::VERTICAL_SCALE
            }
            Overlay::Flow3d | Overlay::None => 0.0,
        };
        let _ = v;
        let variant = (world.col_xy(tile.0).0 / 3) % 6;
        let mat = if variant == 4 {
            &palette.diag_unique[tile.0]
        } else {
            &palette.diag[variant]
        };
        if m.0 != *mat {
            m.0 = mat.clone();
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
        // A layer hides the surface too: its waves and glare would tint the colours.
        *v = if slice.0 == 0 && *overlay == Overlay::None {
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
    ui_hover: Res<crate::ui::UiHover>,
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
    if ui_hover.0 {
        return;
    }
    let Ok((camera, cam_t)) = cams.single() else {
        return;
    };
    let cursor = crate::graphics::cursor_in_view(window, camera, cursor);
    let Ok(ray) = camera.viewport_to_world(cam_t, cursor) else {
        return;
    };
    pointer.hovered_col = ray_to_floor(&sim.0.world, ray, 1500.0).map(|(col, _)| col);
}

/// March a ray until it meets the seafloor: the column it lands in and how far it went.
pub fn ray_to_floor(world: &World, ray: Ray3d, max: f32) -> Option<(usize, f32)> {
    let (hw, hh) = (
        world.width as f32 * COL / 2.0,
        world.height as f32 * COL / 2.0,
    );
    let mut t = 0.0;
    while t < max {
        let p = ray.origin + *ray.direction * t;
        if p.x.abs() < hw && p.z.abs() < hh {
            let x = ((p.x + hw) / COL) as usize;
            let z = ((p.z + hh) / COL) as usize;
            let col = world.col_index(x.min(world.width - 1), z.min(world.height - 1));
            if p.y <= depth_to_y(world.columns[col].depth) {
                return Some((col, t));
            }
        }
        if p.y < BASE_Y {
            return None;
        }
        t += 0.5;
    }
    None
}

fn draw_highlights(
    sim: Res<SimRes>,
    pointer: Res<Pointer>,
    selection: Res<Selection>,
    targeting: Res<crate::ui::Targeting>,
    placed: Res<crate::ui::Placed>,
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
    // On a touch screen the cursor is wherever the last finger was, so an aimed power shows
    // only where it has been placed.
    let aim_col = if crate::touch::enabled() && targeting.0.is_some() {
        placed.col(&targeting)
    } else {
        pointer.hovered_col
    };
    if let Some(col) = aim_col {
        match targeting.0 {
            Some(power) => {
                let r = sim.0.power_def(power).radius;
                outline(col, r, Color::srgb(1.0, 0.8, 0.2));
            }
            None => outline(col, 0, Color::srgb(0.6, 0.9, 1.0)),
        }
    }
}
