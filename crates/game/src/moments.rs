//! Key moments: when something big happens for the first time (a new tier arrives, the first
//! whale, a challenge done), the sim pauses and the camera flies there, so the player sees it.
//!
//! [`Moments`] remembers which firsts this game has had. It is plain data, so the sim thread
//! gets a copy with each batch of ticks and stops the batch on the tick a moment happens; the
//! main thread then makes the same call on the same events, pauses, and shows the card
//! (`ui::moment`). Which kinds pause is the player's choice ([`MomentSettings`]).

use crate::sim_plugin::{FeedLine, SimRes};
use bevy::prelude::*;
use serde::{Deserialize, Serialize};
use sim::{SLOTS, Sim, SimEvent, SpeciesState};

/// A kind of key moment, each with its own switch in Settings.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum MomentKind {
    /// The first founders of a tier the sea has never had.
    NewTier,
    /// The first species of a tier settles.
    TierSettled,
    FirstWhale,
    /// The first founders of an animal some endgame needs.
    Apex,
    /// The first whale carcass reaches the seafloor.
    WhaleFall,
    Challenge,
    Power,
    /// Every species' first arrival (busy, so off by default).
    EverySpecies,
}

impl MomentKind {
    pub const ALL: [MomentKind; 8] = [
        MomentKind::NewTier,
        MomentKind::TierSettled,
        MomentKind::FirstWhale,
        MomentKind::Apex,
        MomentKind::WhaleFall,
        MomentKind::Challenge,
        MomentKind::Power,
        MomentKind::EverySpecies,
    ];

    /// Its switch's label in Settings.
    pub fn setting_id(self) -> &'static str {
        match self {
            MomentKind::NewTier => "settings-moments-new-tier",
            MomentKind::TierSettled => "settings-moments-tier-settled",
            MomentKind::FirstWhale => "settings-moments-first-whale",
            MomentKind::Apex => "settings-moments-apex",
            MomentKind::WhaleFall => "settings-moments-whale-fall",
            MomentKind::Challenge => "settings-moments-challenge",
            MomentKind::Power => "settings-moments-power",
            MomentKind::EverySpecies => "settings-moments-every-species",
        }
    }

    /// The card's headline (takes `$tier`).
    pub fn headline_id(self) -> &'static str {
        match self {
            MomentKind::NewTier => "moment-new-tier",
            MomentKind::TierSettled => "moment-tier-settled",
            MomentKind::FirstWhale => "moment-first-whale",
            MomentKind::Apex => "moment-apex",
            MomentKind::WhaleFall => "moment-whale-fall",
            MomentKind::Challenge => "moment-challenge",
            MomentKind::Power => "moment-power",
            MomentKind::EverySpecies => "moment-species",
        }
    }
}

/// Which key moments pause the game. Missing fields in an older file take their defaults.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct MomentSettings {
    /// The master switch.
    pub enabled: bool,
    /// Also fly the camera to the place, when there is one.
    pub zoom: bool,
    pub new_tier: bool,
    pub tier_settled: bool,
    pub first_whale: bool,
    pub apex: bool,
    pub whale_fall: bool,
    pub challenge: bool,
    pub power: bool,
    pub every_species: bool,
    /// Offer the Olympus Gazette when a new year's issue comes out.
    pub gazette: bool,
}

impl Default for MomentSettings {
    fn default() -> Self {
        MomentSettings {
            enabled: true,
            zoom: true,
            new_tier: true,
            tier_settled: true,
            first_whale: true,
            apex: true,
            whale_fall: true,
            challenge: true,
            power: true,
            every_species: false,
            gazette: true,
        }
    }
}

impl MomentSettings {
    pub fn get(&self, k: MomentKind) -> bool {
        *self.field(k)
    }

    /// Does this kind pause the game, counting the master switch?
    pub fn pauses(&self, k: MomentKind) -> bool {
        self.enabled && self.get(k)
    }

    fn field(&self, k: MomentKind) -> &bool {
        match k {
            MomentKind::NewTier => &self.new_tier,
            MomentKind::TierSettled => &self.tier_settled,
            MomentKind::FirstWhale => &self.first_whale,
            MomentKind::Apex => &self.apex,
            MomentKind::WhaleFall => &self.whale_fall,
            MomentKind::Challenge => &self.challenge,
            MomentKind::Power => &self.power,
            MomentKind::EverySpecies => &self.every_species,
        }
    }

    pub fn field_mut(&mut self, k: MomentKind) -> &mut bool {
        match k {
            MomentKind::NewTier => &mut self.new_tier,
            MomentKind::TierSettled => &mut self.tier_settled,
            MomentKind::FirstWhale => &mut self.first_whale,
            MomentKind::Apex => &mut self.apex,
            MomentKind::WhaleFall => &mut self.whale_fall,
            MomentKind::Challenge => &mut self.challenge,
            MomentKind::Power => &mut self.power,
            MomentKind::EverySpecies => &mut self.every_species,
        }
    }
}

