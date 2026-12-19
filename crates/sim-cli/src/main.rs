//! Headless runner: simulate a seed for N years, optionally with a scripted player,
//! print a season log, write CSV, and run scenario checks.
//!
//! Usage: sim-cli [--data DIR] [--seed N] [--years N] [--start vents|seeps|open|kelp|reef]
//!                [--policy none|reasonable|focus] [--size ZONES] [--csv FILE] [--check] [--quiet]
//!                [--mod MOD_FOLDER]...  (each applied in order, as the game does)
//!                [--code XXXX-XXXX-XXXX | --daily YYYY-MM-DD|today]
//!
//! `--code` plays a shared sea code (seed, start and size); `--daily` plays a day's daily sea.
//! A code made with mods (16 characters) should be played with the same `--mod` folders; the
//! run warns when they don't match.

use sim::*;
use std::fmt::Write as _;
use std::time::Instant;

struct Args {
    data: String,
    seed: u64,
    years: u32,
    start: Start,
    policy: String,
    csv: Option<String>,
    check: bool,
    quiet: bool,
    ratios: bool,
    probe: Option<(usize, usize)>,
    /// Map size override (zones per side); the data's size if not given.
    size: Option<usize>,
    /// Mod folders to apply on top of the data, in order.
    mods: Vec<String>,
    /// The sea code being played, if any.
    code: Option<challenge::SeaCode>,
}

fn parse_args() -> Args {
    let mut a = Args {
        data: "assets/data".into(),
        seed: 1,
        years: 10,
        start: Start::Vents,
        policy: "reasonable".into(),
        csv: None,
        check: false,
        quiet: false,
        ratios: false,
        probe: None,
        size: None,
        mods: Vec::new(),
        code: None,
    };
    let argv: Vec<String> = std::env::args().skip(1).collect();
    let mut i = 0;
    while i < argv.len() {
        let next = || argv.get(i + 1).cloned().unwrap_or_default();
        match argv[i].as_str() {
            "--data" => a.data = next(),
            "--seed" => a.seed = next().parse().expect("seed"),
            "--years" => a.years = next().parse().expect("years"),
            "--start" => {
                a.start = match next().as_str() {
                    "seeps" => Start::Seeps,
                    "open" => Start::OpenOcean,
                    "kelp" => Start::Kelp,
                    "reef" => Start::Reef,
                    "whalefall" => Start::WhaleFall,
                    "polar" => Start::Polar,
                    _ => Start::Vents,
                }
            }
            "--policy" => a.policy = next(),
            "--size" => a.size = Some(next().parse().expect("size")),
            "--code" | "--daily" => {
                let code = if argv[i] == "--code" {
                    challenge::SeaCode::decode(&next()).unwrap_or_else(|e| panic!("--code: {e}"))
                } else {
                    challenge::SeaCode::daily(parse_day(&next()))
                };
                a.code = Some(code);
                a.seed = code.seed;
                a.start = code.start;
                a.size = Some(code.size);
            }
            "--csv" => a.csv = Some(next()),
            "--mod" => a.mods.push(next()),
            "--check" => {
                a.check = true;
                i += 1;
                continue;
            }
            "--probe" => {
                let v = next();
                let (x, y) = v.split_once(',').expect("--probe x,y");
                a.probe = Some((x.parse().unwrap(), y.parse().unwrap()));
            }
            "--ratios" => {
                a.ratios = true;
                i += 1;
                continue;
            }
            "--quiet" => {
                a.quiet = true;
                i += 1;
                continue;
            }
            other => panic!("unknown argument {other}"),
        }
        i += 2;
    }
    a
}

/// A day for `--daily`: `today` (UTC) or `YYYY-MM-DD`.
fn parse_day(v: &str) -> i64 {
    if v == "today" {
        let secs = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs() as i64)
            .unwrap_or(0);
        return challenge::day_of(secs);
    }
    let parts: Vec<i64> = v
        .split('-')
        .map(|p| p.parse().expect("--daily YYYY-MM-DD"))
        .collect();
    let [y, m, d] = parts[..] else {
        panic!("--daily YYYY-MM-DD")
    };
    challenge::day_from_date(y as i32, m as u32, d as u32)
}

