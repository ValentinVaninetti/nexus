use std::fs;
use std::path::Path;
use telar::house::ROOMS;
use telar::world::World;

fn main() -> anyhow::Result<()> {
    // Generate observations from loom without peeking at systems.rs
    let mut corpus = Vec::new();
    // Create multiple world states
    let mut states = Vec::new();
    for seed in 0..60 {
        let mut w = World::new(seed);
        for _ in 0..30 {
            w.step();
        }
        let (light, warmth, sound) = w.truth();
        states.push((light.clone(), warmth.clone(), sound.clone(), w.lamps.clone(), w.open.clone()));
        // Write to corpus with filler to scatter
        for r in 0..ROOMS.len() {
            corpus.push(b'R');
            corpus.push(b'0' + (r as u8));
            corpus.push(b' ');
            corpus.extend_from_slice(format!("{:04}", (light[r]*1000.0) as i32).as_bytes());
            corpus.push(b' ');
            corpus.extend_from_slice(format!("{:04}", (warmth[r]*1000.0) as i32).as_bytes());
            corpus.push(b' ');
            corpus.extend_from_slice(format!("{:04}", (sound[r]*1000.0) as i32).as_bytes());
            corpus.push(b'\n');
        }
        // Add filler
        for _ in 0..((seed % 20) + 5) {
            corpus.push(b'\n');
        }
    }
    fs::write(Path::new("../../runs/custom_corpus.txt"), &corpus)?;
    println!("wrote corpus with {} states", states.len());
    Ok(())
}
