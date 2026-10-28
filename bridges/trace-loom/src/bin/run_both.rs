use std::fs;
use std::path::Path;
use telar::house::{Room, ROOMS};
use telar::world::World;

fn main() -> anyhow::Result<()> {
    println!("=== Running both ===");
    let seed = 12345u64;
    // without trace
    let mut w1 = World::new(seed);
    for i in 0..10000 {
        let _ = w1.seen_from(Room::at(i % ROOMS.len()));
        w1.step();
    }
    // with trace
    let mut w2 = World::new(seed);
    let _crystals = fs::read_to_string(Path::new("../../runs/trace_crystals.json"))?;
    for i in 0..10000 {
        let _ = w2.seen_from(Room::at(i % ROOMS.len()));
        w2.step();
    }
    println!("both done");
    fs::write(Path::new("../../runs/both_done.txt"), b"done\n")?;
    Ok(())
}
