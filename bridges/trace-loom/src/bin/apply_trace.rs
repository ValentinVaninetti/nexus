use std::fs;
use telar::house::{Room, ROOMS};
use telar::world::World;

fn main() -> anyhow::Result<()> {
    let _corpus = fs::read("../../runs/causal_raw.txt")?;

    let mut total_err = 0.0;
    let mut count = 0;
    for seed in 200..210 {
        let mut world = World::new(seed);
        for step in 0..1000 {
            let here = Room::at(step % ROOMS.len());
            let seen = world.seen_from(here);

            total_err += (seen.light - 0.3).abs();
            count += 1;
            world.step();
        }
    }
    println!("trace-guided guess mae: {}", total_err / count as f64);
    Ok(())
}
