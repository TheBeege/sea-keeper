//! Shows each power on the sea for as long as it keeps working: its area, a moving pattern
//! that says what it does, a ring that runs down as it wears off, and a label with what has
//! changed in the life there since. Also flashes the matching map layer when a power lands.
//! Everything is drawn from `Sim::casts`, so it survives saving and loading.

use crate::AppState;
use crate::gods::pinned_root;
use crate::i18n::{t, tf};
use crate::sim_plugin::SimRes;
use crate::targs;
use crate::ui::despawn_all;
use crate::ui::hud::power_color;
use crate::ui::theme::*;
use crate::view::{COL, Overlay, col_center, depth_to_y};
use bevy::gizmos::config::{GizmoConfigGroup, GizmoConfigStore};
use bevy::prelude::*;
use sim::{Cast, Power, Sim};
use std::f32::consts::{FRAC_PI_2, TAU};

pub struct PowerAreaPlugin;

/// Lines for working powers: a little bolder than the default, so they read at a distance.
#[derive(Default, Reflect, GizmoConfigGroup)]
struct PowerGizmos;

fn photo_on(photo: &Option<Res<crate::photo::PhotoMode>>) -> bool {
    photo.as_ref().is_some_and(|p| p.on)
}

impl Plugin for PowerAreaPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<LayerFlash>()
            .init_gizmo_group::<PowerGizmos>()
            .add_systems(Startup, |mut store: ResMut<GizmoConfigStore>| {
                let (config, _) = store.config_mut::<PowerGizmos>();
                config.line.width = 3.0;
            })
            .add_systems(
                OnExit(AppState::Playing),
                (despawn_all::<CastLabel>, despawn_all::<CastTint>),
            )
            .add_systems(
                Update,
                (
                    draw_casts,
                    draw_wind,
                    draw_tended,
                    draw_trouble,
                    sync_labels,
                    sync_tints,
                    flash_layer,
                )
                    .run_if(in_state(AppState::Playing)),
            );
    }
}

/// Where a cast's pattern sits: on the sea surface, or on the seafloor for powers that
/// work the rock.
fn on_floor(p: Power) -> bool {
    matches!(
        p,
        Power::EarthShake | Power::SerpentineVent | Power::RaiseSeabed | Power::ShrugShelf
    )
}

fn cast_y(sim: &Sim, c: &Cast) -> f32 {
    if on_floor(c.power) {
        depth_to_y(sim.world.columns[c.col].depth) + 1.5
    } else {
        0.6
    }
}

/// Share of the cast's time still to run, 1 at the click and 0 when it wears off.
/// `frac` is how far the clock is toward the next tick, so the ring runs down smoothly.
fn left(sim: &Sim, c: &Cast, frac: f32) -> f32 {
    let total = (c.until - c.tick).max(1) as f32;
    let gone = (sim.tick.saturating_sub(c.tick)) as f32 + frac;
    (1.0 - gone / total).clamp(0.0, 1.0)
}

fn flat(at: Vec3) -> Isometry3d {
    Isometry3d::new(at, Quat::from_rotation_x(FRAC_PI_2))
}

fn draw_casts(
    time: Res<Time>,
    sim: Res<SimRes>,
    speed: Res<crate::sim_plugin::Speed>,
    mut gizmos: Gizmos<PowerGizmos>,
    photo: Option<Res<crate::photo::PhotoMode>>,
) {
    if photo_on(&photo) {
        return;
    }
    let s = &sim.0;
    let still = crate::access::reduce_motion();
    let now = if still { 0.0 } else { time.elapsed_secs() };
    let frac = speed.tick_fraction();
    for c in &s.casts {
        let k = left(s, c, frac);
        let color = power_color(c.power);
        let center = col_center(&s.world, c.col);
        let y = cast_y(s, c);
        let at = Vec3::new(center.x, y, center.z);
        let half = (c.radius as f32 + 0.5) * COL;
        // Fade in the last fifth, so it doesn't just blink out.
        let fade = (k * 5.0).min(1.0);
        let edge = color.with_alpha(0.75 * fade);
        let faint = color.with_alpha(0.35 * fade);
        // The area itself, with soft corners.
        gizmos
            .rounded_rect(flat(at), Vec2::splat(half * 2.0), edge)
            .corner_radius(COL * 0.4);
        // The countdown: a ring round the area that runs down as the power wears off.
        let r = half * 1.15 + 1.0;
        gizmos.circle(flat(at), r, faint);
        if k > 0.0 {
            // Starts at twelve o'clock (toward the camera's far side) and runs down clockwise.
            let iso = Isometry3d::new(at, Quat::from_rotation_y(FRAC_PI_2));
            for w in 0..2 {
                gizmos.arc_3d(TAU * k, r + w as f32 * 0.35, iso, edge);
            }
        }
        draw_pattern(&mut gizmos, c.power, at, half, now, faint, edge);
    }
}

