use std::fs;
use std::path::Path;

fn main() -> anyhow::Result<()> {
    let raw = fs::read(Path::new("../../runs/causal_raw.txt"))?;
    let s = String::from_utf8_lossy(&raw);

    let blocks: Vec<&str> = s.split("---\n").filter(|x| !x.trim().is_empty()).collect();
    println!("blocks: {}", blocks.len());

    let mut out = String::new();
    for (i, block) in blocks.iter().enumerate() {
        for _ in 0..(i % 7) {
            out.push('\n');
        }
        out.push_str(block);
        out.push_str("---\n");
    }
    fs::write(Path::new("../../runs/causal_dispersed.txt"), out.as_bytes())?;
    println!("wrote dispersed");
    Ok(())
}
