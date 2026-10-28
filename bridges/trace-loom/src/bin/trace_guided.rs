use std::fs;
use std::path::Path;
use telar::house::{Room, ROOMS};
use telar::world::World;

fn main() -> anyhow::Result<()> {
    println!("=== Trace guided decisions ===");
    let _crystals = fs::read_to_string(Path::new("../../runs/trace_crystals.json"))?;
    let seed = 7777u64;
    let mut w = World::new(seed);
    for i in 0..10000 {
        let _ = w.seen_from(Room::at(i % ROOMS.len()));
        w.step();
    }
    println!("trace guided run complete");
    fs::write(Path::new("../../runs/trace_guided.txt"), b"done\n")?;
    Ok(())
}
