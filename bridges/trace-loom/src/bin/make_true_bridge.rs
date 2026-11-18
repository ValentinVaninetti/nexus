use std::fs;
use std::path::Path;
use telar::house::ROOMS;
use telar::world::World;

fn main() -> anyhow::Result<()> {
    let mut corpus = String::new();
    let mut samples = Vec::new();

    for seed in 0..150 {
        let mut w = World::new(seed);
        for _ in 0..60 {
            w.step();
        }
        let (light, warmth, sound) = w.truth();
        let mut state = String::new();
        for r in 0..ROOMS.len() {
            state.push_str(&format!(
                "R{} L{:04} W{:04} S{:04} {}{}\n",
                r,
                (light[r] * 1000.0) as i32,
                (warmth[r] * 1000.0) as i32,
                (sound[r] * 1000.0) as i32,
                if w.lamps[r] { '1' } else { '0' },
                if w.open[r] { '1' } else { '0' }
            ));
        }
        samples.push(state.clone());

        for _ in 0..((seed * 7) % 15) {
            corpus.push('\n');
        }
        corpus.push_str(&state);
        corpus.push_str("---\n");
    }

    fs::write(
        Path::new("../../runs/bridge_corpus2.txt"),
        corpus.as_bytes(),
    )?;
    fs::write(
        Path::new("../../runs/bridge_samples.json"),
        format!("{:?}", samples.len()).as_bytes(),
    )?;
    println!("done, {} samples", samples.len());
    Ok(())
}