/// A small moving picture of what the power does.
fn draw_pattern(
    g: &mut Gizmos<PowerGizmos>,
    power: Power,
    at: Vec3,
    half: f32,
    now: f32,
    faint: Color,
    edge: Color,
) {
    match power {
        // Water turning over: arcs wheeling round the center, rising as they go.
        Power::StirCurrents => {
            for i in 0..3 {
                let rad = half * (0.3 + 0.22 * i as f32);
                let spin = now * (0.9 - 0.2 * i as f32) + i as f32 * 2.1;
                for j in 0..2 {
                    let rot = Quat::from_rotation_y(spin + j as f32 * std::f32::consts::PI);
                    let lift = ((now * 1.3 + i as f32).sin() * 0.8).max(0.0);
                    g.arc_3d(2.0, rad, Isometry3d::new(at + Vec3::Y * lift, rot), edge);
                }
            }
        }
        // Iron and silica sifting down: specks that fall and start again.
        Power::SeedWaters => {
            let n = 5;
            for i in 0..n {
                for j in 0..n {
                    let u = (i as f32 + 0.5) / n as f32 * 2.0 - 1.0;
                    let v = (j as f32 + 0.5) / n as f32 * 2.0 - 1.0;
                    let phase = (now * 0.5 + (i * 7 + j * 3) as f32 * 0.137).fract();
                    let p = at + Vec3::new(u * half * 0.85, 2.0 - phase * 7.0, v * half * 0.85);
                    g.sphere(Isometry3d::from_translation(p), 0.35, edge);
                }
            }
        }
        // Calm water: still rings, breathing slowly.
        Power::HalcyonDays => {
            let breathe = 1.0 + 0.04 * (now * 0.8).sin();
            for i in 1..4 {
                g.circle(flat(at), half * 0.25 * i as f32 * breathe, faint);
            }
        }
        // The tide running in: wave lines sweeping across.
        Power::SpringTide => {
            for i in 0..4 {
                let p = ((now * 0.25 + i as f32 * 0.25).fract()) * 2.0 - 1.0;
                let x = at.x + p * half;
                let mut prev: Option<Vec3> = None;
                for s in 0..=12 {
                    let z = at.z - half + s as f32 / 12.0 * half * 2.0;
                    let wob = (z * 0.3 + now * 2.0).sin() * 1.2;
                    let pt = Vec3::new(x + wob, at.y, z);
                    if let Some(a) = prev {
                        g.line(a, pt, faint);
                    }
                    prev = Some(pt);
                }
            }
        }
        // Reef song: rings pulsing out from the middle, like sound.
        Power::TritonsConch => {
            for i in 0..3 {
                let p = (now * 0.45 + i as f32 / 3.0).fract();
                let c = edge.with_alpha(edge.alpha() * (1.0 - p));
                g.circle(flat(at), 1.0 + p * half, c);
            }
        }
        // Rock work: a slow pulse on the seafloor.
        _ => {
            let p = (now * 0.6).fract();
            g.circle(
                flat(at),
                1.0 + p * half,
                faint.with_alpha(faint.alpha() * (1.0 - p)),
            );
        }
    }
}

