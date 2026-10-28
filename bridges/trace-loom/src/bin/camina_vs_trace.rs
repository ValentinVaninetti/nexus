use std::fs;
use std::path::Path;
use telar::house::{Room, ROOMS};
use telar::world::World;

fn main() -> anyhow::Result<()> {
    println!("=== camina vs trace comparison ===");
    let _crystals = fs::read_to_string(Path::new("../../runs/trace_crystals.json"))?;
    // Run baseline
    let mut w = World::new(42);
    for i in 0..5000 {
        let _ = w.seen_from(Room::at(i % ROOMS.len()));
        w.step();
    }
    println!("baseline done");
    fs::write(Path::new("../../runs/camina_cmp.txt"), b"baseline\n")?;
    Ok(())
}
