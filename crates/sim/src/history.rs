//! A world's story: population and Glory over time, and a timeline of the big moments
//! (arrivals, settlings, collapses, challenges, endgames). Saved with the world.
//!
//! Samples are taken once a season. When there are more than [`MAX_SAMPLES`], every other
//! one is dropped and the gap between samples doubles, so a world played for hundreds of
//! years keeps a whole (if coarser) picture in a bounded amount of space.

use crate::{Power, Sim, SimEvent, SpeciesState, Start, TIERS};
use serde::{Deserialize, Serialize};

/// Most population samples kept. Past this the history thins out to half.
pub const MAX_SAMPLES: usize = 512;
/// Most timeline entries kept. Past this the oldest go first.
pub const MAX_MILESTONES: usize = 4000;

/// Every species' total biomass and the Glory, at one moment.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Sample {
    pub tick: u64,
    /// Glory in hand.
    pub glory: f32,
    /// All the Glory earned so far (spending doesn't take it away).
    pub earned: f32,
    /// Total biomass per species, by species index.
    pub pop: Vec<f32>,
}

/// Something worth a line on the timeline.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Mark {
    /// The world was made on this branch.
    Began(Start),
    /// Records start here (a world saved before history was kept).
    RecordsBegin,
    /// A species' first founders arrived.
    Arrived(usize),
    /// A species settled for the first time.
    Settled(usize),
    /// A species that had died out settled again.
    Returned(usize),
    /// A settled species fell below what it needs.
    Collapsed(usize),
    /// A species died out completely.
    DiedOut(usize),
    /// The first species of a trophic tier settled.
    NewTier(u8),
    PowerUnlocked(Power),
    /// One of Olympus's challenges, by goal index.
    Challenge(usize),
    /// An endgame won, by index.
    Endgame(usize),
    /// The first whale carcass reached the seafloor (at this column).
    WhaleFall(usize),
    HeatWave,
    /// A hydrothermal vent went cold (at this column).
    VentDied(usize),
    // Olympus news, for the Gazette. New variants go at the END: saves store the index.
    /// A creature pulled a prank, by index into `data.gods.pranks`.
    Prank(usize),
    /// A god's revenge landed, by god index.
    Meddle(usize),
    /// Poseidon calmed a god with Glory, by god index.
    Offering(usize),
    /// A god went home un-pranked, by god index. Gazette only: the timeline skips these.
    Snubbed(usize),
}

impl Mark {
    /// The species the entry is about, if any.
    pub fn species(self) -> Option<usize> {
        match self {
            Mark::Arrived(s)
            | Mark::Settled(s)
            | Mark::Returned(s)
            | Mark::Collapsed(s)
            | Mark::DiedOut(s) => Some(s),
            _ => None,
        }
    }

