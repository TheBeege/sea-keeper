//! Print how warm and cold water from currents spreads: cargo run -p sim --release --example probe_heat -- [size] [years]
use sim::{Sim, Start, World, data};
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let size: usize = a.get(1).and_then(|v| v.parse().ok()).unwrap_or(24);
    let years: u64 = a.get(2).and_then(|v| v.parse().ok()).unwrap_or(3);
    let mut d = data::load_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/data")).unwrap();
    d.world.width = size;
    d.world.height = size;
    let mut s = Sim::new(d, 7, Start::Vents);
    let tps = s.data.world.ticks_per_season as u64;
    s.run(years * 4 * tps);
    for season in 0..4 {
        s.run(tps);
        let w = &s.world;
        let mut lo = (0.0f64, 0);
        let mut hi = (0.0f64, 0);
        for col in 0..w.columns.len() {
            let h = s.heat_anomaly(World::cell_index(col, 0));
            if h < lo.0 {
                lo = (h, col);
            }
            if h > hi.0 {
                hi = (h, col);
            }
        }
        println!(
            "season {season}: surface anomaly min {:.2} at {:?}, max {:.2} at {:?}",
            lo.0,
            w.col_xy(lo.1),
            hi.0,
            w.col_xy(hi.1)
        );
    }
    // A row-by-row picture of the surface anomaly.
    let w = &s.world;
    for y in (0..w.height).step_by((w.height / 24).max(1)) {
        let line: String = (0..w.width)
            .step_by((w.width / 24).max(1))
            .map(|x| {
                let c = y * w.width + x;
                if !w.cells[World::cell_index(c, 0)].exists {
                    return ' ';
                }
                let h = s.heat_anomaly(World::cell_index(c, 0));
                match h {
                    h if h < -1.5 => 'C',
                    h if h < -0.5 => 'c',
                    h if h < 0.5 => '.',
                    h if h < 1.5 => 'w',
                    _ => 'W',
                }
            })
            .collect();
        println!("{line}");
    }
}
