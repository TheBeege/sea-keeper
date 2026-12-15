//! Sound: a quiet sea bed that comes alive as species settle (each sound group fades in a
//! layer of real reef, fish or vent sounds), distant whale calls once big animals arrive,
//! and short cues for what the sim reports. Built by `tools/gen_audio.py` (sources in `assets/audio/CREDITS.md`).
//! Volumes and mute come from the player's settings; the mute key (M by default) toggles mute.
//!
//! Most cues pick one of several variations and get a small random pitch nudge, rest a moment
//! after playing, and give way to a bigger cue in the same frame, so a busy reef at high
//! speed doesn't turn into a slot machine.

use crate::AppState;
use crate::access::Captions;
use crate::graphics::InBackground;
use crate::settings::{Action, Settings, SettingsScreen};
use crate::sim_plugin::SimRes;
use bevy::audio::{AudioSinkPlayback, Volume};
use bevy::prelude::*;
use sim::{Power, Sim, SimEvent, SpeciesState};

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
            Sfx::Arrived => &["audio/arrived.ogg"],
            Sfx::Settled => &["audio/settled.ogg"],
            Sfx::Left => &["audio/left.ogg"],
            Sfx::Goal => &["audio/goal.ogg"],
            Sfx::Rumble => &["audio/rumble.ogg"],
            Sfx::Swirl => &[
                "audio/swirl_1.ogg",
                "audio/swirl_2.ogg",
                "audio/swirl_3.ogg",
            ],
            Sfx::Sparkle => &["audio/sparkle.ogg"],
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
            // Beege picked exact takes for the rest; play them as they are.
            Sfx::Swirl => 0.03,
            _ => 0.0,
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

    /// Text id of the caption shown when this cue plays.
    fn caption(self) -> &'static str {
        match self {
            Sfx::Arrived => "caption-arrived",
            Sfx::Settled => "caption-settled",
            Sfx::Left => "caption-left",
            Sfx::Goal => "caption-goal",
            Sfx::Rumble => "caption-rumble",
            Sfx::Swirl => "caption-swirl",
            Sfx::Sparkle => "caption-sparkle",
        }
    }
}

/// Text id of the caption for a distant call, by its file.
fn call_caption(file: &str) -> &'static str {
    let name = file.rsplit('/').next().unwrap_or(file);
    if name.starts_with("humpback") {
        "caption-call-humpback"
    } else if name.starts_with("minke") {
        "caption-call-minke"
    } else if name.starts_with("graywhale") {
        "caption-call-gray"
    } else if name.starts_with("bluewhale") {
        "caption-call-blue"
    } else if name.starts_with("bowhead") {
        "caption-call-bowhead"
    } else if name.starts_with("toadfish") {
        "caption-call-toadfish"
    } else if name.starts_with("grouper") {
        "caption-call-grouper"
    } else {
        "caption-call-other"
    }
}

/// Distant animal calls laid over the ambient bed. Each is a real hydrophone recording,
/// with the species that must be settled before it can be heard (any one of them). Fish
/// calls need no species: they come once the sea has tier 3 animals.
const CALLS: [(&str, &[&str]); 14] = [
    ("audio/calls/humpback_1.ogg", &["humpback_whale"]),
    ("audio/calls/humpback_2.ogg", &["humpback_whale"]),
    ("audio/calls/humpback_3.ogg", &["humpback_whale"]),
    ("audio/calls/humpback_4.ogg", &["humpback_whale"]),
    ("audio/calls/humpback_whup.ogg", &["humpback_whale"]),
    // Minke and gray whales aren't in the game; they pass through once whales feed here.
    (
        "audio/calls/minke_boing.ogg",
        &["humpback_whale", "blue_whale"],
    ),
    (
        "audio/calls/graywhale.ogg",
        &["humpback_whale", "blue_whale"],
    ),
    ("audio/calls/bluewhale_1.ogg", &["blue_whale"]),
    ("audio/calls/bluewhale_2.ogg", &["blue_whale"]),
    // Recorded in Barrow Canyon, Alaska; played an octave up (see CREDITS.md).
    ("audio/calls/bowhead_1.ogg", &["bowhead_whale"]),
    ("audio/calls/bowhead_2.ogg", &["bowhead_whale"]),
    ("audio/calls/bowhead_3.ogg", &["bowhead_whale"]),
    ("audio/calls/toadfish.ogg", &[]),
    ("audio/calls/grouper.ogg", &[]),
];

