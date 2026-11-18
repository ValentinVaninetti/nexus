use std::fs;
use std::path::Path;
use telar::house::ROOMS;
use telar::world::World;

fn main() -> anyhow::Result<()> {
    let mut out = String::new();
    for seed in 0..30 {
        let mut w = World::new(seed);
        for _ in 0..15 {
            w.step();
        }
        for &r in ROOMS.iter().take(6) {
            let seen = w.seen_from(r);
            out.push_str(&format!(
                "{} {} {} {} {}\n",
                r.index(),
                (seen.light * 1000.0) as i32,
                (seen.warmth * 1000.0) as i32,
                (seen.sound * 1000.0) as i32,
                if seen.lamp { 1 } else { 0 }
            ));
        }
    }
    let p = Path::new("../../runs/loom_obs_raw.txt");
    fs::write(p, out.as_bytes())?;
    println!("wrote {}", p.display());
    Ok(())
}
