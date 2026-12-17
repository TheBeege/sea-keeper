//! Orbit camera: wheel zooms, right-drag rotates, middle-drag or WASD pans, Q/E turn, T/G
//! tilt. A controller pans with a stick and zooms with the triggers (see `gamepad.rs`).
//! On a touch screen one finger pans, a pinch zooms and a twist turns (see `touch.rs`).
//! Keys and speeds come from the player's settings.

use crate::settings::{Action, Controls};
use crate::view::{COL, col_center, depth_to_y};
use crate::{AppState, sim_plugin::SimRes};
use bevy::camera::Hdr;
use bevy::input::mouse::{AccumulatedMouseMotion, AccumulatedMouseScroll};
use bevy::pbr::{DistanceFog, FogFalloff};
use bevy::post_process::bloom::Bloom;
use bevy::prelude::*;

#[derive(Resource)]
pub struct OrbitCam {
    pub focus: Vec3,
    pub yaw: f32,
    pub pitch: f32,
    pub distance: f32,
    /// Where `focus` is gliding to (set when jumping to a feed entry).
    pub target: Option<Vec3>,
    /// Where `distance` is gliding to (set when a key moment zooms in).
    pub target_distance: Option<f32>,
}

impl Default for OrbitCam {
    fn default() -> Self {
        OrbitCam {
            focus: Vec3::new(0.0, -25.0, 0.0),
            yaw: 0.6,
            pitch: 0.65,
            distance: 260.0,
            target: None,
            target_distance: None,
        }
    }
}

#[derive(Component)]
pub struct MainCamera;

pub struct CameraPlugin;

impl Plugin for CameraPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<OrbitCam>()
            .add_systems(Startup, spawn_camera)
            .add_systems(OnEnter(AppState::Playing), focus_start)
            .add_systems(
                Update,
                (orbit_controls, apply_camera)
                    .chain()
                    // Photo mode flies the camera itself.
                    .run_if(|p: Option<Res<crate::photo::PhotoMode>>| !p.is_some_and(|p| p.on)),
            );
    }
}

/// The soft glow on vents, lanternfish and krill (off on the Low graphics preset).
pub fn bloom() -> Bloom {
    Bloom {
        intensity: 0.12,
        ..Bloom::NATURAL
    }
}

