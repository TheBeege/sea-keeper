//! Visiting gods on screen, and the creatures that prank them.
//!
//! Placeholder art for now: a god is a glowing column over the sea with a round portrait
//! (the god's colour and symbol) floating on top. A creature with a prank ready pops out of
//! the water behind the god and schemes (bobbing and peeking) under a bubble the player taps
//! to give the okay. Poseidon then leans in with a "psst", the prank's line pops up in a
//! speech bubble, and the god shoots off into the sky.
//!
//! Grudges: the top bar's Olympus chip shows each god with its grudge meter. Tapping a god (or
//! a meddle being plotted) opens the offering panel above the powers. A plotted meddle marks
//! its target on the map; when it lands the god appears there with a line and a burst.

use crate::AppState;
use crate::i18n::{self, t, tf};
use crate::sim_plugin::{SimRes, SimWorker};
use crate::targs;
use crate::ui::theme::{self, *};
use crate::ui::{HudRoot, despawn_all};
use crate::view::{COL, Palette, col_center};
use bevy::prelude::*;
use bevy::ui_widgets::Activate;

pub struct GodsPlugin;

impl Plugin for GodsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Stage>()
            .init_resource::<OlympusFocus>()
            .add_systems(OnEnter(AppState::Playing), reset_stage)
            .add_systems(OnExit(AppState::Playing), despawn_all::<Prop>)
            .add_systems(
                Update,
                (
                    sync_visit,
                    sync_schemer,
                    sync_plot,
                    play_show,
                    fill_chip,
                    update_chip,
                    offer_panel,
                    place_labels,
                )
                    .chain()
                    .run_if(in_state(AppState::Playing)),
            )
            .add_observer(on_okay)
            .add_observer(on_olympus_activate);
    }
}

/// Athena's olive green.
const OLIVE: Color = Color::srgb(0.69, 0.78, 0.4);

/// A god's colour and symbol, by id.
pub fn god_look(id: &str) -> (Icon, Color) {
    match id {
        "zeus" => (Icon::Bolt, SUN),
        "hades" => (Icon::Helm, VIOLET),
        "helios" => (Icon::Summer, ORANGE),
        "selene" => (Icon::Crescent, BLUE),
        "demeter" => (Icon::Wheat, GREEN),
        "hephaestus" => (Icon::Hammer, RED),
        "aeolus" => (Icon::Aeolus, TEAL_SOFT),
        "proteus" => (Icon::Seal, TEAL),
        "athena" => (Icon::Owl, OLIVE),
        "hermes" => (Icon::WingedHelm, GOLD_SOFT),
        "aphrodite" => (Icon::Shell, PINK),
        "apollo" => (Icon::Lyre, GOLD),
        _ => (Icon::Glory, GOLD),
    }
}

/// How long each beat of a prank plays, in seconds.
const PSST: f32 = 1.6;
const PUNCHLINE: f32 = 4.5;

/// What is on screen right now.
#[derive(Resource, Default)]
struct Stage {
    /// The visit being shown: (god, zone) and its entities.
    visit: Option<(usize, usize)>,
    god_entities: Vec<Entity>,
    /// The scheming creature: (prank, zone) and its entities.
    schemer: Option<(usize, usize)>,
    schemer_entities: Vec<Entity>,
    /// A prank playing out after the okay.
    show: Option<Show>,
    /// The plotted meddle being marked: (god, zone) and its entities.
    plot: Option<(usize, usize)>,
    plot_entities: Vec<Entity>,
    /// Meddles already shown, so a new one plays once. None until the first look.
    meddles_seen: Option<u32>,
    /// A meddle playing out: seconds left and its entities.
    meddle_show: Option<(f32, Vec<Entity>)>,
}

/// The god whose offering panel is open.
#[derive(Resource, Default)]
struct OlympusFocus {
    god: Option<usize>,
    /// What the open panel was built from, to rebuild only on change.
    built: Option<PanelKey>,
}

#[derive(Clone, PartialEq)]
struct PanelKey {
    god: usize,
    plotting: bool,
    can_offer: bool,
    afford: bool,
    lang: i18n::Lang,
}

/// The top bar's Olympus group; filled with one `GodButton` per god.
#[derive(Component)]
pub struct OlympusChip;

#[derive(Component)]
struct GodButton(usize);

#[derive(Component)]
struct GodMeter(usize);

#[derive(Component)]
struct GodRing(usize);

#[derive(Component)]
struct OfferButton(usize);

#[derive(Component)]
struct CloseOffer;

#[derive(Component)]
struct OfferPanel;

