use std::fs;
use std::path::Path;
use telar::house::ROOMS;
use telar::world::World;

fn main() -> anyhow::Result<()> {
    let mut corpus = Vec::new();

    for seed in 0..200 {
        let mut w = World::new(seed);
        for _ in 0..50 {
            w.step();
        }
        let (light, warmth, sound) = w.truth();
        for r in 0..ROOMS.len() {
            corpus.push(b'S');
            corpus.push(b'0' + (seed % 10) as u8);
            corpus.push(b'R');
            corpus.push(b'0' + (r as u8));
            corpus.push(b' ');
            corpus.extend_from_slice(format!("{:04}", ((light[r]) * 1000.0) as i32).as_bytes());
            corpus.push(b' ');
            corpus.extend_from_slice(format!("{:04}", ((warmth[r]) * 1000.0) as i32).as_bytes());
            corpus.push(b' ');
            corpus.extend_from_slice(format!("{:04}", ((sound[r]) * 1000.0) as i32).as_bytes());
            corpus.push(b' ');
            if w.lamps[r] {
                corpus.push(b'L');
            } else {
                corpus.push(b'l');
            }
            corpus.push(b' ');
            if w.open[r] {
                corpus.push(b'O');
            } else {
                corpus.push(b'o');
            }
            corpus.push(b'\n');
        }

        for _ in 0..((seed * 11) % 40) {
            corpus.push(b'\n');
        }
    }
    fs::write(Path::new("../../runs/propagation_corpus.txt"), &corpus)?;
    println!("wrote {} bytes", corpus.len());
    Ok(())
}
