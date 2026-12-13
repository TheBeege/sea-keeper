//! Developer hooks for rendering screenshots without a person at the keyboard.
//!
//! - `POSEIDON_START=vents|seeps|ocean|kelp|reef` skips the menu and starts that branch.
//! - `POSEIDON_SHOWCASE=1` fills every suitable zone with every species and pauses, to check art.
//! - `POSEIDON_SEASONS=n` runs the sim n seasons before showing it (ignored with SHOWCASE).
//! - `POSEIDON_CAM=x,y,z,yaw,pitch,distance` points the camera.
//! - `POSEIDON_SHOT=a.png` saves a screenshot after a few seconds and quits. Several shots:
//!   `a.png@x,y,z,yaw,pitch,dist;b.png@...` moves the camera before each; `@+x,...` is
//!   relative to where the game first looked, with y
//!   measured up from the seafloor.
//! - `POSEIDON_GALLERY=1` lines up every species on a sand patch at (400, -4, 0).
//! - `POSEIDON_HIDE_UI=1` hides the HUD.
//! - `POSEIDON_FOCUS_SPECIES=id` starts the camera on the zone where that species is most common.

use crate::AppState;
use crate::camera::OrbitCam;
use crate::sim_plugin::{NewGame, SimRes, Speed};
use bevy::prelude::*;
use bevy::render::view::screenshot::{Screenshot, save_to_disk};
use sim::Start;

pub struct DevShotPlugin;

#[derive(Resource)]
struct ShotTimer(f32, usize);

/// Where the camera looked when the game started (shots starting with `+` are relative to it).
#[derive(Resource, Default)]
struct StartFocus(Vec3);

impl Plugin for DevShotPlugin {
    fn build(&self, app: &mut App) {
        let Ok(start) = std::env::var("POSEIDON_START") else {
            return;
        };
        let start = match start.as_str() {
            "seeps" => Start::Seeps,
            "ocean" => Start::OpenOcean,
            "kelp" => Start::Kelp,
            "reef" => Start::Reef,
            _ => Start::Vents,
        };
        app.insert_resource(NewGame(Some(start)))
            .insert_resource(ShotTimer(0.0, 0))
            .init_resource::<StartFocus>()
            .add_systems(
                OnEnter(AppState::Playing),
                prepare.after(crate::camera::focus_start),
            )
            .add_systems(Update, (shoot, hide_ui).run_if(in_state(AppState::Playing)));
    }
}

fn prepare(
    mut sim: ResMut<SimRes>,
    mut speed: ResMut<Speed>,
    mut cam: ResMut<OrbitCam>,
    mut start: ResMut<StartFocus>,
) {
    start.0 = cam.focus;
    let s = &mut sim.0;
    if std::env::var_os("POSEIDON_SHOWCASE").is_some() {
        for a in s.world.seep_active.iter_mut() {
            *a = true;
        }
        s.step();
        let n = s.world.n_species;
        for cell in 0..s.world.n_cells() {
            if !s.world.cells[cell].exists {
                continue;
            }
            for sp in 0..n {
                if s.suitable(cell, sp) {
                    *s.world.pop_mut(cell, sp) = 2.0 + (cell * 7 + sp * 13) as f64 % 5.0;
                }
            }
        }
        speed.set(0.0);
    } else if let Some(n) = std::env::var("POSEIDON_SEASONS")
        .ok()
        .and_then(|v| v.parse::<u64>().ok())
    {
        let ticks = n * s.ticks_per_season();
        s.run(ticks);
        let _ = s.drain_events();
    }
    // Look at the zone where a species is most plentiful.
    if let Ok(id) = std::env::var("POSEIDON_FOCUS_SPECIES")
        && let Some(sp) = s.species_index(&id)
    {
        let w = &s.world;
        let best = (0..w.columns.len()).max_by(|&a, &b| {
            let pa: f64 = (0..sim::SLOTS)
                .map(|sl| w.pop(sim::World::cell_index(a, sl), sp))
                .sum();
            let pb: f64 = (0..sim::SLOTS)
                .map(|sl| w.pop(sim::World::cell_index(b, sl), sp))
                .sum();
            pa.total_cmp(&pb)
        });
        if let Some(col) = best {
            let c = crate::view::col_center(w, col);
            start.0 = c;
            cam.focus = c + Vec3::Y * crate::view::depth_to_y(w.columns[col].depth) * 0.5;
        }
    }
    if let Ok(v) = std::env::var("POSEIDON_CAM") {
        let f: Vec<f32> = v.split(',').filter_map(|x| x.trim().parse().ok()).collect();
        if f.len() == 6 {
            cam.focus = Vec3::new(f[0], f[1], f[2]);
            cam.yaw = f[3];
            cam.pitch = f[4];
            cam.distance = f[5];
            cam.target = None;
        }
    }
}