/// The panel's title, updated in place as the grudge or countdown moves.
#[derive(Component)]
struct OfferTitle;

/// The panel's grudge or countdown bar, updated in place.
#[derive(Component)]
struct OfferFill;

struct Show {
    prank: usize,
    god: usize,
    god_pos: Vec3,
    critter_pos: Vec3,
    clock: f32,
    entities: Vec<Entity>,
    /// Spawned the punchline yet.
    punch: bool,
}

/// A 3D thing that belongs to the show, animated by `kind`.
#[derive(Component)]
struct Prop {
    kind: PropKind,
    base: Vec3,
    born: f32,
}

#[derive(Clone, Copy, PartialEq)]
enum PropKind {
    Glow,
    Schemer,
    Puff(Vec3),
}

/// The pranked god's portrait: shakes with rage, then shoots off into the sky.
#[derive(Component)]
struct Rising {
    base: Vec3,
    born: f32,
}

/// Pinned UI whose top would be above this (interface px) hides: that's the top bar.
const TOP_BAR_BOTTOM: f32 = crate::ui::hud::TOP - 8.0;

/// A UI node pinned to a point in the world.
#[derive(Component)]
pub(crate) struct Pinned {
    pub at: Vec3,
    /// Screen offset of the node's top-left from the projected point, in pixels.
    pub offset: Vec2,
}

/// The bubble over a scheming creature: tap it to give the okay.
#[derive(Component)]
pub struct OkayButton;

fn reset_stage(mut stage: ResMut<Stage>, mut focus: ResMut<OlympusFocus>) {
    *stage = Stage::default();
    *focus = OlympusFocus::default();
}

fn despawn(commands: &mut Commands, list: &mut Vec<Entity>) {
    for e in list.drain(..) {
        if let Ok(mut ec) = commands.get_entity(e) {
            ec.despawn();
        }
    }
}

/// Where the god floats over a zone.
fn god_point(world: &sim::World, col: usize) -> Vec3 {
    col_center(world, col) + Vec3::Y * 9.0
}

/// Where the schemer pops up: just behind the god, as the camera sees it.
fn schemer_point(world: &sim::World, god_col: usize, cam: Vec3) -> Vec3 {
    let g = col_center(world, god_col);
    let mut away = Vec3::new(g.x - cam.x, 0.0, g.z - cam.z).normalize_or_zero();
    if away == Vec3::ZERO {
        away = Vec3::Z;
    }
    let side = Vec3::new(away.z, 0.0, -away.x);
    g + away * (COL * 0.35) + side * (COL * 0.3) + Vec3::Y * 1.2
}

fn unlit(materials: &mut Assets<StandardMaterial>, c: Color, a: f32) -> Handle<StandardMaterial> {
    materials.add(StandardMaterial {
        base_color: c.with_alpha(a),
        emissive: LinearRgba::from(c) * 0.6,
        unlit: true,
        alpha_mode: AlphaMode::Blend,
        ..default()
    })
}

/// A round portrait: the god's colour and symbol, with the name under it.
fn portrait(icons: &Icons, icon: Icon, color: Color, name: String, size: f32) -> impl Bundle {
    (
        Node {
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            row_gap: px(3),
            ..default()
        },
        children![
            (
                Node {
                    width: px(size),
                    height: px(size),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    border: UiRect::all(px(2)),
                    border_radius: BorderRadius::all(px(size)),
                    ..default()
                },
                BackgroundColor(theme::alpha(color, 0.3).with_alpha(0.85)),
                BorderColor::all(color),
                children![icons.node(icon, size * 0.55, INK)],
            ),
            (
                Node {
                    padding: UiRect::axes(px(8), px(1)),
                    border_radius: BorderRadius::all(px(99)),
                    ..default()
                },
                BackgroundColor(PANEL),
                children![text(name, 12.0, color)],
            ),
        ],
    )
}

/// A speech bubble.
fn bubble(s: String, color: Color) -> impl Bundle {
    (
        Node {
            max_width: px(440),
            padding: UiRect::axes(px(12), px(7)),
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::all(px(14)),
            ..default()
        },
        BackgroundColor(PANEL_SOLID),
        BorderColor::all(color),
        children![text(s, 14.0, INK)],
    )
}

pub(crate) fn pinned_root(at: Vec3, offset: Vec2) -> impl Bundle {
    (
        HudRoot,
        Pinned { at, offset },
        GlobalZIndex(20),
        Node {
            position_type: PositionType::Absolute,
            ..default()
        },
        Visibility::Hidden,
    )
}

