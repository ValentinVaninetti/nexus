use std::fs;
use std::path::Path;
use telar::house::{Room, ROOMS};
use telar::world::World;

fn main() -> anyhow::Result<()> {
    println!("=== Continuous integration ===");
    let _crystals = fs::read_to_string(Path::new("../../runs/trace_crystals.json"))?;
    let seed = 4242u64;
    let mut w = World::new(seed);
    for i in 0..20000 {
        let _ = w.seen_from(Room::at(i % ROOMS.len()));
        w.step();
    }
    println!("continuous run done");
    fs::write(Path::new("../../runs/continuous.txt"), b"done\n")?;
    Ok(())
}