/// One key moment: what kind, and where to look.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Moment {
    pub kind: MomentKind,
    pub species: Option<usize>,
    pub col: Option<usize>,
    pub tier: Option<u8>,
}

/// The firsts this game has had. Built from the sim's state when a game starts or loads, so
/// nothing that already happened pauses again.
#[derive(Resource, Clone, Default, Debug)]
pub struct Moments {
    /// The game these flags belong to (its seed and species count).
    game: Option<(u64, usize)>,
    arrived: Vec<bool>,
    settled: Vec<bool>,
    tier_arrived: [bool; 8],
    tier_settled: [bool; 8],
    whale: bool,
    whale_fall: bool,
    /// Per species: named by some endgame.
    apex: Vec<bool>,
}

impl Moments {
    /// Catch up with the sim's state. A different game starts the flags afresh; the same one
    /// (a power, a quick load) only adds what its state shows has happened.
    pub fn sync(&mut self, sim: &Sim) {
        let n = sim.data.species.len();
        let game = (sim.seed, n);
        if self.game != Some(game) {
            *self = Moments {
                game: Some(game),
                arrived: vec![false; n],
                settled: vec![false; n],
                apex: (0..n)
                    .map(|s| {
                        let id = &sim.data.species[s].id;
                        sim.data
                            .endgames
                            .endgames
                            .iter()
                            .any(|e| e.needs.iter().flatten().any(|x| x == id))
                    })
                    .collect(),
                ..default()
            };
        }
        for s in 0..n.min(sim.rules.len()) {
            let r = &sim.rules[s];
            let settled = r.state == SpeciesState::Established || r.recolonizing;
            let arrived = settled
                || matches!(
                    r.state,
                    SpeciesState::Establishing { .. } | SpeciesState::Cooldown { .. }
                );
            if arrived {
                self.mark_arrived(sim, s);
            }
            if settled {
                self.mark_settled(sim, s);
            }
        }
        if !sim.world.carcasses.is_empty() {
            self.whale_fall = true;
        }
    }

    fn tier(sim: &Sim, s: usize) -> usize {
        (sim.data.species[s].tier as usize).min(7)
    }

    fn mark_arrived(&mut self, sim: &Sim, s: usize) {
        self.arrived[s] = true;
        self.tier_arrived[Self::tier(sim, s)] = true;
        if sim.is_whale(s) {
            self.whale = true;
        }
    }

    fn mark_settled(&mut self, sim: &Sim, s: usize) {
        self.settled[s] = true;
        self.tier_settled[Self::tier(sim, s)] = true;
    }

    /// Is this event a key moment the player wants to stop for? Notes it as seen either way,
    /// so turning a kind on later never replays old news. Of several kinds that fit, the most
    /// specific wins (a first whale over a new tier).
    pub fn check(&mut self, sim: &Sim, ev: &SimEvent, prefs: &MomentSettings) -> Option<Moment> {
        if self.game.is_none() || self.arrived.len() != sim.data.species.len() {
            self.sync(sim);
        }
        let mut fits = Vec::new();
        let (species, col, tier) = match *ev {
            SimEvent::Arrived { species, col } => {
                let tier = Self::tier(sim, species);
                if sim.is_whale(species) && !self.whale {
                    fits.push(MomentKind::FirstWhale);
                }
                if self.apex[species] && !self.arrived[species] {
                    fits.push(MomentKind::Apex);
                }
                if tier >= 1 && !self.tier_arrived[tier] {
                    fits.push(MomentKind::NewTier);
                }
                if !self.arrived[species] {
                    fits.push(MomentKind::EverySpecies);
                }
                self.mark_arrived(sim, species);
                (Some(species), Some(col), Some(tier as u8))
            }
            SimEvent::Established { species } => {
                let tier = Self::tier(sim, species);
                if tier >= 1 && !self.tier_settled[tier] {
                    fits.push(MomentKind::TierSettled);
                }
                self.mark_settled(sim, species);
                (Some(species), busiest_col(sim, species), Some(tier as u8))
            }
            SimEvent::WhaleFall { col } => {
                if !self.whale_fall {
                    fits.push(MomentKind::WhaleFall);
                }
                self.whale_fall = true;
                (None, Some(col), None)
            }
            SimEvent::GoalCompleted { .. } => {
                fits.push(MomentKind::Challenge);
                (None, None, None)
            }
            SimEvent::PowerUnlocked { .. } => {
                fits.push(MomentKind::Power);
                (None, None, None)
            }
            _ => return None,
        };
        let kind = fits.into_iter().find(|k| prefs.pauses(*k))?;
        Some(Moment {
            kind,
            species,
            col,
            tier,
        })
    }
}

/// The zone where a species has the most biomass.
pub fn busiest_col(sim: &Sim, s: usize) -> Option<usize> {
    let n = sim.world.n_species;
    (0..sim.world.columns.len())
        .map(|c| {
            let total: f64 = (0..SLOTS)
                .map(|slot| sim.world.pop[(c * SLOTS + slot) * n + s])
                .sum();
            (c, total)
        })
        .filter(|(_, t)| *t > 0.0)
        .max_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(c, _)| c)
}

