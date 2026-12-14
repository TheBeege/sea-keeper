//! The soundtrack. Pieces are built by `tools/gen_music.py` on the same synthesized Greek
//! instruments and tuning as the cues, each biome in its own mode.
//!
//! The music keeps out of the way, as in most slow builders: a piece plays, then the sea
//! gets a few quiet minutes before the next. When things go wrong (species dying out, a god
//! meddling) a calm piece fades and an uneasy one comes in; an uneasy piece always plays out.
//! The title screen has its own theme.

use crate::AppState;
use crate::access::Captions;
use crate::audio::{ForceMute, SfxQueue, levels};
use crate::graphics::InBackground;
use crate::settings::Settings;
use crate::sim_plugin::SimRes;
use bevy::audio::{AudioSinkPlayback, Volume};
use bevy::prelude::*;
use sim::Start;

/// Loudness before the player's Music volume. The pieces sit at -27 LUFS, under the cues.
const MUSIC_BASE: f32 = 0.85;
/// Seconds for a piece to fade out when it gives way.
const FADE_OUT: f32 = 3.0;
/// Trouble this big (see `SfxQueue::take_trouble`) within `TROUBLE_WINDOW` turns the music uneasy.
const TROUBLE_AT: f32 = 2.0;
const TROUBLE_WINDOW: f32 = 90.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Mood {
    Title,
    Calm,
    Trouble,
}

/// The pieces for each biome, by its file-name key.
fn biome(start: Start) -> &'static str {
    match start {
        Start::Vents => "vents",
        Start::Seeps => "seeps",
        Start::OpenOcean => "ocean",
        Start::Kelp => "kelp",
        Start::Reef => "reef",
        Start::WhaleFall => "whalefall",
        // No polar pieces yet: the open ocean's music fits the cold open water best.
        Start::Polar => "ocean",
    }
}

fn pieces(mood: Mood, start: Start) -> Vec<String> {
    match mood {
        Mood::Title => vec!["audio/music/title.ogg".into()],
        Mood::Trouble => (1..=2)
            .map(|n| format!("audio/music/trouble_{n}.ogg"))
            .collect(),
        Mood::Calm => (1..=2)
            .map(|n| format!("audio/music/{}_{n}.ogg", biome(start)))
            .collect(),
    }
}

/// Seconds of quiet after a piece ends.
fn gap(mood: Mood) -> f32 {
    match mood {
        Mood::Title => 20.0 + fastrand::f32() * 20.0,
        Mood::Calm => 90.0 + fastrand::f32() * 120.0,
        Mood::Trouble => 30.0 + fastrand::f32() * 30.0,
    }
}

#[derive(Component)]
struct Piece {
    /// 1 while playing; falls to 0 as the piece fades out, then it is despawned.
    gain: f32,
    fading: bool,
}

#[derive(Resource)]
struct Director {
    playing: Option<(Entity, Mood)>,
    /// Real time before which no new piece starts.
    next: f32,
    last: String,
    /// Trouble heard recently, decaying to nothing over `TROUBLE_WINDOW`.
    trouble: f32,
}

impl Default for Director {
    fn default() -> Self {
        Self {
            playing: None,
            next: 1.5,
            last: String::new(),
            trouble: 0.0,
        }
    }
}

pub struct MusicPlugin;

impl Plugin for MusicPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Director>()
            .add_systems(
                OnEnter(AppState::Menu),
                |mut d: ResMut<Director>, time: Res<Time<Real>>| {
                    // Leave the game's music; the title theme follows shortly.
                    d.next = time.elapsed_secs() + 2.0;
                    d.trouble = 0.0;
                },
            )
            .add_systems(
                OnEnter(AppState::Playing),
                |mut d: ResMut<Director>, time: Res<Time<Real>>| {
                    // Let the sea be heard on its own for a while first.
                    d.next = time.elapsed_secs() + 20.0 + fastrand::f32() * 15.0;
                    d.trouble = 0.0;
                },
            )
            .add_systems(Update, (direct, fade).chain());
    }
}

