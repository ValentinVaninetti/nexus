use std::fs;
use std::path::Path;

fn main() -> anyhow::Result<()> {
    // Create custom corpus where we control surfaces
    // We'll make a simple corpus with clear patterns
    let mut out = String::new();
    // Pattern: room N has value V, sometimes related to others
    // Repeat with variations
    for seed in 0..100 {
        // block of observations
        for r in 0..13 {
            let v = ((seed * 7 + r * 3) % 900 + 100) as i32;
            out.push_str(&format!("R{} {:04} X\n", r, v));
        }
        out.push_str("---\n");
    }
    fs::write(Path::new("../../runs/test_pattern.txt"), out.as_bytes())?;
    println!("wrote");
    Ok(())
}