/// Cues waiting to be played this frame.
#[derive(Resource, Default)]
pub struct SfxQueue(Vec<Sfx>, u32);

impl SfxQueue {
    /// Queue one cue (at most one of each per frame).
    pub fn push(&mut self, cue: Sfx) {
        if !self.0.contains(&cue) {
            self.0.push(cue);
        }
    }

    /// How much went wrong in the sea since the music last asked (see `music`): a species
    /// dying out counts 1, a god meddling 2.
    pub fn take_trouble(&mut self) -> u32 {
        std::mem::take(&mut self.1)
    }

    pub fn push_event(&mut self, ev: &SimEvent) {
        self.1 += match ev {
            SimEvent::Collapsed { .. } => 1,
            SimEvent::MeddleComing { .. } => 2,
            _ => 0,
        };
        let cue = match ev {
            SimEvent::Arrived { .. } => Sfx::Arrived,
            SimEvent::Established { .. } => Sfx::Settled,
            SimEvent::FailedToEstablish { .. } | SimEvent::Collapsed { .. } => Sfx::Left,
            SimEvent::GoalCompleted { .. } | SimEvent::EndgameWon { .. } => Sfx::Goal,
            SimEvent::WhaleFall { .. } => Sfx::Rumble,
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
            SimEvent::GodVisits { .. } => Sfx::Sparkle,
            SimEvent::PrankReady { .. } => Sfx::Swirl,
            SimEvent::Prank { .. } => Sfx::Goal,
            SimEvent::MeddleComing { .. } => Sfx::Swirl,
            SimEvent::Meddle { .. } => Sfx::Rumble,
            SimEvent::Offering { .. } => Sfx::Sparkle,
            _ => return,
        };
        // At high speed many cues land in one frame; one of each is plenty.
        if !self.0.contains(&cue) {
            self.0.push(cue);
        }
    }
}

/// `SEA_KEEPER_MUTE` silences the game for this run without touching saved settings.
#[derive(Resource)]
pub(crate) struct ForceMute(bool);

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
            .init_resource::<LifeMix>()
            .insert_resource(ForceMute(crate::appenv::var_os("MUTE").is_some()))
            .add_systems(OnEnter(AppState::Playing), start_ambient)
            .add_systems(Update, sync_ambient_volume)
            .add_systems(
                Update,
                (play_cues, play_calls, life_layers, life_voices, mute_key)
                    .run_if(in_state(AppState::Playing)),
            );
    }
}

/// Channel volumes after the player's settings, forced mute and muting in the background.
pub(crate) struct Levels {
    pub music: f32,
    ambience: f32,
    life: f32,
    effects: f32,
}

pub(crate) fn levels(settings: &Settings, force: &ForceMute, bg: &InBackground) -> Levels {
    if force.0 || (bg.on && settings.mute_in_background) {
        Levels {
            music: 0.0,
            ambience: 0.0,
            life: 0.0,
            effects: 0.0,
        }
    } else {
        Levels {
            music: settings.music_level(),
            ambience: settings.ambience_level(),
            life: settings.life_level(),
            effects: settings.effects_level(),
        }
    }
}

fn start_ambient(
    mut commands: Commands,
    assets: Res<AssetServer>,
    settings: Res<Settings>,
    force: Res<ForceMute>,
    bg: Res<InBackground>,
    existing: Query<(), With<Ambient>>,
) {
    if !existing.is_empty() {
        return;
    }
    let level = levels(&settings, &force, &bg).ambience;
    commands.spawn((
        Ambient,
        AudioPlayer::new(assets.load(crate::mods::asset("audio/ambient.ogg"))),
        PlaybackSettings::LOOP.with_volume(Volume::Linear(AMBIENT_BASE * level)),
    ));
    // Every life layer loops from the start, silent until its species settle.
    for (i, layer) in Life::LAYERS.iter().enumerate() {
        commands.spawn((
            LifeLayer(i),
            AudioPlayer::new(assets.load(crate::mods::asset(layer.loop_file()))),
            PlaybackSettings::LOOP.with_volume(Volume::Linear(0.0)),
        ));
    }
}

