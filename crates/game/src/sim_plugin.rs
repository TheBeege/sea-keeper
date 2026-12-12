//! Owns the `Sim`, ticks it in real time, and turns its events into Triton's feed.

use crate::AppState;
use crate::triton;
use bevy::prelude::*;
use sim::{GameData, Sim, Start};
use std::path::PathBuf;

/// The running simulation.
#[derive(Resource)]
pub struct SimRes(pub Sim);

/// Game data, kept for new games and loading saves.
#[derive(Resource, Clone)]
pub struct DataRes(pub GameData);

/// Ticks per second at 1x speed (tunable; one tick is one game week).
pub const BASE_TICKS_PER_SECOND: f32 = 1.0;

/// Speed multiplier; 0 is paused.
#[derive(Resource)]
pub struct Speed {
    pub multiplier: f32,
    /// Speed to return to when unpausing.
    pub last: f32,
    acc: f32,
}

impl Default for Speed {
    fn default() -> Self {
        Speed {
            multiplier: 1.0,
            last: 1.0,
            acc: 0.0,
        }
    }
}

/// Triton's messages, newest last.
#[derive(Resource, Default)]
pub struct Feed {
    pub lines: Vec<FeedLine>,
}

pub struct FeedLine {
    pub text: String,
    /// Column to jump to when clicked, if any.
    #[allow(dead_code)]
    pub col: Option<usize>,
}

impl Feed {
    pub fn push(&mut self, text: impl Into<String>, col: Option<usize>) {
        self.lines.push(FeedLine {
            text: text.into(),
            col,
        });
        if self.lines.len() > 60 {
            self.lines.remove(0);
        }
    }
}

/// Request to start a new game.
#[derive(Resource)]
pub struct NewGame(pub Start);

pub struct SimPlugin;

impl Plugin for SimPlugin {
    fn build(&self, app: &mut App) {
        let data = load_data();
        app.insert_resource(DataRes(data))
            .init_resource::<Speed>()
            .init_resource::<Feed>()
            .add_systems(Update, start_new_game.run_if(resource_exists::<NewGame>))
            .add_systems(
                Update,
                (speed_keys, run_ticks, save_keys).run_if(in_state(AppState::Playing)),
            );
    }
}

/// Find `assets/data` next to the working directory, the executable, or the source tree.
pub fn data_dir() -> PathBuf {
    let mut candidates = vec![PathBuf::from("assets/data")];
    if let Ok(exe) = std::env::current_exe()
        && let Some(dir) = exe.parent()
    {
        candidates.push(dir.join("assets/data"));
    }
    candidates.push(PathBuf::from(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../assets/data"
    )));
    candidates
        .into_iter()
        .find(|p| p.join("species.mvp.ron").exists())
        .unwrap_or_else(|| PathBuf::from("assets/data"))
}

fn load_data() -> GameData {
    match sim::data::load_dir(data_dir()) {
        Ok(d) => d,
        Err(e) => panic!("Could not load game data: {e}"),
    }
}

fn start_new_game(
    mut commands: Commands,
    req: Res<NewGame>,
    data: Res<DataRes>,
    mut feed: ResMut<Feed>,
    mut next: ResMut<NextState<AppState>>,
) {
    let seed = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(1);
    let sim = Sim::new(data.0.clone(), seed, req.0);
    feed.lines.clear();
    feed.push(triton::opening_line(req.0), None);
    commands.insert_resource(SimRes(sim));
    commands.remove_resource::<NewGame>();
    next.set(AppState::Playing);
}

fn speed_keys(keys: Res<ButtonInput<KeyCode>>, mut speed: ResMut<Speed>) {
    if keys.just_pressed(KeyCode::Space) {
        speed.toggle_pause();
    }
    for (key, m) in [
        (KeyCode::Digit8, 1.0),
        (KeyCode::Digit9, 3.0),
        (KeyCode::Digit0, 10.0),
    ] {
        if keys.just_pressed(key) {
            speed.set(m);
        }
    }
}

impl Speed {
    pub fn set(&mut self, m: f32) {
        self.multiplier = m;
        if m > 0.0 {
            self.last = m;
        }
    }
    pub fn toggle_pause(&mut self) {
        if self.multiplier > 0.0 {
            self.multiplier = 0.0;
        } else {
            self.multiplier = self.last;
        }
    }
}

fn run_ticks(
    time: Res<Time>,
    mut speed: ResMut<Speed>,
    mut sim: ResMut<SimRes>,
    mut feed: ResMut<Feed>,
) {
    if speed.multiplier <= 0.0 {
        return;
    }
    speed.acc += time.delta_secs() * BASE_TICKS_PER_SECOND * speed.multiplier;
    let mut steps = 0;
    while speed.acc >= 1.0 && steps < 12 {
        speed.acc -= 1.0;
        steps += 1;
        sim.0.step();
        let events = sim.0.drain_events();
        for ev in events {
            if let Some((text, col)) = triton::describe(&sim.0, &ev) {
                feed.push(text, col);
            }
        }
    }
    if steps >= 12 {
        speed.acc = 0.0;
    }
}

fn save_path() -> PathBuf {
    PathBuf::from("saves/quicksave.bin")
}

fn save_keys(
    keys: Res<ButtonInput<KeyCode>>,
    mut sim: ResMut<SimRes>,
    data: Res<DataRes>,
    mut feed: ResMut<Feed>,
) {
    if keys.just_pressed(KeyCode::F5) {
        let path = save_path();
        let _ = std::fs::create_dir_all("saves");
        match std::fs::write(&path, sim.0.save()) {
            Ok(()) => feed.push("Saved. Even gods like a checkpoint.", None),
            Err(e) => feed.push(format!("Could not save: {e}"), None),
        }
    }
    if keys.just_pressed(KeyCode::F9) {
        match std::fs::read(save_path()) {
            Ok(bytes) => match Sim::load(&bytes, data.0.clone()) {
                Ok(loaded) => {
                    sim.0 = loaded;
                    feed.push("Loaded. The sea remembers.", None);
                }
                Err(e) => feed.push(format!("Could not load: {e}"), None),
            },
            Err(_) => feed.push("No quicksave yet. Press F5 to save.", None),
        }
    }
}
