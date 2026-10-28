use std::fs;
use std::path::Path;
use telar::house::{Room, ROOMS};
use telar::world::World;

fn main() -> anyhow::Result<()> {
    println!("=== Test wired ===");
    let _crystals = fs::read_to_string(Path::new("../../runs/trace_crystals.json"))?;
    let seed = 555u64;
    let mut w = World::new(seed);
    for i in 0..5000 {
        let _ = w.seen_from(Room::at(i % ROOMS.len()));
        w.step();
    }
    println!("wired test done");
    fs::write(Path::new("../../runs/wired_test.txt"), b"done\n")?;
    Ok(())
}