#[allow(clippy::too_many_arguments)]
fn sync_visit(
    mut commands: Commands,
    sim: Res<SimRes>,
    icons: Res<Icons>,
    time: Res<Time>,
    mut stage: ResMut<Stage>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let s = &sim.0;
    let now = s.olympus.visit.as_ref().map(|v| (v.god, v.col));
    if now == stage.visit {
        return;
    }
    let mut old = std::mem::take(&mut stage.god_entities);
    despawn(&mut commands, &mut old);
    stage.visit = now;
    let Some((god, col)) = now else { return };
    let id = &s.data.gods.gods[god].id;
    let (icon, color) = god_look(id);
    let top = god_point(&s.world, col);
    let base = col_center(&s.world, col);
    let glow = commands
        .spawn((
            Prop {
                kind: PropKind::Glow,
                base,
                born: time.elapsed_secs(),
            },
            Mesh3d(meshes.add(Cylinder::new(COL * 0.22, top.y))),
            MeshMaterial3d(unlit(&mut materials, color, 0.3)),
            Transform::from_translation(base + Vec3::Y * top.y * 0.5),
        ))
        .id();
    let label = commands
        .spawn(pinned_root(top, Vec2::new(-40.0, -120.0)))
        .with_children(|p| {
            p.spawn(portrait(&icons, icon, color, i18n::god_name(s, god), 64.0));
        })
        .id();
    stage.god_entities = vec![glow, label];
}

#[allow(clippy::too_many_arguments)]
fn sync_schemer(
    mut commands: Commands,
    sim: Res<SimRes>,
    icons: Res<Icons>,
    time: Res<Time>,
    palette: Option<Res<Palette>>,
    cam: Query<&GlobalTransform, With<Camera3d>>,
    mut stage: ResMut<Stage>,
) {
    let s = &sim.0;
    let now = s.ready_prank().map(|(p, _, god_col)| (p, god_col));
    if now == stage.schemer {
        return;
    }
    let mut old = std::mem::take(&mut stage.schemer_entities);
    despawn(&mut commands, &mut old);
    stage.schemer = now;
    let Some((prank, god_col)) = now else { return };
    let Some(sp) = s.species_index(&s.data.gods.pranks[prank].species) else {
        return;
    };
    let cam_pos = cam
        .iter()
        .next()
        .map(|g| g.translation())
        .unwrap_or(Vec3::Y * 100.0);
    let at = schemer_point(&s.world, god_col, cam_pos);
    let mut list = Vec::new();
    if let Some(look) = palette.as_ref().and_then(|p| p.looks[sp].as_ref()) {
        list.push(
            commands
                .spawn((
                    Prop {
                        kind: PropKind::Schemer,
                        base: at,
                        born: time.elapsed_secs(),
                    },
                    Mesh3d(look.variants[0].clone()),
                    MeshMaterial3d(look.material.clone()),
                    Transform::from_translation(at).with_scale(Vec3::splat(2.6)),
                ))
                .id(),
        );
    }
    let name = i18n::species_name(&s.data.species[sp]);
    list.push(
        commands
            .spawn(pinned_root(at, Vec2::new(36.0, -30.0)))
            .with_children(|p| {
                p.spawn((
                    BlocksWorld,
                    button_base(
                        OkayButton,
                        ButtonLook {
                            normal: PANEL_SOLID,
                            hover: theme::alpha(GOLD, 0.3).with_alpha(0.95),
                            active: theme::alpha(GOLD, 0.4).with_alpha(0.95),
                            border: GOLD,
                            border_active: GOLD,
                        },
                        Node {
                            flex_direction: FlexDirection::Column,
                            align_items: AlignItems::Center,
                            padding: UiRect::axes(px(12), px(6)),
                            row_gap: px(2),
                            border_radius: BorderRadius::all(px(14)),
                            ..default()
                        },
                    ),
                ))
                .with_children(|b| {
                    b.spawn(text(format!("{name}: {}", t("prank-scheming")), 12.0, BODY));
                    b.spawn(Node {
                        column_gap: px(6),
                        align_items: AlignItems::Center,
                        ..default()
                    })
                    .with_children(|r| {
                        r.spawn(icons.node(Icon::Trident, 16.0, GOLD));
                        r.spawn(text(t("prank-okay"), 14.0, GOLD_SOFT));
                    });
                });
            })
            .id(),
    );
    stage.schemer_entities = list;
}

