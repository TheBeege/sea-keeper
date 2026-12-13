//! Sound: a quiet sea bed, distant animal calls scattered over it, and short cues for what
//! the sim reports. Built by `tools/gen_audio.py` (sources in `assets/audio/CREDITS.md`).
//! Volumes and mute come from the player's settings; the mute key (M by default) toggles mute.
//!
//! Cues pick one of several variations and get a small random pitch nudge, rest a moment
//! after playing, and give way to a bigger cue in the same frame, so a busy reef at high
//! speed doesn't turn into a slot machine.

use crate::AppState;
use crate::settings::{Action, Settings, SettingsScreen};
use bevy::audio::{AudioSinkPlayback, Volume};
use bevy::prelude::*;
use sim::{Power, SimEvent};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Sfx {
    Arrived,
    Settled,
    Left,
    Goal,
    Rumble,
    Swirl,
    Sparkle,
}

impl Sfx {
    const ALL: [Sfx; 7] = [
        Sfx::Arrived,
        Sfx::Settled,
        Sfx::Left,
        Sfx::Goal,
        Sfx::Rumble,
        Sfx::Swirl,
        Sfx::Sparkle,
    ];

    fn files(self) -> &'static [&'static str] {
        match self {
            Sfx::Arrived => &[
                "audio/arrived_1.ogg",
                "audio/arrived_2.ogg",
                "audio/arrived_3.ogg",
                "audio/arrived_4.ogg",
            ],
            Sfx::Settled => &[
                "audio/settled_1.ogg",
                "audio/settled_2.ogg",
                "audio/settled_3.ogg",
                "audio/settled_4.ogg",
            ],
            Sfx::Left => &[
                "audio/left_1.ogg",
                "audio/left_2.ogg",
                "audio/left_3.ogg",
                "audio/left_4.ogg",
            ],
            Sfx::Goal => &["audio/goal.ogg"],
            Sfx::Rumble => &["audio/rumble_1.ogg", "audio/rumble_2.ogg"],
            Sfx::Swirl => &[
                "audio/swirl_1.ogg",
                "audio/swirl_2.ogg",
                "audio/swirl_3.ogg",
            ],
            Sfx::Sparkle => &[
                "audio/sparkle_1.ogg",
                "audio/sparkle_2.ogg",
                "audio/sparkle_3.ogg",
            ],
        }
    }

    /// Seconds before the same cue may play again. Frequent sim events get longer rests.
    fn rest(self) -> f32 {
        match self {
            Sfx::Arrived | Sfx::Left => 0.6,
            Sfx::Settled => 0.4,
            Sfx::Goal => 0.0,
            Sfx::Rumble | Sfx::Swirl | Sfx::Sparkle => 0.15,
        }
    }

    /// How far (as a playback-speed ratio) the pitch may wander either way.
    fn pitch_spread(self) -> f32 {
        match self {
            Sfx::Goal => 0.0, // a melody; keep it in tune
            Sfx::Rumble => 0.08,
            _ => 0.03,
        }
    }

    /// Bigger cues hide smaller ones queued in the same frame.
    fn weight(self) -> u8 {
        match self {
            Sfx::Goal => 3,
            Sfx::Rumble | Sfx::Swirl | Sfx::Sparkle => 2,
            Sfx::Settled => 1,
            Sfx::Arrived | Sfx::Left => 0,
        }
    }

    fn index(self) -> usize {
        Sfx::ALL.iter().position(|&c| c == self).unwrap()
    }
}

/// Distant animal calls laid over the ambient bed. Each is a real hydrophone recording.
const CALLS: [&str; 9] = [
    "audio/calls/humpback_1.ogg",
    "audio/calls/humpback_2.ogg",
    "audio/calls/humpback_3.ogg",
    "audio/calls/humpback_4.ogg",
    "audio/calls/humpback_whup.ogg",
    "audio/calls/minke_boing.ogg",
    "audio/calls/graywhale.ogg",
    "audio/calls/toadfish.ogg",
    "audio/calls/grouper.ogg",
];

/// Cues waiting to be played this frame.
#[derive(Resource, Default)]
pub struct SfxQueue(Vec<Sfx>);

impl SfxQueue {
    pub fn push_event(&mut self, ev: &SimEvent) {
        let cue = match ev {
            SimEvent::Arrived { .. } => Sfx::Arrived,
            SimEvent::Established { .. } => Sfx::Settled,
            SimEvent::FailedToEstablish { .. } | SimEvent::Collapsed { .. } => Sfx::Left,
            SimEvent::GoalCompleted { .. } => Sfx::Goal,
            SimEvent::VentOpened { .. }
            | SimEvent::VentSealed { .. }
            | SimEvent::SeepWoken { .. } => Sfx::Rumble,
            SimEvent::PowerUsed { power, .. } => match power {
                Power::EarthShake => return, // the vent event plays the rumble
                Power::StirCurrents => Sfx::Swirl,
                Power::SeedWaters => Sfx::Sparkle,
                Power::RaiseSeabed => Sfx::Rumble,
            },
            _ => return,
        };
        // At high speed many cues land in one frame; one of each is plenty.
        if !self.0.contains(&cue) {
            self.0.push(cue);
        }
    }
}

/// `POSEIDON_MUTE` silences the game for this run without touching saved settings.
#[derive(Resource)]
struct ForceMute(bool);