/// The depth layer of a column where a species has the most biomass.
pub fn busiest_slot(sim: &Sim, col: usize, s: usize) -> Option<usize> {
    let n = sim.world.n_species;
    (0..SLOTS)
        .map(|slot| (slot, sim.world.pop[(col * SLOTS + slot) * n + s]))
        .filter(|(_, p)| *p > 0.0)
        .max_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(slot, _)| slot)
}

/// The moment on screen: the game is paused on it until the player carries on.
#[derive(Resource, Default)]
pub struct ActiveMoment(pub Option<(Moment, FeedLine)>);

pub struct MomentsPlugin;

impl Plugin for MomentsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Moments>()
            .init_resource::<ActiveMoment>()
            .add_systems(
                Update,
                clear_on_resume.run_if(in_state(crate::AppState::Playing)),
            )
            .add_systems(OnExit(crate::AppState::Playing), clear);
    }
}

/// Unpausing (the card's button, the pause key or a speed button) puts the card away.
fn clear_on_resume(speed: Res<crate::sim_plugin::Speed>, mut active: ResMut<ActiveMoment>) {
    if active.0.is_some() && speed.multiplier > 0.0 {
        active.0 = None;
    }
}

fn clear(mut active: ResMut<ActiveMoment>) {
    active.0 = None;
}

/// Glide the camera in on a moment: to the zone, at the depth the species lives, close up.
pub fn frame(cam: &mut crate::camera::OrbitCam, sim: &SimRes, m: &Moment) {
    let Some(col) = m.col else { return };
    let s = &sim.0;
    if col >= s.world.columns.len() {
        return;
    }
    crate::ui::fly_to(cam, s, col);
    if let Some(sp) = m.species
        && let Some(slot) = busiest_slot(s, col, sp)
        && let Some(t) = cam.target.as_mut()
    {
        let (top, bottom) = crate::view::slot_y_range(&s.world, col, slot);
        t.y = (top + bottom) * 0.5;
    }
    let big = m.tier.is_some_and(|t| t >= 5) || m.kind == MomentKind::WhaleFall;
    cam.target_distance = Some(if big { 110.0 } else { 70.0 });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn data() -> sim::GameData {
        sim::data::load_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/data"))
            .expect("game data loads")
    }

    #[test]
    fn a_new_tier_pauses_once() {
        let sim = Sim::new(data(), 7, sim::Start::Vents);
        let mut m = Moments::default();
        m.sync(&sim);
        let prefs = MomentSettings::default();
        // A tier-2 species nobody has seen yet.
        let s = (0..sim.data.species.len())
            .find(|&s| sim.data.species[s].tier == 2 && sim.rules[s].state == SpeciesState::Locked)
            .expect("a locked tier-2 species");
        let ev = SimEvent::Arrived { species: s, col: 3 };
        let got = m.check(&sim, &ev, &prefs).expect("pauses");
        assert!(matches!(got.kind, MomentKind::NewTier | MomentKind::Apex));
        assert_eq!(got.col, Some(3));
        assert_eq!(m.check(&sim, &ev, &prefs), None, "only the first time");
    }

    #[test]
    fn switches_turn_moments_off() {
        let sim = Sim::new(data(), 7, sim::Start::Vents);
        let ev = SimEvent::GoalCompleted { goal: 0 };
        let mut m = Moments::default();
        let off = MomentSettings {
            enabled: false,
            ..default()
        };
        assert_eq!(m.check(&sim, &ev, &off), None);
        let no_challenges = MomentSettings {
            challenge: false,
            ..default()
        };
        assert_eq!(m.check(&sim, &ev, &no_challenges), None);
        assert!(m.check(&sim, &ev, &MomentSettings::default()).is_some());
    }

    #[test]
    fn a_first_whale_beats_a_new_tier() {
        let sim = Sim::new(data(), 7, sim::Start::OpenOcean);
        let Some(w) = (0..sim.data.species.len()).find(|&s| sim.is_whale(s)) else {
            return;
        };
        let mut m = Moments::default();
        let got = m
            .check(
                &sim,
                &SimEvent::Arrived { species: w, col: 0 },
                &MomentSettings::default(),
            )
            .expect("pauses");
        assert_eq!(got.kind, MomentKind::FirstWhale);
    }

    #[test]
    fn starting_species_are_old_news() {
        let sim = Sim::new(data(), 7, sim::Start::Kelp);
        let mut m = Moments::default();
        m.sync(&sim);
        let prefs = MomentSettings {
            every_species: true,
            ..default()
        };
        for s in 0..sim.data.species.len() {
            if sim.rules[s].state == SpeciesState::Established {
                let ev = SimEvent::Arrived { species: s, col: 0 };
                assert_eq!(m.check(&sim, &ev, &prefs), None);
            }
        }
    }
}
