//! Orbit camera: wheel zooms, right-drag rotates, middle-drag or WASD pans, Q/E turn.
//! Keys and speeds come from the player's settings.

use crate::settings::{Action, Controls};
use crate::view::{col_center, depth_to_y};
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
}

impl Default for OrbitCam {
    fn default() -> Self {
        OrbitCam {
            focus: Vec3::new(0.0, -25.0, 0.0),
            yaw: 0.6,
            pitch: 0.65,
            distance: 260.0,
            target: None,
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
            .add_systems(Update, (orbit_controls, apply_camera).chain());
    }
}

fn spawn_camera(mut commands: Commands) {
    commands.spawn((
        MainCamera,
        Camera3d::default(),
        Transform::from_xyz(0.0, 120.0, 220.0).looking_at(Vec3::ZERO, Vec3::Y),
        // HDR and a soft bloom so vent mouths, lanternfish and krill glow.
        Hdr,
        Bloom {
            intensity: 0.12,
            ..Bloom::NATURAL
        },
        DistanceFog {
            color: Color::srgb(0.03, 0.11, 0.19),
            falloff: FogFalloff::Linear {
                start: 200.0,
                end: 650.0,
            },
            ..default()
        },
    ));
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
    let col = s
        .world
        .vents
        .first()
        .map(|v| v.col)
        .unwrap_or_else(|| s.world.col_index(s.world.width / 3, s.world.height / 2));
    let c = col_center(&s.world, col);
    cam.focus = Vec3::new(c.x, depth_to_y(s.world.columns[col].depth) * 0.5, c.z);
    cam.distance = 180.0;
}

fn orbit_controls(
    mut cam: ResMut<OrbitCam>,
    controls: Controls,
    motion: Res<AccumulatedMouseMotion>,
    scroll: Res<AccumulatedMouseScroll>,
    time: Res<Time>,
    windows: Query<&Window>,
    ui_scale: Res<UiScale>,
) {
    let over_ui = windows
        .iter()
        .next()
        .and_then(|w| {
            w.cursor_position()
                .map(|p| crate::ui::cursor_over_ui(p, w, ui_scale.0))
        })
        .unwrap_or(false);
    let dt = time.delta_secs();
    let s = controls.settings();
    let (turn, zoom, pan_mult) = (s.camera_rotate, s.camera_zoom, s.camera_pan);
    let invert = if s.invert_vertical { -1.0 } else { 1.0 };
    if controls.mouse_pressed(MouseButton::Right) {
        cam.yaw -= motion.delta.x * 0.005 * turn;
        cam.pitch = (cam.pitch + motion.delta.y * 0.004 * turn * invert).clamp(0.09, 1.55);
    }
    if controls.active() && !over_ui && scroll.delta.y != 0.0 {
        let factor = (1.0 - scroll.delta.y.clamp(-5.0, 5.0) * 0.1 * zoom).clamp(0.5, 1.5);
        cam.distance = (cam.distance * factor).clamp(12.0, 700.0);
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
    if controls.mouse_pressed(MouseButton::Middle) {
        let k = cam.distance * 0.002;
        pan += (-right * motion.delta.x + forward * motion.delta.y) * k / pan_speed.max(1e-3);
    }
    if pan != Vec3::ZERO {
        cam.target = None;
        cam.focus += pan * pan_speed;
    }
    if let Some(t) = cam.target {
        let f = cam.focus;
        cam.focus = f.lerp(t, (dt * 4.0).min(1.0));
        if cam.focus.distance(t) < 0.5 {
            cam.target = None;
        }
    }
}

fn apply_camera(cam: Res<OrbitCam>, mut q: Query<&mut Transform, With<MainCamera>>) {
    let Ok(mut t) = q.single_mut() else {
        return;
    };
    let offset = Vec3::new(
        cam.yaw.sin() * cam.pitch.cos(),
        cam.pitch.sin(),
        cam.yaw.cos() * cam.pitch.cos(),
    ) * cam.distance;
    *t = Transform::from_translation(cam.focus + offset).looking_at(cam.focus, Vec3::Y);
}
