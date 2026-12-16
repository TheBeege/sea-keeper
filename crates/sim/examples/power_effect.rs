//! Probe: how much does one power use change the sea? Runs twin seas with and without it.
//! Usage: cargo run --release -p sim --example power_effect -- [reef|open|vents|seeps|kelp] [years]
use sim::*;
fn life_col(s: &Sim) -> usize {
    let n = s.world.n_species;
    (0..s.world.columns.len())
        .max_by(|&a, &b| {
            let l =
                |c: usize| -> f64 { s.world.pop[c * SLOTS * n..(c + 1) * SLOTS * n].iter().sum() };
            l(a).total_cmp(&l(b))
        })
        .unwrap()
}
fn local(s: &Sim, col: usize, r: i32) -> Vec<f64> {
    let n = s.world.n_species;
    let mut v = vec![0.0; n];
    for (c, _) in s.world.within(col, r) {
        for slot in 0..SLOTS {
            let cell = World::cell_index(c, slot);
            for (sp, x) in v.iter_mut().enumerate() {
                *x += s.world.pop(cell, sp);
            }
        }
    }
    v
}
fn by_tier(s: &Sim, v: &[f64]) -> [f64; 7] {
    let mut t = [0.0; 7];
    for (i, x) in v.iter().enumerate() {
        t[s.data.species[i].tier as usize] += x;
    }
    t
}
fn main() {
    let args: Vec<String> = std::env::args().collect();
    let start = match args.get(1).map(|s| s.as_str()).unwrap_or("reef") {
        "vents" => Start::Vents,
        "seeps" => Start::Seeps,
        "open" => Start::OpenOcean,
        "kelp" => Start::Kelp,
        _ => Start::Reef,
    };
    let years: u64 = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(2);
    let data = data::load_dir("assets/data").unwrap();
    let mut base = Sim::new(data, 7, start);
    let tps = base.ticks_per_season();
    while base.tick < years * 4 * tps {
        base.step();
    }
    let col = life_col(&base);
    println!(
        "start {:?} year {years} col {col} glory {:.0}",
        start, base.glory
    );
    for power in [
        Power::StirCurrents,
        Power::SeedWaters,
        Power::TritonsConch,
        Power::EarthShake,
    ] {
        let mut a = base.clone();
        let mut b = base.clone();
        a.glory = 500.0;
        b.glory = 500.0;
        if let Err(e) = a.apply_now(Command { power, col }) {
            println!("{power:?}: {e:?}");
            continue;
        }
        let mut line = format!("{power:?}:");
        for seasons in [1u64, 2, 4, 8] {
            while b.tick < base.tick + seasons * tps {
                a.step();
                b.step();
            }
            let (la, lb) = (
                by_tier(&a, &local(&a, col, 3)),
                by_tier(&b, &local(&b, col, 3)),
            );
            let (ga, gb) = (
                by_tier(&a, &a.world.totals()),
                by_tier(&b, &b.world.totals()),
            );
            let pct = |x: f64, y: f64| {
                if y > 1e-9 {
                    100.0 * (x - y) / y
                } else if x > 1e-9 {
                    f64::INFINITY
                } else {
                    0.0
                }
            };
            line += &format!("\n  +{seasons}s local%:");
            for t in 0..5 {
                line += &format!(" T{t} {:+.1}", pct(la[t], lb[t]));
            }
            line += "  world%:";
            for t in 0..5 {
                line += &format!(" T{t} {:+.1}", pct(ga[t], gb[t]));
            }
            line += &format!(
                "  glory {:+.1}",
                (a.glory + a.power_def(power).cost) - b.glory
            );
            let est = |s: &Sim| {
                s.rules
                    .iter()
                    .filter(|r| r.state == sim::SpeciesState::Established)
                    .count()
            };
            line += &format!("  est {} vs {}", est(&a), est(&b));
        }
        println!("{line}");
    }
}