#[allow(clippy::too_many_arguments)]
fn direct(
    mut commands: Commands,
    mut director: ResMut<Director>,
    mut sfx: ResMut<SfxQueue>,
    mut captions: ResMut<Captions>,
    mut pieces_q: Query<&mut Piece>,
    assets: Res<AssetServer>,
    state: Res<State<AppState>>,
    sim: Option<Res<SimRes>>,
    time: Res<Time<Real>>,
) {
    let now = time.elapsed_secs();
    let d = &mut *director;
    d.trouble = (d.trouble - time.delta_secs() * TROUBLE_AT / TROUBLE_WINDOW).max(0.0);
    let heard = sfx.take_trouble();
    let playing = *state.get() == AppState::Playing;
    if playing {
        d.trouble += heard as f32;
    }
    let start = sim.as_ref().map(|s| s.0.start);
    let want = match (playing, start) {
        (false, _) | (true, None) => Mood::Title,
        _ if d.trouble >= TROUBLE_AT => Mood::Trouble,
        _ => Mood::Calm,
    };

    // A piece that ended on its own was despawned.
    if let Some((e, mood)) = d.playing
        && pieces_q.get(e).is_err()
    {
        d.playing = None;
        d.next = d.next.max(now + gap(mood));
    }
    if let Some((e, mood)) = d.playing {
        // Give way: the title theme leaves the game, calm leaves for trouble. Trouble plays out.
        let give_way = (mood == Mood::Title) != (want == Mood::Title)
            || (mood == Mood::Calm && want == Mood::Trouble);
        if give_way && let Ok(mut p) = pieces_q.get_mut(e) {
            p.fading = true;
            d.playing = None;
            d.next = now + FADE_OUT;
        }
        return;
    }
    if now < d.next || (want == Mood::Title && playing) {
        return;
    }
    let options = pieces(want, start.unwrap_or(Start::OpenOcean));
    let mut pick = options[fastrand::usize(..options.len())].clone();
    if pick == d.last && options.len() > 1 {
        let at = options.iter().position(|o| *o == pick).unwrap_or(0);
        pick = options[(at + 1) % options.len()].clone();
    }
    match want {
        Mood::Calm => captions.push("caption-music-calm"),
        Mood::Trouble => captions.push("caption-music-trouble"),
        Mood::Title => {}
    }
    let e = commands
        .spawn((
            Piece {
                gain: 1.0,
                fading: false,
            },
            AudioPlayer::new(assets.load(crate::mods::asset(&pick))),
            // Starts silent; `fade` sets the real volume next frame.
            PlaybackSettings::DESPAWN.with_volume(Volume::Linear(0.0)),
        ))
        .id();
    d.last = pick;
    d.playing = Some((e, want));
}

/// Follow the Music volume, and fade out pieces that are giving way.
fn fade(
    mut commands: Commands,
    mut pieces_q: Query<(Entity, &mut Piece, Option<&mut AudioSink>)>,
    settings: Res<Settings>,
    force: Res<ForceMute>,
    bg: Res<InBackground>,
    time: Res<Time<Real>>,
) {
    let level = levels(&settings, &force, &bg).music;
    for (e, mut p, sink) in &mut pieces_q {
        if p.fading {
            p.gain -= time.delta_secs() / FADE_OUT;
            if p.gain <= 0.0 {
                commands.entity(e).despawn();
                continue;
            }
        }
        if let Some(mut sink) = sink {
            let want = Volume::Linear(MUSIC_BASE * level * p.gain);
            if sink.volume() != want {
                sink.set_volume(want);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn every_piece_exists() {
        let assets = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets");
        for start in [
            Start::Vents,
            Start::Seeps,
            Start::OpenOcean,
            Start::Kelp,
            Start::Reef,
            Start::WhaleFall,
        ] {
            for mood in [Mood::Title, Mood::Calm, Mood::Trouble] {
                for f in pieces(mood, start) {
                    assert!(assets.join(&f).is_file(), "missing {f}");
                }
            }
        }
    }

    #[test]
    fn music_captions_have_text() {
        for id in ["caption-music-calm", "caption-music-trouble"] {
            assert_ne!(crate::i18n::t(id), id);
        }
    }

    #[test]
    fn quiet_gaps_are_long_for_calm() {
        for _ in 0..50 {
            assert!(gap(Mood::Calm) >= 90.0);
            assert!(gap(Mood::Trouble) <= 60.0);
        }
    }
}