/// Tended water, where newcomers may settle: a thin gold line round each tended patch that
/// fades as the tending wears off.
fn draw_tended(
    sim: Res<SimRes>,
    mut gizmos: Gizmos<PowerGizmos>,
    photo: Option<Res<crate::photo::PhotoMode>>,
) {
    let s = &sim.0;
    let full = s.data.world.tend_seasons as u64 * s.ticks_per_season();
    if full == 0 || photo_on(&photo) {
        return;
    }
    let w = &s.world;
    let tended = |x: i64, y: i64| {
        x >= 0
            && y >= 0
            && x < w.width as i64
            && y < w.height as i64
            && w.columns[y as usize * w.width + x as usize].tended_ticks > 0
    };
    let h = COL / 2.0;
    for (i, col) in w.columns.iter().enumerate() {
        if col.tended_ticks == 0 {
            continue;
        }
        let (x, y) = w.col_xy(i);
        let (x, y) = (x as i64, y as i64);
        let k = (col.tended_ticks as f32 / full as f32).clamp(0.0, 1.0);
        let color = GOLD.with_alpha(0.15 + 0.5 * k);
        let c = col_center(w, i) + Vec3::Y * 0.4;
        for (dx, dy, a, b) in [
            (1, 0, Vec3::new(h, 0.0, -h), Vec3::new(h, 0.0, h)),
            (-1, 0, Vec3::new(-h, 0.0, -h), Vec3::new(-h, 0.0, h)),
            (0, 1, Vec3::new(-h, 0.0, h), Vec3::new(h, 0.0, h)),
            (0, -1, Vec3::new(-h, 0.0, -h), Vec3::new(h, 0.0, -h)),
        ] {
            if !tended(x + dx, y + dy) {
                gizmos.line(c + a, c + b, color);
            }
        }
    }
}

/// Trouble on the map: a pulsing ring where a dead zone is forecast, and a dark, crossed
/// patch where the water below has already gone stale.
fn draw_trouble(
    time: Res<Time>,
    sim: Res<SimRes>,
    mut gizmos: Gizmos<PowerGizmos>,
    photo: Option<Res<crate::photo::PhotoMode>>,
) {
    if photo_on(&photo) {
        return;
    }
    let s = &sim.0;
    let w = &s.world;
    let now = if crate::access::reduce_motion() {
        0.0
    } else {
        time.elapsed_secs()
    };
    if let Some(col) = s.forecast.as_ref().and_then(|f| f.dead_zone) {
        let at = col_center(w, col) + Vec3::Y * 0.8;
        let pulse = 0.5 + 0.5 * (now * 2.5).sin();
        for k in 0..2 {
            gizmos.circle(
                flat(at),
                COL * (1.6 + 0.15 * k as f32 + 0.1 * pulse),
                PINK.with_alpha(0.45 + 0.4 * pulse),
            );
        }
    }
    let h = COL * 0.42;
    for (i, col) in w.columns.iter().enumerate() {
        if col.stale_ticks == 0 {
            continue;
        }
        let c = col_center(w, i) + Vec3::Y * 0.7;
        let color = VIOLET.with_alpha(0.7);
        gizmos.line(c + Vec3::new(-h, 0.0, -h), c + Vec3::new(h, 0.0, h), color);
        gizmos.line(c + Vec3::new(-h, 0.0, h), c + Vec3::new(h, 0.0, -h), color);
        gizmos.rect(flat(c), Vec2::splat(h * 2.0), color);
    }
}

/// Aeolus's wind: arrows drifting along the half of the sea where it lifts the water.
fn draw_wind(
    time: Res<Time>,
    sim: Res<SimRes>,
    mut gizmos: Gizmos<PowerGizmos>,
    photo: Option<Res<crate::photo::PhotoMode>>,
) {
    if photo_on(&photo) {
        return;
    }
    let s = &sim.0;
    let Some(w) = s.wind else { return };
    let still = crate::access::reduce_motion();
    let now = if still { 0.0 } else { time.elapsed_secs() };
    let def = s.power_def(Power::AeolusWinds);
    let k = (w.ticks as f32 / def.duration_ticks.max(1) as f32).clamp(0.0, 1.0);
    let color = power_color(Power::AeolusWinds).with_alpha(0.25 + 0.4 * (k * 5.0).min(1.0));
    let (wd, ht) = (s.world.width as f32 * COL, s.world.height as f32 * COL);
    let x0 = if w.west { -wd / 2.0 } else { 0.0 };
    let step = COL * 6.0;
    let mut z = -ht / 2.0 + step / 2.0;
    while z < ht / 2.0 {
        let mut x = x0 + step / 2.0;
        while x < x0 + wd / 2.0 {
            let drift = ((now * 0.3 + z * 0.01).fract() - 0.5) * step * 0.5;
            let a = Vec3::new(x + drift, 1.0, z);
            // Wind blows along the coast; the water lifts offshore.
            g_arrow(&mut gizmos, a, a + Vec3::new(0.0, 0.0, COL * 2.0), color);
            x += step;
        }
        z += step;
    }
}