/// Camera for one shot: whether it is relative to the start, and x,y,z,yaw,pitch,distance.
type ShotView = (bool, Vec<f32>);

/// One screenshot: where to save it and, optionally, where to point the camera first.
fn shot_list() -> Vec<(String, Option<ShotView>)> {
    let Ok(v) = std::env::var("POSEIDON_SHOT") else {
        return Vec::new();
    };
    // `a.png` or `a.png@x,y,z,yaw,pitch,dist;b.png@...`
    v.split(';')
        .filter(|s| !s.is_empty())
        .map(|item| match item.split_once('@') {
            Some((path, cam)) => (
                path.to_string(),
                Some((
                    cam.starts_with('+'),
                    cam.trim_start_matches('+')
                        .split(',')
                        .filter_map(|x| x.trim().parse().ok())
                        .collect(),
                )),
            ),
            None => (item.to_string(), None),
        })
        .collect()
}

fn shoot(
    mut commands: Commands,
    time: Res<Time>,
    mut timer: ResMut<ShotTimer>,
    mut cam: ResMut<OrbitCam>,
    start: Res<StartFocus>,
    sim: Res<SimRes>,
    mut exit: MessageWriter<AppExit>,
) {
    let shots = shot_list();
    if shots.is_empty() {
        return;
    }
    timer.0 += time.delta_secs();
    let wait: f32 = std::env::var("POSEIDON_SHOT_WAIT")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(4.0);
    let gap = 2.5;
    let index = timer.1;
    if index >= shots.len() {
        if timer.0 > wait + gap * shots.len() as f32 + 3.0 {
            exit.write(AppExit::Success);
        }
        return;
    }
    let (path, view) = &shots[index];
    let due = wait + gap * index as f32;
    // Point the camera a moment before the shot so the frame settles.
    if let Some((relative, f)) = view
        && f.len() == 6
        && timer.0 > due - gap * 0.8
    {
        cam.focus = if *relative {
            // x and z from where the game first looked, y above the seafloor there.
            let (x, z) = (start.0.x + f[0], start.0.z + f[2]);
            Vec3::new(
                x,
                crate::art::terrain::height_at(&sim.0.world, x, z) + f[1],
                z,
            )
        } else {
            Vec3::new(f[0], f[1], f[2])
        };
        cam.yaw = f[3];
        cam.pitch = f[4];
        cam.distance = f[5];
        cam.target = None;
    }
    if timer.0 > due {
        commands
            .spawn(Screenshot::primary_window())
            .observe(save_to_disk(path.clone()));
        timer.1 += 1;
    }
}

/// `POSEIDON_HIDE_UI=1` hides the HUD for clean shots.
fn hide_ui(mut q: Query<&mut Visibility, (With<Node>, Without<ChildOf>)>) {
    if std::env::var_os("POSEIDON_HIDE_UI").is_none() {
        return;
    }
    for mut v in &mut q {
        *v = Visibility::Hidden;
    }
}
