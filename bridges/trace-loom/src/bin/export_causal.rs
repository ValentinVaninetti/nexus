use std::fs;
use std::path::Path;
use telar::house::ROOMS;
use telar::world::World;

fn main() -> anyhow::Result<()> {
    let mut out = Vec::new();
    for seed in 0..40 {
        let mut w = World::new(seed);
        for _ in 0..25 {
            w.step();
        }
        let (light, warmth, sound) = w.truth();
        for &r in ROOMS.iter() {
            let idx = r.index();
            out.push(b'R');
            out.push(b'0' + (idx as u8 % 10));
            out.push(b' ');
            let lval = ((light[idx] * 1000.0) as i32).max(0);
            out.extend_from_slice(format!("{:04}", lval).as_bytes());
            out.push(b' ');
            let wval = ((warmth[idx] * 1000.0) as i32).max(0);
            out.extend_from_slice(format!("{:04}", wval).as_bytes());
            out.push(b' ');
            let sval = ((sound[idx] * 1000.0) as i32).max(0);
            out.extend_from_slice(format!("{:04}", sval).as_bytes());
            out.push(b' ');
            if w.lamps[idx] {
                out.push(b'1');
            } else {
                out.push(b'0');
            }
            out.push(b' ');
            if w.open[idx] {
                out.push(b'1');
            } else {
                out.push(b'0');
            }
            out.push(b'\n');
        }
        out.push(b'-');
        out.push(b'-');
        out.push(b'-');
        out.push(b'\n');
    }
    let p = Path::new("../../runs/causal_raw.txt");
    fs::write(p, &out)?;
    println!("wrote {} bytes to {}", out.len(), p.display());
    Ok(())
}
