//! Owns the `Sim`, ticks it in real time, and turns its events into Triton's feed.

use crate::AppState;
use crate::achievements::Achievements;
use crate::moments::{ActiveMoment, MomentSettings, Moments};
use crate::profile::{Celebration, Profile};
use crate::saves::{SaveKind, Store, WorldMeta};
use crate::settings::{Action, Controls, Settings};
use crate::triton;
use bevy::prelude::*;
use sim::{GameData, Sim, Start};
use std::path::PathBuf;

/// The running simulation.
#[derive(Resource)]
pub struct SimRes(pub Sim);

/// Runs the simulation on its own thread, so a slow tick on a big map never holds up a
/// frame. The worker owns the real `Sim`; after each batch of ticks it sends back a copy,
/// which becomes [`SimRes`]. Commands queued on `SimRes` travel to the worker with the next
/// batch. Anything that replaces `SimRes` wholesale (new game, load) must call
/// [`SimWorker::reset`] so the worker picks up the new state.
#[derive(Resource)]
pub struct SimWorker {
    jobs: std::sync::mpsc::Sender<Job>,
    done: std::sync::Mutex<std::sync::mpsc::Receiver<Done>>,
    busy: bool,
    needs_reset: bool,
    epoch: u64,
}

struct Job {
    epoch: u64,
    reset: Option<Box<Sim>>,
    commands: Vec<sim::Command>,
    ticks: u32,
    /// Write an autosave into this world after the batch.
    autosave: Option<(Store, String)>,
    /// Stop the batch on a tick with a key moment, so the game pauses right on it.
    moments: Option<(Moments, MomentSettings)>,
}

struct Done {
    epoch: u64,
    sim: Box<Sim>,
    events: Vec<sim::SimEvent>,
    /// The autosave's result, if one was asked for.
    saved: Option<Result<(), String>>,
}

impl SimWorker {
    fn spawn() -> SimWorker {
        let (jobs, job_rx) = std::sync::mpsc::channel::<Job>();
        let (done_tx, done) = std::sync::mpsc::channel::<Done>();
        std::thread::Builder::new()
            .name("sim".into())
            .spawn(move || {
                let mut current: Option<Sim> = None;
                while let Ok(job) = job_rx.recv() {
                    if let Some(s) = job.reset {
                        current = Some(*s);
                    }
                    let Some(sim) = current.as_mut() else {
                        continue;
                    };
                    sim.pending.extend(job.commands);
                    let mut events = Vec::new();
                    let mut moments = job.moments;
                    for _ in 0..job.ticks {
                        sim.step();
                        let fresh = sim.drain_events();
                        // Check every event, so later ones are noted as seen too.
                        let mut stop = false;
                        if let Some((m, prefs)) = moments.as_mut() {
                            for ev in &fresh {
                                stop |= m.check(sim, ev, prefs).is_some();
                            }
                        }
                        events.extend(fresh);
                        if stop {
                            break;
                        }
                    }
                    // Saving here keeps the frame smooth on big maps.
                    let saved = job.autosave.map(|(store, world)| {
                        store
                            .write_save(&world, SaveKind::Auto, sim)
                            .map(|_| ())
                            .map_err(|e| e.to_string())
                    });
                    let out = Done {
                        epoch: job.epoch,
                        sim: Box::new(sim.snapshot()),
                        events,
                        saved,
                    };
                    if done_tx.send(out).is_err() {
                        break;
                    }
                }
            })
            .expect("can start the simulation thread");
        SimWorker {
            jobs,
            done: std::sync::Mutex::new(done),
            busy: false,
            needs_reset: true,
            epoch: 0,
        }
    }

    /// `SimRes` was replaced: send it to the worker with the next batch, and drop any batch
    /// still running on the old state.
    pub fn reset(&mut self) {
        self.needs_reset = true;
        self.busy = false;
        self.epoch += 1;
    }
}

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

/// Map size (zones per side) for the next new game. Starts at the data's size (96), or
/// `SEA_KEEPER_MAP_SIZE` if set.
#[derive(Resource, Clone, Copy, PartialEq, Eq)]
pub struct MapSize(pub usize);

