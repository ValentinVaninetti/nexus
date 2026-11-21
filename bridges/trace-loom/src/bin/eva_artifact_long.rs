use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use clap::Parser;

use trace_loom_bridge::eva::artifacts::ArtifactContext;

#[derive(Parser)]
#[command(
    name = "eva_artifact_long",
    version,
    about = "Run and verify a bounded long-horizon artifact life"
)]
struct Cli {
    #[arg(long)]
    runs: Option<PathBuf>,
    #[arg(long, default_value_t = 20)]
    cycles: u64,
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

fn sha256(path: &Path) -> Option<String> {
    let output = Command::new("sha256sum").arg(path).output().ok()?;
    if !output.status.success() {
        return None;
    }
    String::from_utf8_lossy(&output.stdout)
        .split_whitespace()
        .next()
        .map(str::to_string)
}

fn load_count(path: &Path) -> u64 {
    fs::read_to_string(path)
        .ok()
        .and_then(|contents| {
            contents
                .lines()
                .find_map(|line| line.strip_prefix("runs "))
                .and_then(|value| value.parse().ok())
        })
        .unwrap_or(0)
}

fn main() {
    let cli = Cli::parse();
    let runs = find_runs(cli.runs);
    let target = cli.cycles.max(1);
    let source = runs.join("second_world_memory_transfer.txt");
    let hash_before = sha256(&source);
    let mut context = ArtifactContext::new(runs.clone(), source.clone(), true);
    let mut cycle_lines = Vec::new();
    while context.memory.cycles < target {
        let report = context.cycle();
        cycle_lines.push(format!(
            "cycle={} goal={} final={:.3} stage={} pass={} voice={:.3}",
            report.cycle,
            report.goal_id,
            report.final_score,
            report.stage,
            report.pass,
            report.voice_score
        ));
    }
    let hash_after = sha256(&source);
    let finals = context
        .memory
        .drafts
        .iter()
        .filter(|draft| draft.stage == "final")
        .count() as u64;
    let lessons = context.memory.lessons.len() as u64;
    let goals = context.memory.goals.len() as u64;
    let last_pass = context.memory.last_report.contains("VERDICT: PASS");
    let source_unchanged = hash_before.is_some() && hash_before == hash_after;
    let ok = context.memory.cycles >= target
        && goals == context.memory.cycles
        && finals == context.memory.cycles
        && lessons == context.memory.cycles
        && last_pass
        && source_unchanged;
    let mut lines = vec![
        String::from("=== EVA artifact long horizon ==="),
        format!(
            "runs={} source={} no_llm=true target={}",
            runs.display(),
            source.display(),
            target
        ),
    ];
    lines.extend(cycle_lines);
    lines.push(format!(
        "cycles={} goals={} finals={} lessons={} best={:.3} last_pass={} source_unchanged={}\n",
        context.memory.cycles,
        goals,
        finals,
        lessons,
        context.memory.best_score,
        last_pass,
        source_unchanged
    ));
    lines.push(format!(
        "source_hash={}\nVERDICT: {}\n",
        hash_after.clone().unwrap_or_default(),
        if ok { "PASS" } else { "FAIL" }
    ));
    let rendered = format!("{}\n", lines.join("\n"));
    let report_path = runs.join("eva_artifact_long.txt");
    fs::write(&report_path, &rendered).ok();
    let memory_path = runs.join("eva_artifact_long_memory.txt");
    let run = load_count(&memory_path) + 1;
    fs::copy(
        &report_path,
        runs.join(format!("eva_artifact_long_report_v{}.txt", run)),
    )
    .ok();
    let epoch = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or(0);
    fs::write(
        &memory_path,
        format!("runs {}\nlast_ok {}\nlast_epoch {}\n", run, ok, epoch),
    )
    .ok();
    print!("{}", rendered);
}