/// Follow volume and mute changes from the settings screen and the mute key.
fn sync_ambient_volume(
    settings: Res<Settings>,
    force: Res<ForceMute>,
    bg: Res<InBackground>,
    mut ambient: Query<&mut AudioSink, With<Ambient>>,
) {
    let level = levels(&settings, &force, &bg).ambience;
    for mut sink in &mut ambient {
        let want = Volume::Linear(AMBIENT_BASE * level);
        if sink.volume() != want {
            sink.set_volume(want);
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn play_cues(
    mut commands: Commands,
    mut captions: ResMut<Captions>,
    assets: Res<AssetServer>,
    mut queue: ResMut<SfxQueue>,
    mut clock: ResMut<CueClock>,
    time: Res<Time<Real>>,
    settings: Res<Settings>,
    force: Res<ForceMute>,
    bg: Res<InBackground>,
) {
    let level = levels(&settings, &force, &bg).effects;
    let now = time.elapsed_secs();
    let top = queue.0.iter().map(|c| c.weight()).max().unwrap_or(0);
    for cue in queue.0.drain(..) {
        let last = &mut clock.0[cue.index()];
        // Skip if still resting or outshone by a bigger cue this frame.
        if cue.weight() + 1 < top || now - *last < cue.rest() {
            continue;
        }
        *last = now;
        // Captions show even when muted: they say what the sea sounds like.
        captions.push(cue.caption());
        if level <= 0.0 {
            continue;
        }
        let files = cue.files();
        let file = files[fastrand::usize(..files.len())];
        commands.spawn((
            AudioPlayer::new(assets.load(crate::mods::asset(file))),
            PlaybackSettings::DESPAWN
                .with_volume(Volume::Linear(CUE_BASE * level))
                .with_speed(jitter(cue.pitch_spread())),
        ));
    }
}

/// Once tier 3 animals have settled, every 10 to 28 seconds, a distant animal calls (whales only
/// once they have settled): random call (never the same twice
/// running), random loudness, and a random pitch, so the sea never loops audibly.
#[allow(clippy::too_many_arguments)]
fn play_calls(
    mut commands: Commands,
    mut captions: ResMut<Captions>,
    assets: Res<AssetServer>,
    mut clock: ResMut<CallClock>,
    time: Res<Time<Real>>,
    settings: Res<Settings>,
    force: Res<ForceMute>,
    bg: Res<InBackground>,
    sim: Option<Res<SimRes>>,
) {
    let now = time.elapsed_secs();
    if now < clock.next {
        return;
    }
    clock.next = now + 10.0 + fastrand::f32() * 18.0;
    let level = levels(&settings, &force, &bg).ambience;
    // Fish start calling once the sea has tier 3 animals; whales only once they live here.
    let Some(sim) = sim else {
        return;
    };
    let s = &sim.0;
    let big_life =
        (0..s.data.species.len()).any(|i| s.data.species[i].tier >= 3 && established(s, i));
    if !big_life {
        return;
    }
    let settled = |id: &str| s.species_index(id).is_some_and(|i| established(s, i));
    let open: Vec<usize> = (0..CALLS.len())
        .filter(|&i| CALLS[i].1.is_empty() || CALLS[i].1.iter().any(|id| settled(id)))
        .collect();
    let mut pick = open[fastrand::usize(..open.len())];
    if pick == clock.last && open.len() > 1 {
        let at = open.iter().position(|&i| i == pick).unwrap_or(0);
        pick = open[(at + 1) % open.len()];
    }
    clock.last = pick;
    captions.push(call_caption(CALLS[pick].0));
    if level <= 0.0 {
        return;
    }
    let loudness = 0.45 + fastrand::f32() * 0.55;
    commands.spawn((
        AudioPlayer::new(assets.load(crate::mods::asset(CALLS[pick].0))),
        PlaybackSettings::DESPAWN
            .with_volume(Volume::Linear(CALL_BASE * level * loudness))
            .with_speed(jitter(0.1)),
    ));
}

fn mute_key(
    keys: Res<ButtonInput<KeyCode>>,
    pads: Query<&Gamepad>,
    screen: Res<SettingsScreen>,
    mut settings: ResMut<Settings>,
) {
    // Not `Controls`: that reads Settings, and this system writes it.
    let key = settings
        .bindings
        .key(Action::Mute)
        .is_some_and(|k| keys.just_pressed(k));
    let pad = crate::gamepad::just_pressed(pads.iter(), &settings.controller, Action::Mute);
    if !screen.open && (key || pad) {
        settings.muted = !settings.muted;
    }
}

// ---------------------------------------------------------------- the sea comes alive

/// What a settled species adds to the soundscape. Many real species are silent (sharks,
/// jellies, turtles, microbes, kelp), so they add nothing; the ones that do are grouped
/// by the sound their kind really makes.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Life {
    /// Snapping shrimp, crabs, lobsters and grazers crunching: the crackle of a living floor.
    Crackle,
    /// Fish that grunt, drum and knock with their swim bladders.
    Fish,
    /// A vent or seep field thick with worms and shellfish: gurgling water and bubbles.
    Vent,
    /// Schools of small fish, krill and hunters turning: soft swishes.
    School,
    /// Sea otters cracking shells on a chest-stone (one-off sounds, not a loop).
    Otter,
    /// Seals and sea lions calling (one-off sounds, not a loop).
    Seal,
    /// Dolphin whistles.
    Dolphin,
    /// Sperm whale clicks.
    Sperm,
    /// Orca calls.
    Orca,
    /// Beluga whistles, chirps and buzzes.
    Beluga,
}

impl Life {
    const LAYERS: [Life; 4] = [Life::Crackle, Life::Fish, Life::Vent, Life::School];
    const VOICES: [Life; 6] = [
        Life::Otter,
        Life::Seal,
        Life::Dolphin,
        Life::Sperm,
        Life::Orca,
        Life::Beluga,
    ];

    fn of(species_id: &str) -> Option<Life> {
        Some(match species_id {
            "vent_shrimp" | "yeti_crab" | "vent_crab" | "squat_lobster" | "purple_urchin"
            | "parrotfish" => Life::Crackle,
            "vent_eelpout" | "grenadier" | "sheephead" | "humphead_wrasse" | "anglerfish" => {
                Life::Fish
            }
            "giant_tubeworm" | "vent_mussel" | "pompeii_worm" | "vent_limpet" | "seep_tubeworm"
            | "seep_mussel" | "seep_clam" | "ice_worm" => Life::Vent,
            "krill" | "anchovy" | "sardine" | "lanternfish" | "bluefin_tuna" | "humboldt_squid"
            | "swordfish" | "mahi_mahi" | "arctic_cod" | "bristlemouth" => Life::School,
            "sea_otter" => Life::Otter,
            "harbor_seal" | "sea_lion" | "elephant_seal" | "ringed_seal" => Life::Seal,
            "common_dolphin" | "bottlenose_dolphin" => Life::Dolphin,
            "sperm_whale" => Life::Sperm,
            "orca" => Life::Orca,
            "beluga" => Life::Beluga,
            _ => return None,
        })
    }

    /// Text id of the caption for this sound.
    fn caption(self) -> &'static str {
        match self {
            Life::Crackle => "caption-life-crackle",
            Life::Fish => "caption-life-fish",
            Life::Vent => "caption-life-vent",
            Life::School => "caption-life-school",
            Life::Otter => "caption-life-otter",
            Life::Seal => "caption-life-seal",
            Life::Dolphin => "caption-life-dolphin",
            Life::Sperm => "caption-life-sperm",
            Life::Orca => "caption-life-orca",
            Life::Beluga => "caption-life-beluga",
        }
    }

    fn loop_file(self) -> &'static str {
        match self {
            Life::Crackle => "audio/life/crackle.ogg",
            Life::Fish => "audio/life/fish.ogg",
            Life::Vent => "audio/life/vent.ogg",
            Life::School => "audio/life/school.ogg",
            _ => unreachable!("voices have no loop"),
        }
    }

    fn voice_files(self) -> &'static [&'static str] {
        match self {
            Life::Otter => &[
                "audio/life/otter_1.ogg",
                "audio/life/otter_2.ogg",
                "audio/life/otter_3.ogg",
            ],
            Life::Seal => &[
                "audio/life/seal_1.ogg",
                "audio/life/seal_2.ogg",
                "audio/life/seal_3.ogg",
            ],
            Life::Dolphin => &[
                "audio/life/dolphin_1.ogg",
                "audio/life/dolphin_2.ogg",
                "audio/life/dolphin_3.ogg",
            ],
            Life::Sperm => &[
                "audio/life/sperm_1.ogg",
                "audio/life/sperm_2.ogg",
                "audio/life/sperm_3.ogg",
            ],
            Life::Orca => &[
                "audio/life/orca_1.ogg",
                "audio/life/orca_2.ogg",
                "audio/life/orca_3.ogg",
            ],
            Life::Beluga => &[
                "audio/life/beluga_1.ogg",
                "audio/life/beluga_2.ogg",
                "audio/life/beluga_3.ogg",
            ],
            _ => &[],
        }
    }
}

