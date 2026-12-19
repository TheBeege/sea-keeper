//! The `Sim`: world state, rule state, commands, events and saves.

use crate::defs::*;
use crate::world::{SEAFLOOR, Vent, World};
use rand::{Rng, SeedableRng};
use rand_chacha::ChaCha8Rng;
use serde::{Deserialize, Serialize};

/// Where a species stands in the arrival and establishment process.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum SpeciesState {
    Locked,
    Eligible,
    Establishing { seasons_ok: u32 },
    Established,
    Cooldown { seasons_left: u32 },
}

/// Rule-side bookkeeping for one species.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SpeciesRules {
    pub state: SpeciesState,
    /// Seasons' worth of good food so far (fractional: checked every few ticks, and a richer
    /// patch counts faster). Founders arrive once it reaches [`Sim::attraction_needed`].
    pub attraction: f64,
    /// Tick the founders arrived. Settling is judged once a season, counted from this tick.
    pub arrived_tick: u64,
    /// Halves the food requirement when a once-established species returns.
    pub recolonizing: bool,
    /// Already penalized for being below MVP.
    pub collapsed: bool,
    /// Glory earned by this species last season.
    pub last_glory: f64,
    /// Surplus (production minus natural mortality) of the last two seasons.
    pub surplus_history: [f64; 2],
    /// Total biomass at the end of each of the last 20 seasons (oldest first).
    pub history: Vec<f64>,
}

/// Per-species statistics accumulated over the current season.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct SeasonStats {
    pub production: Vec<f64>,
    pub natural_mortality: Vec<f64>,
    pub detritus_produced: f64,
    pub sulfide_produced: f64,
    /// Production per column and species, `col * n_species + species`.
    pub col_production: Vec<f64>,
    pub col_detritus: Vec<f64>,
    pub col_sulfide: Vec<f64>,
    #[serde(default)]
    pub col_methane: Vec<f64>,
    /// Dead matter made in the sunlit band per column: a bloom dying, which can start a
    /// dead zone below it. Saved in its own trailing section (see `Sim::save`).
    #[serde(skip)]
    pub col_bloom: Vec<f64>,
}

/// Per-column food production of the last two seasons, for attraction.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct LocalHistory {
    pub production: [Vec<f64>; 2],
    pub detritus: [Vec<f64>; 2],
    pub sulfide: [Vec<f64>; 2],
    #[serde(default)]
    pub methane: [Vec<f64>; 2],
    /// The last two seasons of `SeasonStats::col_bloom`. Saved in a trailing section.
    #[serde(skip)]
    pub bloom: [Vec<f64>; 2],
}

/// Something the player (or Triton) should hear about.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum SimEvent {
    SeasonStarted {
        season: Season,
        year: u32,
    },
    Arrived {
        species: usize,
        col: usize,
    },
    Established {
        species: usize,
    },
    /// Part of a species left a hungry, crowded or dangerous patch and is heading for better
    /// water at `to`.
    Wandering {
        species: usize,
        from: usize,
        to: usize,
        why: crate::wander::Push,
    },
    /// A travelling group reached its new water with `kept` of its members (0-1).
    WanderArrived {
        species: usize,
        from: usize,
        col: usize,
        kept: f32,
    },
    /// A travelling group starved on the way, at `col`.
    WanderLost {
        species: usize,
        col: usize,
    },
    /// A settled species reached a new vent, seep or whale fall away from its others.
    Spread {
        species: usize,
        col: usize,
    },
    /// A species that had died out has settled again (sent right after its `Established`).
    Returned {
        species: usize,
    },
    FailedToEstablish {
        species: usize,
    },
    Collapsed {
        species: usize,
        /// The main reason, from last season's losses and needs.
        cause: Option<crate::diag::Cause>,
    },
    /// A settled species is shrinking fast enough to crash within a few seasons.
    Shrinking {
        species: usize,
        cause: Option<crate::diag::Cause>,
        /// Seasons left before it drops below its minimum, at this rate.
        seasons: u32,
    },
    Recolonizing {
        species: usize,
    },
    VentOpened {
        col: usize,
    },
    /// Earth-shake woke a dormant cold seep.
    SeepWoken {
        col: usize,
    },
    VentSealed {
        col: usize,
    },
    VentWaning {
        col: usize,
    },
    VentDied {
        col: usize,
    },
    /// Storms broke out this season; `col` is the middle of the first one.
    Storm {
        col: usize,
    },
    HeatWave,
    /// The forecast for next season holds trouble: Triton warns the player a season ahead.
    HeatWaveComing,
    DeadZoneComing {
        col: usize,
    },
    /// A power used at just the right moment did more than usual.
    Combo {
        combo: Combo,
        col: usize,
    },
    /// A dead zone formed: the water below the surface ran out of oxygen.
    DeadZone {
        col: usize,
    },
    PowerUsed {
        power: Power,
        col: usize,
    },
    /// A new power is ready to use.
    PowerUnlocked {
        power: Power,
    },
    /// Proteus, held fast, tells what the next season brings.
    Prophecy(Prophecy),
    GoalCompleted {
        goal: usize,
    },
    /// A whale carcass reached the seafloor.
    WhaleFall {
        col: usize,
    },
    /// Olympus concedes: an endgame's apex animals are all settled.
    EndgameWon {
        endgame: usize,
    },
    /// A god comes down to hover over a zone.
    GodVisits {
        god: usize,
        col: usize,
    },
    /// The god went home un-pranked.
    GodLeft {
        god: usize,
    },
    /// A creature near the visiting god is scheming; it waits for the player's okay.
    PrankReady {
        prank: usize,
        col: usize,
    },
    /// The player said yes and the prank played.
    Prank {
        prank: usize,
        god: usize,
        col: usize,
        /// The first time this prank was played in this game.
        first: bool,
        glory: f64,
    },
    /// A god's grudge meter is full: it will meddle here when the warning runs out.
    MeddleComing {
        god: usize,
        col: usize,
    },
    /// The meddle landed.
    Meddle {
        god: usize,
        col: usize,
    },
    /// Poseidon calmed a god with Glory.
    Offering {
        god: usize,
        glory: f64,
    },
}

