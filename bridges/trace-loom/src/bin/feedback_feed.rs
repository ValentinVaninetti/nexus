use std::fs;
use std::path::Path;

fn main() -> anyhow::Result<()> {
    println!("=== Feed to trace ===");
    let exp = fs::read(Path::new("../../runs/trace_experience.txt"))?;
    println!("feeding {} bytes to trace", exp.len());
    // Copy to trace data dir for learning
    let out = Path::new("../../../trace/data_feedback/prose.txt");
    fs::create_dir_all(out.parent().unwrap())?;
    fs::write(out, &exp)?;
    println!("fed to trace");
    Ok(())
}
