//! Probe: do new vents far from the start ever get life?
use sim::*;
fn main() {
    let args: Vec<String> = std::env::args().collect();
    let start = match args.get(1).map(|s| s.as_str()) {
        Some("kelp") => Start::Kelp,
        Some("ocean") => Start::OpenOcean,
        _ => Start::Vents,
    };
    let data = data::load_dir("assets/data").unwrap();
    let mut s = Sim::new(data, 7, start);
    let tps = s.ticks_per_season();
    s.run(tps * 4 * 3); // 3 years to settle
    let w = s.world.width;
    let start_vents: Vec<usize> = s.world.vents.iter().map(|v| v.col).collect();
    println!("map {}x{}, start vents {:?}", w, s.world.height, start_vents.iter().map(|c| (c % w, c / w)).collect::<Vec<_>>());
    // Pick 3 deep columns next to each other, far from any start vent.
    let deep: Vec<usize> = (0..s.world.columns.len())
        .filter(|&c| s.world.columns[c].depth > 2500.0)
        .collect();
    let far = *deep.iter().min_by_key(|&&c| { let (x, y) = (c % w, c / w); x.abs_diff(60) + y.abs_diff(60) }).unwrap();
    let new: Vec<usize> = vec![far, far + 2, far + 2 * w];
    for &c in &new {
        s.glory = 1e6;
        for c in s.cooldowns.iter_mut() { *c = 0; }
        s.apply_now(Command { power: Power::EarthShake, col: c }).ok();
        for _ in 0..1 { s.step(); }
    }
    println!("new vents at {:?}", new.iter().map(|c| (c % w, c / w)).collect::<Vec<_>>());
    let ids: Vec<(usize, String)> = s.data.species.iter().enumerate().filter(|(_, d)| d.branch == defs::Branch::Vents).map(|(i, d)| (i, d.id.clone())).collect();
    for y in 0..=8 {
        let mut here = Vec::new();
        let mut sulf = 0.0;
        for &c in &new {
            sulf += s.world.cells[World::cell_index(c, world::SEAFLOOR)].sulfide;
            for (i, id) in &ids {
                for k in s.world.within(c, 2) {
                    let b = s.world.pop(World::cell_index(k.0, world::SEAFLOOR), *i);
                    if b > 0.01 && !here.contains(id) { here.push(id.clone()); }
                }
            }
        }
        let est: Vec<&String> = ids.iter().filter(|(i, _)| s.rules[*i].state == SpeciesState::Established).map(|x| &x.1).collect();
        println!("year +{y}: sulfide at new vents {:.1}; vent species near new vents {:?}; established anywhere {}", sulf / 3.0, here, est.len());
        s.run(tps * 4);
    }
}
