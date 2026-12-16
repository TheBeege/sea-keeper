//! Probe: how fast do vent species reach vents Poseidon opens far from the start, and does a
//! tight cluster of vents hold more life than one alone?
//!
//! cargo run -p sim --release --example probe_new_vents -- [vents|kelp] [1|3]
use sim::*;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let start = match args.get(1).map(|s| s.as_str()) {
        Some("kelp") => Start::Kelp,
        _ => Start::Vents,
    };
    let count: usize = args.get(2).and_then(|a| a.parse().ok()).unwrap_or(3);
    let data = data::load_dir("assets/data").unwrap();
    let mut s = Sim::new(data, 7, start);
    let tps = s.ticks_per_season();
    s.run(tps * 4 * 3);
    let w = s.world.width;
    let deep: Vec<usize> = (0..s.world.columns.len())
        .filter(|&c| s.world.columns[c].depth > 2500.0)
        .collect();
    let far = *deep
        .iter()
        .min_by_key(|&&c| (c % w).abs_diff(60) + (c / w).abs_diff(60))
        .unwrap();
    // A tight cluster: the vent and its east and south neighbours.
    let new: Vec<usize> = [far, far + 1, far + w].into_iter().take(count).collect();
    for &c in &new {
        s.glory = 1e6;
        for cd in s.cooldowns.iter_mut() {
            *cd = 0;
        }
        s.apply_now(Command {
            power: Power::EarthShake,
            col: c,
        })
        .ok();
    }
    s.drain_events();
    let t0 = s.tick;
    let ids: Vec<(usize, String)> = s
        .data
        .species
        .iter()
        .enumerate()
        .filter(|(_, d)| d.branch == Branch::Vents)
        .map(|(i, d)| (i, d.id.clone()))
        .collect();
    println!(
        "{count} new vent(s) at {:?}",
        new.iter().map(|c| (c % w, c / w)).collect::<Vec<_>>()
    );
    for _ in 0..tps * 4 * 5 {
        s.step();
        for ev in s.drain_events() {
            if let SimEvent::Spread { species, col } = ev {
                println!(
                    "  season {:2}: {} reached ({}, {})",
                    (s.tick - t0) / tps,
                    s.data.species[species].id,
                    col % w,
                    col / w
                );
            }
        }
    }
    let mut here = Vec::new();
    let mut biomass = 0.0;
    for (i, id) in &ids {
        let mut b = 0.0;
        for &c in &new {
            for (k, _) in s.world.within(c, 2) {
                b += s.world.pop(World::cell_index(k, SEAFLOOR), *i);
            }
        }
        if b > 0.01 {
            here.push(id.clone());
            biomass += b;
        }
    }
    let temps: Vec<String> = new
        .iter()
        .map(|&c| {
            format!(
                "{:.0}",
                s.world.cells[World::cell_index(c, SEAFLOOR)].temperature
            )
        })
        .collect();
    println!(
        "after 5 years: {} vent species, biomass {:.0}, vent floor temps {:?} C\n  {:?}",
        here.len(),
        biomass,
        temps,
        here
    );
}
