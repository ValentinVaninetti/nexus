use std::fs;
use std::path::Path;
use telar::house::{Room, ROOMS};
use telar::world::World;

fn main() -> anyhow::Result<()> {
    println!("=== Scaling bridge ===");
    for seed in 0..50u64 {
        let mut w = World::new(seed);
        for _ in 0..100 {
            let _ = w.seen_from(Room::at((seed as usize) % ROOMS.len()));
            w.step();
        }
    }
    println!("scaled: 50 worlds");
    fs::write(Path::new("../../runs/scale.txt"), b"scaled\n")?;
    Ok(())
}
