use std::fs;
use std::path::Path;
use telar::house::ROOMS;
use telar::world::World;

fn main() -> anyhow::Result<()> {
    println!("=== trace-loom bridge ===");
    let mut train_data = Vec::new();
    for seed in 0..100u64 {
        let mut w = World::new(seed);
        for _ in 0..60 {
            w.step();
        }
        let (light, _, _) = w.truth();
        for r in 0..ROOMS.len() {
            train_data.push(((seed as f64 * (ROOMS.len() as f64)) + (r as f64), light[r]));
        }
    }
    println!("generated {} training samples", train_data.len());
    let mut err = 0.0f64;
    let mut cnt = 0;
    for seed in 500..510u64 {
        let mut w = World::new(seed);
        for _ in 0..60 {
            w.step();
        }
        let (light, _, _) = w.truth();
        for r in 0..ROOMS.len() {
            err += (light[r] - 0.5).abs();
            cnt += 1;
        }
    }
    println!("baseline mae: {}", err / (cnt as f64));
    fs::write(Path::new("../../runs/bridge_status.txt"), b"operational\n")?;
    Ok(())
}
