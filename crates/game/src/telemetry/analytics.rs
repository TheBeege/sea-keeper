//! Anonymous play statistics, for players who opted in.
//!
//! The questions these answer are balance questions: which starts players pick, how long
//! each tier takes to arrive, which powers get used, and where games are left. So the events
//! are few and coarse:
//!
//! | event              | when                                   |
//! |--------------------|----------------------------------------|
//! | `app_started`      | once per launch                        |
//! | `game_started`     | a new or loaded game begins            |
//! | `tier_reached`     | the first species of a higher tier settles |
//! | `power_unlocked`   | a power becomes available              |
//! | `power_first_used` | a power is used for the first time in a game |
//! | `goal_completed`   | one of Olympus's challenges is done    |
//! | `endgame_won`      | an endgame is won                      |
//! | `progress`         | every 5 minutes of unpaused play       |
//! | `game_left`        | back to the title, or the game closed  |
//!
//! Every event carries the game's version, the operating system, the language and a random
//! id made for this install (kept in `analytics-id.txt`; Settings can make a new one). No
//! names, world names, paths, hardware ids or IP addresses are put in by the game.
//!
//! Events are batched and sent from a background thread. Nothing is kept on disk: if a send
//! fails, that batch is dropped.

use super::{app_version, iso_time, now_secs, os_name, random_hex};
use crate::AppState;
use crate::settings::Settings;
use crate::sim_plugin::{SimRes, Speed};
use bevy::prelude::*;
use serde_json::{Map, Value, json};
use sim::{Power, Sim, SpeciesState};
use std::sync::mpsc;
use std::time::Duration;

/// Real seconds of unpaused play between `progress` events.
const PROGRESS_EVERY: f32 = 300.0;
/// Send when this many events are waiting...
const BATCH: usize = 25;
/// ...or this many seconds after the oldest one.
const FLUSH_EVERY: f32 = 60.0;

/// Where statistics go.
#[derive(Clone, Debug, PartialEq)]
pub enum Sink {
    /// PostHog's capture API. Project keys start `phc_`.
    PostHog { host: String, key: String },
    /// Aptabase. App keys look like `A-EU-1234567890` (EU, US, or SH for self-hosted).
    Aptabase { host: String, key: String },
}

impl Sink {
    /// Work out the service from the key. `host` overrides the default (needed for a
    /// self-hosted Aptabase, or PostHog's US cloud).
    pub fn from_key(key: &str, host: Option<&str>) -> Option<Sink> {
        let host = host.map(|h| h.trim_end_matches('/').to_string());
        if key.starts_with("phc_") {
            return Some(Sink::PostHog {
                host: host.unwrap_or_else(|| "https://eu.i.posthog.com".into()),
                key: key.into(),
            });
        }
        let region = key.strip_prefix("A-")?.split('-').next()?;
        let host = match (region, host) {
            (_, Some(h)) => h,
            ("EU", None) => "https://eu.aptabase.com".into(),
            ("US", None) => "https://us.aptabase.com".into(),
            _ => return None,
        };
        Some(Sink::Aptabase {
            host,
            key: key.into(),
        })
    }

    /// The request body for a batch.
    fn body(&self, batch: &Batch) -> (String, Value) {
        match self {
            Sink::PostHog { host, key } => {
                let events: Vec<Value> = batch
                    .events
                    .iter()
                    .map(|e| {
                        let mut props = batch.common.clone();
                        props.extend(e.props.clone());
                        props.insert("$session_id".into(), json!(batch.session));
                        // Anonymous events: no person profile, no GeoIP lookup.
                        props.insert("$process_person_profile".into(), json!(false));
                        props.insert("$geoip_disable".into(), json!(true));
                        props.insert("$ip".into(), Value::Null);
                        json!({
                            "event": e.name,
                            "distinct_id": batch.install,
                            "timestamp": iso_time(e.time),
                            "properties": props,
                        })
                    })
                    .collect();
                (
                    format!("{host}/batch/"),
                    json!({ "api_key": key, "historical_migration": false, "batch": events }),
                )
            }
            Sink::Aptabase { host, .. } => {
                let events: Vec<Value> = batch
                    .events
                    .iter()
                    .map(|e| {
                        // Aptabase takes flat string and number values only.
                        let props: Map<String, Value> = e
                            .props
                            .iter()
                            .map(|(k, v)| {
                                let v = match v {
                                    Value::Bool(b) => json!(if *b { "yes" } else { "no" }),
                                    Value::Null => json!(""),
                                    other => other.clone(),
                                };
                                (k.clone(), v)
                            })
                            .collect();
                        json!({
                            "timestamp": iso_time(e.time),
                            "sessionId": batch.session,
                            "eventName": e.name,
                            "systemProps": {
                                "isDebug": cfg!(debug_assertions),
                                "locale": batch.common.get("language").cloned().unwrap_or_default(),
                                "osName": os_name(),
                                "osVersion": "",
                                "appVersion": app_version(),
                                "sdkVersion": format!("sea-keeper@{}", app_version()),
                            },
                            "props": props,
                        })
                    })
                    .collect();
                (format!("{host}/api/v0/events"), Value::Array(events))
            }
        }
    }

