//! Data definitions loaded from `assets/data/*.ron`.
//!
//! Every tuning number in the game lives in these structs. Nothing here
//! should be hard-coded elsewhere.

use serde::{Deserialize, Serialize};

/// Which starting branch a species belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Branch {
    Vents,
    Seeps,
    OpenOcean,
    Kelp,
    Reef,
    /// Unlocked after the player's first settled whale: life on a sunken carcass.
    WhaleFall,
    /// The frozen north: sea ice, ice algae, Arctic cod, seals, narwhals and bowheads.
    Polar,
}

/// The roads branches merge into from tier 4 up. Each ends in its own endgame.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Route {
    Deep,
    OpenWater,
    Coastal,
    /// The polar seas keep to themselves: their big animals need the ice.
    Polar,
}

impl Route {
    pub const ALL: [Route; 4] = [Route::Deep, Route::OpenWater, Route::Coastal, Route::Polar];
    /// The three routes the orca capstone asks for (the polar seas are a side trip).
    pub const CLASSIC: [Route; 3] = [Route::Deep, Route::OpenWater, Route::Coastal];
}

impl Branch {
    /// Every branch, including whale fall and the polar seas.
    pub const ALL: [Branch; 7] = [
        Branch::Vents,
        Branch::Seeps,
        Branch::OpenOcean,
        Branch::Kelp,
        Branch::Reef,
        Branch::WhaleFall,
        Branch::Polar,
    ];
    /// The five original branches (the "Five gardens" challenge counts these).
    pub const CLASSIC: [Branch; 5] = [
        Branch::Vents,
        Branch::Seeps,
        Branch::OpenOcean,
        Branch::Kelp,
        Branch::Reef,
    ];

    /// The route this branch joins from tier 4 up.
    pub fn route(self) -> Route {
        match self {
            Branch::Vents | Branch::Seeps | Branch::WhaleFall => Route::Deep,
            Branch::OpenOcean => Route::OpenWater,
            Branch::Polar => Route::Polar,
            Branch::Kelp | Branch::Reef => Route::Coastal,
        }
    }

    pub fn index(self) -> usize {
        self as usize
    }

    /// One-letter tag used in the codex.
    pub fn letter(self) -> char {
        match self {
            Branch::Vents => 'V',
            Branch::Seeps => 'S',
            Branch::OpenOcean => 'O',
            Branch::Kelp => 'K',
            Branch::Reef => 'R',
            Branch::WhaleFall => 'W',
            Branch::Polar => 'P',
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Branch::Vents => "vents",
            Branch::Seeps => "cold seeps",
            Branch::OpenOcean => "open ocean",
            Branch::Kelp => "kelp forest",
            Branch::Reef => "coral reef",
            Branch::WhaleFall => "whale fall",
            Branch::Polar => "polar seas",
        }
    }
}

/// How a species gets its energy.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Role {
    /// Grows on light or sulfide plus nutrients.
    Producer,
    /// Hosts symbiotic bacteria; grows on sulfide without eating.
    SymbiontHost,
    /// Eats other species and/or detritus.
    Consumer,
}

/// Energy source for producers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Energy {
    Light,
    Sulfide,
    /// Methane leaking from cold seeps.
    Methane,
}

/// Dissolved nutrients tracked per cell.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Nutrient {
    Nitrate,
    Iron,
    Silica,
}

/// Depth slots in a column. `Seafloor` is the bottom cell of every column.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Band {
    Sunlit,
    Twilight,
    Midnight,
    Abyss,
    Seafloor,
}

impl Band {
    pub const ALL: [Band; 5] = [
        Band::Sunlit,
        Band::Twilight,
        Band::Midnight,
        Band::Abyss,
        Band::Seafloor,
    ];
    pub const WATER: [Band; 4] = [Band::Sunlit, Band::Twilight, Band::Midnight, Band::Abyss];

    pub fn index(self) -> usize {
        self as usize
    }

    pub fn from_index(i: usize) -> Band {
        Band::ALL[i]
    }