/// The sizes offered in the menu, with rough recommended specs:
/// (zones per side, name key, CPU cores, GB of memory, needs a dedicated GPU).
///
/// From benchmarks on a 4-core 2.1 GHz server CPU: a simulation step takes about 2 ms at
/// 24x24, 10 ms at 48x48, 43 ms at 96x96 and 90 ms at 128x128, against a budget of about
/// 130 ms at top speed. Creatures are only modeled near the camera, so graphics load is
/// about the same at every size.
pub const MAP_SIZES: [(usize, &str, u32, u32, bool); 4] = [
    (24, "map-size-classic", 2, 4, false),
    (48, "map-size-medium", 4, 8, false),
    (96, "map-size-large", 4, 8, true),
    (128, "map-size-huge", 6, 16, true),
];

/// Request to start a game: a new world, or a save from an existing one.
#[derive(Resource, Clone, Debug)]
pub enum NewGame {
    /// A new sea. With a name it becomes a world on disk with saves; without one (screenshot
    /// and benchmark runs) it is never saved.
    Fresh {
        start: Start,
        name: Option<String>,
        /// A shared sea to start (its seed and map size); a new sea of the chosen map size
        /// if `None`.
        code: Option<sim::challenge::SeaCode>,
        /// Make it a challenge world: no laurels, and a score (see [`crate::challenge`]).
        challenge: Option<crate::saves::ChallengeMeta>,
    },
    Load {
        world: String,
        save: String,
    },
    /// Triton's lesson: a small practice sea with a quick food chain, never saved.
    Tutorial,
}

/// The practice sea of Triton's lesson: open water on the classic small map, with a fixed seed
/// so every player gets the same first newcomers.
pub const TUTORIAL_START: Start = Start::OpenOcean;
pub const TUTORIAL_SIZE: usize = 24;
pub const TUTORIAL_SEED: u64 = 7;

/// Make the game data quicker for the lesson: more Glory to try powers with, and grazers and
/// small fish that answer a food surplus in a season or two instead of three to six. Other
/// producers keep their usual pace, so the first newcomers aren't lost in a crowd of algae.
pub fn tutorial_data(data: &mut GameData) {
    data.world.width = TUTORIAL_SIZE;
    data.world.height = TUTORIAL_SIZE;
    data.world.starting_glory = data.world.starting_glory.max(150.0);
    let seasons = &mut data.world.tier_attraction_seasons;
    seasons[2] = 1;
    seasons[3] = seasons[3].min(4);
}

/// Is the game running Triton's lesson (the practice sea)?
#[derive(Resource, Default, Clone, Copy, PartialEq, Eq)]
pub struct TutorialSea(pub bool);

/// The world being played, if it is kept on disk.
#[derive(Resource, Clone, Debug, Default)]
pub struct ActiveWorld(pub Option<(String, WorldMeta)>);

/// Seconds of unpaused play since the last autosave.
#[derive(Resource, Default)]
pub struct AutosaveClock(pub f32);

/// A problem to show on the title screen (such as a save that would not load).
#[derive(Resource, Default)]
pub struct MenuNotice(pub Option<String>);

pub struct SimPlugin;