/// What Proteus foresees for the coming season.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Prophecy {
    /// Center zones of the storm blocks Zeus will hit.
    pub storms: Vec<usize>,
    pub heatwave: bool,
    /// Where a dead zone will form next season.
    #[serde(default)]
    pub dead_zone: Option<usize>,
    /// Vents that will die within two seasons.
    pub dying_vents: Vec<usize>,
    /// Species whose founders are one good season away.
    pub arrivals: Vec<usize>,
    /// Gods likely to drop by next season.
    pub visitors: Vec<usize>,
    /// Gods plotting a meddle.
    #[serde(default)]
    pub meddles: Vec<usize>,
}

/// The weather Zeus has in store for one season, rolled a season ahead so Proteus can see it.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Weather {
    /// One entry per 12 x 12-zone storm block, row by row.
    pub storms: Vec<bool>,
    pub heatwave: bool,
    /// Where a dead zone will form under a rotting bloom, if anywhere.
    #[serde(default)]
    pub dead_zone: Option<usize>,
}

/// Aeolus's prevailing wind: upwelling along one half of the map, less on the other.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Wind {
    /// The upwelling coast is the western half (x < width / 2) when true.
    pub west: bool,
    pub strength: f64,
    pub ticks: u32,
}

/// A power the player used that is still working, so the game can show its area until it
/// wears off and say what changed there since.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Cast {
    pub power: Power,
    pub col: usize,
    pub radius: i32,
    pub tick: u64,
    /// The tick the power stops working.
    pub until: u64,
    /// Plankton and grazers (tiers 1 and 2) in the area when it was used.
    pub base: [f64; 2],
}

/// Powers that do more when the sea is ready for them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Combo {
    /// Stir the currents at a new or full moon: the spring tide mixes the water harder.
    TidalChurn,
    /// Seed the waters where a storm has just stirred up the deep: iron meets nitrate and
    /// the water blooms.
    StormBloom,
    /// Stir a patch Triton's conch is already singing to: the song carries on the current,
    /// and the conch plays a season longer.
    TravellingSong,
}

/// The moon's phase, one step per tick through the lunar cycle.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MoonPhase {
    New,
    Waxing,
    Full,
    Waning,
}

/// Poseidon's powers. The first three are there from the start; the rest unlock as the sea
/// fills up (see `unlock` in `powers.ron`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Power {
    EarthShake,
    StirCurrents,
    SeedWaters,
    RaiseSeabed,
    HalcyonDays,
    SpringTide,
    SerpentineVent,
    ShrugShelf,
    AeolusWinds,
    TritonsConch,
    Proteus,
}

impl Power {
    pub const COUNT: usize = 11;
    pub const ALL: [Power; Power::COUNT] = [
        Power::EarthShake,
        Power::StirCurrents,
        Power::SeedWaters,
        Power::RaiseSeabed,
        Power::HalcyonDays,
        Power::SpringTide,
        Power::SerpentineVent,
        Power::ShrugShelf,
        Power::AeolusWinds,
        Power::TritonsConch,
        Power::Proteus,
    ];
    /// The starting powers that the "try every power" challenge asks for.
    pub const BASIC: [Power; 3] = [Power::EarthShake, Power::StirCurrents, Power::SeedWaters];
    pub fn index(self) -> usize {
        self as usize
    }
}

/// A player command, applied at the start of the next tick.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Command {
    pub power: Power,
    pub col: usize,
}

#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum CommandError {
    #[error("not enough Glory ({have:.0} of {need:.0})")]
    NotEnoughGlory { have: f64, need: f64 },
    #[error("still recharging ({ticks} ticks left)")]
    OnCooldown { ticks: u32 },
    #[error("that column is outside the map")]
    OutOfBounds,
    #[error("seeding only works where there is sunlit water")]
    NoSunlitWater,
    #[error("the seabed here is already as high as Poseidon will raise it")]
    AlreadyShallow,
    #[error("that power is still locked")]
    Locked,
    #[error("that power only works in {0:?}")]
    WrongSeason(Season),
    #[error("that power only works at new or full moon")]
    NeedsSpringTide,
    #[error("there is no deeper water next to this spot for the mud to slide into")]
    NoSlope,
    #[error("there is already a vent here")]
    VentHere,
}

/// Which branch the player starts on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Start {
    Vents,
    Seeps,
    OpenOcean,
    Kelp,
    Reef,
    /// Unlocked by the player's first settled whale: starts on a fresh whale carcass.
    WhaleFall,
    /// The polar sea in the far north, starting from ice algae and a spring bloom.
    Polar,
}

/// The whole simulation. Owns no rendering or input state.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Sim {
    #[serde(skip)]
    pub data: GameData,
    pub seed: u64,
    /// The branch the player started on. Picks which of Olympus's challenges apply.
    pub start: Start,
    pub tick: u64,
    pub world: World,
    pub rules: Vec<SpeciesRules>,
    pub glory: f64,
    pub cooldowns: Vec<u32>,
    pub heatwave: bool,
    pub stats: SeasonStats,
    pub local: LocalHistory,
    /// Which goals are done, by index into `data.goals`.
    pub goals_done: Vec<bool>,
    /// Which endgames are won, by index into `data.endgames.endgames`.
    pub endgames_won: Vec<bool>,
    /// Per species: whale biomass that has died naturally but not yet sunk as a carcass.
    pub fall_debt: Vec<f64>,
    /// Which powers have been used at least once, by `Power::index`.
    pub powers_used: Vec<bool>,
    /// How many times each power has been used, by `Power::index`.
    pub power_uses: Vec<u32>,
    /// Which powers are unlocked, by `Power::index`.
    pub unlocked: Vec<bool>,
    /// Zeus's weather for the next season, rolled one season ahead.
    pub forecast: Option<Weather>,
    /// Aeolus's prevailing wind, while it blows.
    pub wind: Option<Wind>,
    /// Visiting gods and the pranks played on them.
    pub olympus: crate::gods::Olympus,
    /// Powers still working, oldest first.
    #[serde(default)]
    pub casts: Vec<Cast>,
    pub rng: ChaCha8Rng,
    /// Population and Glory over time, and the timeline. Saved after the rest of the sim (see
    /// [`Sim::save`]) so saves from before it existed still load.
    #[serde(skip)]
    pub history: crate::history::History,
    #[serde(skip)]
    pub pending: Vec<Command>,
    /// Settled species on their way to a new, empty spot: (spot column, species, good
    /// seasons so far). Not saved: after a load the wait starts again, a few seasons at most.
    #[serde(skip)]
    pub(crate) spreading: Vec<(usize, usize, u32)>,
    #[serde(skip)]
    pub events: Vec<SimEvent>,
    /// Per-species diet, resolved to indices once.
    #[serde(skip)]
    pub(crate) diets: Vec<Vec<(Food, f64)>>,
    /// Cached habitat suitability, `cell * n_species + species`. Rebuilt every tick.
    #[serde(skip)]
    pub(crate) suit: Vec<bool>,
    /// Reused per-tick buffer, so a big map doesn't allocate megabytes every tick.
    #[serde(skip)]
    pub(crate) scratch: Vec<f64>,
    #[serde(skip)]
    pub(crate) feed: FeedBuffers,
    /// Why each species grows or shrinks, for the player (display only, not saved).
    #[serde(skip)]
    pub diag: crate::diag::Diag,
    /// Heat carried by currents and the flow field. Saved after the history (see
    /// [`Sim::save`]) so saves from before it existed still load.
    #[serde(skip)]
    pub flow: crate::flow::Flow,
    /// Season sums for judging when animals leave a patch (not saved).
    #[serde(skip)]
    pub(crate) press: crate::wander::Press,
}