    /// Top and bottom depth in meters for water bands.
    pub fn depth_range(self) -> (f64, f64) {
        match self {
            Band::Sunlit => (0.0, 200.0),
            Band::Twilight => (200.0, 1000.0),
            Band::Midnight => (1000.0, 4000.0),
            Band::Abyss => (4000.0, 11000.0),
            Band::Seafloor => (0.0, 11000.0),
        }
    }
}

/// The four seasons. A season is `ticks_per_season` ticks long.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Season {
    Spring,
    Summer,
    Autumn,
    Winter,
}

impl Season {
    pub const ALL: [Season; 4] = [
        Season::Spring,
        Season::Summer,
        Season::Autumn,
        Season::Winter,
    ];
    pub fn index(self) -> usize {
        self as usize
    }
    pub fn from_index(i: usize) -> Season {
        Season::ALL[i % 4]
    }
}

/// How a species moves between cells.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum Movement {
    /// Carried by currents.
    Drifter,
    /// Swims toward better feeding.
    Swimmer,
    /// Adults never move; releases larvae in breeding seasons.
    Sessile { larval_share: f64 },
    /// Lives in its band but also feeds in the band above.
    Migrator,
    /// Lives in its band, swims toward food like a swimmer, and dives to feed in every band
    /// below it in the same column (whales, seals, deep squid). Prey below is reachable at
    /// `WorldConfig::diver_reach`.
    Diver,
}

/// One entry of a diet list.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DietItem {
    /// A species id, or `detritus`, or `sulfide`.
    pub food: String,
    pub preference: f64,
}

/// A producer's requirement for one nutrient.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NutrientNeed {
    pub nutrient: Nutrient,
    /// Half-saturation constant.
    pub k: f64,
    /// Nutrient used per unit of new biomass.
    pub stoich: f64,
}

/// One species. See the technical design, section 8.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SpeciesDef {
    pub id: String,
    pub name: String,
    pub branch: Branch,
    pub tier: u8,
    pub role: Role,
    #[serde(default)]
    pub energy: Option<Energy>,
    #[serde(default)]
    pub needs: Vec<NutrientNeed>,
    /// Max growth per tick for producers and symbiont hosts.
    #[serde(default)]
    pub mu: f64,
    /// Half-saturation for light or sulfide.
    #[serde(default)]
    pub k_energy: f64,
    /// Crowding cap per cell for producers and hosts.
    #[serde(default = "default_space_cap")]
    pub space_cap: f64,
    #[serde(default)]
    pub diet: Vec<DietItem>,
    #[serde(default)]
    pub attack: f64,
    #[serde(default)]
    pub handling: f64,
    /// Share of eaten food (or sulfide) that becomes new biomass.
    pub efficiency: f64,
    /// Natural mortality per tick.
    pub mortality: f64,
    /// Crowding mortality coefficient (q).
    pub crowding: f64,
    pub bands: Vec<Band>,
    pub temp_range: (f64, f64),
    #[serde(default)]
    pub needs_vent_within: Option<u32>,
    /// Only lives within this many columns of a leaking cold seep.
    #[serde(default)]
    pub needs_seep_within: Option<u32>,
    /// Only lives within this many columns of a whale fall that is still feeding the seafloor.
    #[serde(default)]
    pub needs_fall_within: Option<u32>,
    /// Only lives where the seafloor is at most this deep (meters).
    #[serde(default)]
    pub max_depth: Option<f64>,
    pub movement: Movement,
    pub body_mass_g: f64,
    pub breeding_seasons: Vec<Season>,
    pub off_season_factor: f64,
    /// Minimum viable population (total biomass).
    pub mvp: f64,
    /// How many animals make up the minimum viable population. Only the player sees this:
    /// it turns biomass into a headcount on screen, and the sim never reads it. Left out, it
    /// is worked out from `body_mass_g` (see `SpeciesDef::mvp_headcount`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mvp_count: Option<f64>,
    pub founder_biomass: f64,
    pub establish_seasons: u32,
    /// How much food this species wants before it comes, as a multiple of the usual
    /// threshold (1.0 = usual). Light-fed producers have no food to wait for; for them it
    /// slows (above 1) or speeds (below 1) the wait instead. When unset, each species gets its
    /// own fixed value between 0.7 and 1.4 from its id, so species don't move in step.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attraction: Option<f64>,
    pub glory: f64,
    pub fact: String,
    /// Draw this species like another one (that species' id). New species from mods have no
    /// art of their own; without this they show as a faint haze.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub looks_like: Option<String>,
}

