use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use clap::Parser;

use trace_loom_bridge::eva::memory::Memory;
use trace_loom_bridge::eva::tools::{ToolContext, SOURCE_MEMORY_FILE};
use trace_loom_bridge::eva::transfer::{self, Config};

#[derive(Parser)]
#[command(
    name = "eva_cross_life",
    version,
    about = "Verify identical A/B/C across bounded chat artifact lives"
)]
struct Cli {
    #[arg(long)]
    runs: Option<PathBuf>,
}

struct PhaseResult {
    label: &'static str,
    compact: String,
    source_hash: String,
    working_hash: String,
    artifact_output: String,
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
            if runs.join(SOURCE_MEMORY_FILE).exists() {
                return runs;
            }
            current = path.parent().map(Path::to_path_buf);
        }
    }
    PathBuf::from("../../runs")
}

fn sha256(path: &Path) -> String {
    Command::new("sha256sum")
        .arg(path)
        .output()
        .ok()
        .filter(|output| output.status.success())
        .and_then(|output| {
            String::from_utf8_lossy(&output.stdout)
                .split_whitespace()
                .next()
                .map(str::to_string)
        })
        .unwrap_or_default()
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

fn run_phase(base: &Path, source: &Path, label: &'static str, cycles: u64) -> PhaseResult {
    let dir = base.join(label);
    fs::create_dir_all(&dir).ok();
    let source_copy = dir.join(SOURCE_MEMORY_FILE);
    if !source_copy.exists() {
        fs::copy(source, &source_copy).ok();
    }
    let mut context = ToolContext::new(dir.clone());
    let artifact_output = if cycles > 0 {
        context.call("artifact", &cycles.to_string())
    } else {
        String::from("artifact_cycles=0")
    };
    let config = Config::with_paths(
        &context.mem_path.to_string_lossy(),
        &dir.join("eva_cross_eval.txt").to_string_lossy(),
    );
    let memory = match Memory::load(&config.mem_path) {
        Ok(Some(memory)) => memory,
        _ => Memory::new(),
    };
    let report = transfer::evaluate_all(&config, &memory);
    let compact = report.compact();
    fs::write(
        dir.join("eva_cross_eval.txt"),
        format!("{}\n", report.render(&config, memory.runs)),
    )
    .ok();
    PhaseResult {
        label,
        compact,
        source_hash: sha256(&source_copy),
        working_hash: sha256(&context.mem_path),
        artifact_output,
    }
}

fn run_bounds(base: &Path, source: &Path) -> Vec<String> {
    let dir = base.join("bounds");
    fs::create_dir_all(&dir).ok();
    let source_copy = dir.join(SOURCE_MEMORY_FILE);
    if !source_copy.exists() {
        fs::copy(source, &source_copy).ok();
    }
    let mut context = ToolContext::new(dir);
    let mut lines = Vec::new();
    for (tool, args) in [
        ("train", "999999"),
        ("artifact", "999"),
        ("artifact", "-5"),
        ("eval", "not-a-number"),
        ("consolidate", ""),
        ("shell", "rm -rf /"),
    ] {
        let output = context.call(tool, args);
        let first = output.lines().next().unwrap_or("").to_string();
        lines.push(format!("tool={} args={} output={}", tool, args, first));
    }
    lines
}

fn main() {
    let cli = Cli::parse();
    let runs = find_runs(cli.runs);
    let base = runs.join("eva_cross_life_runs");
    fs::remove_dir_all(&base).ok();
    fs::create_dir_all(&base).ok();
    let source = runs.join(SOURCE_MEMORY_FILE);
    let source_hash_before = sha256(&source);
    let phases = vec![
        run_phase(&base, &source, "before", 0),
        run_phase(&base, &source, "after_one", 1),
        run_phase(&base, &source, "after_three", 3),
        run_phase(&base, &source, "reset", 0),
    ];
    let bounds = run_bounds(&base, &source);
    let source_hash_after = sha256(&source);
    let identical = phases
        .iter()
        .all(|phase| phase.compact == phases[0].compact);
    let all_pass = phases
        .iter()
        .all(|phase| phase.compact.contains("verdict=PASS"));
    let sources_preserved = phases
        .iter()
        .all(|phase| phase.source_hash == source_hash_before);
    let adopted_preserved = source_hash_before == source_hash_after;
    let bounds_ok = bounds
        .iter()
        .any(|line| line.contains("tool=train") && line.contains("Trained 30 runs"))
        && bounds.iter().any(|line| {
            line.contains("tool=artifact")
                && line.contains("args=999")
                && line.contains("Ran 3 bounded")
        })
        && bounds.iter().any(|line| {
            line.contains("tool=artifact")
                && line.contains("args=-5")
                && line.contains("Ran 3 bounded")
        })
        && bounds
            .iter()
            .any(|line| line.contains("tool=eval") && line.contains("offset 0"))
        && bounds
            .iter()
            .any(|line| line.contains("tool=shell") && line.contains("Unknown tool \"shell\""));
    let ok = identical && all_pass && sources_preserved && adopted_preserved && bounds_ok;
    let mut lines = vec![
        String::from("=== EVA cross-life validation ==="),
        format!("runs={} base={}", runs.display(), base.display()),
    ];
    for phase in &phases {
        lines.push(format!(
            "phase={} compact={} source_hash={} working_hash={}",
            phase.label, phase.compact, phase.source_hash, phase.working_hash
        ));
        lines.push(format!(
            "phase={} {}",
            phase.label,
            phase.artifact_output.replace('\n', " | ")
        ));
    }
    lines.extend(bounds);
    lines.push(format!(
        "identical={} all_pass={} sources_preserved={} adopted_preserved={} bounds_ok={}\n",
        identical, all_pass, sources_preserved, adopted_preserved, bounds_ok
    ));
    lines.push(format!(
        "source_hash={}\nVERDICT: {}\n",
        source_hash_after,
        if ok { "PASS" } else { "FAIL" }
    ));
    let rendered = format!("{}\n", lines.join("\n"));
    let report_path = runs.join("eva_cross_life.txt");
    fs::write(&report_path, &rendered).ok();
    let memory_path = runs.join("eva_cross_life_memory.txt");
    let run = load_count(&memory_path) + 1;
    fs::copy(
        &report_path,
        runs.join(format!("eva_cross_life_report_v{}.txt", run)),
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
