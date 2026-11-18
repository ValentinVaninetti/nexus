use std::fs;
use std::path::Path;
use telar::house::{Room, ROOMS};
use telar::probe::{thinned, Probe};
use telar::world::World;

fn main() -> anyhow::Result<()> {
    println!("=== Better mapping attempt ===");
    let mut world = World::new(42);
    let mut lived = Vec::new();
    for step in 0..20000 {
        let here = Room::at(step % ROOMS.len());
        let seen = world.seen_from(here);
        let point = vec![
            seen.light,
            seen.warmth,
            seen.sound,
            if seen.lamp { 1.0f64 } else { 0.0f64 },
            if seen.window_open { 1.0f64 } else { 0.0f64 },
        ];
        lived.push((point, seen.light));
        world.step();
    }
    let half = lived.len() / 2;
    let probe = Probe::learn(&thinned(&lived[..half], 4000), 8);

    let mut trace_enhanced_err = 0.0f64;
    let mut cnt = 0;
    for seed in 1000..1010u64 {
        let mut world2 = World::new(seed);
        for step in 0..3000 {
            let here = Room::at(step % ROOMS.len());
            let seen = world2.seen_from(here);
            let point = vec![
                seen.light,
                seen.warmth,
                seen.sound,
                if seen.lamp { 1.0f64 } else { 0.0f64 },
                if seen.window_open { 1.0f64 } else { 0.0f64 },
            ];
            let guess = probe.guess(&point);
            trace_enhanced_err += (guess - seen.light).abs();
            cnt += 1;
            world2.step();
        }
    }
    println!(
        "probe with context MAE: {}",
        trace_enhanced_err / cnt as f64
    );
    fs::write(
        Path::new("../../runs/mapping_results.txt"),
        format!("{}\n", trace_enhanced_err / cnt as f64).as_bytes(),
    )?;
    Ok(())
}
