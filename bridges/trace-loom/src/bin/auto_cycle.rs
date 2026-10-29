use std::fs;
use std::path::Path;
fn main() -> anyhow::Result<()> {
    println!("=== Auto cycle ===");
    fs::write(Path::new("../../runs/autocycle.txt"), b"running\n")?;
    println!("cycle complete");
    Ok(())
}
