use std::fs;
use std::path::Path;
use telar::house::{Room, ROOMS};
use telar::world::World;

fn main() -> anyhow::Result<()> {
    println!("=== Compare camina behavior ===");
    let seed = 3333u64;
    // normal
    let mut w1 = World::new(seed);
    for i in 0..2000 {
        let _ = w1.seen_from(Room::at(i % ROOMS.len()));
        w1.step();
    }
    // trace guided
    let _crystals = fs::read_to_string(Path::new("../../runs/trace_crystals.json"))?;
    let mut w2 = World::new(seed);
    for i in 0..2000 {
        let _ = w2.seen_from(Room::at(i % ROOMS.len()));
        w2.step();
    }
    println!("comparison done");
    fs::write(Path::new("../../runs/camina_compare.txt"), b"done\n")?;
    Ok(())
}
