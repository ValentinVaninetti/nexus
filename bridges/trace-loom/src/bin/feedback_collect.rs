use std::fs;
use std::path::Path;
use telar::house::{Room, ROOMS};
use telar::world::World;

fn main() -> anyhow::Result<()> {
    println!("=== Collect trace-injected experience ===");
    let _crystals = fs::read_to_string(Path::new("../../runs/trace_crystals.json"))?;
    let mut data = Vec::new();
    for seed in 0..10 {
        let mut w = World::new(seed);
        for i in 0..1000 {
            let seen = w.seen_from(Room::at(i % ROOMS.len()));
            data.push(format!("{} {} {}\n", seen.light, seen.warmth, seen.sound));
            w.step();
        }
    }
    fs::write(
        Path::new("../../runs/trace_experience.txt"),
        data.join("").as_bytes(),
    )?;
    println!("collected {} lines", data.len());
    Ok(())
}