    /// The column the entry happened at, if any.
    pub fn col(self) -> Option<usize> {
        match self {
            Mark::WhaleFall(c) | Mark::VentDied(c) => Some(c),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Milestone {
    pub tick: u64,
    pub mark: Mark,
}

/// The world's history. Lives on [`Sim::history`] and is saved next to it.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct History {
    /// Seasons between samples: 1 at first, doubling each time the history thins out.
    pub every: u64,
    /// The first tick on record (0 unless the world predates history).
    pub start_tick: u64,
    pub samples: Vec<Sample>,
    pub milestones: Vec<Milestone>,
    /// Glory earned since the world began (or records began).
    pub earned: f64,
    /// Firsts already on the timeline, per species and per tier.
    arrived: Vec<bool>,
    settled: Vec<bool>,
    tiers: Vec<bool>,
    whale_fall: bool,
    /// Per species: the tick of its last collapse on the timeline, so a species hovering at
    /// the edge doesn't fill it with the same news.
    last_collapse: Vec<Option<u64>>,
}

/// A species' collapses closer together than this many seasons share one timeline entry.
pub const COLLAPSE_QUIET_SEASONS: u64 = 8;

impl History {
    /// A fresh history for a world just made: its starting species are settled at tick 0.
    pub fn begin(sim: &Sim) -> History {
        let mut h = History::catch_up(sim);
        h.milestones.clear();
        h.note(sim.tick, Mark::Began(sim.start));
        for s in 0..sim.rules.len() {
            if sim.rules[s].state == SpeciesState::Established {
                h.note(sim.tick, Mark::Settled(s));
            }
        }
        h
    }

    /// Start keeping history mid-game: what has already happened is taken as known, so it
    /// doesn't show up as news.
    pub fn catch_up(sim: &Sim) -> History {
        let n = sim.data.species.len();
        let mut h = History {
            every: 1,
            start_tick: sim.tick,
            arrived: vec![false; n],
            settled: vec![false; n],
            last_collapse: vec![None; n],
            tiers: vec![false; TIERS],
            whale_fall: !sim.world.carcasses.is_empty(),
            ..Default::default()
        };
        for s in 0..n.min(sim.rules.len()) {
            let r = &sim.rules[s];
            let settled = r.state == SpeciesState::Established || r.recolonizing;
            if settled {
                h.settled[s] = true;
                h.arrived[s] = true;
                h.tiers[tier(sim, s)] = true;
            } else if matches!(
                r.state,
                SpeciesState::Establishing { .. } | SpeciesState::Cooldown { .. }
            ) {
                h.arrived[s] = true;
            }
        }
        if sim.tick > 0 {
            h.note(sim.tick, Mark::RecordsBegin);
        }
        h.sample(sim);
        h
    }

    /// Has this history been set up for a world with `n` species?
    pub fn fits(&self, n: usize) -> bool {
        self.every > 0
            && self.arrived.len() == n
            && self.settled.len() == n
            && self.last_collapse.len() == n
    }

    /// Note news that happens outside a tick (a prank okayed, an offering made), with the
    /// Glory it brought in.
    pub(crate) fn note_now(&mut self, sim: &Sim, mark: Mark, gained: f64) {
        if !self.fits(sim.data.species.len()) {
            *self = History::catch_up(sim);
        }
        if gained > 0.0 {
            self.earned += gained;
        }
        self.note(sim.tick, mark);
    }

    fn note(&mut self, tick: u64, mark: Mark) {
        if self.milestones.len() >= MAX_MILESTONES {
            self.milestones.remove(0);
        }
        self.milestones.push(Milestone { tick, mark });
    }

    /// Take a sample of the world as it is now.
    pub fn sample(&mut self, sim: &Sim) {
        let pop = sim.world.totals().into_iter().map(|v| v as f32).collect();
        let s = Sample {
            tick: sim.tick,
            glory: sim.glory as f32,
            earned: self.earned as f32,
            pop,
        };
        match self.samples.last_mut() {
            Some(last) if last.tick == s.tick => *last = s,
            _ => self.samples.push(s),
        }
        if self.samples.len() > MAX_SAMPLES {
            self.thin();
        }
    }

    /// Keep every other sample (always the first and the last), and sample half as often.
    fn thin(&mut self) {
        let last = self.samples.pop();
        let mut i = 0;
        self.samples.retain(|_| {
            i += 1;
            i % 2 == 1
        });
        self.samples.extend(last);
        self.every = self.every.saturating_mul(2).max(1);
    }

    /// [`History::observe`] for tests and tools.
    #[doc(hidden)]
    pub fn observe_for_test(&mut self, sim: &Sim, events: &[SimEvent]) {
        self.observe(sim, events, 0.0);
    }

    /// Note what one tick did: `events` are the events the tick raised, `gained` the Glory
    /// it brought in.
    pub(crate) fn observe(&mut self, sim: &Sim, events: &[SimEvent], gained: f64) {
        if !self.fits(sim.data.species.len()) {
            *self = History::catch_up(sim);
        }
        if gained > 0.0 {
            self.earned += gained;
        }
        let t = sim.tick;
        for ev in events {
            match *ev {
                SimEvent::Arrived { species, .. } => {
                    if !self.arrived[species] {
                        self.arrived[species] = true;
                        self.note(t, Mark::Arrived(species));
                    }
                }
                SimEvent::Established { species } => {
                    self.arrived[species] = true;
                    if !self.settled[species] {
                        self.settled[species] = true;
                        self.note(t, Mark::Settled(species));
                        let tier = tier(sim, species);
                        if !self.tiers[tier] {
                            self.tiers[tier] = true;
                            if tier >= 1 {
                                self.note(t, Mark::NewTier(tier as u8));
                            }
                        }
                    }
                }
                SimEvent::Returned { species } => self.note(t, Mark::Returned(species)),
                SimEvent::Collapsed { species, .. } => {
                    let quiet = COLLAPSE_QUIET_SEASONS * sim.ticks_per_season();
                    let last = self.last_collapse[species];
                    if last.is_none_or(|l| t >= l + quiet) {
                        self.note(t, Mark::Collapsed(species));
                    }
                    self.last_collapse[species] = Some(t);
                }
                SimEvent::Recolonizing { species } => self.note(t, Mark::DiedOut(species)),
                SimEvent::PowerUnlocked { power } => self.note(t, Mark::PowerUnlocked(power)),
                SimEvent::GoalCompleted { goal } => self.note(t, Mark::Challenge(goal)),
                SimEvent::EndgameWon { endgame } => self.note(t, Mark::Endgame(endgame)),
                SimEvent::WhaleFall { col } => {
                    if !self.whale_fall {
                        self.whale_fall = true;
                        self.note(t, Mark::WhaleFall(col));
                    }
                }
                SimEvent::HeatWave => self.note(t, Mark::HeatWave),
                SimEvent::VentDied { col } => self.note(t, Mark::VentDied(col)),
                SimEvent::Meddle { god, .. } => self.note(t, Mark::Meddle(god)),
                SimEvent::GodLeft { god } => self.note(t, Mark::Snubbed(god)),
                _ => {}
            }
        }
        let tps = sim.ticks_per_season().max(1);
        if t.is_multiple_of(tps) && (t / tps).is_multiple_of(self.every.max(1)) {
            self.sample(sim);
        }
    }
}

fn tier(sim: &Sim, s: usize) -> usize {
    (sim.data.species[s].tier as usize).min(TIERS - 1)
}