/// Life layers sit just under the bed at full strength; several together lift the sea.
const LIFE_BASE: f32 = 0.9;
const VOICE_BASE: f32 = 0.7;

#[derive(Component)]
struct LifeLayer(usize);

/// Current loudness of each life layer (they fade, never jump) and when each voice is due.
#[derive(Resource, Default)]
struct LifeMix {
    gain: [f32; 4],
    /// Which layers have something to play, so a caption marks each one coming in.
    heard: [bool; 4],
    voice_next: [f32; 6],
}

fn established(sim: &Sim, i: usize) -> bool {
    matches!(sim.rules[i].state, SpeciesState::Established)
}

/// How many settled species belong to each sound group.
fn life_counts(sim: &Sim) -> [u32; 10] {
    let mut counts = [0; 10];
    for (i, def) in sim.data.species.iter().enumerate() {
        if let Some(life) = Life::of(&def.id)
            && established(sim, i)
        {
            counts[life as usize] += 1;
        }
    }
    counts
}

/// The first species in a group brings its layer in at a little over half strength; each
/// further one adds more, up to full.
fn layer_target(count: u32) -> f32 {
    if count == 0 {
        0.0
    } else {
        (0.55 + 0.2 * (count - 1) as f32).min(1.0)
    }
}

#[allow(clippy::too_many_arguments)]
fn life_layers(
    mut captions: ResMut<Captions>,
    sim: Option<Res<SimRes>>,
    time: Res<Time<Real>>,
    settings: Res<Settings>,
    force: Res<ForceMute>,
    bg: Res<InBackground>,
    mut mix: ResMut<LifeMix>,
    mut layers: Query<(&LifeLayer, &mut AudioSink)>,
) {
    let counts = sim.map(|s| life_counts(&s.0)).unwrap_or_default();
    // About four seconds to fade a layer in or out.
    let k = 1.0 - (-time.delta_secs() / 1.5).exp();
    for (i, layer) in Life::LAYERS.iter().enumerate() {
        let target = layer_target(counts[*layer as usize]);
        mix.gain[i] += (target - mix.gain[i]) * k;
        if (target > 0.0) != mix.heard[i] {
            mix.heard[i] = target > 0.0;
            if target > 0.0 {
                captions.push(layer.caption());
            }
        }
    }
    let level = levels(&settings, &force, &bg).life;
    for (layer, mut sink) in &mut layers {
        let want = Volume::Linear(LIFE_BASE * level * mix.gain[layer.0]);
        if sink.volume() != want {
            sink.set_volume(want);
        }
    }
}