impl SpeciesDef {
    /// Whether the player sees this species as a count of animals. Producers (plankton,
    /// algae, kelp, coral) and microbes show as how much of their room they fill instead.
    pub fn counted(&self) -> bool {
        self.role != Role::Producer && self.body_mass_g >= 1e-4
    }

    /// Animals in the minimum viable population: `mvp_count`, or else a number that falls
    /// with body size (about 50 blue whales, 300 great whites, 24,000 anchovies, 1.2
    /// million copepods), rounded to two figures.
    pub fn mvp_headcount(&self) -> f64 {
        let n = self
            .mvp_count
            .unwrap_or_else(|| 50.0 * (1e8 / self.body_mass_g.max(1e-6)).powf(0.4));
        two_figures(n.max(1.0))
    }

    /// Biomass of one animal, in sim units. `None` for species shown as coverage.
    pub fn biomass_per_head(&self) -> Option<f64> {
        self.counted().then(|| self.mvp / self.mvp_headcount())
    }

    /// How many animals this much biomass is. `None` for species shown as coverage.
    pub fn headcount(&self, biomass: f64) -> Option<f64> {
        self.biomass_per_head().map(|h| biomass / h)
    }
}

/// `n` rounded to two significant figures (1234 -> 1200, 57.6 -> 58).
fn two_figures(n: f64) -> f64 {
    if n < 100.0 {
        return n.round();
    }
    let step = 10f64.powi(n.log10().floor() as i32 - 1);
    (n / step).round() * step
}