/// Buffers the feeding step keeps between ticks (all zero between uses).
#[derive(Debug, Clone, Default)]
pub(crate) struct FeedBuffers {
    pub demand: Vec<f64>,
    pub det_demand: Vec<f64>,
    pub asks: Vec<Ask>,
}

/// One predator's ask on one food: (predator cell, predator, food, source cell, amount).
pub(crate) type Ask = (usize, usize, Food, usize, f64);

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Food {
    Species(usize),
    Detritus,
    Sulfide,
}

pub const SAVE_VERSION: u32 = 13;

/// The oldest save version that still loads. Version 12 made arrival progress fractional.
pub const OLDEST_SAVE_VERSION: u32 = 13;

#[derive(Serialize)]
struct SaveFileOut<'a> {
    version: u32,
    species_ids: Vec<String>,
    sim: &'a Sim,
    history: &'a crate::history::History,
    flow: &'a crate::flow::Flow,
    /// Bloom dead matter (this season so far, last two seasons), another trailing section.
    bloom: (&'a Vec<f64>, &'a [Vec<f64>; 2]),
}

#[derive(Deserialize)]
struct SaveFile {
    version: u32,
    species_ids: Vec<String>,
    sim: Sim,
    history: crate::history::History,
}

#[derive(Debug, thiserror::Error)]
pub enum SaveError {
    #[error("this save is from a newer version ({0})")]
    TooNew(u32),
    #[error("this save is from an older version ({0}) and can't be loaded")]
    TooOld(u32),
    #[error("the save is damaged: {0}")]
    Corrupt(String),
    #[error("the save's species list does not match the game data")]
    SpeciesMismatch,
}

impl Sim {
    /// Start a new game.
    pub fn new(data: GameData, seed: u64, start: Start) -> Sim {
        let mut rng = ChaCha8Rng::seed_from_u64(seed);
        let n = data.species.len();
        let world = World::generate(&data.world, n, &mut rng);
        let rules = (0..n)
            .map(|_| SpeciesRules {
                state: SpeciesState::Locked,
                attraction: 0.0,
                arrived_tick: 0,
                recolonizing: false,
                collapsed: false,
                last_glory: 0.0,
                surplus_history: [0.0; 2],
                history: Vec::new(),
            })
            .collect();
        let mut sim = Sim {
            seed,
            start,
            tick: 0,
            world,
            rules,
            glory: data.world.starting_glory,
            cooldowns: vec![0; Power::COUNT],
            heatwave: false,
            stats: SeasonStats::default(),
            local: LocalHistory::default(),
            goals_done: Vec::new(),
            endgames_won: Vec::new(),
            fall_debt: Vec::new(),
            powers_used: vec![false; Power::COUNT],
            power_uses: vec![0; Power::COUNT],
            unlocked: vec![false; Power::COUNT],
            forecast: None,
            wind: None,
            olympus: crate::gods::Olympus::default(),
            casts: Vec::new(),
            rng,
            history: Default::default(),
            pending: Vec::new(),
            spreading: Vec::new(),
            events: Vec::new(),
            diets: Vec::new(),
            suit: Vec::new(),
            scratch: Vec::new(),
            feed: FeedBuffers::default(),
            diag: Default::default(),
            press: Default::default(),
            flow: Default::default(),
            data,
        };
        sim.resolve_diets();
        sim.reset_stats();
        match start {
            Start::Vents => {
                let col = sim.world.ridge_column();
                let lifespan =
                    sim.data.world.starting_vent_lifespan_seasons * sim.data.world.ticks_per_season;
                sim.open_vent(col, lifespan);
                sim.environment_step();
                sim.seed_established("sulfur_bacteria");
            }
            Start::Seeps => {
                sim.world.seep_active.iter_mut().for_each(|a| *a = true);
                // Let methane build up first, as it has for thousands of years.
                for _ in 0..8 {
                    sim.environment_step();
                }
                sim.seed_established("methane_archaea");
            }
            Start::OpenOcean => {
                sim.environment_step();
                sim.seed_established("diatoms");
                sim.seed_established("prochlorococcus");
            }
            Start::Kelp => {
                sim.environment_step();
                sim.seed_established("giant_kelp");
                sim.seed_established("sea_lettuce");
            }
            Start::Reef => {
                sim.environment_step();
                sim.seed_established("reef_coral");
                sim.seed_established("turf_algae");
            }
            Start::WhaleFall => {
                let col = sim.world.abyssal_column();
                let size = sim.data.endgames.whale_fall.start_size;
                sim.sink_carcass(col, size);
                // Skip the first weeks: the scavengers are already at work when the game opens.
                for _ in 0..4 {
                    sim.environment_step();
                }
                sim.seed_established("whalefall_bacteria");
            }
            Start::Polar => {
                sim.environment_step();
                sim.seed_established("ice_algae");
                sim.seed_established("phaeocystis");
            }
        }
        // Poseidon's first visit: the home patch starts tended, so the first newcomers can
        // come while the player learns what the powers do.
        let ticks = sim.data.world.home_tend_seasons as u64 * sim.ticks_per_season();
        if ticks > 0 {
            let home = sim.home_col();
            for (c, _) in sim.world.within(home, 2) {
                sim.world.columns[c].tended_ticks = ticks as u32;
            }
        }
        sim.check_unlocks();
        sim.events.clear();
        sim.history = crate::history::History::begin(&sim);
        sim
    }