/// The player tapped the scheming creature.
#[allow(clippy::too_many_arguments)]
fn on_okay(
    ev: On<Activate>,
    buttons: Query<(), With<OkayButton>>,
    mut commands: Commands,
    // Not there on the title screen, where every button press also reaches this observer.
    sim: Option<ResMut<SimRes>>,
    worker: Option<ResMut<SimWorker>>,
    mut stage: ResMut<Stage>,
    props: Query<&Transform, With<Prop>>,
    icons: Res<Icons>,
    time: Res<Time>,
) {
    if buttons.get(ev.entity).is_err() {
        return;
    }
    let (Some(mut sim), Some(mut worker)) = (sim, worker) else {
        return;
    };
    let Some((prank, _, god_col)) = sim.0.ready_prank() else {
        return;
    };
    let god = sim.0.olympus.visit.as_ref().map(|v| v.god).unwrap_or(0);
    let critter_pos = stage
        .schemer_entities
        .first()
        .and_then(|&e| props.get(e).ok())
        .map(|t| t.translation)
        .unwrap_or_else(|| god_point(&sim.0.world, god_col));
    if !sim.0.approve_prank() {
        return;
    }
    // Changed here, not on the sim thread: send this state with the next batch.
    worker.reset();
    let god_pos = god_point(&sim.0.world, god_col);
    // Keep the creature on stage for the show; the visit's own entities go.
    let keep = std::mem::take(&mut stage.schemer_entities);
    let mut entities = Vec::new();
    for e in keep {
        if props.get(e).is_ok() {
            entities.push(e);
        } else if let Ok(mut ec) = commands.get_entity(e) {
            ec.despawn();
        }
    }
    stage.schemer = None;
    // Poseidon leans in with a word in its ear.
    let poseidon = commands
        .spawn(pinned_root(critter_pos, Vec2::new(36.0, -30.0)))
        .with_children(|p| {
            p.spawn(Node {
                column_gap: px(6),
                align_items: AlignItems::Center,
                ..default()
            })
            .with_children(|r| {
                r.spawn(portrait(
                    &icons,
                    Icon::Trident,
                    TEAL,
                    t("god-poseidon"),
                    52.0,
                ));
                r.spawn(bubble(t("prank-psst"), TEAL));
            });
        })
        .id();
    entities.push(poseidon);
    let (icon, color) = god_look(&sim.0.data.gods.gods[god].id);
    let rising = commands
        .spawn(pinned_root(god_pos, Vec2::new(-40.0, -120.0)))
        .with_children(|p| {
            p.spawn(portrait(
                &icons,
                icon,
                color,
                i18n::god_name(&sim.0, god),
                64.0,
            ));
        })
        .insert(Rising {
            base: god_pos,
            born: time.elapsed_secs() + PSST,
        })
        .id();
    entities.push(rising);
    stage.show = Some(Show {
        prank,
        god,
        god_pos,
        critter_pos,
        clock: 0.0,
        entities,
        punch: false,
    });
}

#[allow(clippy::too_many_arguments)]
fn play_show(
    mut commands: Commands,
    time: Res<Time>,
    sim: Res<SimRes>,
    mut stage: ResMut<Stage>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut props: Query<(&Prop, &mut Transform)>,
    mut rising: Query<(&Rising, &mut Pinned)>,
) {
    let now = time.elapsed_secs();
    for (r, mut pin) in &mut rising {
        let k = (now - r.born).max(0.0);
        let shake = if k < 1.0 { (k * 60.0).sin() * 0.4 } else { 0.0 };
        let up = if k > 1.0 {
            (k - 1.0).powi(2) * 30.0
        } else {
            0.0
        };
        pin.at = r.base + Vec3::new(shake, up, 0.0);
    }
    // Animate every prop.
    for (prop, mut tr) in &mut props {
        let age = now - prop.born;
        match prop.kind {
            PropKind::Glow => {
                let pulse = 1.0 + 0.06 * (age * 2.0).sin();
                tr.scale = Vec3::new(pulse, 1.0, pulse);
            }
            PropKind::Schemer => {
                // Bob, peek left and right, and rub its hands (a quick wiggle).
                let peek = (age * 1.3).sin();
                let side = Vec3::new(peek * 1.2, 0.0, 0.0);
                tr.translation = prop.base + side + Vec3::Y * ((age * 3.0).sin() * 0.3);
                tr.rotation = Quat::from_rotation_y(peek * 0.9 + std::f32::consts::FRAC_PI_2)
                    * Quat::from_rotation_z((age * 11.0).sin() * 0.08);
            }
            PropKind::Puff(dir) => {
                let k = age.max(0.0);
                tr.translation = prop.base + dir * k * 6.0;
                tr.scale = Vec3::splat((1.0 - k / 1.4).max(0.0) * 1.2);
            }
        }
    }
    let Some(show) = &mut stage.show else { return };
    show.clock += time.delta_secs();
    if !show.punch && show.clock >= PSST {
        show.punch = true;
        // Puff of mischief between the creature and the god.
        let (_, color) = god_look(&sim.0.data.gods.gods[show.god].id);
        let mesh = meshes.add(Sphere::new(0.6));
        let mat = unlit(&mut materials, color, 0.55);
        let mid = show.critter_pos.lerp(show.god_pos, 0.5);
        for i in 0..14 {
            let a = i as f32 * 2.4;
            let dir = Vec3::new(a.cos(), 0.4 + 0.5 * (i as f32 * 0.7).sin(), a.sin());
            show.entities.push(
                commands
                    .spawn((
                        Prop {
                            kind: PropKind::Puff(dir),
                            base: mid,
                            born: now,
                        },
                        Mesh3d(mesh.clone()),
                        MeshMaterial3d(mat.clone()),
                        Transform::from_translation(mid),
                    ))
                    .id(),
            );
        }
        let line = i18n::prank_line(&sim.0, show.prank);
        show.entities.push(
            commands
                .spawn(pinned_root(show.god_pos, Vec2::new(40.0, -110.0)))
                .with_children(|p| {
                    p.spawn(bubble(line, GOLD));
                })
                .id(),
        );
    }
    if show.clock >= PSST + PUNCHLINE {
        let mut list = std::mem::take(&mut show.entities);
        despawn(&mut commands, &mut list);
        stage.show = None;
    }
}

