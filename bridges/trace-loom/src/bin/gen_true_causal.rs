use std::fs;
use std::path::Path;

fn main() -> anyhow::Result<()> {
    // Read raw causal observations
    let raw = fs::read(Path::new("../../runs/causal_raw.txt"))?;
    let s = String::from_utf8_lossy(&raw);
    let blocks: Vec<String> = s.split("---\n")
        .filter(|x| !x.trim().is_empty())
        .map(|x| x.to_string())
        .collect();
    
    // Build corpus with relations scattered
    let mut out = String::new();
    // Interleave blocks and add noise to scatter positions
    for _round in 0..3 {
        for (i, block) in blocks.iter().enumerate() {
            // scatter
            for _ in 0..((i * 13) % 23) {
                out.push(' ');
            }
            out.push_str(block);
            out.push('\n');
            // insert some other blocks in between
            if i % 3 == 0 && blocks.len() > 10 {
                for _ in 0..5 {
                    out.push(' ');
                }
                out.push_str(&blocks[(i + 7) % blocks.len()]);
                out.push('\n');
            }
        }
    }
    fs::write(Path::new("../../runs/causal_true.txt"), out.as_bytes())?;
    println!("wrote true causal corpus, {} bytes", out.len());
    Ok(())
}
