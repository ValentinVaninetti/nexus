use std::env;
use std::fs;
use std::path::{Path, PathBuf};

use clap::Parser;

use trace_loom_bridge::eva::activity;
use trace_loom_bridge::eva::artifacts::ArtifactContext;

#[derive(Parser)]
#[command(
    name = "eva_write",
    version,
    about = "Self-directed artifact loop for EVA"
)]
struct Cli {
    #[arg(long)]
    runs: Option<PathBuf>,
    #[arg(long, default_value_t = 1)]
    cycles: usize,
    #[arg(long)]
    no_llm: bool,
    #[arg(long)]
    model: Option<String>,
    #[arg(long)]
    show: bool,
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
    if let Some(model) = cli.model {
        env::set_var("NEXUS_LLM_MODEL", model);
    }
    let runs = find_runs(cli.runs);
    activity::touch(&runs);
    let source = runs.join("second_world_memory_transfer.txt");
    let mut context = ArtifactContext::new(runs, source, cli.no_llm);
    println!("=== eva artifact loop ===");
    println!(
        "Resuming {} cycles, best score {:.3}.",
        context.memory.cycles, context.memory.best_score
    );
    for _ in 0..cli.cycles {
        let report = context.cycle();
        print!(
            "{}",
            report.render(&context.memory_path, &context.state_path, &context.memory)
        );
        println!(
            "Artifact: {}",
            context
                .runs_dir
                .join(format!("eva_artifact_cycle_{}.txt", report.cycle))
                .display()
        );
    }
    if cli.show {
        if let Some(draft) = context
            .memory
            .drafts
            .iter()
            .rev()
            .find(|draft| draft.stage == "final")
        {
            println!("=== latest artifact ===\n{}", draft.text);
        }
        if let Some(lesson) = context.memory.lessons.last() {
            println!("=== latest lesson ===\n{}", lesson.text);
        }
    }
    let _ = fs::metadata(&context.report_path);
}