/// Keep pinned UI over its point in the world, hidden when behind the camera, in photo mode,
/// or when it would start under the top bar (it draws above the HUD, and on a phone it would
/// cover the bar's buttons).
fn place_labels(
    cam: Query<(&Camera, &GlobalTransform), With<Camera3d>>,
    scale: Res<UiScale>,
    mut q: Query<(&Pinned, &mut Node, &mut Visibility)>,
    photo: Option<Res<crate::photo::PhotoMode>>,
) {
    let photo_on = photo.is_some_and(|p| p.on);
    let Some((camera, cam_t)) = cam.iter().next() else {
        return;
    };
    for (pin, mut node, mut vis) in &mut q {
        match camera.world_to_viewport(cam_t, pin.at) {
            Ok(p) if !photo_on && p.y / scale.0.max(0.01) + pin.offset.y >= TOP_BAR_BOTTOM => {
                let k = scale.0.max(0.01);
                node.left = px(p.x / k + pin.offset.x);
                node.top = px(p.y / k + pin.offset.y);
                if *vis != Visibility::Inherited {
                    *vis = Visibility::Inherited;
                }
            }
            _ => {
                if *vis != Visibility::Hidden {
                    *vis = Visibility::Hidden;
                }
            }
        }
    }
}

/// Mark the target of a plotted meddle: a thin pulsing column and a label.
#[allow(clippy::too_many_arguments)]
fn sync_plot(
    mut commands: Commands,
    sim: Res<SimRes>,
    icons: Res<Icons>,
    time: Res<Time>,
    mut stage: ResMut<Stage>,
    mut focus: ResMut<OlympusFocus>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let s = &sim.0;
    let now_t = time.elapsed_secs();
    // A meddle that landed since the last look plays its show.
    let seen = *stage.meddles_seen.get_or_insert(s.olympus.meddles);
    if s.olympus.meddles > seen {
        stage.meddles_seen = Some(s.olympus.meddles);
        if let Some((god, col)) = stage.plot {
            let mut old = std::mem::take(&mut stage.meddle_show)
                .map(|m| m.1)
                .unwrap_or_default();
            despawn(&mut commands, &mut old);
            let id = &s.data.gods.gods[god].id;
            let (icon, color) = god_look(id);
            let top = god_point(&s.world, col);
            let mut list = Vec::new();
            let mesh = meshes.add(Sphere::new(0.7));
            let mat = unlit(&mut materials, color, 0.6);
            let base = col_center(&s.world, col) + Vec3::Y * 2.0;
            for i in 0..18 {
                let a = i as f32 * 2.1;
                let dir = Vec3::new(a.cos(), 0.6 + 0.4 * (i as f32 * 0.9).sin(), a.sin());
                list.push(
                    commands
                        .spawn((
                            Prop {
                                kind: PropKind::Puff(dir),
                                base,
                                born: now_t,
                            },
                            Mesh3d(mesh.clone()),
                            MeshMaterial3d(mat.clone()),
                            Transform::from_translation(base),
                        ))
                        .id(),
                );
            }
            list.push(
                commands
                    .spawn(pinned_root(top, Vec2::new(-40.0, -120.0)))
                    .with_children(|p| {
                        p.spawn(portrait(&icons, icon, color, i18n::god_name(s, god), 64.0));
                    })
                    .id(),
            );
            list.push(
                commands
                    .spawn(pinned_root(top, Vec2::new(40.0, -110.0)))
                    .with_children(|p| {
                        p.spawn(bubble(t(&format!("meddle-line-{id}")), color));
                    })
                    .id(),
            );
            stage.meddle_show = Some((PUNCHLINE, list));
        }
    }
    if let Some((left, _)) = &mut stage.meddle_show {
        *left -= time.delta_secs();
        if *left <= 0.0 {
            let mut list = stage.meddle_show.take().map(|m| m.1).unwrap_or_default();
            despawn(&mut commands, &mut list);
        }
    }

    let now = s.plotted_meddle().map(|(g, c, _)| (g, c));
    if now == stage.plot {
        return;
    }
    let mut old = std::mem::take(&mut stage.plot_entities);
    despawn(&mut commands, &mut old);
    // A plot that ended (landed or calmed) closes the panel it opened.
    if let Some((g, _)) = stage.plot
        && focus.god == Some(g)
    {
        focus.god = None;
    }
    stage.plot = now;
    let Some((god, col)) = now else { return };
    // A new plot opens the offering panel on the plotting god.
    focus.god = Some(god);
    let (icon, color) = god_look(&s.data.gods.gods[god].id);
    let base = col_center(&s.world, col);
    let height = 14.0;
    let ring = commands
        .spawn((
            Prop {
                kind: PropKind::Glow,
                base,
                born: now_t,
            },
            Mesh3d(meshes.add(Cylinder::new(COL * 0.5, height))),
            MeshMaterial3d(unlit(&mut materials, color, 0.14)),
            Transform::from_translation(base + Vec3::Y * height * 0.5),
        ))
        .id();
    let label = commands
        .spawn(pinned_root(
            base + Vec3::Y * height,
            Vec2::new(-60.0, -40.0),
        ))
        .with_children(|p| {
            p.spawn((
                Node {
                    column_gap: px(6),
                    align_items: AlignItems::Center,
                    padding: UiRect::axes(px(10), px(4)),
                    border: UiRect::all(px(1)),
                    border_radius: BorderRadius::all(px(99)),
                    ..default()
                },
                BackgroundColor(PANEL_SOLID),
                BorderColor::all(color),
            ))
            .with_children(|r| {
                r.spawn(icons.node(icon, 16.0, color));
                r.spawn(text(
                    tf(
                        "meddle-brewing",
                        &targs! { "god" => i18n::god_name(s, god) },
                    ),
                    13.0,
                    INK,
                ));
            });
        })
        .id();
    stage.plot_entities = vec![ring, label];
}

