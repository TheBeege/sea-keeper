//! Sound: an ambient sea loop plus short cues for what the sim reports.
//! All sounds are synthesized by `tools/gen_audio.py`. Volumes and mute come from the
//! player's settings; the mute key (M by default) toggles mute.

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
    fn file(self) -> &'static str {
        match self {
            Sfx::Arrived => "audio/conch.ogg",
            Sfx::Settled => "audio/settled.ogg",
            Sfx::Left => "audio/left.ogg",
            Sfx::Goal => "audio/goal.ogg",
            Sfx::Rumble => "audio/rumble.ogg",
            Sfx::Swirl => "audio/swirl.ogg",
            Sfx::Sparkle => "audio/sparkle.ogg",
        }
    }
}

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
                // The vent event plays the rumble.
                Power::EarthShake | Power::SerpentineVent => return,
                Power::StirCurrents | Power::SpringTide | Power::AeolusWinds => Sfx::Swirl,
                Power::SeedWaters | Power::HalcyonDays | Power::Proteus => Sfx::Sparkle,
                Power::RaiseSeabed | Power::ShrugShelf => Sfx::Rumble,
                // The arrival cue is already a conch call.
                Power::TritonsConch => Sfx::Arrived,
            },
            SimEvent::PowerUnlocked { .. } => Sfx::Goal,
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

/// Ambient loop and cue loudness before the player's volume settings.
const AMBIENT_BASE: f32 = 0.6;
const CUE_BASE: f32 = 0.8;

#[derive(Component)]
struct Ambient;

pub struct AudioFxPlugin;

impl Plugin for AudioFxPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<SfxQueue>()
            .insert_resource(ForceMute(std::env::var_os("POSEIDON_MUTE").is_some()))
            .add_systems(OnEnter(AppState::Playing), start_ambient)
            .add_systems(Update, sync_ambient_volume)
            .add_systems(
                Update,
                (play_cues, mute_key).run_if(in_state(AppState::Playing)),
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
    settings: Res<Settings>,
    force: Res<ForceMute>,
) {
    let level = if force.0 {
        0.0
    } else {
        settings.effects_level()
    };
    for cue in queue.0.drain(..) {
        if level <= 0.0 {
            continue;
        }
        commands.spawn((
            AudioPlayer::new(assets.load(cue.file())),
            PlaybackSettings::DESPAWN.with_volume(Volume::Linear(CUE_BASE * level)),
        ));
    }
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
