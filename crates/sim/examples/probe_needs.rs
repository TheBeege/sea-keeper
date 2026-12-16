//! Print how each species is doing (needs, losses, cause) after a few years.
//! `cargo run -p sim --release --example probe_needs -- kelp 40`
use sim::*;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let start = match args.get(1).map(String::as_str).unwrap_or("kelp") {
        "reef" => Start::Reef,
        "vents" => Start::Vents,
        "seeps" => Start::Seeps,
        "open" => Start::OpenOcean,
        "polar" => Start::Polar,
        _ => Start::Kelp,
    };
    let seasons: u64 = args.get(2).and_then(|a| a.parse().ok()).unwrap_or(40);
    let data = data::load_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/data")).unwrap();
    let mut s = Sim::new(data, 7, start);
    let tps = s.ticks_per_season() as u64;
    for _ in 0..seasons * tps {
        s.step();
        for e in s.drain_events() {
            match e {
                SimEvent::Collapsed { .. } | SimEvent::Shrinking { .. } => {
                    println!("t{} {:?}", s.tick / tps, e)
                }
                _ => {}
            }
        }
    }
    for sp in 0..s.data.species.len() {
        if s.world.total(sp) <= 0.0 {
            continue;
        }
        let Some(r) = s.report(sp) else { continue };
        println!(
            "\n{} total {:.1} mvp {} trend {:?} left {:?} gained {:.1} cause {:?}",
            s.data.species[sp].id,
            s.world.total(sp),
            s.data.species[sp].mvp,
            r.trend.map(|t| (t * 100.0).round()),
            r.seasons_left,
            r.gained,
            r.cause
        );
        println!(
            "  losses {:?}",
            r.losses
                .iter()
                .map(|(c, v)| (
                    c.map(|c| match c {
                        Cause::Eaten(p) => format!("eaten:{}", s.data.species[p].id),
                        c => format!("{c:?}"),
                    })
                    .unwrap_or("age".into()),
                    v.round()
                ))
                .collect::<Vec<_>>()
        );
        println!(
            "  needs {:?} temp {:.1}",
            r.needs
                .iter()
                .map(|(n, v)| (format!("{n:?}"), (v * 100.0).round()))
                .collect::<Vec<_>>(),
            r.temp
        );
    }
}
