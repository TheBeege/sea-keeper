//! Sound: an ambient sea loop plus short cues for what the sim reports.
//! All sounds are synthesized by `tools/gen_audio.py`. M toggles mute.

use crate::AppState;
use bevy::audio::Volume;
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

#[derive(Resource)]
pub struct Muted(pub bool);

#[derive(Component)]
struct Ambient;

pub struct AudioFxPlugin;

impl Plugin for AudioFxPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<SfxQueue>()
            .insert_resource(Muted(std::env::var_os("POSEIDON_MUTE").is_some()))
            .add_systems(OnEnter(AppState::Playing), start_ambient)
            .add_systems(
                Update,
                (play_cues, mute_key).run_if(in_state(AppState::Playing)),
            );
    }
}

fn start_ambient(
    mut commands: Commands,
    assets: Res<AssetServer>,
    muted: Res<Muted>,
    existing: Query<(), With<Ambient>>,
) {
    if !existing.is_empty() {
        return;
    }
    let mut settings = PlaybackSettings::LOOP.with_volume(Volume::Linear(0.6));
    settings.muted = muted.0;
    commands.spawn((
        Ambient,
        AudioPlayer::new(assets.load("audio/ambient.ogg")),
        settings,
    ));
}

fn play_cues(
    mut commands: Commands,
    assets: Res<AssetServer>,
    mut queue: ResMut<SfxQueue>,
    muted: Res<Muted>,
) {
    for cue in queue.0.drain(..) {
        if muted.0 {
            continue;
        }
        commands.spawn((
            AudioPlayer::new(assets.load(cue.file())),
            PlaybackSettings::DESPAWN.with_volume(Volume::Linear(0.8)),
        ));
    }
}

fn mute_key(
    keys: Res<ButtonInput<KeyCode>>,
    mut muted: ResMut<Muted>,
    mut ambient: Query<&mut AudioSink, With<Ambient>>,
) {
    if keys.just_pressed(KeyCode::KeyM) {
        muted.0 = !muted.0;
        for mut sink in &mut ambient {
            if muted.0 {
                sink.mute();
            } else {
                sink.unmute();
            }
        }
    }
}
