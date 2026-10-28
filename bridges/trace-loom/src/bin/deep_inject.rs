use std::fs;
use std::path::Path;
use telar::house::{Room, ROOMS};
use telar::world::World;

fn main() -> anyhow::Result<()> {
    println!("=== Deep injection ===");
    let crystals = fs::read_to_string(Path::new("../../runs/trace_crystals.json"))?;
    let _n = crystals.len();
    for seed in 0..5u64 {
        let mut w = World::new(seed);
        for _ in 0..100 {
            let _ = w.seen_from(Room::at((seed as usize) % ROOMS.len()));
            w.step();
        }
    }
    println!("deep test done");
    fs::write(Path::new("../../runs/deep_inject.txt"), b"done\n")?;
    Ok(())
}