fn start_branch(start: Start) -> Branch {
    match start {
        Start::Vents => Branch::Vents,
        Start::Seeps => Branch::Seeps,
        Start::OpenOcean => Branch::OpenOcean,
        Start::Kelp => Branch::Kelp,
        Start::Reef => Branch::Reef,
        Start::WhaleFall => Branch::WhaleFall,
        Start::Polar => Branch::Polar,
    }
}

/// Column where the branch's settled species are most crowded.
fn branch_center(sim: &Sim, branch: Branch) -> Option<usize> {
    let members: Vec<usize> = (0..sim.data.species.len())
        .filter(|&s| {
            sim.data.species[s].branch == branch && sim.rules[s].state == SpeciesState::Established
        })
        .collect();
    let mut best: Option<(f64, usize)> = None;
    for col in 0..sim.world.columns.len() {
        let mut t = 0.0;
        for slot in 0..SLOTS {
            let cell = World::cell_index(col, slot);
            for &s in &members {
                t += sim.world.pop(cell, s) / sim.data.species[s].space_cap;
            }
        }
        if t > 0.0 && best.is_none_or(|(b, _)| t > b) {
            best = Some((t, col));
        }
    }
    best.map(|(_, c)| c)
}

/// The next species the player is chasing in their branch: one whose founders are already
/// being drawn in (the furthest along), else the lowest tier not yet settled.
fn next_target(sim: &Sim, branch: Branch) -> Option<usize> {
    let open: Vec<usize> = (0..sim.data.species.len())
        .filter(|&s| {
            sim.data.species[s].branch == branch
                && sim.data.species[s].tier >= 2
                && sim.rules[s].state != SpeciesState::Established
        })
        .collect();
    open.iter()
        .copied()
        .filter(|&s| sim.rules[s].state == SpeciesState::Eligible && sim.rules[s].attraction > 0.0)
        .max_by_key(|&s| (sim.rules[s].attraction as u32, sim.data.species[s].tier))
        .or_else(|| {
            open.iter()
                .copied()
                .min_by_key(|&s| sim.data.species[s].tier)
        })
}