fn default_space_cap() -> f64 {
    200.0
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SpeciesFile {
    pub species: Vec<SpeciesDef>,
}

/// Map and physics constants.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct WorldConfig {
    pub width: usize,
    pub height: usize,
    pub ticks_per_season: u32,
    /// Deep-water nutrient baselines that deep bands relax toward.
    pub deep_nitrate: f64,
    pub deep_iron: f64,
    pub deep_silica: f64,
    /// Starting sunlit nutrients.
    pub surface_nitrate: f64,
    pub surface_iron: f64,
    pub surface_silica: f64,
    pub deep_relax_rate: f64,
    pub upwelling_base: f64,
    pub upwelling_flux: f64,
    pub detritus_sink: f64,
    pub remineralization: f64,
    pub detritus_from_feeding: f64,
    pub sulfide_decay: f64,
    pub sulfide_neighbor_share: f64,
    pub plume_share: f64,
    pub vent_iron: f64,
    pub vent_heat_center: f64,
    pub vent_heat_neighbor: f64,
    pub current_speed: f64,
    /// Share of a cell's heat anomaly (warm or cold water brought by currents) lost to the
    /// air each tick.
    #[serde(default)]
    pub heat_relax: f64,
    /// How strongly upwelling above the normal seasonal stirring chills the surface, per unit
    /// of extra upwelling and degree of difference with the water below.
    #[serde(default)]
    pub upwelling_chill: f64,
    /// Largest heat anomaly, in degrees C, either way. Keeps small maps (where each zone spans
    /// more latitude) from building fierce warm and cold tongues.
    #[serde(default)]
    pub heat_max: f64,
    pub swim_share: f64,
    pub unsuitable_death: f64,
    pub extinction_floor: f64,
    pub max_eaten_share: f64,
    /// Share of a prey's space cap in each cell that predators can't reach (cracks, burrows,
    /// mats too thin to graze). Keeps founders from wiping out a small prey pool.
    #[serde(default)]
    pub prey_refuge: f64,
    pub migrator_reach: f64,
    pub larval_radius: i32,
    pub band_temperature: [f64; 4],
    pub vent_lifespan_seasons: (u32, u32),
    pub starting_vent_lifespan_seasons: u32,
    pub vent_wane_seasons: u32,
    pub sulfide_per_output: f64,
    pub glory_tithe: f64,
    pub glory_per_species: f64,
    pub glory_health_mvp_multiple: f64,
    pub collapse_penalty: f64,
    pub attraction_multiple: f64,
    pub attraction_seasons: u32,
    pub failure_cooldown_seasons: u32,
    pub starting_glory: f64,
    /// Sunlit-water temperature offset at the north edge and the south edge of the map (C).
    /// Twilight water gets half of it.
    #[serde(default)]
    pub latitude_temp: (f64, f64),
    /// How strongly upwelling on the shallow shelf draws on offshore deep water (0 = none).
    #[serde(default)]
    pub coastal_upwelling: f64,
    /// Real seconds per tick at 1x speed (presentation pacing; the sim itself is tick-based).
    #[serde(default = "one")]
    pub seconds_per_tick: f64,
    /// Radius (in columns) of the patch founders look at when deciding to come.
    #[serde(default = "two")]
    pub attraction_radius: i32,
    /// Extra attraction multiple per tier (index = tier). Higher tiers need a bigger prey base.
    #[serde(default = "ones")]
    pub tier_attraction_multiple: [f64; TIERS],
    /// Seasons of sustained surplus needed before founders arrive (index = tier).
    /// Falls back to `attraction_seasons` where zero.
    #[serde(default)]
    pub tier_attraction_seasons: [u32; TIERS],
    /// Ticks between arrival checks for one species. Each species is checked on its own beat
    /// within that stride, so arrivals land at any time, not only when a season ends.
    #[serde(default = "four")]
    pub attraction_check_ticks: u32,
    /// How a patch's richness sets the pace of the wait. A patch with just enough food counts
    /// three quarters of a season per season; one with this many times the food counts one
    /// and a half.
    /// Species reaching the same prey at once still arrive at different times.
    #[serde(default = "twenty")]
    pub attraction_rich_ratio: f64,
    /// Seasons of good food a settled species needs before it reaches a new, empty vent, seep or
    /// whale fall (index = tier). Like real vent larvae, they come on deep currents.
    #[serde(default = "spread_default")]
    pub spread_seasons: [u32; TIERS],
    /// Animals (tier 2 and up) wait one more season for every this many columns between the
    /// new spot and their nearest population. Microbes are everywhere in deep water and skip it.
    #[serde(default = "spread_zones_default")]
    pub spread_zones_per_season: u32,
    /// Most extra seasons the distance can add.
    #[serde(default = "four")]
    pub spread_max_distance_seasons: u32,
    /// Methane a cold seep leaks into its seafloor cell per tick (neighbors get a third).
    /// Seeps never die: slow and steady, unlike vents.
    #[serde(default)]
    pub seep_methane: f64,
    /// Share of methane lost per tick (escapes or is eaten by free-living microbes).
    #[serde(default)]
    pub methane_decay: f64,
    /// Sulfide released per unit of methane that methane-eating producers use. In real
    /// sediments, archaea and sulfate-reducing bacteria turn methane into sulfide together.
    #[serde(default)]
    pub methane_to_sulfide: f64,
    /// Share of the prey in deeper bands of its column that a diver can reach per tick.
    #[serde(default)]
    pub diver_reach: f64,
    /// Species of this tier and above need a species of the tier below settled first
    /// (0 = no gate).
    #[serde(default)]
    pub tier_gate: u8,
    /// New founders only settle in a patch Poseidon has worked within this many seasons: each
    /// power marks the zones it touches. 0 turns the rule off (life comes on its own).
    #[serde(default)]
    pub tend_seasons: u32,
    /// Seasons the start's home patch counts as tended when a game begins, so the first life
    /// arrives while the player learns the powers.
    #[serde(default)]
    pub home_tend_seasons: u32,
    /// The polar sea along the north edge. `None` keeps the classic map's climate.
    #[serde(default)]
    pub polar: Option<PolarConfig>,
    /// Ticks in one lunar cycle (new, waxing, full, waning). A tick is about a week and a
    /// real lunar month is 29.5 days, so 4.
    #[serde(default = "four")]
    pub lunar_ticks: u32,
    /// Animals leaving hungry, crowded or dangerous patches in groups.
    #[serde(default)]
    pub wander: crate::wander::WanderConfig,
}