impl Plugin for SimPlugin {
    fn build(&self, app: &mut App) {
        let data = load_data();
        // Before the menu first looks for worlds.
        migrate_old_saves(&data);
        let size = crate::appenv::var("MAP_SIZE")
            .ok()
            .and_then(|v| v.parse().ok())
            // Phones start on the Medium map: the bigger ones need a desktop processor.
            .unwrap_or(if cfg!(any(target_os = "android", target_os = "ios")) {
                data.world.width.min(48)
            } else {
                data.world.width
            })
            .clamp(8, 256);
        app.insert_resource(MapSize(size))
            .insert_resource(DataRes(data))
            .init_resource::<Speed>()
            .init_resource::<Feed>()
            .insert_resource(SimWorker::spawn())
            .init_resource::<ActiveWorld>()
            .init_resource::<AutosaveClock>()
            .init_resource::<MenuNotice>()
            .init_resource::<TutorialSea>()
            .add_systems(OnExit(AppState::Playing), leave_game)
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

/// Find the `assets` folder. In order: `SEA_KEEPER_ASSETS_DIR`, then the places the installers
/// put it relative to the executable (next to it for the Windows MSI and the archives,
/// `../Resources/assets` inside the macOS app, `../share/sea-keeper/assets` for the Linux
/// packages), then the working directory and the source tree (for `cargo run`).
pub fn assets_dir() -> PathBuf {
    let mut candidates = Vec::new();
    if let Some(dir) = crate::appenv::var_os("ASSETS_DIR") {
        candidates.push(PathBuf::from(dir));
    }
    if let Ok(exe) = std::env::current_exe() {
        // Follow a symlink such as /usr/local/bin/sea-keeper to the real install.
        let exe = std::fs::canonicalize(&exe).unwrap_or(exe);
        if let Some(dir) = exe.parent() {
            candidates.push(dir.join("assets"));
            candidates.push(dir.join("../Resources/assets"));
            candidates.push(dir.join("../share/sea-keeper/assets"));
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

/// The game's data with this run's mods applied (see `crate::mods`).
fn load_data() -> GameData {
    crate::mods::get().data.clone()
}

/// Move the old single autosave and quicksave into worlds, once.
fn migrate_old_saves(data: &GameData) {
    let moved = Store::open().migrate_legacy(&save_dir(), data, |start| {
        crate::i18n::tf(
            "world-name-default",
            &crate::targs! { "start" => crate::i18n::start_label(start), "n" => 1 },
        )
    });
    if moved > 0 {
        info!("moved {moved} old save(s) into worlds");
    }
}

#[allow(clippy::too_many_arguments)]
fn start_new_game(
    mut commands: Commands,
    req: Res<NewGame>,
    data: Res<DataRes>,
    mut feed: ResMut<Feed>,
    mut next: ResMut<NextState<AppState>>,
    mut worker: ResMut<SimWorker>,
    size: Res<MapSize>,
    profile: Res<Profile>,
    mut party: ResMut<Celebration>,
    mut active: ResMut<ActiveWorld>,
    mut clock: ResMut<AutosaveClock>,
    mut notice: ResMut<MenuNotice>,
    mut ach: ResMut<Achievements>,
    mut tutorial: ResMut<TutorialSea>,
) {
    commands.remove_resource::<NewGame>();
    let store = Store::open();
    tutorial.0 = matches!(*req, NewGame::Tutorial);
    let sim = match req.clone() {
        NewGame::Load { world, save } => {
            let Some(entry) = store.world(&world) else {
                notice.0 = Some(crate::i18n::t("worlds-missing"));
                return;
            };
            match store.load(&world, &save, data.0.clone()) {
                Ok(sim) => {
                    feed.lines.clear();
                    feed.push(crate::i18n::t("welcome-back"), None);
                    active.0 = Some((world, entry.meta));
                    sim
                }
                Err(e) => {
                    let loaded = crate::mods::get().active_ids();
                    notice.0 = Some(if entry.meta.mods != loaded {
                        // Most likely why: the world was made with other mods.
                        let none = || crate::i18n::t("mods-list-none");
                        let list = |ids: &[String]| {
                            if ids.is_empty() {
                                none()
                            } else {
                                ids.join(", ")
                            }
                        };
                        crate::i18n::tf(
                            "load-failed-mods",
                            &crate::targs! {
                                "error" => e,
                                "wanted" => list(&entry.meta.mods),
                                "loaded" => list(&loaded),
                            },
                        )
                    } else {
                        crate::i18n::tf("load-failed", &crate::targs! { "error" => e })
                    });
                    return;
                }
            }
        }
        NewGame::Fresh {
            start,
            name,
            code,
            challenge,
        } => {
            feed.lines.clear();
            let (seed, map) = match code {
                Some(c) => (c.seed, c.size),
                None => (crate::challenge::fresh_seed(), size.0),
            };
            feed.add(FeedLine {
                kind: LogKind::Note,
                title: crate::i18n::t("log-note"),
                text: triton::opening_line(start),
                col: None,
                species: None,
                when: None,
                toast: false,
            });
            let mut data = data.0.clone();
            data.world.width = map;
            data.world.height = map;
            let mut sim = Sim::new(data, seed, start);
            // Challenges are played on the same terms by everyone: no laurels.
            let laurels = if challenge.is_some() {
                0
            } else {
                profile.laurels.len()
            };
            if let Some(ch) = &challenge {
                feed.push(
                    crate::i18n::tf(
                        if ch.daily.is_some() {
                            "log-challenge-daily"
                        } else {
                            "log-challenge-code"
                        },
                        &crate::targs! {
                            "years" => crate::challenge::CHALLENGE_YEARS as i64,
                            "code" => crate::challenge::code_of(&sim).unwrap_or_default(),
                        },
                    ),
                    None,
                );
            }
            if laurels > 0 {
                sim.grant_laurels(laurels);
                let glory = laurels as f64 * sim.data.endgames.laurel_glory;
                feed.push(
                    crate::i18n::tf(
                        "log-laurels",
                        &crate::targs! { "count" => laurels as i64, "glory" => glory.round() as i64 },
                    ),
                    None,
                );
            }
            active.0 = None;
            if let Some(name) = name {
                let now = crate::saves::now_ms();
                let meta = WorldMeta {
                    name,
                    start,
                    map_size: map,
                    seed,
                    created: now,
                    last_played: now,
                    challenge,
                    mods: crate::mods::get().active_ids(),
                    mods_print: crate::mods::get().fingerprint,
                };
                // Write a first save so the world shows in the list (and Continue works)
                // even before the first autosave.
                match store.create_world(meta.clone()) {
                    Ok(w) => {
                        let _ = store.write_save(&w.id, SaveKind::Auto, &sim);
                        active.0 = Some((w.id, meta));
                    }
                    Err(e) => feed.push(
                        crate::i18n::tf("save-failed", &crate::targs! { "error" => e.to_string() }),
                        None,
                    ),
                }
            }
            sim
        }
        NewGame::Tutorial => {
            feed.lines.clear();
            feed.add(FeedLine {
                kind: LogKind::Note,
                title: crate::i18n::t("log-note"),
                text: crate::i18n::t("lesson-opening"),
                col: None,
                species: None,
                when: None,
                toast: false,
            });
            let mut data = data.0.clone();
            tutorial_data(&mut data);
            active.0 = None;
            Sim::new(data, TUTORIAL_SEED, TUTORIAL_START)
        }
    };
    worker.reset();
    party.0 = None;
    clock.0 = 0.0;
    notice.0 = None;
    // A save from before achievements existed may already have earned some.
    for i in ach.observe(&sim, None) {
        feed.add(achievement_line(&ach, i));
    }
    commands.insert_resource(SimRes(sim));
    next.set(AppState::Playing);
}

/// Leaving a game for the title: drop any batch still running on it.
fn leave_game(mut worker: ResMut<SimWorker>, mut speed: ResMut<Speed>) {
    worker.reset();
    *speed = Speed::default();
}

/// Save the running game into the active world now. Returns the problem, if any.
pub fn save_now(active: &ActiveWorld, kind: SaveKind, sim: &Sim) -> Result<(), String> {
    let Some((world, _)) = &active.0 else {
        return Err(crate::i18n::t("save-no-world"));
    };
    Store::open()
        .write_save(world, kind, sim)
        .map(|_| ())
        .map_err(|e| e.to_string())
}

fn speed_keys(controls: Controls, mut speed: ResMut<Speed>) {
    if controls.just_pressed(Action::Pause) {
        speed.toggle_pause();
    }
    if controls.just_pressed(Action::CycleSpeed) {
        // 1x -> 3x -> 10x -> 30x -> 1x; from pause, resume at 1x.
        let next = match speed.multiplier {
            m if m <= 0.0 => 1.0,
            m if m < 3.0 => 3.0,
            m if m < 10.0 => 10.0,
            m if m < 30.0 => 30.0,
            _ => 1.0,
        };
        speed.set(next);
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
    /// How far the clock is toward the next tick, 0 to just under 1. With ticks several
    /// seconds long, timers on screen add this so they run down smoothly between ticks.
    pub fn tick_fraction(&self) -> f32 {
        self.acc.clamp(0.0, 0.999)
    }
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

#[allow(clippy::too_many_arguments)]
fn run_ticks(
    time: Res<Time>,
    mut speed: ResMut<Speed>,
    mut sim: ResMut<SimRes>,
    mut worker: ResMut<SimWorker>,
    mut feed: ResMut<Feed>,
    mut sfx: ResMut<crate::audio::SfxQueue>,
    settings: Res<Settings>,
    mut profile: ResMut<Profile>,
    mut party: ResMut<Celebration>,
    world: Res<ActiveWorld>,
    mut clock: ResMut<AutosaveClock>,
    mut ach: ResMut<Achievements>,
    mut moments: ResMut<Moments>,
    mut active: ResMut<ActiveMoment>,
    mut cam: ResMut<crate::camera::OrbitCam>,
) {
    let was_active = active.0.is_some();
    let prefs = &settings.moments;
    let mut on_event = |sim: &SimRes, ev: &sim::SimEvent, feed: &mut Feed| {
        let moment = moments.check(&sim.0, ev, prefs);
        handle_event(
            sim,
            ev,
            moment,
            feed,
            &mut sfx,
            &mut profile,
            &mut party,
            &mut ach,
            &mut active,
        );
    };
    // Collect a finished batch first, even while paused.
    if worker.busy {
        let got = worker.done.get_mut().ok().and_then(|rx| rx.try_recv().ok());
        if let Some(done) = got {
            worker.busy = false;
            if done.epoch == worker.epoch {
                // Commands queued while the batch ran go with the next one.
                let pending = std::mem::take(&mut sim.0.pending);
                sim.0 = *done.sim;
                sim.0.pending = pending;
                for ev in done.events {
                    on_event(&sim, &ev, &mut feed);
                }
            }
            if let Some(Err(e)) = done.saved {
                feed.warn(
                    crate::i18n::t("autosave-failed-title"),
                    crate::i18n::tf("save-failed", &crate::targs! { "error" => e }),
                );
            }
        }
    }
    // Powers apply on the click, even while paused: pass on what they did.
    for ev in sim.0.drain_events() {
        on_event(&sim, &ev, &mut feed);
    }
    // A key moment: stop right there and look.
    if !was_active && let Some((m, _)) = active.0 {
        speed.multiplier = 0.0;
        speed.acc = 0.0;
        if prefs.zoom {
            crate::moments::frame(&mut cam, &sim, &m);
        }
        return;
    }
    if speed.multiplier <= 0.0 {
        return;
    }
    clock.0 += time.delta_secs();
    let ticks_per_second = 1.0 / sim.0.data.world.seconds_per_tick.max(0.01) as f32;
    speed.acc += time.delta_secs() * ticks_per_second * speed.multiplier;
    if worker.busy || speed.acc < 1.0 {
        // If the sim can't keep up, don't let a backlog build.
        speed.acc = speed.acc.min(12.0);
        return;
    }
    let ticks = (speed.acc.floor() as u32).min(12);
    speed.acc -= ticks as f32;
    if ticks >= 12 {
        speed.acc = 0.0;
    }
    let reset = std::mem::take(&mut worker.needs_reset).then(|| Box::new(sim.0.snapshot()));
    let interval = settings.autosave_minutes as f32 * 60.0;
    let autosave = match &world.0 {
        Some((world, _)) if interval > 0.0 && clock.0 >= interval => {
            clock.0 = 0.0;
            Some((Store::open(), world.clone()))
        }
        _ => None,
    };
    if reset.is_some() {
        moments.sync(&sim.0);
    }
    let job = Job {
        epoch: worker.epoch,
        reset,
        commands: std::mem::take(&mut sim.0.pending),
        ticks,
        autosave,
        moments: prefs.enabled.then(|| (moments.clone(), prefs.clone())),
    };
    if worker.jobs.send(job).is_ok() {
        worker.busy = true;
    }
}

/// Pass one of the sim's events to the log, the sound effects and the profile. A key moment
/// (the first one in a batch) goes on the moment card instead of a toast.
#[allow(clippy::too_many_arguments)]
fn handle_event(
    sim: &SimRes,
    ev: &sim::SimEvent,
    moment: Option<crate::moments::Moment>,
    feed: &mut Feed,
    sfx: &mut crate::audio::SfxQueue,
    profile: &mut Profile,
    party: &mut Celebration,
    ach: &mut Achievements,
    active: &mut ActiveMoment,
) {
    sfx.push_event(ev);
    for i in ach.observe(&sim.0, Some(ev)) {
        feed.add(achievement_line(ach, i));
        sfx.push(crate::audio::Sfx::Goal);
    }
    if let Some(mut line) = triton::describe(&sim.0, ev) {
        if let Some(m) = moment
            && active.0.is_none()
        {
            line.toast = false;
            active.0 = Some((m, line.clone()));
        }
        feed.add(line);
    }
    if profile.note(&sim.0, ev) {
        profile.save();
        if matches!(ev, sim::SimEvent::Established { .. }) {
            feed.add(FeedLine {
                kind: LogKind::Olympus,
                title: crate::i18n::t("log-whalefall-unlocked"),
                text: crate::i18n::t("feed-whalefall-unlocked"),
                col: None,
                species: None,
                when: None,
                toast: true,
            });
        }
    }
    if let sim::SimEvent::EndgameWon { endgame } = ev {
        party.0 = Some(*endgame);
    }
}

/// The log entry (and toast) for an achievement just earned.
fn achievement_line(ach: &Achievements, i: usize) -> FeedLine {
    let def = &ach.defs[i];
    FeedLine {
        kind: LogKind::Olympus,
        title: crate::i18n::t("ach-unlocked"),
        text: format!(
            "{}: {}",
            crate::i18n::achievement_title(def),
            crate::i18n::achievement_text(def)
        ),
        col: None,
        species: None,
        when: None,
        toast: true,
    }
}

/// Where saves go: `SEA_KEEPER_SAVE_DIR` if set, else the user's data folder
/// (for example `~/.local/share/sea-keeper/saves`), else `saves/` in the working directory.
pub fn save_dir() -> PathBuf {
    if let Some(dir) = crate::appenv::var_os("SAVE_DIR") {
        return PathBuf::from(dir);
    }
    dirs::data_dir()
        .map(|d| crate::appenv::app_dir(&d).join("saves"))
        .unwrap_or_else(|| PathBuf::from("saves"))
}

/// F5 writes the world's quicksave; F9 loads it.
fn save_keys(
    controls: Controls,
    mut sim: ResMut<SimRes>,
    data: Res<DataRes>,
    mut feed: ResMut<Feed>,
    mut worker: ResMut<SimWorker>,
    active: Res<ActiveWorld>,
) {
    if controls.just_pressed(Action::QuickSave) {
        match save_now(&active, SaveKind::Quick, &sim.0) {
            Ok(()) => feed.push(crate::i18n::t("save-done"), None),
            Err(e) => feed.push(
                crate::i18n::tf("save-failed", &crate::targs! { "error" => e }),
                None,
            ),
        }
    }
    if controls.just_pressed(Action::QuickLoad) {
        let Some((world, _)) = &active.0 else {
            feed.push(crate::i18n::t("save-no-world"), None);
            return;
        };
        let store = Store::open();
        let has_quick = store
            .world(world)
            .is_some_and(|w| w.saves.iter().any(|s| s.meta.kind == SaveKind::Quick));
        if !has_quick {
            feed.push(
                crate::i18n::tf(
                    "load-none",
                    &crate::targs! { "key" => controls.settings().bindings.label(Action::QuickSave) },
                ),
                None,
            );
            return;
        }
        match store.load(world, "quick", data.0.clone()) {
            Ok(loaded) => {
                sim.0 = loaded;
                worker.reset();
                feed.push(crate::i18n::t("load-done"), None);
            }
            Err(e) => feed.push(
                crate::i18n::tf("load-failed", &crate::targs! { "error" => e }),
                None,
            ),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sim::SpeciesState;

    fn tutorial_sim() -> Sim {
        let mut data = sim::data::load_dir(data_dir()).expect("game data");
        tutorial_data(&mut data);
        Sim::new(data, TUTORIAL_SEED, TUTORIAL_START)
    }

    /// Seasons until a species not there at the start is trying to settle, and until one has.
    fn newcomer_seasons(sim: &mut Sim) -> (Option<u64>, Option<u64>) {
        let base: Vec<SpeciesState> = sim.rules.iter().map(|r| r.state).collect();
        let tps = sim.ticks_per_season();
        let (mut arrived, mut settled) = (None, None);
        for season in 1..=30u64 {
            sim.run(tps);
            for (r, b) in sim.rules.iter().zip(&base) {
                let new = *b != SpeciesState::Established;
                if !new {
                    continue;
                }
                if arrived.is_none() && matches!(r.state, SpeciesState::Establishing { .. }) {
                    arrived = Some(season);
                }
                if r.state == SpeciesState::Established {
                    arrived.get_or_insert(season);
                    settled.get_or_insert(season);
                }
            }
            if settled.is_some() {
                break;
            }
        }
        (arrived, settled)
    }

    /// The lesson's "wait for newcomers" and "help them settle" steps must not drag: a player
    /// who only does the lesson's one Seed near the algae sees grazers arrive and settle
    /// within a few minutes at 3x.
    #[test]
    fn tutorial_newcomers_come_quickly() {
        let mut sim = tutorial_sim();
        let home = sim.home_col();
        sim.apply_now(sim::Command {
            power: sim::Power::SeedWaters,
            col: home,
        })
        .expect("the lesson's seed");
        let (arrived, settled) = newcomer_seasons(&mut sim);
        let present: Vec<&str> = sim
            .rules
            .iter()
            .zip(&sim.data.species)
            .filter(|(r, _)| r.state != SpeciesState::Locked && r.state != SpeciesState::Eligible)
            .map(|(_, d)| d.id.as_str())
            .collect();
        eprintln!(
            "tutorial: arrived after {arrived:?} seasons, settled after {settled:?}: {present:?}"
        );
        assert!(arrived.is_some_and(|s| s <= 4), "arrived {arrived:?}");
        assert!(settled.is_some_and(|s| s <= 10), "settled {settled:?}");
    }
}
