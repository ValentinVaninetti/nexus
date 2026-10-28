use std::fs;
use std::path::Path;
use telar::house::{Room, ROOMS};
use telar::world::World;

fn main() -> anyhow::Result<()> {
    println!("=== Phase 5: Feedback loop prep ===");
    let crystals = fs::read_to_string(Path::new("../../runs/trace_crystals.json"))?;
    println!("trace crystals: {} bytes", crystals.len());
    let mut w = World::new(5555);
    for i in 0..5000 {
        let _ = w.seen_from(Room::at(i % ROOMS.len()));
        w.step();
    }
    println!("feedback prep done");
    fs::write(Path::new("../../runs/phase5.txt"), b"prep\n")?;
    Ok(())
}
