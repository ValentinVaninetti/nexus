use std::env;
use std::fs;
use std::path::{Path, PathBuf};

use clap::Parser;

use trace_loom_bridge::eva::artifacts::ArtifactContext;

#[derive(Parser)]
#[command(
    name = "eva_artifact_goals",
    version,
    about = "Audit self-generated EVA artifact goals"
)]
struct Cli {
    #[arg(long)]
    runs: Option<PathBuf>,
}

fn find_runs(explicit: Option<PathBuf>) -> PathBuf {
    if let Some(path) = explicit {
        return path;
    }
    let mut bases = Vec::new();
    if let Ok(current) = env::current_dir() {
        bases.push(current);
    }
    if let Ok(executable) = env::current_exe() {
        if let Some(parent) = executable.parent() {
            bases.push(parent.to_path_buf());
        }
    }
    for base in bases {
        let mut current = Some(base);
        while let Some(path) = current {
            let runs = path.join("runs");
            if runs.join("second_world_memory_transfer.txt").exists() {
                return runs;
            }
            current = path.parent().map(Path::to_path_buf);
        }
    }
    PathBuf::from("../../runs")
}

fn main() {
    let cli = Cli::parse();
    let runs = find_runs(cli.runs);
    let source = runs.join("second_world_memory_transfer.txt");
    let context = ArtifactContext::new(runs.clone(), source, true);
    let report = context.goal_report();
    let path = runs.join("eva_artifact_goals.txt");
    fs::write(&path, &report).ok();
    let versioned = runs.join(format!(
        "eva_artifact_goals_v{}.txt",
        context.memory.cycles.max(1)
    ));
    fs::copy(&path, versioned).ok();
    print!("{}", report);
}