    /// The start's home zone: the first vent or whale fall, else the zone with the most life.
    pub fn home_col(&self) -> usize {
        let first = self.world.vents.first().map(|v| v.col);
        let first = first.or_else(|| self.world.carcasses.first().map(|c| c.col));
        first.unwrap_or_else(|| {
            let n = self.world.n_species;
            (0..self.world.columns.len())
                .max_by(|&a, &b| {
                    let life = |c: usize| -> f64 {
                        self.world.pop
                            [c * crate::world::SLOTS * n..(c + 1) * crate::world::SLOTS * n]
                            .iter()
                            .sum()
                    };
                    life(a).total_cmp(&life(b))
                })
                .unwrap_or(0)
        })
    }

    pub(crate) fn resolve_diets(&mut self) {
        let ids: Vec<&str> = self.data.species.iter().map(|s| s.id.as_str()).collect();
        self.diets = self
            .data
            .species
            .iter()
            .map(|s| {
                s.diet
                    .iter()
                    .map(|d| {
                        let food = match d.food.as_str() {
                            "detritus" => Food::Detritus,
                            "sulfide" => Food::Sulfide,
                            id => Food::Species(ids.iter().position(|x| *x == id).unwrap()),
                        };
                        (food, d.preference)
                    })
                    .collect()
            })
            .collect();
    }

    pub(crate) fn reset_stats(&mut self) {
        let n = self.data.species.len();
        self.stats = SeasonStats {
            production: vec![0.0; n],
            natural_mortality: vec![0.0; n],
            detritus_produced: 0.0,
            sulfide_produced: 0.0,
            col_production: vec![0.0; self.world.columns.len() * n],
            col_detritus: vec![0.0; self.world.columns.len()],
            col_sulfide: vec![0.0; self.world.columns.len()],
            col_methane: vec![0.0; self.world.columns.len()],
            col_bloom: vec![0.0; self.world.columns.len()],
        };
    }

    pub fn species_index(&self, id: &str) -> Option<usize> {
        self.data.species.iter().position(|s| s.id == id)
    }

    /// Place a species as already established (used for starting species).
    fn seed_established(&mut self, id: &str) {
        let s = self.species_index(id).expect("starting species exists");
        let total = self.data.species[s].founder_biomass * 4.0;
        self.place_founders(s, total, None);
        self.rules[s].state = SpeciesState::Established;
        self.rules[s].history.push(self.world.total(s));
    }

    pub(crate) fn open_vent(&mut self, col: usize, lifespan: u32) {
        self.world.vents.push(Vent {
            col,
            output: 1.0,
            age: 0,
            lifespan,
            active: true,
            warned: false,
            serpentine: false,
        });
        self.world.recompute_vent_distance();
    }

    pub fn ticks_per_season(&self) -> u64 {
        self.data.world.ticks_per_season as u64
    }

    pub fn season(&self) -> Season {
        Season::from_index(((self.tick / self.ticks_per_season()) % 4) as usize)
    }

    pub fn year(&self) -> u32 {
        (self.tick / (self.ticks_per_season() * 4)) as u32 + 1
    }

    /// The moon's phase this tick.
    pub fn moon_phase(&self) -> MoonPhase {
        let l = self.data.world.lunar_ticks.max(1) as u64;
        match (self.tick % l) * 4 / l {
            0 => MoonPhase::New,
            1 => MoonPhase::Waxing,
            2 => MoonPhase::Full,
            _ => MoonPhase::Waning,
        }
    }

    /// New or full moon: sun and moon pull together and the tides run highest.
    pub fn is_spring_tide(&self) -> bool {
        matches!(self.moon_phase(), MoonPhase::New | MoonPhase::Full)
    }

    pub fn is_unlocked(&self, power: Power) -> bool {
        self.unlocked.get(power.index()).copied().unwrap_or(false)
    }

    fn unlock_met(&self, u: &Unlock) -> bool {
        let est = |s: usize| self.rules[s].state == SpeciesState::Established;
        match u {
            Unlock::Start => true,
            Unlock::Goal(id) => self
                .data
                .goals
                .iter()
                .position(|g| &g.id == id)
                .is_some_and(|g| self.goals_done.get(g).copied().unwrap_or(false)),
            Unlock::Tier(t) => {
                (0..self.data.species.len()).any(|s| est(s) && self.data.species[s].tier >= *t)
            }
            Unlock::Species(id) => self.species_index(id).is_some_and(est),
            Unlock::Used(name, n) => Power::ALL
                .iter()
                .find(|p| format!("{p:?}") == *name)
                .is_some_and(|p| self.power_uses.get(p.index()).copied().unwrap_or(0) >= *n),
            Unlock::Any(list) => list.iter().any(|u| self.unlock_met(u)),
        }
    }

    /// Unlock every power whose condition now holds. Unlocks are permanent.
    pub(crate) fn check_unlocks(&mut self) {
        if self.unlocked.len() != Power::COUNT {
            self.unlocked.resize(Power::COUNT, false);
        }
        for p in Power::ALL {
            if !self.unlocked[p.index()] && self.unlock_met(&self.power_def(p).unlock) {
                self.unlocked[p.index()] = true;
                self.events.push(SimEvent::PowerUnlocked { power: p });
            }
        }
    }

    /// Roll the weather for a season without storing it, for tests and probes.
    #[doc(hidden)]
    pub fn roll_weather_for_test(&mut self, season: Season) -> Weather {
        self.roll_weather(season)
    }

    /// Roll Zeus's weather for a season.
    pub(crate) fn roll_weather(&mut self, season: Season) -> Weather {
        let ev = &self.data.events;
        let (hc, sc) = (ev.heatwave_chance, ev.storm_chance);
        let heatwave = season == Season::Summer && self.rng.random_bool(hc);
        let (w, h) = (self.world.width, self.world.height);
        let blocks = w.div_ceil(crate::rules::STORM_BLOCK) * h.div_ceil(crate::rules::STORM_BLOCK);
        let storms = (0..blocks).map(|_| self.rng.random_bool(sc)).collect();
        // A dead zone forms under the bloom that dropped the most dead matter last season,
        // but only where there are animals below the sunlit band for it to suffocate: a
        // warning over empty water asks the player to fix a problem that hurts nothing.
        let warm = season == Season::Summer || season == Season::Autumn;
        let dead_zone = (warm && self.rng.random_bool(ev.dead_zone_chance.clamp(0.0, 1.0)))
            .then(|| {
                let d = &self.local.bloom[1];
                (0..d.len())
                    .filter(|&c| d[c] >= ev.dead_zone_min_detritus)
                    .filter(|&c| self.animals_below(c) >= ev.dead_zone_min_animals)
                    .max_by(|&a, &b| d[a].total_cmp(&d[b]))
            })
            .flatten();
        Weather {
            storms,
            heatwave,
            dead_zone,
        }
    }

