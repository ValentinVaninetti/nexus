use telar::house::{Room, ROOMS};
use telar::world::World;

fn main() -> anyhow::Result<()> {
    // Test on unseen seeds
    let mut maes = Vec::new();
    for seed in 200..210 {
        let mut world = World::new(seed);
        let mut total_err = 0.0;
        let mut count = 0;
        for _ in 0..5000 {
            let here = Room::at(count % ROOMS.len());
            let seen = world.seen_from(here);
            // simple baseline
            total_err += (seen.light - 0.5).abs();
            count += 1;
            world.step();
        }
        maes.push(total_err / count as f64);
    }
    let avg = maes.iter().sum::<f64>() / maes.len() as f64;
    println!("baseline avg mae on unseen seeds: {}", avg);
    Ok(())
}