    fn post(&self, batch: &Batch, timeout: Duration) -> Result<(), String> {
        let (url, body) = self.body(batch);
        let mut req = super::agent(timeout)
            .post(&url)
            .header("Content-Type", "application/json");
        if let Sink::Aptabase { key, .. } = self {
            req = req.header("App-Key", key);
        }
        req.send(body.to_string().as_bytes())
            .map(|_| ())
            .map_err(|e| e.to_string())
    }
}

#[derive(Clone, Debug)]
pub struct Ev {
    pub name: &'static str,
    pub time: u64,
    pub props: Map<String, Value>,
}

/// Events ready to go, with what they all share.
#[derive(Clone, Debug)]
struct Batch {
    install: String,
    session: String,
    common: Map<String, Value>,
    events: Vec<Ev>,
}

/// The statistics queue. `track` does nothing unless the player opted in and the build has a
/// service.
#[derive(Resource)]
pub struct Analytics {
    sink: Option<Sink>,
    enabled: bool,
    session: String,
    install: Option<String>,
    queue: Vec<Ev>,
    since_flush: f32,
    tx: Option<mpsc::Sender<Batch>>,
}

impl Analytics {
    fn new(sink: Option<Sink>, enabled: bool) -> Analytics {
        Analytics {
            sink,
            enabled,
            session: random_hex(16),
            install: None,
            queue: Vec::new(),
            since_flush: 0.0,
            tx: None,
        }
    }

    pub fn active(&self) -> bool {
        self.enabled && self.sink.is_some()
    }

    pub fn track(&mut self, name: &'static str, props: Map<String, Value>) {
        if !self.active() {
            return;
        }
        self.queue.push(Ev {
            name,
            time: now_secs(),
            props,
        });
    }

    fn batch(&mut self) -> Option<Batch> {
        if self.queue.is_empty() || !self.active() {
            return None;
        }
        let install = self.install.get_or_insert_with(install_id).clone();
        let mut common = Map::new();
        common.insert("app_version".into(), json!(app_version()));
        common.insert("os".into(), json!(os_name()));
        common.insert("arch".into(), json!(std::env::consts::ARCH));
        common.insert("language".into(), json!(crate::i18n::current().code()));
        common.insert(
            "build".into(),
            json!(if cfg!(debug_assertions) {
                "debug"
            } else {
                "release"
            }),
        );
        Some(Batch {
            install,
            session: self.session.clone(),
            common,
            events: std::mem::take(&mut self.queue),
        })
    }

    /// Hand waiting events to the sender thread.
    fn flush(&mut self) {
        self.since_flush = 0.0;
        let Some(batch) = self.batch() else {
            return;
        };
        let Some(sink) = self.sink.clone() else {
            return;
        };
        let tx = self.tx.get_or_insert_with(|| {
            let (tx, rx) = mpsc::channel::<Batch>();
            let _ = std::thread::Builder::new()
                .name("analytics".into())
                .spawn(move || {
                    while let Ok(batch) = rx.recv() {
                        if let Err(e) = sink.post(&batch, Duration::from_secs(10)) {
                            debug!("analytics batch dropped: {e}");
                        }
                    }
                });
            tx
        });
        let _ = tx.send(batch);
    }

    /// The game is closing: send what's left now, briefly.
    fn flush_blocking(&mut self) {
        if let (Some(batch), Some(sink)) = (self.batch(), self.sink.clone()) {
            let _ = sink.post(&batch, Duration::from_secs(2));
        }
    }

