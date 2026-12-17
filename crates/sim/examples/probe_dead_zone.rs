//! Where dead zones form and why: cargo run -p sim --release --example probe_dead_zone -- [start] [years] [seed]
use sim::{Sim, SimEvent, Start, World, data};
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let start = match a.get(1).map(|s| s.as_str()).unwrap_or("vents") {
        "seeps" => Start::Seeps,
        "open" => Start::OpenOcean,
        "kelp" => Start::Kelp,
        "reef" => Start::Reef,
        "polar" => Start::Polar,
        _ => Start::Vents,
    };
    let years: u64 = a.get(2).and_then(|v| v.parse().ok()).unwrap_or(10);
    let seed: u64 = a.get(3).and_then(|v| v.parse().ok()).unwrap_or(7);
    let d = data::load_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/data")).unwrap();
    let mut s = Sim::new(d, seed, start);
    let tps = s.data.world.ticks_per_season as u64;
    println!(
        "map {}x{} home {:?}",
        s.world.width,
        s.world.height,
        s.world.col_xy(s.home_col())
    );
    for season in 0..years * 4 {
        s.run(tps);
        if std::env::var("DZ_TRACE").is_ok() {
            let det = &s.local.detritus[1];
            let mx = (0..det.len()).max_by(|&x, &y| det[x].total_cmp(&det[y]));
            println!(
                "  after s{season}: forecast dz {:?} max det {:?} tick {}",
                s.forecast
                    .as_ref()
                    .map(|f| f.dead_zone.map(|c| s.world.col_xy(c))),
                mx.map(|c| (s.world.col_xy(c), det[c])),
                s.tick
            );
        }
        for e in s.events.drain(..).collect::<Vec<_>>() {
            match e {
                SimEvent::DeadZoneComing { col } | SimEvent::DeadZone { col } => {
                    let det = &s.local.detritus[1];
                    let mut top: Vec<usize> = (0..det.len()).collect();
                    top.sort_by(|&x, &y| det[y].total_cmp(&det[x]));
                    // what dies there: by slot
                    let slot_det: Vec<f64> = (0..sim::SLOTS)
                        .map(|k| s.world.cells[World::cell_index(col, k)].detritus)
                        .collect();
                    println!(
                        "s{season} {} at {:?} det {:.0} (top3 {:?}) cell detritus by band {:?}",
                        if matches!(e, SimEvent::DeadZone { .. }) {
                            "ZONE "
                        } else {
                            "COMING"
                        },
                        s.world.col_xy(col),
                        det.get(col).copied().unwrap_or(0.0),
                        top.iter()
                            .take(3)
                            .map(|&c| (s.world.col_xy(c), det[c] as i64))
                            .collect::<Vec<_>>(),
                        slot_det.iter().map(|v| *v as i64).collect::<Vec<_>>(),
                    );
                }
                _ => {}
            }
        }
    }
}