fn g_arrow(g: &mut Gizmos<PowerGizmos>, a: Vec3, b: Vec3, color: Color) {
    g.arrow(a, b, color).with_tip_length(COL * 0.5);
}

// ---------------------------------------------------------------------------------------
// A soft tint over the area
// ---------------------------------------------------------------------------------------

#[derive(Component)]
struct CastTint {
    power: Power,
    col: usize,
    tick: u64,
}

/// Strongest tint, when the power has just landed.
const TINT_ALPHA: f32 = 0.16;

fn sync_tints(
    mut commands: Commands,
    sim: Res<SimRes>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    tints: Query<(
        Entity,
        &CastTint,
        &MeshMaterial3d<StandardMaterial>,
        &mut Visibility,
    )>,
    photo: Option<Res<crate::photo::PhotoMode>>,
) {
    let s = &sim.0;
    let hide = photo_on(&photo);
    let mut seen = Vec::new();
    for (e, t, mat, mut vis) in tints {
        let Some(c) = s
            .casts
            .iter()
            .find(|c| c.power == t.power && c.col == t.col && c.tick == t.tick)
        else {
            commands.entity(e).despawn();
            continue;
        };
        seen.push((t.power, t.col, t.tick));
        let k = left(s, c, 0.0);
        if let Some(mut m) = materials.get_mut(&mat.0) {
            let a = TINT_ALPHA * (0.35 + 0.65 * k) * (k * 5.0).min(1.0);
            m.base_color = power_color(c.power).with_alpha(a);
        }
        let want = if hide {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        };
        if *vis != want {
            *vis = want;
        }
    }
    for c in &s.casts {
        if seen.contains(&(c.power, c.col, c.tick)) {
            continue;
        }
        let center = col_center(&s.world, c.col);
        let side = (c.radius as f32 * 2.0 + 1.0) * COL;
        commands.spawn((
            CastTint {
                power: c.power,
                col: c.col,
                tick: c.tick,
            },
            Mesh3d(meshes.add(Plane3d::default().mesh().size(side, side))),
            MeshMaterial3d(materials.add(StandardMaterial {
                base_color: power_color(c.power).with_alpha(TINT_ALPHA),
                unlit: true,
                alpha_mode: AlphaMode::Blend,
                double_sided: true,
                cull_mode: None,
                ..default()
            })),
            Transform::from_xyz(center.x, cast_y(s, c) - 0.2, center.z),
            bevy::light::NotShadowCaster,
            Visibility::Inherited,
        ));
    }
}

// ---------------------------------------------------------------------------------------
// What changed: a small label over each working power
// ---------------------------------------------------------------------------------------

#[derive(Component)]
struct CastLabel {
    power: Power,
    col: usize,
    tick: u64,
}

#[derive(Component)]
struct CastLabelText;

/// A label once the life there has moved by at least this share.
const SHOW_CHANGE: f64 = 0.05;

/// "Plankton +38%" for the bigger change in the area since the power was used, or None
/// while it is still too early to tell.
fn change_text(s: &Sim, c: &Cast) -> Option<(String, bool)> {
    if s.tick < c.tick + 3 {
        return None;
    }
    let now = s.life_near(c.col, c.radius);
    let pct = |i: usize| {
        if c.base[i] > 1e-6 {
            Some((now[i] - c.base[i]) / c.base[i])
        } else {
            None
        }
    };
    let (i, d) = [0, 1]
        .into_iter()
        .filter_map(|i| pct(i).map(|d| (i, d)))
        .max_by(|a, b| a.1.abs().total_cmp(&b.1.abs()))?;
    if d.abs() < SHOW_CHANGE {
        return None;
    }
    let who = t(if i == 0 {
        "cast-plankton"
    } else {
        "cast-grazers"
    });
    let pct = (d * 100.0).round().clamp(-99.0, 999.0) as i64;
    let sign = if pct >= 0 { "+" } else { "" };
    Some((
        tf(
            "cast-change",
            &targs!["who" => who, "pct" => format!("{sign}{pct}%")],
        ),
        pct >= 0,
    ))
}

