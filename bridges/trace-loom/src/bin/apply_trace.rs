use std::fs;
use telar::house::{Room, ROOMS};
use telar::world::World;

fn main() -> anyhow::Result<()> {
    // Try to use patterns from trace
    let _corpus = fs::read("../../runs/causal_raw.txt")?;
    // Simple pattern matching
    let mut total_err = 0.0;
    let mut count = 0;
    for seed in 200..210 {
        let mut world = World::new(seed);
        for step in 0..1000 {
            let here = Room::at(step % ROOMS.len());
            let seen = world.seen_from(here);
            // Try to use learned patterns (very naive for now)
            total_err += (seen.light - 0.3).abs(); // guess
            count += 1;
            world.step();
        }
    }
    println!("trace-guided guess mae: {}", total_err / count as f64);
    Ok(())
}