    /// Animal biomass below the sunlit band in and around a column: what a dead zone there
    /// would suffocate.
    pub fn animals_below(&self, col: usize) -> f64 {
        let n = self.world.n_species;
        let mut sum = 0.0;
        for (c, _) in self.world.within(col, 1) {
            for slot in 1..crate::world::SLOTS {
                let cell = World::cell_index(c, slot);
                if !self.world.cells[cell].exists {
                    continue;
                }
                for s in 0..n {
                    if self.data.species[s].role != Role::Producer {
                        sum += self.world.pop(cell, s);
                    }
                }
            }
        }
        sum
    }

    /// What Proteus would say right now.
    pub fn prophecy(&self) -> Prophecy {
        let weather = self.forecast.clone().unwrap_or_default();
        let (w, h) = (self.world.width, self.world.height);
        let (bw, bh) = (
            w.div_ceil(crate::rules::STORM_BLOCK),
            h.div_ceil(crate::rules::STORM_BLOCK),
        );
        let soon = 2 * self.data.world.ticks_per_season;
        Prophecy {
            storms: (0..weather.storms.len())
                .filter(|&b| weather.storms[b])
                .map(|b| {
                    let (bx, by) = (b % bw, b / bw);
                    let (x0, y0) = (bx * w / bw, by * h / bh);
                    let (x1, y1) = ((bx + 1) * w / bw, (by + 1) * h / bh);
                    self.world.col_index((x0 + x1) / 2, (y0 + y1) / 2)
                })
                .collect(),
            heatwave: weather.heatwave,
            dead_zone: weather.dead_zone,
            dying_vents: self
                .world
                .vents
                .iter()
                .filter(|v| v.active && !v.serpentine && v.remaining_ticks() <= soon)
                .map(|v| v.col)
                .collect(),
            arrivals: (0..self.data.species.len())
                .filter(|&s| {
                    self.rules[s].state == SpeciesState::Eligible
                        && self.rules[s].attraction + 1.0 >= self.attraction_needed(s) as f64
                })
                .collect(),
            visitors: self.foretold_visitors(),
            meddles: self.olympus.plot.iter().map(|p| p.god).collect(),
        }
    }

    /// Validate and queue a command. It applies at the start of the next tick.
    pub fn queue(&mut self, cmd: Command) -> Result<(), CommandError> {
        self.check_command(&cmd)?;
        self.pending.push(cmd);
        Ok(())
    }

    /// Validate and apply a command right away, so the player sees the result on the click.
    /// Goals are checked straight after, so a challenge it finishes pays out at once.
    pub fn apply_now(&mut self, cmd: Command) -> Result<(), CommandError> {
        self.check_command(&cmd)?;
        let from = self.events.len();
        self.apply_command(cmd);
        self.check_goals();
        self.olympus_step(from, false);
        Ok(())
    }

    /// Remember a power that keeps working after the click. Powers that act at once count
    /// as working for one season, the time their change takes to show in the life there.
    fn note_cast(&mut self, power: Power, col: usize, def: &PowerDef) {
        let radius = match power {
            Power::AeolusWinds | Power::Proteus => return,
            _ => def.radius,
        };
        let ticks = match power {
            Power::EarthShake
            | Power::SerpentineVent
            | Power::RaiseSeabed
            | Power::ShrugShelf
            | Power::SeedWaters => self.ticks_per_season(),
            _ => def.duration_ticks as u64,
        };
        if ticks == 0 {
            return;
        }
        self.casts.retain(|c| !(c.power == power && c.col == col));
        self.casts.push(Cast {
            power,
            col,
            radius,
            tick: self.tick,
            until: self.tick + ticks,
            base: self.life_near(col, radius),
        });
    }

    /// Mark the zones a power touched as tended, so founders may settle there.
    fn tend(&mut self, power: Power, col: usize, radius: i32) {
        let ticks = self.data.world.tend_seasons as u64 * self.ticks_per_season();
        if ticks == 0 || power == Power::Proteus {
            return;
        }
        // Aeolus blows over half the sea, but his gift is felt most where Poseidon pointed.
        let r = if power == Power::AeolusWinds {
            2
        } else {
            radius.max(1)
        };
        for (c, _) in self.world.within(col, r) {
            let t = &mut self.world.columns[c].tended_ticks;
            *t = (*t).max(ticks as u32);
        }
    }

    /// Plankton and grazers (tiers 1 and 2) within `radius` zones of `col`.
    pub fn life_near(&self, col: usize, radius: i32) -> [f64; 2] {
        let n = self.world.n_species;
        let mut out = [0.0; 2];
        for (c, _) in self.world.within(col, radius) {
            for slot in 0..crate::world::SLOTS {
                let cell = World::cell_index(c, slot);
                for s in 0..n {
                    match self.data.species[s].tier {
                        1 => out[0] += self.world.pop(cell, s),
                        2 => out[1] += self.world.pop(cell, s),
                        _ => {}
                    }
                }
            }
        }
        out
    }

    pub fn power_def(&self, power: Power) -> &PowerDef {
        crate::data::power_def(&self.data.powers, power)
    }

    /// Lift the seabed around `col` and open a fresh vent there.
    pub(crate) fn lift_and_open_vent(&mut self, col: usize, radius: i32, magnitude: f64) {
        let (lo, hi) = self.data.world.vent_lifespan_seasons;
        let seasons = self.rng.random_range(lo..=hi);
        for (c, d) in self.world.within(col, radius) {
            let raise = magnitude / (1.0 + d as f64);
            let depth = &mut self.world.columns[c].depth;
            *depth = (*depth - raise).max(30.0);
            self.world.refresh_existence(c);
        }
        self.open_vent(col, seasons * self.data.world.ticks_per_season);
        self.events.push(SimEvent::VentOpened { col });
    }

