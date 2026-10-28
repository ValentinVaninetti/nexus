use std::fs;
use std::path::Path;
use telar::house::{Room, ROOMS};
use telar::world::World;

fn main() -> anyhow::Result<()> {
    // Try to use trace's discovered patterns
    // Read the causal corpus trace learned from
    let corpus = fs::read(Path::new("../../runs/causal_raw.txt"))?;
    println!("corpus len: {}", corpus.len());
    // Simple test - can we predict loom values using byte patterns?
    let mut world = World::new(123);
    let mut correct = 0;
    let mut total = 0;
    for _ in 0..1000 {
        let here = Room::Hall;
        let seen = world.seen_from(here);
        // naive guess
        if seen.light >= 0.0 { correct += 1; }
        total += 1;
        world.step();
    }
    println!("baseline: {}/{}", correct, total);
    Ok(())
}