/// Loudness before the player's volume settings. The files are already balanced against
/// each other (see `TARGET` in `tools/gen_audio.py`), so these only set the overall mix.
const AMBIENT_BASE: f32 = 0.9;
const CALL_BASE: f32 = 0.8;
const CUE_BASE: f32 = 0.9;

/// When each cue last played, for its rest.
#[derive(Resource, Default)]
struct CueClock([f32; 7]);

/// When the next distant call is due, and which played last.
#[derive(Resource)]
struct CallClock {
    next: f32,
    last: usize,
}

impl Default for CallClock {
    fn default() -> Self {
        // The first call comes a few seconds in, once the bed has settled in the ear.
        Self {
            next: 6.0,
            last: usize::MAX,
        }
    }
}

fn jitter(spread: f32) -> f32 {
    1.0 + (fastrand::f32() * 2.0 - 1.0) * spread
}

#[derive(Component)]
struct Ambient;

pub struct AudioFxPlugin;

impl Plugin for AudioFxPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<SfxQueue>()
            .init_resource::<CueClock>()
            .init_resource::<CallClock>()
            .insert_resource(ForceMute(std::env::var_os("POSEIDON_MUTE").is_some()))
            .add_systems(OnEnter(AppState::Playing), start_ambient)
            .add_systems(Update, sync_ambient_volume)
            .add_systems(
                Update,
                (play_cues, play_calls, mute_key).run_if(in_state(AppState::Playing)),
            );
    }
}

fn music_level(settings: &Settings, force: &ForceMute) -> f32 {
    if force.0 { 0.0 } else { settings.music_level() }
}

fn start_ambient(
    mut commands: Commands,
    assets: Res<AssetServer>,
    settings: Res<Settings>,
    force: Res<ForceMute>,
    existing: Query<(), With<Ambient>>,
) {
    if !existing.is_empty() {
        return;
    }
    let level = music_level(&settings, &force);
    commands.spawn((
        Ambient,
        AudioPlayer::new(assets.load("audio/ambient.ogg")),
        PlaybackSettings::LOOP.with_volume(Volume::Linear(AMBIENT_BASE * level)),
    ));
}

/// Follow volume and mute changes from the settings screen and the mute key.
fn sync_ambient_volume(
    settings: Res<Settings>,
    force: Res<ForceMute>,
    mut ambient: Query<&mut AudioSink, With<Ambient>>,
) {
    let level = music_level(&settings, &force);
    for mut sink in &mut ambient {
        let want = Volume::Linear(AMBIENT_BASE * level);
        if sink.volume() != want {
            sink.set_volume(want);
        }
    }
}

fn play_cues(
    mut commands: Commands,
    assets: Res<AssetServer>,
    mut queue: ResMut<SfxQueue>,
    mut clock: ResMut<CueClock>,
    time: Res<Time<Real>>,
    settings: Res<Settings>,
    force: Res<ForceMute>,
) {
    let level = if force.0 {
        0.0
    } else {
        settings.effects_level()
    };
    let now = time.elapsed_secs();
    let top = queue.0.iter().map(|c| c.weight()).max().unwrap_or(0);
    for cue in queue.0.drain(..) {
        let last = &mut clock.0[cue.index()];
        // Skip if muted, still resting, or outshone by a bigger cue this frame.
        if level <= 0.0 || cue.weight() + 1 < top || now - *last < cue.rest() {
            continue;
        }
        *last = now;
        let files = cue.files();
        let file = files[fastrand::usize(..files.len())];
        commands.spawn((
            AudioPlayer::new(assets.load(file)),
            PlaybackSettings::DESPAWN
                .with_volume(Volume::Linear(CUE_BASE * level))
                .with_speed(jitter(cue.pitch_spread())),
        ));
    }
}

/// Every 10 to 28 seconds, a distant animal calls: random call (never the same twice
/// running), random loudness, and a random pitch, so the sea never loops audibly.
fn play_calls(
    mut commands: Commands,
    assets: Res<AssetServer>,
    mut clock: ResMut<CallClock>,
    time: Res<Time<Real>>,
    settings: Res<Settings>,
    force: Res<ForceMute>,
) {
    let now = time.elapsed_secs();
    if now < clock.next {
        return;
    }
    clock.next = now + 10.0 + fastrand::f32() * 18.0;
    let level = music_level(&settings, &force);
    if level <= 0.0 {
        return;
    }
    let mut pick = fastrand::usize(..CALLS.len());
    if pick == clock.last {
        pick = (pick + 1) % CALLS.len();
    }
    clock.last = pick;
    let loudness = 0.45 + fastrand::f32() * 0.55;
    commands.spawn((
        AudioPlayer::new(assets.load(CALLS[pick])),
        PlaybackSettings::DESPAWN
            .with_volume(Volume::Linear(CALL_BASE * level * loudness))
            .with_speed(jitter(0.1)),
    ));
}

fn mute_key(
    keys: Res<ButtonInput<KeyCode>>,
    screen: Res<SettingsScreen>,
    mut settings: ResMut<Settings>,
) {
    // Not `Controls`: that reads Settings, and this system writes it.
    if !screen.open && keys.just_pressed(settings.bindings.key(Action::Mute)) {
        settings.muted = !settings.muted;
    }
}
