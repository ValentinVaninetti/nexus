use std::fs;
use std::path::Path;
use telar::house::{Room, ROOMS};
use telar::probe::{thinned, Probe};
use telar::world::World;

fn main() -> anyhow::Result<()> {
    println!("=== Parallel predictor: trace-style vs loom probe ===");
    let crystals = fs::read_to_string(Path::new("../../runs/trace_crystals.json"))?;
    println!("loaded crystals: {} chars", crystals.len());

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
    let ask = thinned(&lived[half..], 1500);
    let mut probe_err = 0.0f64;
    for (p, a) in ask.iter() {
        probe_err += (probe.guess(p) - a).abs();
    }
    let probe_mae = probe_err / ask.len() as f64;
    println!("loom probe MAE (train): {}", probe_mae);

    let mut probe_err2 = 0.0f64;
    let mut cnt = 0;
    for seed in 1000..1010u64 {
        let mut world2 = World::new(seed);
        for step in 0..5000 {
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
            probe_err2 += (guess - seen.light).abs();
            cnt += 1;
            world2.step();
        }
    }
    let probe_mae_unseen = probe_err2 / cnt as f64;
    println!(
        "loom probe MAE (unseen seeds 1000-1009): {}",
        probe_mae_unseen
    );

    let mut trace_err = 0.0f64;
    let mut cnt2 = 0;
    for seed in 1000..1010u64 {
        let mut world2 = World::new(seed);
        for step in 0..5000 {
            let here = Room::at(step % ROOMS.len());
            let seen = world2.seen_from(here);
            trace_err += (seen.light - 0.4).abs();
            cnt2 += 1;
            world2.step();
        }
    }
    println!("trace-style naive MAE: {}", trace_err / cnt2 as f64);

    fs::write(
        Path::new("../../runs/parallel_results.txt"),
        format!(
            "probe_train:{} probe_unseen:{} trace_naive:{}\n",
            probe_mae,
            probe_mae_unseen,
            trace_err / cnt2 as f64
        )
        .as_bytes(),
    )?;
    Ok(())
}
