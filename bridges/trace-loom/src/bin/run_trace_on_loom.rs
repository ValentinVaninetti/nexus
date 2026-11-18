use std::fs;
use std::path::Path;
use telar::house::ROOMS;
use telar::world::World;

fn main() -> anyhow::Result<()> {
    let mut data = Vec::new();
    for seed in 0..50 {
        let mut w = World::new(seed);
        for _ in 0..40 {
            w.step();
        }
        let (light, warmth, sound) = w.truth();
        for r in 0..ROOMS.len() {
            data.extend_from_slice(
                format!(
                    "{} {} {} {}\n",
                    r,
                    ((light[r] * 100.0) as i32),
                    ((warmth[r] * 100.0) as i32),
                    ((sound[r] * 100.0) as i32)
                )
                .as_bytes(),
            );
        }
    }
    fs::write(Path::new("../../runs/loom_for_trace.txt"), &data)?;
    println!("wrote {} bytes", data.len());
    Ok(())
}