/// The polar sea in the far north: cold water, sea ice and long winter nights.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PolarConfig {
    /// Share of the map's height, from the north edge, that the polar sea reaches into.
    pub rows: f64,
    /// Share of those rows that are fully polar; the rest blend into the temperate sea.
    pub core: f64,
    /// Yearly mean sunlit temperature in the polar core (C).
    pub surface_temp: f64,
    /// Share of the normal seasonal swing the polar surface gets (sea ice buffers it).
    pub season_swing: f64,
    /// Twilight water temperature in the core (C). Real Arctic water warms a little below the
    /// cold surface layer, where Atlantic water slides in underneath.
    pub twilight_temp: f64,
    /// Sea ice covers a zone while its surface water is at or below this temperature (C).
    pub ice_temp: f64,
    /// Share of sunlight that gets through sea ice and its snow.
    pub ice_light: f64,
    /// Share of winter light lost in the core to the polar night.
    pub polar_night: f64,
    /// Extra mixing in autumn and winter, when forming ice squeezes out sinking brine.
    #[serde(default)]
    pub freeze_mixing: f64,
    /// A shallow shelf sea in the polar north-west, where walruses dig for clams: its depth (m)
    /// and how far east it reaches (share of the map's width).
    pub shelf_depth: f64,
    pub shelf_width: f64,
}

/// Seawater freezes at about -1.8 C, so open water never gets colder.
pub const SEAWATER_FREEZING: f64 = -1.8;

fn four() -> u32 {
    4
}

/// Tiers 0 (energy) to 6 (apex).
pub const TIERS: usize = 7;

fn one() -> f64 {
    1.0
}

fn two() -> i32 {
    2
}

fn twenty() -> f64 {
    20.0
}

fn spread_default() -> [u32; TIERS] {
    [1, 1, 2, 3, 4, 4, 4]
}

fn spread_zones_default() -> u32 {
    15
}

fn ones() -> [f64; TIERS] {
    [1.0; TIERS]
}

/// Season modifiers, indexed Spring, Summer, Autumn, Winter.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct SeasonsConfig {
    pub light: [f64; 4],
    pub mixing: [f64; 4],
    pub surface_temp_offset: [f64; 4],
}

/// What it takes to unlock a power.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum Unlock {
    /// Available from the first second.
    #[default]
    Start,
    /// This Olympus challenge (by goal id) is done.
    Goal(String),
    /// Any species of this tier has been established.
    Tier(u8),
    /// This species has been established.
    Species(String),
    /// This power (by name, e.g. "StirCurrents") used at least this many times.
    Used(String, u32),
    /// Any one of these.
    Any(Vec<Unlock>),
}

/// When in the sky's calendar a power can be used.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Sky {
    /// Any time.
    #[default]
    Any,
    /// Only in this season.
    Season(Season),
    /// Only at new or full moon, when the sun and moon line up.
    SpringTide,
}