/// Put one portrait button per god into the top bar's Olympus group.
fn fill_chip(
    mut commands: Commands,
    sim: Res<SimRes>,
    icons: Res<Icons>,
    chips: Query<(Entity, Option<&Children>), With<OlympusChip>>,
) {
    let n = sim.0.data.gods.gods.len();
    for (chip, kids) in &chips {
        if kids.map(|k| k.len()).unwrap_or(0) == n {
            continue;
        }
        commands.entity(chip).despawn_related::<Children>();
        commands.entity(chip).with_children(|c| {
            for g in 0..n {
                let (icon, color) = god_look(&sim.0.data.gods.gods[g].id);
                c.spawn(button_base(
                    GodButton(g),
                    ButtonLook::GHOST,
                    Node {
                        width: px(25),
                        height: px(44),
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        row_gap: px(3),
                        border_radius: BorderRadius::all(px(10)),
                        ..default()
                    },
                ))
                .with_children(|b| {
                    b.spawn((
                        GodRing(g),
                        Node {
                            width: px(21),
                            height: px(21),
                            align_items: AlignItems::Center,
                            justify_content: JustifyContent::Center,
                            border: UiRect::all(px(1)),
                            border_radius: BorderRadius::all(px(21)),
                            ..default()
                        },
                        BackgroundColor(theme::alpha(color, 0.2)),
                        BorderColor::all(theme::alpha(color, 0.6)),
                        children![icons.node(icon, 12.0, color)],
                    ));
                    b.spawn((
                        Node {
                            width: px(18),
                            height: px(4),
                            border_radius: BorderRadius::all(px(2)),
                            ..default()
                        },
                        BackgroundColor(theme::alpha(LINE_STRONG, 0.35)),
                    ))
                    .with_children(|m| {
                        m.spawn((
                            GodMeter(g),
                            Node {
                                width: percent(0),
                                height: percent(100),
                                border_radius: BorderRadius::all(px(2)),
                                ..default()
                            },
                            BackgroundColor(GOLD),
                        ));
                    });
                });
            }
        });
    }
}