/// A player who sticks to their starting branch: tends the patch where its next species
/// would settle with every power they have, checking in every few ticks.
pub fn focus_policy(sim: &mut Sim, start: Start) {
    if sim.tick % 4 != 1 {
        return;
    }
    let branch = start_branch(start);
    let home = branch_center(sim, branch);
    let center = next_target(sim, branch)
        .map(|s| sim.food_supply_at(s))
        .filter(|&(f, c)| f > 0.0 && f.is_finite() && c > 0)
        .map(|(_, c)| c)
        .or(home)
        .unwrap_or_else(|| sim.world.ridge_column());
    let try_power = |sim: &mut Sim, power: Power, col: usize, keep: f64| {
        sim.glory >= keep + sim.power_cost(power) && sim.queue(Command { power, col }).is_ok()
    };
    // Founders on their way: sing to the patch first.
    if try_power(sim, Power::TritonsConch, center, 0.0) {
        return;
    }
    // Follow the guide's "Flex a little" challenge: try Earth-shake once, on the ridge.
    if !sim.powers_used[Power::EarthShake.index()] {
        let ridge = sim.world.ridge_column();
        let (rx, ry) = sim.world.col_xy(ridge);
        let col = sim.world.col_index(rx, (ry + 3).min(sim.world.height - 1));
        if try_power(sim, Power::EarthShake, col, 0.0) {
            return;
        }
    }
    match start {
        Start::Vents => {
            let active = sim.world.vents.iter().filter(|v| v.active).count();
            if active < 3 {
                let ridge = sim.world.ridge_column();
                let (rx, ry) = sim.world.col_xy(ridge);
                for dy in [2i64, -2, 4, -4, 6, -6] {
                    let y = ry as i64 + dy;
                    if y < 0 || y >= sim.world.height as i64 {
                        continue;
                    }
                    let col = sim.world.col_index(rx, y as usize);
                    if try_power(sim, Power::EarthShake, col, 0.0) {
                        return;
                    }
                }
            }
            if let Some(h) = home
                && try_power(sim, Power::SerpentineVent, h, 0.0)
            {
                return;
            }
        }
        Start::Seeps => {
            if let Some(i) = sim.world.seep_active.iter().position(|&a| !a) {
                let col = sim.world.seeps[i];
                if try_power(sim, Power::EarthShake, col, 0.0) {
                    return;
                }
            }
            // Slide shelf mud down toward the seeps, upslope of the patch.
            for (c, _) in sim.world.within(center, 2) {
                if sim.world.columns[c].depth < sim.world.columns[center].depth
                    && try_power(sim, Power::ShrugShelf, c, 0.0)
                {
                    return;
                }
            }
        }
        Start::OpenOcean => {
            if try_power(sim, Power::AeolusWinds, center, 25.0) {
                return;
            }
        }
        Start::Polar => {
            // The polar bloom runs on winter mixing: blow the winds over it.
            if try_power(sim, Power::AeolusWinds, center, 25.0) {
                return;
            }
        }
        Start::Kelp | Start::Reef | Start::WhaleFall => {
            if sim.glory >= 300.0
                && let Some(col) = shallows_frontier(sim)
                && try_power(sim, Power::RaiseSeabed, col, 0.0)
            {
                return;
            }
        }
    }
    // Save up for the next song once the conch is in hand.
    let keep = if sim.is_unlocked(Power::TritonsConch) {
        sim.power_cost(Power::TritonsConch)
    } else {
        0.0
    };
    for power in [
        Power::HalcyonDays,
        Power::SpringTide,
        Power::StirCurrents,
        Power::SeedWaters,
    ] {
        if try_power(sim, power, center, keep) {
            return;
        }
    }
}

/// A simple "reasonable player": keeps a second vent open, stirs and seeds the sunlit zone.
pub fn reasonable_policy(sim: &mut Sim) {
    if sim.tick % sim.ticks_per_season() != 1 {
        return;
    }
    let active: Vec<usize> = sim
        .world
        .vents
        .iter()
        .filter(|v| v.active)
        .map(|v| v.col)
        .collect();
    // Open vents along the ridge until there are three.
    if active.len() < 3 && sim.glory >= sim.power_cost(Power::EarthShake) {
        let ridge = sim.world.ridge_column();
        let (rx, ry) = sim.world.col_xy(ridge);
        let offsets = [0i64, 2, -2, 4, -4];
        for dy in offsets {
            let y = ry as i64 + dy;
            if y < 0 || y >= sim.world.height as i64 {
                continue;
            }
            let col = sim.world.col_index(rx, y as usize);
            if !sim.world.vents.iter().any(|v| v.col == col && v.active)
                && sim
                    .queue(Command {
                        power: Power::EarthShake,
                        col,
                    })
                    .is_ok()
            {
                return;
            }
        }
    }
    // Tend one patch: the best fish patch once there is one, else the middle of the map.
    // Rotate between the open-ocean fish patch, the kelp coast and the reef.
    let focus =
        ["anchovy", "sea_otter", "giant_triton"][(sim.tick / sim.ticks_per_season()) as usize % 3];
    let center = sim
        .species_index(focus)
        .map(|i| sim.food_supply_at(i))
        .filter(|&(f, _)| f > 0.0)
        .map(|(_, c)| c)
        .unwrap_or_else(|| {
            sim.world
                .col_index(sim.world.width / 3, sim.world.height / 2)
        });
    // With three vents going, wake the cold seeps one by one.
    if active.len() >= 3
        && let Some(i) = sim.world.seep_active.iter().position(|&a| !a)
        && sim
            .queue(Command {
                power: Power::EarthShake,
                col: sim.world.seeps[i],
            })
            .is_ok()
    {
        return;
    }
    // Late game: spend spare Glory lifting the seabed next to kelp or coral, to grow the shallows.
    if sim.glory >= 300.0
        && let Some(col) = shallows_frontier(sim)
        && sim
            .queue(Command {
                power: Power::RaiseSeabed,
                col,
            })
            .is_ok()
    {
        return;
    }
    // Newer powers, once unlocked: shield the patch in winter, sing to it, ride spring tides.
    for power in [Power::HalcyonDays, Power::TritonsConch, Power::SpringTide] {
        if sim.glory >= 100.0 + sim.power_cost(power)
            && sim.queue(Command { power, col: center }).is_ok()
        {
            return;
        }
    }
    let reserve = if active.len() < 3 {
        sim.power_cost(Power::EarthShake)
    } else {
        0.0
    };
    for power in [Power::StirCurrents, Power::SeedWaters] {
        if sim.glory >= reserve + sim.power_cost(power)
            && sim.queue(Command { power, col: center }).is_ok()
        {
            return;
        }
    }
}

