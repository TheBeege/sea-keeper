//! Owns the `Sim`, ticks it in real time, and turns its events into Triton's feed.

use crate::AppState;
use crate::settings::{Action, Controls, Settings};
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

/// What kind of event a log entry is about; sets its colour, icon and filter.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum LogKind {
    Life,
    Earth,
    Seasons,
    Olympus,
    Trouble,
    /// Saves, loads and other notes from Triton.
    Note,
}

/// Triton's log, newest last.
#[derive(Resource, Default)]
pub struct Feed {
    pub lines: Vec<FeedLine>,
    /// Counts every entry ever pushed, so the UI can tell which ones are new.
    pub pushed: u64,
}

#[derive(Clone, Debug)]
pub struct FeedLine {
    pub kind: LogKind,
    /// Short headline; empty for plain notes.
    pub title: String,
    pub text: String,
    /// Column to fly to from "Show me", if any.
    pub col: Option<usize>,
    /// Species the entry is about, if any.
    pub species: Option<usize>,
    /// Season and year it happened.
    pub when: Option<(sim::Season, u32)>,
    /// Also worth a toast at the top of the screen.
    pub toast: bool,
}

impl Feed {
    pub fn add(&mut self, line: FeedLine) {
        self.lines.push(line);
        self.pushed += 1;
        if self.lines.len() > 80 {
            self.lines.remove(0);
        }
    }

    /// A plain note from Triton.
    pub fn push(&mut self, text: impl Into<String>, col: Option<usize>) {
        self.add(FeedLine {
            kind: LogKind::Note,
            title: String::new(),
            text: text.into(),
            col,
            species: None,
            when: None,
            toast: false,
        });
    }

    /// A note that also shows as a toast (used for refused powers).
    pub fn warn(&mut self, title: impl Into<String>, text: impl Into<String>) {
        self.add(FeedLine {
            kind: LogKind::Trouble,
            title: title.into(),
            text: text.into(),
            col: None,
            species: None,
            when: None,
            toast: true,
        });
    }
}

/// Request to start a new game.
#[derive(Resource)]
pub struct NewGame(pub Option<Start>);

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

/// The asset root (the folder holding `data/` and `audio/`), as Bevy's asset path.
pub fn assets_root() -> String {
    let dir = assets_dir();
    let dir = std::fs::canonicalize(&dir).unwrap_or(dir);
    dir.to_string_lossy().into_owned()
}

/// The game data folder, `<assets>/data`.
pub fn data_dir() -> PathBuf {
    assets_dir().join("data")
}

/// Find the `assets` folder. In order: `POSEIDON_ASSETS_DIR`, then the places the installers
/// put it relative to the executable (next to it for the Windows MSI and the archives,
/// `../Resources/assets` inside the macOS app, `../share/poseidon/assets` for the Linux
/// packages), then the working directory and the source tree (for `cargo run`).
pub fn assets_dir() -> PathBuf {
    let mut candidates = Vec::new();
    if let Some(dir) = std::env::var_os("POSEIDON_ASSETS_DIR") {
        candidates.push(PathBuf::from(dir));
    }
    if let Ok(exe) = std::env::current_exe() {
        // Follow a symlink such as /usr/local/bin/poseidon to the real install.
        let exe = std::fs::canonicalize(&exe).unwrap_or(exe);
        if let Some(dir) = exe.parent() {
            candidates.push(dir.join("assets"));
            candidates.push(dir.join("../Resources/assets"));
            candidates.push(dir.join("../share/poseidon/assets"));
        }
    }
    candidates.push(PathBuf::from("assets"));
    candidates.push(PathBuf::from(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../assets"
    )));
    candidates
        .into_iter()
        .find(|p| p.join("data/species.mvp.ron").exists())
        .unwrap_or_else(|| PathBuf::from("assets"))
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
    feed.lines.clear();
    let loaded = match req.0 {
        Some(_) => None,
        None => std::fs::read(autosave_path())
            .ok()
            .and_then(|bytes| Sim::load(&bytes, data.0.clone()).ok()),
    };
    let sim = match (loaded, req.0) {
        (Some(sim), _) => {
            feed.push(crate::i18n::t("welcome-back"), None);
            sim
        }
        (None, start) => {
            let start = start.unwrap_or(Start::Vents);
            let seed = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_secs())
                .unwrap_or(1);
            feed.add(FeedLine {
                kind: LogKind::Note,
                title: crate::i18n::t("log-note"),
                text: triton::opening_line(start),
                col: None,
                species: None,
                when: None,
                toast: false,
            });
            Sim::new(data.0.clone(), seed, start)
        }
    };
    commands.insert_resource(SimRes(sim));
    commands.remove_resource::<NewGame>();
    next.set(AppState::Playing);
}