    /// The deepest column next to `col` that is at least 100 m deeper, if any.
    pub(crate) fn slope_below(&self, col: usize) -> Option<usize> {
        let depth = self.world.columns[col].depth;
        self.world
            .within(col, 1)
            .into_iter()
            .map(|(c, _)| c)
            .filter(|&c| self.world.columns[c].depth > depth + 100.0)
            .max_by(|&a, &b| {
                self.world.columns[a]
                    .depth
                    .total_cmp(&self.world.columns[b].depth)
            })
    }

    pub fn check_command(&self, cmd: &Command) -> Result<(), CommandError> {
        if cmd.col >= self.world.columns.len() {
            return Err(CommandError::OutOfBounds);
        }
        if !self.is_unlocked(cmd.power) {
            return Err(CommandError::Locked);
        }
        let def = self.power_def(cmd.power);
        match def.sky {
            Sky::Any => {}
            Sky::Season(s) if self.season() != s => return Err(CommandError::WrongSeason(s)),
            Sky::Season(_) => {}
            Sky::SpringTide if !self.is_spring_tide() => {
                return Err(CommandError::NeedsSpringTide);
            }
            Sky::SpringTide => {}
        }
        let cd = self.cooldowns[cmd.power.index()];
        if cd > 0 {
            return Err(CommandError::OnCooldown { ticks: cd });
        }
        if self.glory < def.cost {
            return Err(CommandError::NotEnoughGlory {
                have: self.glory,
                need: def.cost,
            });
        }
        if cmd.power == Power::SeedWaters && !self.world.cells[World::cell_index(cmd.col, 0)].exists
        {
            return Err(CommandError::NoSunlitWater);
        }
        if cmd.power == Power::RaiseSeabed
            && self.world.columns[cmd.col].depth <= self.data.powers.raise_seabed_min_depth + 1.0
        {
            return Err(CommandError::AlreadyShallow);
        }
        if cmd.power == Power::ShrugShelf && self.slope_below(cmd.col).is_none() {
            return Err(CommandError::NoSlope);
        }
        if cmd.power == Power::SerpentineVent
            && self
                .world
                .vents
                .iter()
                .any(|v| v.active && v.col == cmd.col)
        {
            return Err(CommandError::VentHere);
        }
        Ok(())
    }

    pub(crate) fn apply_command(&mut self, cmd: Command) {
        if self.check_command(&cmd).is_err() {
            return;
        }
        let def = self.power_def(cmd.power).clone();
        self.glory -= def.cost;
        self.cooldowns[cmd.power.index()] = def.cooldown_ticks;
        self.events.push(SimEvent::PowerUsed {
            power: cmd.power,
            col: cmd.col,
        });
        self.powers_used[cmd.power.index()] = true;
        self.note_cast(cmd.power, cmd.col, &def);
        self.tend(cmd.power, cmd.col, def.radius);
        if let Some(n) = self.power_uses.get_mut(cmd.power.index()) {
            *n += 1;
        }
        match cmd.power {
            Power::EarthShake => {
                if let Some(v) = self
                    .world
                    .vents
                    .iter_mut()
                    .find(|v| v.col == cmd.col && v.active)
                {
                    v.active = false;
                    v.output = 0.0;
                    self.world.recompute_vent_distance();
                    self.events.push(SimEvent::VentSealed { col: cmd.col });
                } else if let Some(i) = self
                    .world
                    .seep_near(cmd.col)
                    .filter(|&i| !self.world.seep_active[i])
                {
                    // Shaking the slope cracks the mud and the methane starts to leak.
                    self.world.seep_active[i] = true;
                    self.events.push(SimEvent::SeepWoken {
                        col: self.world.seeps[i],
                    });
                } else {
                    self.lift_and_open_vent(cmd.col, def.radius, def.magnitude);
                }
            }
            Power::StirCurrents => {
                let pc = self.data.powers.combos.clone();
                let tidal = pc.tidal_churn > 1.0 && self.is_spring_tide();
                let mult = if tidal { pc.tidal_churn } else { 1.0 };
                let song = self
                    .world
                    .within(cmd.col, def.radius)
                    .iter()
                    .any(|&(c, _)| self.world.columns[c].song_ticks > 0);
                let song_more =
                    (pc.travelling_song_ticks > 0 && song).then_some(pc.travelling_song_ticks);
                for (c, _) in self.world.within(cmd.col, def.radius) {
                    let col = &mut self.world.columns[c];
                    col.stir_bonus = def.magnitude * mult;
                    col.stir_ticks = def.duration_ticks;
                    if let Some(more) = song_more {
                        col.song_ticks = col.song_ticks.max(1) + more;
                    }
                }
                if tidal {
                    self.events.push(SimEvent::Combo {
                        combo: Combo::TidalChurn,
                        col: cmd.col,
                    });
                }
                if song_more.is_some() {
                    self.events.push(SimEvent::Combo {
                        combo: Combo::TravellingSong,
                        col: cmd.col,
                    });
                }
            }
            Power::SeedWaters => {
                let pc = self.data.powers.combos.clone();
                let stormy = pc.storm_bloom > 1.0
                    && self
                        .world
                        .within(cmd.col, def.radius)
                        .iter()
                        .any(|&(c, _)| self.world.columns[c].storm_ticks > 0);
                let mult = if stormy { pc.storm_bloom } else { 1.0 };
                for (c, _) in self.world.within(cmd.col, def.radius) {
                    let cell = &mut self.world.cells[World::cell_index(c, 0)];
                    if cell.exists {
                        cell.iron += def.magnitude * 0.1 * mult;
                        cell.silica += def.magnitude * mult;
                    }
                }
                if stormy {
                    self.events.push(SimEvent::Combo {
                        combo: Combo::StormBloom,
                        col: cmd.col,
                    });
                }
            }
            Power::RaiseSeabed => {
                // Lift the seabed toward the light: the center loses `magnitude` of its depth,
                // neighbors half as much. Shallows become room for kelp and coral.
                let floor = self.data.powers.raise_seabed_min_depth;
                for (c, d) in self.world.within(cmd.col, def.radius) {
                    let frac = def.magnitude / (1.0 + d as f64);
                    let depth = &mut self.world.columns[c].depth;
                    if *depth > floor {
                        *depth = (*depth * (1.0 - frac)).max(floor);
                    }
                    self.world.refresh_existence(c);
                }
                self.world.recompute_vent_distance();
            }
            Power::HalcyonDays => {
                // Aeolus calms the winds so Alcyone can nest on the sea.
                for (c, _) in self.world.within(cmd.col, def.radius) {
                    let col = &mut self.world.columns[c];
                    col.calm_ticks = def.duration_ticks;
                    col.storm_ticks = 0;
                }
            }
            Power::SpringTide => {
                // Tides mix shallow shelf water hardest; the open ocean barely notices.
                let deep_share = self.data.powers.spring_tide_deep_share;
                for (c, _) in self.world.within(cmd.col, def.radius) {
                    let shelf = !self.world.cells[World::cell_index(c, 1)].exists;
                    let col = &mut self.world.columns[c];
                    col.tide_bonus = def.magnitude * if shelf { 1.0 } else { deep_share };
                    col.tide_ticks = def.duration_ticks;
                }
            }
            Power::SerpentineVent => {
                // Seawater meets mantle rock and makes hydrogen and warm alkaline water, with
                // no magma at all. Lost City has been venting for over 120,000 years.
                self.world.vents.push(Vent {
                    col: cmd.col,
                    output: def.magnitude,
                    age: 0,
                    lifespan: u32::MAX,
                    active: true,
                    warned: false,
                    serpentine: true,
                });
                self.world.recompute_vent_distance();
                self.events.push(SimEvent::VentOpened { col: cmd.col });
            }
            Power::ShrugShelf => {
                // A turbidity current: shelf mud and everything on it pours downslope.
                if let Some(below) = self.slope_below(cmd.col) {
                    let bury = self.data.powers.shrug_bury_share;
                    let n = self.world.n_species;
                    let floor = World::cell_index(cmd.col, SEAFLOOR);
                    let mut moved = 0.0;
                    for slot in 0..crate::world::SLOTS {
                        let cell = World::cell_index(cmd.col, slot);
                        let d = self.world.cells[cell].detritus * def.magnitude;
                        self.world.cells[cell].detritus -= d;
                        moved += d;
                    }
                    for s in 0..n {
                        let p = self.world.pop_mut(floor, s);
                        let buried = *p * bury;
                        *p -= buried;
                        moved += buried;
                    }
                    self.world.cells[World::cell_index(below, SEAFLOOR)].detritus += moved;
                }
            }
            Power::AeolusWinds => {
                let (x, _) = self.world.col_xy(cmd.col);
                self.wind = Some(Wind {
                    west: x < self.world.width / 2,
                    strength: def.magnitude,
                    ticks: def.duration_ticks,
                });
            }
            Power::TritonsConch => {
                for (c, _) in self.world.within(cmd.col, def.radius) {
                    self.world.columns[c].song_ticks = def.duration_ticks;
                }
            }
            Power::Proteus => {
                if self.forecast.is_none() {
                    let next = Season::from_index(self.season().index() + 1);
                    self.forecast = Some(self.roll_weather(next));
                }
                self.events.push(SimEvent::Prophecy(self.prophecy()));
            }
        }
    }

