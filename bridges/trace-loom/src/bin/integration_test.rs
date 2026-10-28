use std::fs;
use std::path::Path;
use telar::house::{Room, ROOMS};
use telar::world::World;

fn main() -> anyhow::Result<()> {
    println!("=== Integration test ===");
    // Test with trace crystals loaded
    let crystals = fs::read_to_string(Path::new("../../runs/trace_crystals.json"))?;
    println!("loaded {} bytes of trace knowledge", crystals.len());
    // Run loom simulation
    let mut w = World::new(777);
    for i in 0..2000 {
        let _ = w.seen_from(Room::at(i % ROOMS.len()));
        w.step();
    }
    println!("integration test complete");
    fs::write(Path::new("../../runs/integration.txt"), b"ok\n")?;
    Ok(())
}