fn speed_keys(controls: Controls, mut speed: ResMut<Speed>) {
    if controls.just_pressed(Action::Pause) {
        speed.toggle_pause();
    }
    for (action, m) in [
        (Action::Speed1, 1.0),
        (Action::Speed3, 3.0),
        (Action::Speed10, 10.0),
        (Action::Speed30, 30.0),
    ] {
        if controls.just_pressed(action) {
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
    mut sfx: ResMut<crate::audio::SfxQueue>,
    settings: Res<Settings>,
) {
    // Powers apply on the click, even while paused, so always pass on what happened.
    drain(&mut sim, &mut feed, &mut sfx);
    if speed.multiplier <= 0.0 {
        return;
    }
    let ticks_per_second = 1.0 / sim.0.data.world.seconds_per_tick.max(0.01) as f32;
    speed.acc += time.delta_secs() * ticks_per_second * speed.multiplier;
    let mut steps = 0;
    while speed.acc >= 1.0 && steps < 12 {
        speed.acc -= 1.0;
        steps += 1;
        sim.0.step();
        if settings.autosave && sim.0.tick.is_multiple_of(sim.0.ticks_per_season()) {
            let _ = std::fs::create_dir_all(save_dir());
            let _ = std::fs::write(autosave_path(), sim.0.save());
        }
        drain(&mut sim, &mut feed, &mut sfx);
    }
    if steps >= 12 {
        speed.acc = 0.0;
    }
}

/// Pass the sim's new events to the log and the sound effects.
fn drain(sim: &mut SimRes, feed: &mut Feed, sfx: &mut crate::audio::SfxQueue) {
    for ev in sim.0.drain_events() {
        sfx.push_event(&ev);
        if let Some(line) = triton::describe(&sim.0, &ev) {
            feed.add(line);
        }
    }
}

/// Where saves go: `POSEIDON_SAVE_DIR` if set, else the user's data folder
/// (for example `~/.local/share/poseidon/saves`), else `saves/` in the working directory.
pub fn save_dir() -> PathBuf {
    if let Some(dir) = std::env::var_os("POSEIDON_SAVE_DIR") {
        return PathBuf::from(dir);
    }
    dirs::data_dir()
        .map(|d| d.join("poseidon").join("saves"))
        .unwrap_or_else(|| PathBuf::from("saves"))
}

fn save_path() -> PathBuf {
    save_dir().join("quicksave.bin")
}

/// Written at the start of every season; the menu's Continue button loads it.
pub fn autosave_path() -> PathBuf {
    save_dir().join("autosave.bin")
}

fn save_keys(
    controls: Controls,
    mut sim: ResMut<SimRes>,
    data: Res<DataRes>,
    mut feed: ResMut<Feed>,
) {
    if controls.just_pressed(Action::QuickSave) {
        let path = save_path();
        let _ = std::fs::create_dir_all(save_dir());
        match std::fs::write(&path, sim.0.save()) {
            Ok(()) => feed.push(crate::i18n::t("save-done"), None),
            Err(e) => feed.push(
                crate::i18n::tf("save-failed", &crate::targs! { "error" => e.to_string() }),
                None,
            ),
        }
    }
    if controls.just_pressed(Action::QuickLoad) {
        match std::fs::read(save_path()) {
            Ok(bytes) => match Sim::load(&bytes, data.0.clone()) {
                Ok(loaded) => {
                    sim.0 = loaded;
                    feed.push(crate::i18n::t("load-done"), None);
                }
                Err(e) => feed.push(
                    crate::i18n::tf("load-failed", &crate::targs! { "error" => e.to_string() }),
                    None,
                ),
            },
            Err(_) => feed.push(
                crate::i18n::tf(
                    "load-none",
                    &crate::targs! { "key" => controls.settings().bindings.label(Action::QuickSave) },
                ),
                None,
            ),
        }
    }
}
