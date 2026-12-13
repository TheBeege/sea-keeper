//! Benchmark: tick cost by phase on a populated map.
//! Usage: cargo run --release -p sim --example bench_map -- DATA_DIR [YEARS]
use sim::*;
use std::time::{Duration, Instant};
fn main() {
    let args: Vec<String> = std::env::args().collect();
    let dir = args.get(1).cloned().unwrap_or("assets/data".into());
    let years: u64 = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(4);
    let data = data::load_dir(&dir).unwrap();
    let mut s = Sim::new(data, 1, Start::Vents);
    // Fill the map: seed every species everywhere it can live, so the cost is the worst case.
    let n = s.data.species.len();
    for cell in 0..s.world.n_cells() {
        for sp in 0..n {
            if s.suitable(cell, sp) {
                *s.world.pop_mut(cell, sp) = 1.0;
            }
        }
    }
    let tps = s.ticks_per_season() * 4;
    s.run(tps); // settle one year
    let mut sums = [Duration::ZERO; 9];
    let mut names = [""; 9];
    let mut worst = Duration::ZERO;
    let ticks = tps * years;
    for _ in 0..ticks {
        let t0 = Instant::now();
        let p = s.step_profiled();
        worst = worst.max(t0.elapsed());
        for (i, (nm, d)) in p.iter().enumerate() {
            sums[i] += *d;
            names[i] = nm;
        }
        s.drain_events();
    }
    let total: Duration = sums.iter().sum();
    let live = s.world.pop.iter().filter(|&&v| v > 0.0).count();
    println!(
        "map {}x{} cols={} pop_slots={} live={} | mean {:.2} ms/tick, worst {:.2} ms",
        s.world.width,
        s.world.height,
        s.world.columns.len(),
        s.world.pop.len(),
        live,
        total.as_secs_f64() * 1000.0 / ticks as f64,
        worst.as_secs_f64() * 1000.0
    );
    for i in 0..9 {
        println!(
            "  {:12} {:7.2} ms",
            names[i],
            sums[i].as_secs_f64() * 1000.0 / ticks as f64
        );
    }
    let t0 = Instant::now();
    let bytes = s.save();
    println!(
        "  save: {:.1} ms, {} KB",
        t0.elapsed().as_secs_f64() * 1000.0,
        bytes.len() / 1024
    );
}