fn spawn_camera(mut commands: Commands) {
    let mut cam = commands.spawn((
        MainCamera,
        Camera3d::default(),
        Transform::from_xyz(0.0, 120.0, 220.0).looking_at(Vec3::ZERO, Vec3::Y),
        // A far plane past the whole of the biggest map, seen from the farthest zoom.
        Projection::Perspective(PerspectiveProjection {
            far: 8000.0,
            ..default()
        }),
        // HDR and a soft bloom so vent mouths, lanternfish and krill glow.
        Hdr,
        bloom(),
        DistanceFog {
            color: Color::srgb(0.03, 0.11, 0.19),
            falloff: FogFalloff::Linear {
                start: 200.0,
                end: 650.0,
            },
            ..default()
        },
    ));
    // GPU-driven (indirect) drawing loses every see-through mesh on some Android chips
    // (Adreno 750: map layer tiles, flow arrows, tints all vanish; bevy_hanabi #548 sees
    // the same on Adreno 740/830/840). Phones draw few enough meshes not to miss it.
    if cfg!(target_os = "android") {
        cam.insert(bevy::render::view::NoIndirectDrawing);
    }
    commands.spawn((
        DirectionalLight {
            illuminance: 9000.0,
            ..default()
        },
        Transform::from_xyz(50.0, 200.0, 80.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
    commands.insert_resource(GlobalAmbientLight {
        color: Color::srgb(0.6, 0.75, 1.0),
        brightness: 350.0,
        ..default()
    });
}

pub fn focus_start(mut cam: ResMut<OrbitCam>, sim: Res<SimRes>) {
    let s = &sim.0;
    let col = start_col(s);
    let c = col_center(&s.world, col);
    cam.focus = Vec3::new(c.x, depth_to_y(s.world.columns[col].depth) * 0.5, c.z);
    cam.distance = 180.0;
}

/// Where life starts: the first vent or whale fall, or else the zone with the most life.
pub fn start_col(s: &sim::Sim) -> usize {
    let first = s.world.vents.first().map(|v| v.col);
    let first = first.or_else(|| s.world.carcasses.first().map(|c| c.col));
    first.unwrap_or_else(|| {
        let n = s.world.n_species;
        (0..s.world.columns.len())
            .max_by(|&a, &b| {
                let life = |c: usize| -> f64 {
                    s.world.pop[c * sim::SLOTS * n..(c + 1) * sim::SLOTS * n]
                        .iter()
                        .sum()
                };
                life(a).total_cmp(&life(b))
            })
            .unwrap_or(0)
    })
}

#[allow(clippy::too_many_arguments)]
fn orbit_controls(
    mut cam: ResMut<OrbitCam>,
    controls: Controls,
    motion: Res<AccumulatedMouseMotion>,
    scroll: Res<AccumulatedMouseScroll>,
    time: Res<Time>,
    ui_hover: Res<crate::ui::UiHover>,
    pad: Res<crate::gamepad::PadState>,
    mut touch: ResMut<crate::touch::TouchCam>,
    windows: Query<&Window, With<bevy::window::PrimaryWindow>>,
    sim: Option<Res<SimRes>>,
) {
    let touch = touch.take();
    // Map size, for the zoom and pan limits (the classic size before a game starts).
    let (w, h) = sim
        .as_ref()
        .map(|s| (s.0.world.width, s.0.world.height))
        .unwrap_or((24, 24));
    let over_ui = ui_hover.0;
    let dt = time.delta_secs();
    let s = controls.settings();
    let (turn, zoom, pan_mult) = (s.camera_rotate, s.camera_zoom, s.camera_pan);
    let invert = if s.invert_vertical { -1.0 } else { 1.0 };
    if controls.mouse_pressed(MouseButton::Right) {
        cam.yaw -= motion.delta.x * 0.005 * turn;
        cam.pitch = (cam.pitch + motion.delta.y * 0.004 * turn * invert).clamp(0.09, 1.55);
    }
    if controls.active() && !over_ui && !touch.panel_scroll && scroll.delta.y != 0.0 {
        let factor = (1.0 - scroll.delta.y.clamp(-5.0, 5.0) * 0.1 * zoom).clamp(0.5, 1.5);
        cam.distance = (cam.distance * factor).clamp(12.0, max_distance(w, h));
        cam.target_distance = None;
    }
    if controls.active() && pad.zoom != 0.0 {
        let factor = (1.0 - pad.zoom * 1.6 * zoom * dt).clamp(0.5, 1.5);
        cam.distance = (cam.distance * factor).clamp(12.0, max_distance(w, h));
        cam.target_distance = None;
    }
    if controls.active() && touch.zoom != 1.0 {
        cam.distance = (cam.distance * touch.zoom.clamp(0.5, 2.0)).clamp(12.0, max_distance(w, h));
        cam.target_distance = None;
    }
    if controls.active() {
        // Twisting two fingers turns the sea with them; sliding them sideways spins it the
        // way they slide, like dragging with the right mouse button; sliding them up tilts
        // towards the horizon.
        cam.yaw -= touch.turn + touch.spin * 0.004 * turn;
        cam.pitch = (cam.pitch + touch.tilt * 0.005 * turn * invert).clamp(0.09, 1.55);
    }
    if controls.pressed(Action::TiltUp) {
        cam.pitch = (cam.pitch + 1.0 * turn * dt).clamp(0.09, 1.55);
    }
    if controls.pressed(Action::TiltDown) {
        cam.pitch = (cam.pitch - 1.0 * turn * dt).clamp(0.09, 1.55);
    }
    let forward = Vec3::new(-cam.yaw.sin(), 0.0, -cam.yaw.cos());
    let right = Vec3::new(cam.yaw.cos(), 0.0, -cam.yaw.sin());
    let pan_speed = cam.distance * 0.8 * pan_mult * dt;
    let mut pan = Vec3::ZERO;
    if controls.pressed(Action::PanForward) {
        pan += forward;
    }
    if controls.pressed(Action::PanBack) {
        pan -= forward;
    }
    if controls.pressed(Action::PanRight) {
        pan += right;
    }
    if controls.pressed(Action::PanLeft) {
        pan -= right;
    }
    if controls.pressed(Action::Rise) {
        pan += Vec3::Y;
    }
    if controls.pressed(Action::Sink) {
        pan -= Vec3::Y;
    }
    if controls.pressed(Action::TurnLeft) {
        cam.yaw += 1.5 * turn * dt;
    }
    if controls.pressed(Action::TurnRight) {
        cam.yaw -= 1.5 * turn * dt;
    }
    if controls.active() {
        pan += right * pad.pan.x + forward * pad.pan.y;
    }
    if controls.mouse_pressed(MouseButton::Middle) {
        let k = cam.distance * 0.002;
        pan += (-right * motion.delta.x + forward * motion.delta.y) * k / pan_speed.max(1e-3);
    }
    if controls.active() && touch.pan != Vec2::ZERO {
        // The sea follows the finger: world units per screen pixel at the focus point, for
        // the default 45 degree field of view.
        let height = windows
            .single()
            .map(|w| w.height())
            .unwrap_or(720.0)
            .max(1.0);
        let k = 2.0 * cam.distance * (std::f32::consts::FRAC_PI_8).tan() / height;
        let along = k / cam.pitch.sin().max(0.35);
        let world = -right * touch.pan.x * k + forward * touch.pan.y * along;
        pan += world / pan_speed.max(1e-3);
    }
    if pan != Vec3::ZERO {
        cam.target = None;
        cam.focus += pan * pan_speed;
        // Stay over the map.
        let (hx, hz) = (w as f32 * COL / 2.0, h as f32 * COL / 2.0);
        cam.focus.x = cam.focus.x.clamp(-hx, hx);
        cam.focus.z = cam.focus.z.clamp(-hz, hz);
    }
    // Reduced motion: cut straight to where the camera is going.
    if crate::access::reduce_motion() {
        if let Some(t) = cam.target.take() {
            cam.focus = t;
        }
        if let Some(d) = cam.target_distance.take() {
            cam.distance = d;
        }
    }
    if let Some(t) = cam.target {
        let f = cam.focus;
        cam.focus = f.lerp(t, (dt * 4.0).min(1.0));
        if cam.focus.distance(t) < 0.5 {
            cam.target = None;
        }
    }
    if let Some(d) = cam.target_distance {
        let now = cam.distance;
        cam.distance = now + (d - now) * (dt * 2.5).min(1.0);
        if (cam.distance - d).abs() < 0.5 {
            cam.target_distance = None;
        }
    }
}

/// Far enough out to see the whole map at once.
fn max_distance(w: usize, h: usize) -> f32 {
    (w.max(h) as f32 * COL * 1.2).max(700.0)
}

fn apply_camera(
    cam: Res<OrbitCam>,
    mut q: Query<(&mut Transform, &mut DistanceFog), With<MainCamera>>,
) {
    let Ok((mut t, mut fog)) = q.single_mut() else {
        return;
    };
    // The fog recedes as the camera pulls back, so a zoomed-out view shows the whole map
    // while close up the far side still fades into blue (same as before at the default zoom).
    fog.falloff = FogFalloff::Linear {
        start: 0.4 * cam.distance + 100.0,
        end: 1.5 * cam.distance + 260.0,
    };
    let offset = Vec3::new(
        cam.yaw.sin() * cam.pitch.cos(),
        cam.pitch.sin(),
        cam.yaw.cos() * cam.pitch.cos(),
    ) * cam.distance;
    *t = Transform::from_translation(cam.focus + offset).looking_at(cam.focus, Vec3::Y);
}