/// A deeper column right next to kelp or coral, where raising the seabed would add habitat.
fn shallows_frontier(sim: &Sim) -> Option<usize> {
    let builders: Vec<usize> = ["giant_kelp", "reef_coral"]
        .iter()
        .filter_map(|id| sim.species_index(id))
        .collect();
    let mut best: Option<(f64, usize)> = None;
    for col in 0..sim.world.columns.len() {
        let depth = sim.world.columns[col].depth;
        if !(45.0..800.0).contains(&depth) {
            continue;
        }
        let near: f64 = sim
            .world
            .within(col, 1)
            .into_iter()
            .map(|(c, _)| {
                let cell = World::cell_index(c, 0);
                builders
                    .iter()
                    .map(|&b| sim.world.pop(cell, b))
                    .sum::<f64>()
            })
            .sum();
        if near > 0.0 && best.is_none_or(|(n, _)| near > n) {
            best = Some((near, col));
        }
    }
    best.map(|(_, c)| c)
}

const PROBE: [&str; 8] = [
    "diatoms",
    "coccolithophores",
    "dinoflagellates",
    "prochlorococcus",
    "copepods",
    "krill",
    "anchovy",
    "sardine",
];

fn state_char(s: SpeciesState) -> char {
    match s {
        SpeciesState::Locked => '.',
        SpeciesState::Eligible => 'e',
        SpeciesState::Establishing { .. } => '+',
        SpeciesState::Established => '#',
        SpeciesState::Cooldown { .. } => 'x',
    }
}