/// Settled otters, seals, dolphins, sperm whales, orcas and belugas make themselves heard
/// every 12 to 30 seconds.
#[allow(clippy::too_many_arguments)]
fn life_voices(
    mut commands: Commands,
    mut captions: ResMut<Captions>,
    assets: Res<AssetServer>,
    sim: Option<Res<SimRes>>,
    time: Res<Time<Real>>,
    settings: Res<Settings>,
    force: Res<ForceMute>,
    bg: Res<InBackground>,
    mut mix: ResMut<LifeMix>,
) {
    let counts = sim.map(|s| life_counts(&s.0)).unwrap_or_default();
    let now = time.elapsed_secs();
    let level = levels(&settings, &force, &bg).life;
    for (i, voice) in Life::VOICES.iter().enumerate() {
        if counts[*voice as usize] == 0 {
            // Not here (yet): the first call comes a few seconds after they settle.
            mix.voice_next[i] = now + 3.0 + fastrand::f32() * 5.0;
            continue;
        }
        if now < mix.voice_next[i] {
            continue;
        }
        mix.voice_next[i] = now + 12.0 + fastrand::f32() * 18.0;
        captions.push(voice.caption());
        if level <= 0.0 {
            continue;
        }
        let files = voice.voice_files();
        commands.spawn((
            AudioPlayer::new(
                assets.load(crate::mods::asset(files[fastrand::usize(..files.len())])),
            ),
            PlaybackSettings::DESPAWN
                .with_volume(Volume::Linear(
                    VOICE_BASE * level * (0.6 + fastrand::f32() * 0.4),
                ))
                .with_speed(jitter(0.05)),
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    fn data() -> sim::GameData {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/data");
        sim::data::load_dir(dir).expect("game data loads")
    }

    #[test]
    fn every_sound_file_exists() {
        let assets = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets");
        let mut files: Vec<&str> = Sfx::ALL
            .iter()
            .flat_map(|c| c.files().iter().copied())
            .collect();
        files.extend(CALLS.iter().map(|c| c.0));
        files.extend(Life::LAYERS.iter().map(|l| l.loop_file()));
        files.extend(
            Life::VOICES
                .iter()
                .flat_map(|v| v.voice_files().iter().copied()),
        );
        files.push("audio/ambient.ogg");
        for f in files {
            assert!(assets.join(f).is_file(), "missing {f}");
        }
    }

    /// Every sound has a caption with English text, and no call falls through to the
    /// generic one.
    #[test]
    fn every_sound_has_a_caption() {
        let mut ids: Vec<&str> = Sfx::ALL.iter().map(|c| c.caption()).collect();
        for c in CALLS {
            assert_ne!(call_caption(c.0), "caption-call-other", "{}", c.0);
            ids.push(call_caption(c.0));
        }
        ids.extend(
            Life::LAYERS
                .iter()
                .chain(Life::VOICES.iter())
                .map(|l| l.caption()),
        );
        ids.push("caption-call-other");
        for id in ids {
            assert_ne!(crate::i18n::t(id), id, "no English caption for {id}");
        }
    }

    #[test]
    fn life_groups_name_real_species() {
        let data = data();
        let ids: Vec<&str> = data.species.iter().map(|s| s.id.as_str()).collect();
        let named = [
            "vent_shrimp",
            "yeti_crab",
            "vent_crab",
            "squat_lobster",
            "purple_urchin",
            "parrotfish",
            "vent_eelpout",
            "grenadier",
            "sheephead",
            "humphead_wrasse",
            "giant_tubeworm",
            "vent_mussel",
            "pompeii_worm",
            "vent_limpet",
            "seep_tubeworm",
            "seep_mussel",
            "seep_clam",
            "ice_worm",
            "krill",
            "anchovy",
            "sardine",
            "lanternfish",
            "bluefin_tuna",
            "humboldt_squid",
            "sea_otter",
            "harbor_seal",
            "swordfish",
            "mahi_mahi",
            "sea_lion",
            "elephant_seal",
            "common_dolphin",
            "bottlenose_dolphin",
            "sperm_whale",
            "orca",
            "beluga",
        ];
        for id in named {
            assert!(ids.contains(&id), "{id} is not a species");
            assert!(Life::of(id).is_some());
        }
    }

    #[test]
    fn starting_species_are_silent() {
        // The sea starts featureless; life is earned.
        for id in [
            "sulfur_bacteria",
            "methane_archaea",
            "diatoms",
            "prochlorococcus",
            "giant_kelp",
            "sea_lettuce",
            "reef_coral",
            "turf_algae",
        ] {
            assert!(Life::of(id).is_none(), "{id} should be silent");
        }
    }

    #[test]
    fn sharks_and_squid_are_silent() {
        // Actually true: sharks have no voice, and beaked whales click too high for us to hear.
        for id in [
            "great_white",
            "tiger_shark",
            "mako_shark",
            "blue_shark",
            "giant_squid",
            "cuvier_beaked_whale",
        ] {
            assert!(Life::of(id).is_none(), "{id} should be silent");
        }
    }

    #[test]
    fn whale_calls_name_real_species() {
        let data = data();
        for (_, needs) in CALLS {
            for id in needs {
                assert!(data.species.iter().any(|s| s.id == *id), "{id}");
            }
        }
    }

    #[test]
    fn layers_fade_in_with_more_species() {
        assert_eq!(layer_target(0), 0.0);
        assert!(layer_target(1) > 0.0);
        assert!(layer_target(3) > layer_target(1));
        assert_eq!(layer_target(10), 1.0);
    }
}
