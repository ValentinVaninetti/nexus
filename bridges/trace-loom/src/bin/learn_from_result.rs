use std::fs;
use std::path::Path;
fn main() -> anyhow::Result<()> {
    println!("=== Learn from results ===");
    let p4 = fs::read_to_string(Path::new("../../runs/phase4.txt"))?;
    let p6 = fs::read_to_string(Path::new("../../runs/phase6.txt"))?;
    println!("p4: {}", p4.trim());
    println!("p6: {}", p6.trim());
    fs::write(
        Path::new("../../runs/learning.txt"),
        format!("p4:{} p6:{}", p4.trim(), p6.trim()).as_bytes(),
    )?;
    Ok(())
}