    /// Make a new install id (Settings > Privacy).
    pub fn reset_id(&mut self) {
        let path = id_path();
        let _ = std::fs::remove_file(&path);
        self.install = None;
        self.session = random_hex(16);
    }
}

fn id_path() -> std::path::PathBuf {
    crate::settings::settings_path().with_file_name("analytics-id.txt")
}

/// The random id for this install, made the first time statistics are sent.
fn install_id() -> String {
    let path = id_path();
    if let Ok(s) = std::fs::read_to_string(&path) {
        let s = s.trim();
        if s.len() == 32 && s.chars().all(|c| c.is_ascii_hexdigit()) {
            return s.to_string();
        }
    }
    let id = random_hex(16);
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let _ = std::fs::write(&path, &id);
    id
}

/// What the current game has already reported, to send only what changed.
#[derive(Resource, Default)]
pub struct GameTrack {
    /// Unpaused real seconds in this game since it was started or loaded.
    play_secs: f32,
    next_progress: f32,
    max_tier: u8,
    powers_used: Vec<bool>,
    unlocked: Vec<bool>,
    goals_done: Vec<bool>,
    endgames_won: Vec<bool>,
    playing: bool,
}

impl GameTrack {
    fn baseline(sim: &Sim) -> GameTrack {
        GameTrack {
            play_secs: 0.0,
            next_progress: PROGRESS_EVERY,
            max_tier: max_tier(sim),
            powers_used: sim.powers_used.clone(),
            unlocked: sim.unlocked.clone(),
            goals_done: sim.goals_done.clone(),
            endgames_won: sim.endgames_won.clone(),
            playing: true,
        }
    }
}

/// The highest tier with a settled species.
pub fn max_tier(sim: &Sim) -> u8 {
    sim.rules
        .iter()
        .zip(&sim.data.species)
        .filter(|(r, _)| r.state == SpeciesState::Established)
        .map(|(_, d)| d.tier)
        .max()
        .unwrap_or(0)
}

pub fn power_id(p: Power) -> String {
    let s = format!("{p:?}");
    // EarthShake -> earth_shake
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if c.is_uppercase() && i > 0 {
            out.push('_');
        }
        out.push(c.to_ascii_lowercase());
    }
    out
}

/// Where a game stands: shared by `progress`, `game_left` and the milestones.
fn standing(sim: &Sim, track: &GameTrack) -> Map<String, Value> {
    let mut m = Map::new();
    m.insert("start".into(), json!(format!("{:?}", sim.start)));
    m.insert("map_size".into(), json!(sim.world.width));
    m.insert("tick".into(), json!(sim.tick));
    m.insert("year".into(), json!(sim.year()));
    // Game time at 1x speed, so pacing compares across players who use fast-forward.
    let game_minutes = sim.tick as f64 * sim.data.world.seconds_per_tick / 60.0;
    m.insert(
        "game_minutes".into(),
        json!((game_minutes * 10.0).round() / 10.0),
    );
    m.insert(
        "play_minutes".into(),
        json!((track.play_secs as f64 / 6.0).round() / 10.0),
    );
    m
}

fn progress_props(sim: &Sim, track: &GameTrack, speed: f32) -> Map<String, Value> {
    let mut m = standing(sim, track);
    m.insert("max_tier".into(), json!(max_tier(sim)));
    m.insert("settled".into(), json!(sim.established_count()));
    m.insert("glory".into(), json!(sim.glory.round() as i64));
    m.insert(
        "goals_done".into(),
        json!(sim.goals_done.iter().filter(|d| **d).count()),
    );
    m.insert(
        "endgames_won".into(),
        json!(sim.endgames_won.iter().filter(|d| **d).count()),
    );
    m.insert("speed".into(), json!(speed));
    for p in Power::ALL {
        let uses = sim.power_uses.get(p.index()).copied().unwrap_or(0);
        m.insert(format!("uses_{}", power_id(p)), json!(uses));
    }
    m
}

pub struct AnalyticsPlugin;

impl Plugin for AnalyticsPlugin {
    fn build(&self, app: &mut App) {
        let sink = super::crash::backends().analytics.clone();
        let enabled = app
            .world()
            .get_resource::<Settings>()
            .is_some_and(|s| s.privacy.analytics);
        app.insert_resource(Analytics::new(sink, enabled))
            .init_resource::<GameTrack>()
            .add_systems(PostStartup, app_started)
            .add_systems(OnEnter(AppState::Playing), game_started)
            .add_systems(OnExit(AppState::Playing), game_left)
            .add_systems(
                Update,
                (
                    follow_settings,
                    watch_game.run_if(in_state(AppState::Playing)),
                    tick_flush,
                )
                    .chain(),
            )
            .add_systems(Last, on_exit);
    }
}