fn main() {
    let args = parse_args();
    let data = data::load_dir(&args.data).unwrap_or_else(|e| {
        eprintln!("data error: {e}");
        std::process::exit(2);
    });
    if let Some(m) = args
        .mods
        .iter()
        .find(|m| !std::path::Path::new(m).join(mods::MANIFEST).is_file())
    {
        eprintln!("{m} is not a mod folder (no {})", mods::MANIFEST);
        std::process::exit(2);
    }
    let mods: Vec<(String, std::path::PathBuf)> =
        args.mods.iter().map(|m| (m.clone(), m.into())).collect();
    let (data, outcomes) = mods::apply_all(data, &mods);
    for ((id, _), outcome) in mods.iter().zip(outcomes) {
        if let mods::Outcome::Failed(e) = outcome {
            eprintln!("mod {id}: {e}");
            std::process::exit(2);
        }
    }
    if let Some(code) = args.code {
        // The code as this run's mods make it, and whether they match the code's.
        let print = mods::fingerprint(&mods);
        eprintln!("sea code {}", code.with_mods(print).encode());
        if code.mods_match(print) != challenge::ModsMatch::Same {
            eprintln!("warning: the code was made with other mods, so this sea differs from it");
        }
    }
    let names: Vec<String> = data.species.iter().map(|s| s.id.clone()).collect();
    let mut data = data;
    if let Some(n) = args.size {
        data.world.width = n;
        data.world.height = n;
    }
    let mut sim = Sim::new(data, args.seed, args.start);
    let tps = sim.ticks_per_season();
    let total_ticks = args.years as u64 * 4 * tps;

    let mut csv = String::from("tick,year,season,glory");
    for n in &names {
        let _ = write!(csv, ",{n}");
    }
    csv.push('\n');

    let mut first_arrival: Option<u64> = None;
    // Tier 4+ species and the tick each first established.
    let mut est_at: Vec<(usize, u64)> = Vec::new();
    let mut unlocks: Vec<(Power, u64)> = Vec::new();
    let mut goals_done: Vec<(usize, u64)> = Vec::new();
    let mut first_t3 = [None::<u64>; Branch::ALL.len()];
    // first_est[branch][tier]
    let mut first_est = [[None::<u64>; sim::TIERS]; Branch::ALL.len()];
    let mut probe_acc = [0.0f64; 8];
    let mut glory_spent = 0.0;
    let mut glory_by_year: Vec<f64> = Vec::new();
    let mut powers_used = 0u32;
    // Groups on the move: left, arrived, starved, share kept by those that arrived.
    let mut wander = (0u32, 0u32, 0u32, 0.0f64);
    let mut sunlit_by_season: Vec<[f64; 4]> = Vec::new();
    let mut max_cell_ratio: f64 = 0.0;
    let mut sim_time = std::time::Duration::ZERO;

    while sim.tick < total_ticks {
        if args.policy == "reasonable" {
            reasonable_policy(&mut sim);
        } else if args.policy == "focus" {
            focus_policy(&mut sim, args.start);
        } else if let Some(xy) = args.policy.strip_prefix("tend:") {
            // Experiment: tend one patch with every power but earth-shake, Glory permitting.
            let (x, y) = xy.split_once(',').expect("tend:x,y");
            let col = sim.world.col_index(x.parse().unwrap(), y.parse().unwrap());
            sim.glory = sim.glory.max(1000.0);
            for power in [Power::StirCurrents, Power::SeedWaters] {
                let _ = sim.queue(Command { power, col });
            }
        }
        let t0 = Instant::now();
        sim.step();
        sim_time += t0.elapsed();
        for ev in sim.drain_events() {
            match &ev {
                SimEvent::Arrived { .. } if first_arrival.is_none() => {
                    first_arrival = Some(sim.tick)
                }
                SimEvent::Established { species } => {
                    let def = &sim.data.species[*species];
                    let b = def.branch.index();
                    let t = (def.tier as usize).min(sim::TIERS - 1);
                    if def.tier >= 4 && !est_at.iter().any(|(s, _)| s == species) {
                        est_at.push((*species, sim.tick));
                    }
                    if first_est[b][t].is_none() {
                        first_est[b][t] = Some(sim.tick);
                    }
                    if def.tier == 3 && first_t3[b].is_none() {
                        first_t3[b] = Some(sim.tick);
                    }
                }
                SimEvent::PowerUsed { power, .. } => {
                    glory_spent += sim.power_cost(*power);
                    powers_used += 1;
                }
                SimEvent::PowerUnlocked { power } => unlocks.push((*power, sim.tick)),
                SimEvent::GoalCompleted { goal } => goals_done.push((*goal, sim.tick)),
                SimEvent::Wandering { .. } => wander.0 += 1,
                SimEvent::WanderArrived { kept, .. } => {
                    wander.1 += 1;
                    wander.3 += *kept as f64;
                }
                SimEvent::WanderLost { .. } => wander.2 += 1,
                _ => {}
            }
            if !args.quiet {
                match &ev {
                    SimEvent::SeasonStarted { .. } => {}
                    SimEvent::Arrived { species, .. }
                    | SimEvent::Established { species }
                    | SimEvent::FailedToEstablish { species }
                    | SimEvent::Collapsed { species, .. }
                    | SimEvent::Recolonizing { species } => {
                        println!("  t{:5} {:?} {}", sim.tick, ev_name(&ev), names[*species])
                    }
                    other => println!("  t{:5} {other:?}", sim.tick),
                }
            }
        }
        // Track sunlit producer totals per season for the bloom check.
        let year = ((sim.tick - 1) / (4 * tps)) as usize;
        if sunlit_by_season.len() <= year {
            sunlit_by_season.push([0.0; 4]);
        }
        let si = sim.season().index();
        let producers: f64 = (0..names.len())
            .filter(|&s| {
                sim.data.species[s].energy == Some(Energy::Light)
                    && sim.data.species[s].branch == Branch::OpenOcean // phytoplankton only
            })
            .map(|s| {
                // Temperate (northern) half only: the tropics have no strong spring bloom.
                let half = sim.world.width * (sim.world.height / 2);
                (0..half)
                    .map(|c| sim.world.pop(World::cell_index(c, 0), s))
                    .sum::<f64>()
            })
            .sum();
        sunlit_by_season[year][si] = sunlit_by_season[year][si].max(producers);

        for s in 0..names.len() {
            let cap = sim.data.species[s].space_cap;
            if matches!(
                sim.data.species[s].role,
                Role::Producer | Role::SymbiontHost
            ) {
                for c in 0..sim.world.n_cells() {
                    max_cell_ratio = max_cell_ratio.max(sim.world.pop(c, s) / cap);
                }
            }
        }

        if sim.tick.is_multiple_of(tps) {
            let _ = write!(
                csv,
                "{},{},{:?},{:.1}",
                sim.tick,
                sim.year(),
                sim.season(),
                sim.glory
            );
            for s in 0..names.len() {
                let _ = write!(csv, ",{:.3}", sim.world.total(s));
            }
            csv.push('\n');
            if sim.tick.is_multiple_of(4 * tps) {
                glory_by_year.push(sim.glory + glory_spent);
            }
            if let Some((x, y)) = args.probe {
                let center = sim.world.col_index(x, y);
                let n = names.len();
                for (k, sp) in PROBE.iter().enumerate() {
                    let s = sim.species_index(sp).unwrap();
                    probe_acc[k] += sim
                        .world
                        .within(center, 2)
                        .iter()
                        .map(|&(c, _)| {
                            sim.local.production[1]
                                .get(c * n + s)
                                .copied()
                                .unwrap_or(0.0)
                        })
                        .sum::<f64>();
                }
            }
            if args.probe.is_some() && sim.tick.is_multiple_of(4 * tps) {
                let mut line = String::new();
                for (k, sp) in PROBE.iter().enumerate() {
                    let _ = write!(line, "{sp}={:.0} ", probe_acc[k]);
                }
                probe_acc = [0.0; 8];
                println!("year {:3} patch production: {line}", sim.year() - 1);
            }
            if false {
                let (x, y) = args.probe.unwrap();
                let center = sim.world.col_index(x, y);
                let n = names.len();
                let mut line = String::new();
                for sp in ["diatoms", "copepods", "krill", "anchovy", "sardine"] {
                    let s = sim.species_index(sp).unwrap();
                    let p: f64 = sim
                        .world
                        .within(center, 2)
                        .iter()
                        .map(|&(c, _)| {
                            sim.local.production[1]
                                .get(c * n + s)
                                .copied()
                                .unwrap_or(0.0)
                        })
                        .sum();
                    let _ = write!(line, "{sp}={p:.0} ");
                }
                println!("year {:3} patch production: {line}", sim.year() - 1);
            }
            if args.ratios && sim.tick.is_multiple_of(4 * tps) && sim.year() % 2 == 1 {
                let mut line = String::new();
                for (s, n) in names.iter().enumerate() {
                    if sim.data.species[s].tier >= 2 {
                        let r = sim.food_supply(s) / sim.founder_needs(s).max(1e-12);
                        let _ = write!(line, "{n}={r:.0} ");
                    }
                }
                println!("year {:3} ratios: {line}", sim.year() - 1);
            }
            if !args.quiet && sim.tick.is_multiple_of(4 * tps) {
                let states: String = sim.rules.iter().map(|r| state_char(r.state)).collect();
                println!(
                    "year {:3} glory {:7.0} states [{}] vents {}",
                    sim.year() - 1,
                    sim.glory,
                    states,
                    sim.world.vents.iter().filter(|v| v.active).count()
                );
                let mut line = String::new();
                for (s, n) in names.iter().enumerate() {
                    let t = sim.world.total(s);
                    if t > 0.0 {
                        let _ = write!(line, "{n}={t:.0} ");
                    }
                }
                println!("    {line}");
            }
        }
    }
    let elapsed = sim_time;
    if let Some(path) = &args.csv {
        std::fs::write(path, csv).expect("write csv");
    }
    println!(
        "ran {} years in {:.2}s ({:.1} ms/year); established {}/{}",
        args.years,
        elapsed.as_secs_f64(),
        elapsed.as_secs_f64() * 1000.0 / args.years as f64,
        sim.established_count(),
        names.len()
    );
    println!(
        "first arrival: {:?} ticks; first T3 established: vents {:?}, open ocean {:?} (ticks)",
        first_arrival, first_t3[0], first_t3[2]
    );

    let spt = sim.data.world.seconds_per_tick;
    let fmt = |t: Option<u64>| match t {
        Some(t) => format!("{:.0}min", t as f64 * spt / 60.0),
        None => "never".into(),
    };
    for (b, name) in ["vents", "seeps", "open", "kelp", "reef", "whale", "polar"]
        .iter()
        .enumerate()
    {
        println!(
            "{name:>6}: first established T1 {} | T2 {} | T3 {} | T4 {} | T5 {} | T6 {}  (at 1x)",
            fmt(first_est[b][1]),
            fmt(first_est[b][2]),
            fmt(first_est[b][3]),
            fmt(first_est[b][4]),
            fmt(first_est[b][5]),
            fmt(first_est[b][6])
        );
    }
    let big: Vec<String> = est_at
        .iter()
        .map(|&(s, t)| {
            let d = &sim.data.species[s];
            format!("{} T{} {}", d.id, d.tier, fmt(Some(t)))
        })
        .collect();
    println!("tier 4+ established: {}", big.join(", "));
    if std::env::var("SIM_WHY").is_ok() {
        for s in 0..sim.data.species.len() {
            let d = &sim.data.species[s];
            if d.tier < 4 {
                continue;
            }
            println!(
                "  {:>20} T{} {:?} total {:.2} supply {:.2} needs {:.2}",
                d.id,
                d.tier,
                sim.rules[s].state,
                sim.world.totals()[s],
                sim.food_supply(s),
                sim.attraction_threshold(s)
            );
        }
    }
    let per_season = |y: usize| {
        let a = glory_by_year
            .get(y.saturating_sub(1))
            .copied()
            .unwrap_or(0.0);
        let b = glory_by_year.get(y).copied().unwrap_or(a);
        (b - a) / 4.0
    };
    println!(
        "glory income per season: year 2 {:.0}, year 10 {:.0}, year 20 {:.0}, year 35 {:.0}",
        per_season(2),
        per_season(10),
        per_season(20),
        per_season(35)
    );
    println!(
        "glory: spent {glory_spent:.0} on {powers_used} powers, balance {:.0} at the end",
        sim.glory
    );
    println!(
        "wandering: {} groups left, {} arrived (kept {:.0}% on average), {} starved on the way",
        wander.0,
        wander.1,
        100.0 * wander.3 / wander.1.max(1) as f64,
        wander.2
    );
    let unlocked: Vec<String> = unlocks
        .iter()
        .map(|(p, t)| format!("{p:?} {:.0}min", *t as f64 * spt / 60.0))
        .collect();
    println!("powers unlocked: {}", unlocked.join(", "));
    let goals: Vec<String> = goals_done
        .iter()
        .map(|(g, t)| format!("{} {:.0}min", sim.data.goals[*g].id, *t as f64 * spt / 60.0))
        .collect();
    println!(
        "challenges done {}/{}: {}",
        goals.len(),
        sim.data.goals.len(),
        goals.join(", ")
    );

    if args.check {
        let mut failures = Vec::new();
        let years_with_spring_peak = sunlit_by_season
            .iter()
            .skip(1)
            .filter(|y| y[0] >= y[1] && y[0] >= y[2] && y[0] >= y[3] && y[0] > 0.0)
            .count();
        let counted = sunlit_by_season.len().saturating_sub(1).max(1);
        println!("spring bloom peaks: {years_with_spring_peak}/{counted} years");
        // Player stirring changes the seasons on purpose, so only judge the bloom without a player.
        // Temperate seas also get autumn blooms in some years, so spring must win 70% of years.
        if args.policy == "none" && (years_with_spring_peak as f64) < 0.7 * counted as f64 {
            failures.push("spring bloom does not dominate".to_string());
        }
        if max_cell_ratio > 1.1 {
            failures.push(format!("cell exceeded space cap: {max_cell_ratio:.2}x"));
        }
        // Pacing targets count seasons, not real minutes, so a change to seconds_per_tick
        // (the real-time pace) doesn't move them. They were set when a season took 52 s.
        let seasons = |t: u64| t as f64 / sim.ticks_per_season().max(1) as f64;
        if args.policy == "none" {
            // Life follows Poseidon's hand: a sea nobody tends never gains a species.
            if sim.data.world.tend_seasons > 0
                && let Some(t) = first_arrival
            {
                failures.push(format!("founders came to an untended sea at tick {t}"));
            }
        } else if first_arrival.is_none_or(|t| seasons(t) > 12.0) {
            failures.push(format!("first arrival too late: {first_arrival:?}"));
        }
        // Pacing (design target): with a reasonable player, the first T3 settles after
        // 29-104 seasons, and T2 before that. Only judged on runs long enough to see it.
        if args.policy == "reasonable" && seasons(total_ticks) >= 138.0 {
            let t3 = first_est.iter().filter_map(|b| b[3]).min();
            match t3 {
                Some(t) if (29.0..=104.0).contains(&seasons(t)) => {}
                other => failures.push(format!(
                    "first T3 outside 29-104 seasons: {:?}",
                    other.map(seasons)
                )),
            }
        }
        let ms_per_year = elapsed.as_secs_f64() * 1000.0 / args.years as f64;
        // 200 ms a year on the classic 24 x 24 map, scaled by the number of zones.
        let budget = 200.0 * (sim.world.columns.len() as f64 / 576.0).max(1.0);
        if ms_per_year > budget {
            failures.push(format!("too slow: {ms_per_year:.1} ms per year"));
        }
        if failures.is_empty() {
            println!("CHECKS PASSED");
        } else {
            for f in &failures {
                println!("CHECK FAILED: {f}");
            }
            std::process::exit(1);
        }
    }
}

fn ev_name(ev: &SimEvent) -> &'static str {
    match ev {
        SimEvent::Arrived { .. } => "arrived",
        SimEvent::Established { .. } => "ESTABLISHED",
        SimEvent::FailedToEstablish { .. } => "failed",
        SimEvent::Collapsed { .. } => "collapsed",
        SimEvent::Recolonizing { .. } => "wiped out",
        _ => "",
    }
}
