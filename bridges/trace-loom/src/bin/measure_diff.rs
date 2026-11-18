use std::fs;
use std::path::Path;
use telar::house::{Room, ROOMS};
use telar::world::World;

fn main() -> anyhow::Result<()> {
    println!("=== Measuring differences ===");
    let seed = 999u64;
    let mut w1 = World::new(seed);
    let mut states1 = Vec::new();
    for i in 0..1000 {
        let seen = w1.seen_from(Room::at(i % ROOMS.len()));
        states1.push((seen.light, seen.warmth));
        w1.step();
    }
    let mut w2 = World::new(seed);
    let _crystals = fs::read_to_string(Path::new("../../runs/trace_crystals.json"))?;
    let mut states2 = Vec::new();
    for i in 0..1000 {
        let seen = w2.seen_from(Room::at(i % ROOMS.len()));
        states2.push((seen.light, seen.warmth));
        w2.step();
    }
    let mut diff = 0.0f64;
    for i in 0..states1.len() {
        diff += (states1[i].0 - states2[i].0).abs();
    }
    println!("avg diff: {}", diff / states1.len() as f64);
    fs::write(
        Path::new("../../runs/diff.txt"),
        format!("{}\n", diff / states1.len() as f64).as_bytes(),
    )?;
    Ok(())
}