fn app_started(mut a: ResMut<Analytics>) {
    a.track("app_started", Map::new());
}

/// Turning statistics off drops anything not yet sent; turning them on starts sending.
fn follow_settings(settings: Res<Settings>, mut a: ResMut<Analytics>) {
    if !settings.is_changed() {
        return;
    }
    let on = settings.privacy.analytics;
    if a.enabled != on {
        a.enabled = on;
        if !on {
            a.queue.clear();
        }
    }
}

fn game_started(
    sim: Option<Res<SimRes>>,
    mut track: ResMut<GameTrack>,
    mut a: ResMut<Analytics>,
    profile: Res<crate::profile::Profile>,
    tutorial: Res<crate::sim_plugin::TutorialSea>,
) {
    let Some(sim) = sim else {
        return;
    };
    *track = GameTrack::baseline(&sim.0);
    let mut props = standing(&sim.0, &track);
    props.insert("new_game".into(), json!(sim.0.tick == 0));
    props.insert("max_tier".into(), json!(track.max_tier));
    props.insert("laurels".into(), json!(profile.laurels.len()));
    props.insert("tutorial".into(), json!(tutorial.0));
    a.track("game_started", props);
}

fn game_left(
    sim: Option<Res<SimRes>>,
    mut track: ResMut<GameTrack>,
    mut a: ResMut<Analytics>,
    speed: Res<Speed>,
) {
    if !track.playing {
        return;
    }
    track.playing = false;
    if let Some(sim) = sim {
        let mut props = progress_props(&sim.0, &track, speed.multiplier);
        props.insert("reason".into(), json!("menu"));
        a.track("game_left", props);
    }
    a.flush();
}

/// Compare the game with what was already reported, and report the difference.
fn watch_game(
    time: Res<Time>,
    sim: Option<Res<SimRes>>,
    speed: Res<Speed>,
    mut track: ResMut<GameTrack>,
    mut a: ResMut<Analytics>,
) {
    let Some(sim) = sim else {
        return;
    };
    if !track.playing {
        return;
    }
    if speed.multiplier > 0.0 {
        track.play_secs += time.delta_secs();
    }
    if !a.active() {
        // Keep the baseline current, so turning statistics on mid-game doesn't replay history.
        let play = track.play_secs;
        let next = track.next_progress;
        *track = GameTrack::baseline(&sim.0);
        track.play_secs = play;
        track.next_progress = next;
        return;
    }
    let s = &sim.0;
    let tier = max_tier(s);
    while track.max_tier < tier {
        track.max_tier += 1;
        let mut p = standing(s, &track);
        p.insert("tier".into(), json!(track.max_tier));
        a.track("tier_reached", p);
    }
    for pw in Power::ALL {
        let i = pw.index();
        if s.unlocked.get(i) == Some(&true) && track.unlocked.get(i) == Some(&false) {
            let mut p = standing(s, &track);
            p.insert("power".into(), json!(power_id(pw)));
            a.track("power_unlocked", p);
        }
        if s.powers_used.get(i) == Some(&true) && track.powers_used.get(i) == Some(&false) {
            let mut p = standing(s, &track);
            p.insert("power".into(), json!(power_id(pw)));
            a.track("power_first_used", p);
        }
    }
    track.unlocked = s.unlocked.clone();
    track.powers_used = s.powers_used.clone();
    for (i, done) in s.goals_done.iter().enumerate() {
        if *done && track.goals_done.get(i) == Some(&false) {
            let mut p = standing(s, &track);
            p.insert("goal".into(), json!(s.data.goals[i].id));
            a.track("goal_completed", p);
        }
    }
    track.goals_done = s.goals_done.clone();
    for (i, won) in s.endgames_won.iter().enumerate() {
        if *won && track.endgames_won.get(i) == Some(&false) {
            let mut p = standing(s, &track);
            p.insert("endgame".into(), json!(s.data.endgames.endgames[i].id));
            a.track("endgame_won", p);
        }
    }
    track.endgames_won = s.endgames_won.clone();
    if track.play_secs >= track.next_progress {
        track.next_progress += PROGRESS_EVERY;
        let p = progress_props(s, &track, speed.multiplier);
        a.track("progress", p);
    }
}

