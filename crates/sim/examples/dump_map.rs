//! Print a map's depths (one row per line) for previews: dump_map DATA_DIR SEED
use sim::*;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let data = data::load_dir(&a[1]).unwrap();
    let s = Sim::new(data, a[2].parse().unwrap(), Start::Vents);
    let w = &s.world;
    println!(
        "{} {} seeps {:?} vents {:?}",
        w.width,
        w.height,
        w.seeps,
        w.vents.iter().map(|v| v.col).collect::<Vec<_>>()
    );
    for y in 0..w.height {
        let row: Vec<String> = (0..w.width)
            .map(|x| format!("{:.0}", w.columns[w.col_index(x, y)].depth))
            .collect();
        println!("{}", row.join(","));
    }
}
