//! Debug helper: watch the reef corner.
use sim::*;
fn main() {
    let data = data::load_dir("assets/data").unwrap();
    let mut s = Sim::new(data, 1, Start::Reef);
    let coral = s.species_index("reef_coral").unwrap();
    let turf = s.species_index("turf_algae").unwrap();
    for t in 0..120 {
        if t % 6 == 0 {
            let cells: Vec<usize> = (0..s.world.columns.len())
                .map(|c| World::cell_index(c, 0))
                .filter(|&c| s.world.pop(c, coral) > 0.0)
                .collect();
            let suit = (0..s.world.columns.len())
                .filter(|&c| s.suitable(World::cell_index(c, 0), coral))
                .count();
            let (n, tmp): (f64, f64) = cells.iter().fold((0.0, 0.0), |a, &c| {
                (
                    a.0 + s.world.cells[c].nitrate,
                    a.1 + s.world.cells[c].temperature,
                )
            });
            let k = cells.len().max(1) as f64;
            println!(
                "t{t:3} {:?} coral={:.0} turf={:.0} cells={} suitable={} N={:.2} T={:.1}",
                s.season(),
                s.world.total(coral),
                s.world.total(turf),
                cells.len(),
                suit,
                n / k,
                tmp / k
            );
        }
        s.step();
    }
}