/// Grudge meters fill toward red; the plotting god's ring glows.
fn update_chip(
    sim: Res<SimRes>,
    time: Res<Time>,
    mut meters: Query<(&GodMeter, &mut Node, &mut BackgroundColor), Without<GodRing>>,
    mut rings: Query<(&GodRing, &mut BorderColor, &mut BackgroundColor), Without<GodMeter>>,
) {
    let s = &sim.0;
    let plotting = s.plotted_meddle().map(|p| p.0);
    for (m, mut node, mut bg) in &mut meters {
        let k = if plotting == Some(m.0) {
            1.0
        } else {
            s.grudge(m.0) as f32
        };
        node.width = percent(k * 100.0);
        let c = if k >= 0.999 { RED } else { GOLD.mix(&RED, k) };
        *bg = BackgroundColor(c);
    }
    let pulse = 0.5 + 0.5 * (time.elapsed_secs() * 4.0).sin();
    for (r, mut border, mut bg) in &mut rings {
        let (_, color) = god_look(&s.data.gods.gods[r.0].id);
        let calm = s.grudge(r.0) <= 0.0 && plotting != Some(r.0);
        let (b, f) = if plotting == Some(r.0) {
            (
                RED.mix(&color, pulse),
                theme::alpha(RED, 0.25 + 0.2 * pulse),
            )
        } else if calm {
            (theme::alpha(color, 0.35), theme::alpha(color, 0.1))
        } else {
            (color, theme::alpha(color, 0.25))
        };
        *border = BorderColor::all(b);
        *bg = BackgroundColor(f);
    }
}

/// The offering panel above the powers, for the focused god.
///
/// The panel is rebuilt only when its buttons change. The title and bar move every tick while
/// a meddle counts down, so they are updated in place: rebuilding the panel under a finger or
/// a held mouse button loses the press, and the close and offer buttons then never fire.
#[allow(clippy::too_many_arguments)]
fn offer_panel(
    mut commands: Commands,
    sim: Res<SimRes>,
    icons: Res<Icons>,
    lang: Res<i18n::CurrentLang>,
    mut focus: ResMut<OlympusFocus>,
    panels: Query<Entity, With<OfferPanel>>,
    mut titles: Query<&mut Text, With<OfferTitle>>,
    mut fills: Query<&mut Node, With<OfferFill>>,
) {
    let s = &sim.0;
    let key = focus
        .god
        .filter(|&g| g < s.data.gods.gods.len())
        .map(|god| PanelKey {
            god,
            plotting: s.plotted_meddle().is_some_and(|p| p.0 == god),
            can_offer: s.can_offer(god),
            afford: s.glory >= s.offering_cost(),
            lang: lang.0,
        });
    if key == focus.built && (key.is_none() || !panels.is_empty()) {
        if let Some(k) = &key {
            let (title, _, fill) = panel_live(s, k);
            for mut t in &mut titles {
                if t.0 != title {
                    t.0 = title.clone();
                }
            }
            for mut n in &mut fills {
                let w = percent(fill * 100.0);
                if n.width != w {
                    n.width = w;
                }
            }
        }
        return;
    }
    for e in &panels {
        commands.entity(e).despawn();
    }
    focus.built = key.clone();
    let Some(k) = key else { return };
    let god = k.god;
    let id = s.data.gods.gods[god].id.clone();
    let (icon, color) = god_look(&id);
    let name = i18n::god_name(s, god);
    let args = offer_args(s, god);
    let (title, title_color, fill) = panel_live(s, &k);
    let body = t(&format!("meddle-desc-{id}"));
    commands
        .spawn((
            HudRoot,
            OfferPanel,
            Node {
                position_type: PositionType::Absolute,
                left: px(0),
                right: px(0),
                bottom: px(108),
                justify_content: JustifyContent::Center,
                ..default()
            },
        ))
        .with_children(|row| {
            row.spawn((
                BlocksWorld,
                Node {
                    max_width: px(640),
                    padding: UiRect::axes(px(16), px(12)),
                    column_gap: px(14),
                    align_items: AlignItems::Center,
                    border: UiRect::all(px(1)),
                    border_radius: BorderRadius::all(px(16)),
                    ..default()
                },
                BackgroundColor(PANEL_SOLID),
                BorderColor::all(if k.plotting { RED } else { LINE_STRONG }),
            ))
            .with_children(|p| {
                p.spawn(portrait(&icons, icon, color, name.clone(), 44.0));
                p.spawn(Node {
                    flex_direction: FlexDirection::Column,
                    row_gap: px(5),
                    flex_shrink: 1.0,
                    ..default()
                })
                .with_children(|c| {
                    c.spawn((OfferTitle, heading(title, 15.0, title_color)));
                    c.spawn(text(body, 13.0, BODY));
                    c.spawn((
                        Node {
                            width: px(220),
                            height: px(5),
                            border_radius: BorderRadius::all(px(3)),
                            ..default()
                        },
                        BackgroundColor(theme::alpha(LINE_STRONG, 0.35)),
                    ))
                    .with_children(|b| {
                        b.spawn((
                            OfferFill,
                            Node {
                                width: percent(fill * 100.0),
                                height: percent(100),
                                border_radius: BorderRadius::all(px(3)),
                                ..default()
                            },
                            BackgroundColor(if k.plotting { RED } else { GOLD }),
                        ));
                    });
                });
                if k.can_offer {
                    let look = if k.afford {
                        ButtonLook::PRIMARY
                    } else {
                        ButtonLook::OUTLINE
                    };
                    let ink = if k.afford { ON_ACCENT } else { QUIET };
                    p.spawn(button_base(
                        OfferButton(god),
                        look,
                        Node {
                            flex_shrink: 0.0,
                            ..row_node(40.0)
                        },
                    ))
                    .with_children(|b| {
                        b.spawn(icons.node(Icon::Glory, 16.0, ink));
                        let label = if k.afford {
                            tf("olympus-offer", &args)
                        } else {
                            tf("olympus-offer-short", &args)
                        };
                        b.spawn(text(label, 14.0, ink));
                    });
                }
                p.spawn(button_base(
                    CloseOffer,
                    ButtonLook::GHOST,
                    Node {
                        width: px(32),
                        flex_shrink: 0.0,
                        padding: UiRect::ZERO,
                        ..row_node(32.0)
                    },
                ))
                .with_children(|b| {
                    b.spawn(icons.node(Icon::Close, 14.0, QUIET));
                });
            });
        });
}