fn tick_flush(time: Res<Time>, mut a: ResMut<Analytics>) {
    if a.queue.is_empty() {
        a.since_flush = 0.0;
        return;
    }
    a.since_flush += time.delta_secs();
    if a.queue.len() >= BATCH || a.since_flush >= FLUSH_EVERY {
        a.flush();
    }
}

/// The window is closing: note where the game was left and send what's waiting.
fn on_exit(
    mut exits: MessageReader<AppExit>,
    sim: Option<Res<SimRes>>,
    mut track: ResMut<GameTrack>,
    mut a: ResMut<Analytics>,
    speed: Res<Speed>,
) {
    if exits.read().next().is_none() {
        return;
    }
    if track.playing
        && let Some(sim) = sim
    {
        track.playing = false;
        let mut props = progress_props(&sim.0, &track, speed.multiplier);
        props.insert("reason".into(), json!("quit"));
        a.track("game_left", props);
    }
    a.flush_blocking();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_pick_the_service() {
        assert_eq!(
            Sink::from_key("phc_abc", None),
            Some(Sink::PostHog {
                host: "https://eu.i.posthog.com".into(),
                key: "phc_abc".into()
            })
        );
        assert_eq!(
            Sink::from_key("phc_abc", Some("https://us.i.posthog.com/")),
            Some(Sink::PostHog {
                host: "https://us.i.posthog.com".into(),
                key: "phc_abc".into()
            })
        );
        assert!(matches!(
            Sink::from_key("A-EU-123", None),
            Some(Sink::Aptabase { host, .. }) if host == "https://eu.aptabase.com"
        ));
        // Self-hosted Aptabase needs its host.
        assert_eq!(Sink::from_key("A-SH-123", None), None);
        assert!(Sink::from_key("A-SH-123", Some("https://stats.example.org")).is_some());
        assert_eq!(Sink::from_key("whatever", None), None);
    }

    fn batch() -> Batch {
        let mut props = Map::new();
        props.insert("tier".into(), json!(2));
        props.insert("new_game".into(), json!(true));
        let mut common = Map::new();
        common.insert("language".into(), json!("ko"));
        Batch {
            install: "i".repeat(32),
            session: "s".repeat(32),
            common,
            events: vec![Ev {
                name: "tier_reached",
                time: 1_797_163_119,
                props,
            }],
        }
    }

    #[test]
    fn posthog_events_are_anonymous() {
        let sink = Sink::from_key("phc_k", None).unwrap();
        let (url, body) = sink.body(&batch());
        assert_eq!(url, "https://eu.i.posthog.com/batch/");
        assert_eq!(body["api_key"], "phc_k");
        let ev = &body["batch"][0];
        assert_eq!(ev["event"], "tier_reached");
        assert_eq!(ev["timestamp"], "2026-12-13T11:58:39Z");
        assert_eq!(ev["properties"]["$process_person_profile"], false);
        assert_eq!(ev["properties"]["tier"], 2);
        assert_eq!(ev["properties"]["language"], "ko");
    }

    #[test]
    fn aptabase_props_are_flat() {
        let sink = Sink::from_key("A-US-1", None).unwrap();
        let (url, body) = sink.body(&batch());
        assert_eq!(url, "https://us.aptabase.com/api/v0/events");
        let ev = &body[0];
        assert_eq!(ev["eventName"], "tier_reached");
        assert_eq!(ev["props"]["new_game"], "yes");
        assert_eq!(ev["systemProps"]["locale"], "ko");
    }

    #[test]
    fn power_ids_are_snake_case() {
        assert_eq!(power_id(Power::EarthShake), "earth_shake");
        assert_eq!(power_id(Power::Proteus), "proteus");
    }

    #[test]
    fn nothing_tracked_without_consent_or_service() {
        let mut a = Analytics::new(None, true);
        a.track("x", Map::new());
        assert!(a.queue.is_empty());
        let mut a = Analytics::new(Sink::from_key("phc_k", None), false);
        a.track("x", Map::new());
        assert!(a.queue.is_empty());
        let mut a = Analytics::new(Sink::from_key("phc_k", None), true);
        a.track("x", Map::new());
        assert_eq!(a.queue.len(), 1);
    }
}