    /// Advance one tick (one game week).
    pub fn step(&mut self) {
        let from = self.events.len();
        let cmds = std::mem::take(&mut self.pending);
        for c in cmds {
            self.apply_command(c);
        }
        let (first_event, glory) = (self.events.len(), self.glory);
        self.diag.ensure(self.data.species.len());
        self.press_ensure();
        for cd in &mut self.cooldowns {
            *cd = cd.saturating_sub(1);
        }
        self.environment_step();
        self.water_step();
        self.heat_step();
        self.producer_step();
        self.feeding_step();
        self.mortality_step();
        self.movement_step();
        self.wander_travel();
        self.cleanup_step();
        self.tick += 1;
        let now = self.tick;
        self.casts.retain(|c| c.until > now);
        if self.tick.is_multiple_of(self.ticks_per_season()) {
            self.season_end();
        }
        self.arrivals_step();
        self.check_goals();
        self.olympus_step(from, true);
        self.record_history(first_event, glory);
    }

    /// Note this tick's events and Glory in the world's history.
    fn record_history(&mut self, first_event: usize, glory_before: f64) {
        let mut h = std::mem::take(&mut self.history);
        let events = self.events.get(first_event..).unwrap_or(&[]);
        h.observe(self, events, self.glory - glory_before);
        self.history = h;
    }

    /// Advance one tick and report how long each phase took (benchmarks only).
    #[doc(hidden)]
    pub fn step_profiled(&mut self) -> [(&'static str, std::time::Duration); 9] {
        use std::time::Instant;
        let mut out = [("", std::time::Duration::ZERO); 9];
        let mut t = Instant::now();
        let mut lap = |i: usize, name: &'static str, t: &mut Instant| {
            out[i] = (name, t.elapsed());
            *t = Instant::now();
        };
        let from = self.events.len();
        let cmds = std::mem::take(&mut self.pending);
        for c in cmds {
            self.apply_command(c);
        }
        let (first_event, glory) = (self.events.len(), self.glory);
        self.diag.ensure(self.data.species.len());
        self.press_ensure();
        for cd in &mut self.cooldowns {
            *cd = cd.saturating_sub(1);
        }
        lap(0, "commands", &mut t);
        self.environment_step();
        lap(1, "environment", &mut t);
        self.water_step();
        lap(2, "water", &mut t);
        self.producer_step();
        lap(3, "producers", &mut t);
        self.feeding_step();
        lap(4, "feeding", &mut t);
        self.mortality_step();
        lap(5, "mortality", &mut t);
        self.movement_step();
        self.wander_travel();
        lap(6, "movement", &mut t);
        self.cleanup_step();
        self.tick += 1;
        if self.tick.is_multiple_of(self.ticks_per_season()) {
            self.season_end();
        }
        self.arrivals_step();
        lap(7, "season_end", &mut t);
        self.check_goals();
        self.olympus_step(from, true);
        self.record_history(first_event, glory);
        lap(8, "goals", &mut t);
        out
    }

    /// A copy for display, without the per-tick work buffers (which can be tens of MB on a
    /// big map and are rebuilt on the next step anyway).
    pub fn snapshot(&mut self) -> Sim {
        let scratch = std::mem::take(&mut self.scratch);
        let feed = std::mem::take(&mut self.feed);
        let copy = self.clone();
        self.scratch = scratch;
        self.feed = feed;
        copy
    }

