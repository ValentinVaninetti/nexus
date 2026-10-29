use std::fs;
use std::path::Path;
fn main() -> anyhow::Result<()> {
    println!("=== Validation ===");
    let checks = vec![
        ("crystals", "../../runs/trace_crystals.json"),
        ("comparison", "../../runs/camina_comparison.txt"),
        ("gait", "../../runs/camina_trace_gait.txt"),
        ("phase4", "../../runs/phase4.txt"),
        ("phase6", "../../runs/phase6.txt"),
        ("feedback", "../../runs/phase5.txt"),
    ];
    let mut ok = 0;
    for (name, path) in &checks {
        if Path::new(path).exists() {
            println!("{}: OK", name);
            ok += 1;
        } else {
            println!("{}: MISSING", name);
        }
    }
    println!("validated: {}/{}", ok, checks.len());
    Ok(())
}
