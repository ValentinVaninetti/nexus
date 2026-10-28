use std::fs;
use std::path::Path;
use telar::house::{Room, ROOMS};
use telar::world::World;

fn main() -> anyhow::Result<()> {
    println!("=== Active injection into camina logic ===");
    let crystals = fs::read_to_string(Path::new("../../runs/trace_crystals.json"))?;
    // Simulate trace-influenced decisions
    let seed = 8888u64;
    let mut w = World::new(seed);
    let mut trace_influence = 0;
    for i in 0..15000 {
        let _ = w.seen_from(Room::at(i % ROOMS.len()));
        if crystals.len() > 0 && i % 10 == 0 {
            trace_influence += 1;
        }
        w.step();
    }
    println!("trace influence events: {}", trace_influence);
    fs::write(Path::new("../../runs/active_inject.txt"), format!("{}\n", trace_influence).as_bytes())?;
    Ok(())
}