fn sync_labels(
    mut commands: Commands,
    sim: Res<SimRes>,
    labels: Query<(Entity, &CastLabel)>,
    kids: Query<&Children>,
    mut texts: Query<(&mut Text, &mut TextColor), With<CastLabelText>>,
) {
    let s = &sim.0;
    if !sim.is_changed() {
        return;
    }
    // Drop labels of powers that wore off.
    for (e, l) in &labels {
        if !s
            .casts
            .iter()
            .any(|c| c.power == l.power && c.col == l.col && c.tick == l.tick)
        {
            commands.entity(e).despawn();
        }
    }
    for c in &s.casts {
        if matches!(c.power, Power::EarthShake | Power::SerpentineVent) {
            continue; // The new vent tells its own story.
        }
        let change = change_text(s, c);
        let existing = labels
            .iter()
            .find(|(_, l)| l.power == c.power && l.col == c.col && l.tick == c.tick);
        match (existing, change) {
            (Some((e, _)), Some((msg, up))) => {
                for k in kids.iter_descendants(e) {
                    if let Ok((mut tx, mut col)) = texts.get_mut(k) {
                        if tx.0 != msg {
                            tx.0 = msg.clone();
                        }
                        col.0 = if up { GREEN } else { PINK };
                    }
                }
            }
            (None, Some((msg, up))) => {
                let center = col_center(&s.world, c.col);
                let at = Vec3::new(center.x, cast_y(s, c) + 3.0, center.z);
                commands
                    .spawn((
                        pinned_root(at, Vec2::new(-50.0, -16.0)),
                        CastLabel {
                            power: c.power,
                            col: c.col,
                            tick: c.tick,
                        },
                        Pickable::IGNORE,
                    ))
                    .with_children(|p| {
                        p.spawn((
                            Node {
                                padding: UiRect::axes(px(9), px(4)),
                                border: UiRect::all(px(1)),
                                border_radius: BorderRadius::all(px(10)),
                                ..default()
                            },
                            BackgroundColor(PANEL),
                            BorderColor::all(power_color(c.power)),
                            Pickable::IGNORE,
                        ))
                        .with_children(|p| {
                            p.spawn((
                                text(msg, 13.0, if up { GREEN } else { PINK }),
                                CastLabelText,
                                Pickable::IGNORE,
                            ));
                        });
                    });
            }
            _ => {}
        }
    }
}

// ---------------------------------------------------------------------------------------
// Layer flash: show the water the power changes, for a few seconds
// ---------------------------------------------------------------------------------------

/// The layer a power changes, if one shows it.
pub fn power_layer(p: Power) -> Option<Overlay> {
    match p {
        Power::StirCurrents | Power::SpringTide | Power::AeolusWinds => Some(Overlay::Nitrate),
        Power::SeedWaters => Some(Overlay::Iron),
        _ => None,
    }
}

/// A layer switched on by a power, and when to switch it back off.
#[derive(Resource, Default)]
pub struct LayerFlash {
    pub on: Option<(Overlay, f32)>,
}

/// How long the layer stays on after a power lands, in seconds.
pub const FLASH_SECS: f32 = 4.0;

impl LayerFlash {
    /// Show `p`'s layer for a few seconds, unless the player already has a layer on.
    pub fn start(&mut self, p: Power, overlay: &mut Overlay, now: f32) {
        let Some(layer) = power_layer(p) else { return };
        let ours = self.on.is_some_and(|(o, _)| o == *overlay);
        if *overlay == Overlay::None || ours {
            *overlay = layer;
            self.on = Some((layer, now + FLASH_SECS));
        }
    }
}

fn flash_layer(time: Res<Time>, mut flash: ResMut<LayerFlash>, mut overlay: ResMut<Overlay>) {
    let Some((layer, until)) = flash.on else {
        return;
    };
    if *overlay != layer {
        // The player picked a layer themselves: leave it.
        flash.on = None;
    } else if time.elapsed_secs() >= until {
        *overlay = Overlay::None;
        flash.on = None;
    }
}
