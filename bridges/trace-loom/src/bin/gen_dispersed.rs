use std::fs;
use std::path::Path;

fn main() -> anyhow::Result<()> {
    // Read causal raw
    let raw = fs::read(Path::new("../../runs/causal_raw.txt"))?;
    let s = String::from_utf8_lossy(&raw);
    // Split by ---
    let blocks: Vec<&str> = s.split("---\n").filter(|x| !x.trim().is_empty()).collect();
    println!("blocks: {}", blocks.len());
    
    // For each block, we have room observations
    // Try to find patterns - rooms that might be related
    // Create a corpus where relations are scattered
    let mut out = String::new();
    for (i, block) in blocks.iter().enumerate() {
        // Add some padding/random spacing to scatter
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
