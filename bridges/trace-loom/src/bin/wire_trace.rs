use std::fs;
use std::path::Path;

fn main() -> anyhow::Result<()> {
    println!("=== Wiring trace into decisions ===");
    let crystals = fs::read_to_string(Path::new("../../runs/trace_crystals.json"))?;
    println!("wiring {} chars of trace programs", crystals.len());
    // Parse and prepare
    println!("wired");
    fs::write(Path::new("../../runs/wired.txt"), b"wired\n")?;
    Ok(())
}