    /// Apply queued commands immediately (tests and tools only).
    #[doc(hidden)]
    pub fn apply_pending_for_test(&mut self) {
        let cmds = std::mem::take(&mut self.pending);
        for c in cmds {
            self.apply_command(c);
        }
    }

    /// Advance many ticks.
    pub fn run(&mut self, ticks: u64) {
        for _ in 0..ticks {
            self.step();
        }
    }

    /// Take all events produced since the last call.
    pub fn drain_events(&mut self) -> Vec<SimEvent> {
        std::mem::take(&mut self.events)
    }

    /// Serialize to a compressed save.
    pub fn save(&self) -> Vec<u8> {
        let file = SaveFileOut {
            version: SAVE_VERSION,
            species_ids: self.data.species.iter().map(|s| s.id.clone()).collect(),
            sim: self,
            history: &self.history,
            flow: &self.flow,
            bloom: (&self.stats.col_bloom, &self.local.bloom),
        };
        let raw = postcard::to_allocvec(&file).expect("sim state serializes");
        zstd::encode_all(raw.as_slice(), 3).expect("compression works in memory")
    }

    /// Load a save made by [`Sim::save`], re-attaching game data.
    pub fn load(bytes: &[u8], data: GameData) -> Result<Sim, SaveError> {
        let raw = zstd::decode_all(bytes).map_err(|e| SaveError::Corrupt(e.to_string()))?;
        let corrupt = |e: postcard::Error| SaveError::Corrupt(e.to_string());
        let (version, _) = postcard::take_from_bytes::<u32>(&raw).map_err(corrupt)?;
        if version > SAVE_VERSION {
            return Err(SaveError::TooNew(version));
        }
        if version < OLDEST_SAVE_VERSION {
            return Err(SaveError::TooOld(version));
        }
        let (f, rest): (SaveFile, _) = postcard::take_from_bytes(&raw).map_err(corrupt)?;
        debug_assert_eq!(f.version, version);
        // Heat carried by currents came later, as a trailing section; older saves end here.
        let (flow, rest) = if rest.is_empty() {
            (None, rest)
        } else {
            let (f, rest) =
                postcard::take_from_bytes::<crate::flow::Flow>(rest).map_err(corrupt)?;
            (Some(f), rest)
        };
        // Bloom tallies for dead zones came later still; older saves start them from zero.
        type Bloom = (Vec<f64>, [Vec<f64>; 2]);
        let bloom: Option<Bloom> = if rest.is_empty() {
            None
        } else {
            Some(postcard::from_bytes(rest).map_err(corrupt)?)
        };
        let (species_ids, sim, history) = (f.species_ids, f.sim, Some(f.history));
        let ids: Vec<String> = data.species.iter().map(|s| s.id.clone()).collect();
        if ids != species_ids {
            return Err(SaveError::SpeciesMismatch);
        }
        let mut sim = sim;
        sim.data = data;
        sim.resolve_diets();
        sim.flow = flow.unwrap_or_default();
        let cols = sim.world.columns.len();
        match bloom {
            Some((now, hist)) if now.len() == cols => {
                sim.stats.col_bloom = now;
                sim.local.bloom = hist;
            }
            _ => sim.stats.col_bloom = vec![0.0; cols],
        }
        sim.history = match history {
            Some(h) if h.fits(sim.data.species.len()) => h,
            _ => crate::history::History::catch_up(&sim),
        };
        Ok(sim)
    }

    /// Glory a power costs.
    pub fn power_cost(&self, power: Power) -> f64 {
        self.power_def(power).cost
    }

    /// Is a species allowed in this cell right now? Uses the per-tick cache when present.
    pub fn suitable(&self, cell: usize, s: usize) -> bool {
        let n = self.world.n_species;
        if self.suit.len() == self.world.n_cells() * n {
            return self.suit[cell * n + s];
        }
        self.compute_suitable(cell, s)
    }

    /// Rebuild the suitability cache from the current environment.
    pub(crate) fn rebuild_suitability(&mut self) {
        use rayon::prelude::*;
        let mut v = std::mem::take(&mut self.suit);
        let n = self.world.n_species;
        v.clear();
        v.resize(self.world.n_cells() * n, false);
        // Each cell's row is independent, so rows are filled in parallel.
        let this = &*self;
        v.par_chunks_mut(n.max(1) * 64)
            .enumerate()
            .for_each(|(chunk, rows)| {
                for (k, row) in rows.chunks_mut(n.max(1)).enumerate() {
                    let cell = chunk * 64 + k;
                    if !this.world.cells[cell].exists {
                        continue;
                    }
                    for (s, out) in row.iter_mut().enumerate() {
                        *out = this.compute_suitable(cell, s);
                    }
                }
            });
        self.suit = v;
    }

    fn near_active_seep(&self, col: usize, r: u32) -> bool {
        let (x, y) = self.world.col_xy(col);
        self.world
            .seeps
            .iter()
            .zip(&self.world.seep_active)
            .any(|(&s, &on)| {
                let (sx, sy) = self.world.col_xy(s);
                on && x.abs_diff(sx).max(y.abs_diff(sy)) as u32 <= r
            })
    }

    fn compute_suitable(&self, cell: usize, s: usize) -> bool {
        let env = &self.world.cells[cell];
        if !env.exists {
            return false;
        }
        let def = &self.data.species[s];
        let slot = cell % crate::world::SLOTS;
        let col = cell / crate::world::SLOTS;
        if !def.bands.iter().any(|b| b.index() == slot) {
            return false;
        }
        if env.temperature < def.temp_range.0 || env.temperature > def.temp_range.1 {
            return false;
        }
        if let Some(r) = def.needs_vent_within
            && self.world.vent_distance[col] > r
        {
            return false;
        }
        if let Some(r) = def.needs_seep_within
            && !self.near_active_seep(col, r)
        {
            return false;
        }
        if let Some(r) = def.needs_fall_within
            && self
                .world
                .fall_distance
                .get(col)
                .copied()
                .unwrap_or(u32::MAX)
                > r
        {
            return false;
        }
        if let Some(d) = def.max_depth
            && self.world.columns[col].depth > d
        {
            return false;
        }
        // Light producers need a sunlit cell; seafloor cells deeper than the sunlit zone have none.
        if def.energy == Some(Energy::Light) && slot == SEAFLOOR {
            return false;
        }
        true
    }
}