/// One power's tuning.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct PowerDef {
    /// How the power is unlocked. Once unlocked it stays unlocked.
    #[serde(default)]
    pub unlock: Unlock,
    /// When it can be used.
    #[serde(default)]
    pub sky: Sky,
    pub cost: f64,
    /// Cooldown in ticks.
    pub cooldown_ticks: u32,
    pub radius: i32,
    /// Power-specific magnitude (upwelling bonus, nutrient amount, seafloor raise in m).
    pub magnitude: f64,
    /// Duration in ticks for lasting effects.
    pub duration_ticks: u32,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct PowersConfig {
    pub earth_shake: PowerDef,
    pub stir_currents: PowerDef,
    pub seed_waters: PowerDef,
    #[serde(default)]
    pub raise_seabed: PowerDef,
    #[serde(default)]
    pub halcyon_days: PowerDef,
    #[serde(default)]
    pub spring_tide: PowerDef,
    #[serde(default)]
    pub serpentine_vent: PowerDef,
    #[serde(default)]
    pub shrug_shelf: PowerDef,
    #[serde(default)]
    pub aeolus_winds: PowerDef,
    #[serde(default)]
    pub tritons_conch: PowerDef,
    #[serde(default)]
    pub proteus: PowerDef,
    /// Share of the seafloor life on the slipping shelf that the mudslide buries.
    #[serde(default)]
    pub shrug_bury_share: f64,
    /// A spring tide stirs shelf columns fully, deep columns by this share.
    #[serde(default)]
    pub spring_tide_deep_share: f64,
    /// Raise the seabed never lifts a column shallower than this (meters).
    #[serde(default = "default_raise_min")]
    pub raise_seabed_min_depth: f64,
    /// Powers that do more at the right moment.
    #[serde(default)]
    pub combos: ComboConfig,
}

/// How much more a power does when it lands at the right moment (1 or 0 turns one off).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ComboConfig {
    /// Stir's upwelling is multiplied by this at a new or full moon.
    #[serde(default)]
    pub tidal_churn: f64,
    /// Seed's iron and silica are multiplied by this in a zone a storm is stirring.
    #[serde(default)]
    pub storm_bloom: f64,
    /// Stirring a patch the conch sings to keeps the song going this many ticks longer.
    #[serde(default)]
    pub travelling_song_ticks: u32,
}

fn default_raise_min() -> f64 {
    8.0
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct EventsConfig {
    /// Chance per season per map quarter.
    pub storm_chance: f64,
    pub storm_mixing: f64,
    pub storm_clarity: f64,
    pub storm_ticks: u32,
    /// Chance per summer.
    pub heatwave_chance: f64,
    pub heatwave_temp: f64,
    /// Degrees the surface cools per unit of upwelling Poseidon adds (Stir, Spring tide):
    /// cold deep water rising takes the edge off a heat wave.
    #[serde(default)]
    pub upwelling_cooling: f64,
    /// Chance per summer and autumn of a dead zone under last season's richest bloom.
    #[serde(default)]
    pub dead_zone_chance: f64,
    /// How long a dead zone lasts unless the water is stirred.
    #[serde(default)]
    pub dead_zone_ticks: u32,
    /// Share of the animals below the sunlit band that die each tick in a dead zone.
    #[serde(default)]
    pub dead_zone_death: f64,
    /// A bloom needs this much dead matter sinking from it in a season to start a dead zone.
    #[serde(default)]
    pub dead_zone_min_detritus: f64,
    /// Animal biomass below the sunlit band (in a 3x3 patch) a dead zone needs to threaten.
    #[serde(default)]
    pub dead_zone_min_animals: f64,
}

/// Everything the sim needs, loaded together.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct GameData {
    pub species: Vec<SpeciesDef>,
    pub world: WorldConfig,
    pub seasons: SeasonsConfig,
    pub powers: PowersConfig,
    pub events: EventsConfig,
    pub goals: Vec<crate::goals::GoalDef>,
    /// Endgames, whale falls and laurels (`endgames.ron`).
    #[serde(default)]
    pub endgames: crate::endgame::EndgamesFile,
    /// Profile-wide achievements (`achievements.ron`).
    #[serde(default)]
    pub achievements: Vec<crate::achievements::AchievementDef>,
    /// Visiting gods and the pranks played on them (`gods.ron`).
    #[serde(default)]
    pub gods: crate::gods::GodsFile,
}
