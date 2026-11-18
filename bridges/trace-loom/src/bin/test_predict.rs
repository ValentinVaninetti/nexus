use telar::house::{Room, ROOMS};
use telar::probe::{thinned, Probe};
use telar::world::World;

fn main() -> anyhow::Result<()> {
    let mut world = World::new(7);
    let mut lived = Vec::new();
    for step in 0..10000 {
        let here = Room::at(step % ROOMS.len());
        let seen = world.seen_from(here);
        let point = vec![seen.light, seen.warmth, seen.sound];
        lived.push((point, seen.light));
        world.step();
    }
    let half = lived.len() / 2;
    let probe = Probe::learn(&thinned(&lived[..half], 4000), 8);
    let ask = thinned(&lived[half..], 1200);
    let mut total = 0.0;
    for (p, a) in ask.iter() {
        total += (probe.guess(p) - a).abs();
    }
    println!("mae: {}", total / ask.len() as f64);
    Ok(())
}