/// Text arguments for the offering panel.
fn offer_args(s: &sim::Sim, god: usize) -> fluent_bundle::FluentArgs<'static> {
    targs! {
        "god" => i18n::god_name(s, god),
        "pct" => (s.grudge(god) * 100.0).round() as i64,
        "glory" => s.offering_cost().round() as i64,
    }
}

/// The panel's moving parts: title, its colour, and how full the bar is (0 to 1).
fn panel_live(s: &sim::Sim, k: &PanelKey) -> (String, Color, f32) {
    let god = k.god;
    let args = offer_args(s, god);
    if k.plotting {
        let warn = s.data.gods.warn_ticks.max(1) as f32;
        let left = s.plotted_meddle().map(|p| p.2).unwrap_or(0) as f32;
        (tf("olympus-plotting", &args), RED, left / warn)
    } else if k.can_offer {
        (tf("olympus-grudge", &args), GOLD_SOFT, s.grudge(god) as f32)
    } else {
        let (_, color) = god_look(&s.data.gods.gods[god].id);
        (tf("olympus-calm", &args), color, 0.0)
    }
}

/// Taps on the Olympus chip and the offering panel.
#[allow(clippy::too_many_arguments)]
fn on_olympus_activate(
    ev: On<Activate>,
    gods: Query<&GodButton>,
    offers: Query<&OfferButton>,
    closes: Query<(), With<CloseOffer>>,
    mut focus: ResMut<OlympusFocus>,
    sim: Option<ResMut<SimRes>>,
    worker: Option<ResMut<SimWorker>>,
) {
    if let Ok(g) = gods.get(ev.entity) {
        focus.god = if focus.god == Some(g.0) {
            None
        } else {
            Some(g.0)
        };
    } else if closes.get(ev.entity).is_ok() {
        focus.god = None;
    } else if let Ok(o) = offers.get(ev.entity) {
        let (Some(mut sim), Some(mut worker)) = (sim, worker) else {
            return;
        };
        if sim.0.make_offering(o.0).is_ok() {
            // Changed here, not on the sim thread: send this state with the next batch.
            worker.reset();
            // The god is calmed: the panel has done its job.
            focus.god = None;
        }
    }
}
