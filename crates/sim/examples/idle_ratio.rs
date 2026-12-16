//! Probe: in an untended sea, how close does each tier's best patch come to drawing founders?
//! Prints, once a year, the best food ratio (supply / what founders need to be drawn) among
//! species still waiting, per tier, and how many species are settled.
//! Usage: cargo run --release -p sim --example idle_ratio -- [start] [years] [size] [data dir]
use sim::*;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let start = match a.get(1).map(|s| s.as_str()).unwrap_or("reef") {
        "vents" => Start::Vents,
        "seeps" => Start::Seeps,
        "open" => Start::OpenOcean,
        "kelp" => Start::Kelp,
        "polar" => Start::Polar,
        _ => Start::Reef,
    };
    let years: u64 = a.get(2).and_then(|s| s.parse().ok()).unwrap_or(8);
    let size: usize = a.get(3).and_then(|s| s.parse().ok()).unwrap_or(48);
    let dir = a.get(4).cloned().unwrap_or("assets/data".into());
    let mut data = data::load_dir(&dir).unwrap();
    data.world.width = size;
    data.world.height = size;
    let mut s = Sim::new(data, 7, start);
    let tps = s.ticks_per_season();
    for y in 1..=years {
        while s.tick < y * 4 * tps {
            s.step();
        }
        let wc = &s.data.world;
        let mut best = [0.0f64; 7];
        let mut est = [0usize; 7];
        for i in 0..s.data.species.len() {
            let def = &s.data.species[i];
            let t = def.tier as usize;
            match s.rules[i].state {
                SpeciesState::Established => est[t] += 1,
                SpeciesState::Eligible => {
                    let m = wc.attraction_multiple * wc.tier_attraction_multiple[t.min(6)];
                    let (sup, _) = s.food_supply_at(i);
                    if sup.is_finite() {
                        let r = sup / (m * s.founder_needs(i)).max(1e-12);
                        best[t] = best[t].max(r);
                    }
                }
                _ => {}
            }
        }
        println!(
            "y{y:2} settled T1 {} T2 {} T3 {} T4 {} | best waiting ratio T2 {:.2} T3 {:.2} T4 {:.2} | glory {:.0} | life {:.0} | surface N {:.2} | max col detritus {:.1}",
            est[1],
            est[2],
            est[3],
            est[4],
            best[2],
            best[3],
            best[4],
            s.glory,
            s.world.totals().iter().sum::<f64>(),
            (0..s.world.columns.len())
                .map(|c| s.world.cells[World::cell_index(c, 0)].nitrate)
                .sum::<f64>()
                / s.world.columns.len() as f64,
            s.local.detritus[1].iter().cloned().fold(0.0, f64::max)
        );
    }
}
