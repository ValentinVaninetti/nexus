use std::fs;
use std::path::Path;

fn main() -> anyhow::Result<()> {
    // Create corpus in style similar to trace's needs
    // Build a large corpus with causal patterns scattered
    let raw = fs::read(Path::new("../../runs/causal_raw.txt"))?;
    let s = String::from_utf8_lossy(&raw);
    let blocks: Vec<String> = s.split("---\n")
        .filter(|x| !x.trim().is_empty())
        .map(|x| x.to_string())
        .collect();
    
    let mut out = String::new();
    // Repeat and interleave many times
    for rep in 0..10 {
        for (i, block) in blocks.iter().enumerate() {
            // Add varying amounts of filler
            let filler = "x".repeat((rep * 7 + i * 3) % 50);
            out.push_str(&filler);
            out.push('\n');
            out.push_str(block);
            out.push('\n');
        }
    }
    fs::write(Path::new("../../runs/causal_exam.txt"), out.as_bytes())?;
    println!("wrote {} bytes", out.len());
    Ok(())
}
