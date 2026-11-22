use std::collections::BTreeMap;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use clap::Parser;

#[derive(Parser)]
#[command(
    name = "eva_report_consistency",
    version,
    about = "Audit final report coherence with measured artifacts and tracked docs"
)]
struct Cli {
    #[arg(long)]
    runs: Option<PathBuf>,
    #[arg(long)]
    root: Option<PathBuf>,
}

struct Memory {
    runs: u64,
    last_ok: bool,
    last_epoch: u64,
    last_phase: u64,
    last_report: String,
}

const SOURCE: &str = "second_world_memory_transfer.txt";

const FROZEN_FILES: &[&str] = &[
    "eva_metrics.txt",
    "eva_transfer_metrics.txt",
    "second_world_memory_transfer.txt",
];

fn find_runs(explicit: Option<PathBuf>) -> PathBuf {
    let mut bases = Vec::new();
    if let Some(path) = explicit {
        if path.join("second_world_memory_transfer.txt").exists() {
            return path;
        }
        if path.join("runs/second_world_memory_transfer.txt").exists() {
            return path.join("runs");
        }
        bases.push(path);
    } else if let Ok(current) = env::current_dir() {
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
            if path.join("runs/second_world_memory_transfer.txt").exists() {
                return path.join("runs");
            }
            current = path.parent().map(Path::to_path_buf);
        }
    }
    PathBuf::from(".")
}

fn read(runs: &Path, name: &str) -> String {
    fs::read_to_string(runs.join(name)).unwrap_or_default()
}

fn field(contents: &str, key: &str) -> Option<String> {
    contents
        .lines()
        .find_map(|line| line.strip_prefix(key))
        .map(|value| value.trim().to_string())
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

fn epoch() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or(0)
}

fn load_count(path: &Path) -> u64 {
    fs::read_to_string(path)
        .ok()
        .and_then(|contents| field(&contents, "runs "))
        .and_then(|value| value.parse().ok())
        .unwrap_or(0)
}

fn parse_memory(contents: &str) -> Memory {
    Memory {
        runs: field(contents, "runs ")
            .and_then(|value| value.parse().ok())
            .unwrap_or(0),
        last_ok: field(contents, "last_ok ")
            .and_then(|value| value.parse().ok())
            .unwrap_or(false),
        last_epoch: field(contents, "last_epoch ")
            .and_then(|value| value.parse().ok())
            .unwrap_or(0),
        last_phase: field(contents, "last_phase ")
            .and_then(|value| value.parse().ok())
            .unwrap_or(0),
        last_report: field(contents, "last_report ").unwrap_or_default(),
    }
}

fn frozen_hashes_ok(runs: &Path, report: &str) -> bool {
    FROZEN_FILES.iter().all(|name| {
        let declared = field(report, &format!("runs/{}=", name)).unwrap_or_default();
        let actual = sha256(&runs.join(name));
        !declared.is_empty() && !actual.is_empty() && declared == actual
    })
}

fn repro_count_ok(runs: &Path, report: &str) -> bool {
    let declared = field(report, "eva_repro: ")
        .and_then(|value| value.split_whitespace().next().map(str::to_string))
        .and_then(|value| value.parse::<u64>().ok())
        .unwrap_or(0);
    let expected = read(runs, "eva_repro_expected_count.txt")
        .trim()
        .parse::<u64>()
        .unwrap_or(0);
    declared > 0 && declared == expected
}

fn checks(runs: &Path, root: &Path) -> BTreeMap<&'static str, bool> {
    let report = read(runs, "eva_final_report.txt");
    let memory = parse_memory(&read(runs, "eva_final_report_memory.txt"));
    let version = memory.runs;
    let phase = memory.last_phase;
    let versioned = runs.join(format!("eva_final_report_v{}.txt", version));
    let version_hash = sha256(&versioned);
    let canonical_hash = sha256(&runs.join("eva_final_report.txt"));
    let version_ok = !canonical_hash.is_empty()
        && canonical_hash == version_hash
        && report.contains(&format!(
            "=== EVA Capability Roadmap Final Report v{} ===",
            version
        ));
    let frozen_ok = frozen_hashes_ok(runs, &report);
    let repro_ok = repro_count_ok(runs, &report);
    let plan = read(root, "PLAN.md");
    let agents = read(root, "AGENTS.md");
    let measured = read(root, "MEASURED.md");
    let phase_ok = report.contains(&format!("{}) final report v{}", phase, version))
        && plan.contains(&format!("- [x] Phase {}", phase))
        && agents.contains(&format!("phase 0-{}", phase))
        && measured.contains(&format!("### Phase {} final report v{}", phase, version));
    let memory_ok = memory.runs == version
        && memory.last_phase == phase
        && memory.last_ok
        && memory.last_epoch > 0
        && memory.last_report == "runs/eva_final_report.txt"
        && !version_hash.is_empty()
        && canonical_hash == version_hash;
    let integrity = read(runs, "eva_integrity_report.txt");
    let repro_report = read(runs, "eva_repro_report.txt");
    let verdict_ok = report.contains("VERDICT: PASS")
        && repro_report.contains("REPRO_OK")
        && !repro_report.contains("REPRO_FAIL")
        && integrity.contains("INTEGRITY_OK");
    let mut result = BTreeMap::new();
    result.insert("version", version_ok);
    result.insert("frozen_hashes", frozen_ok);
    result.insert("repro_count", repro_ok);
    result.insert("phase_marker", phase_ok);
    result.insert("memory_binding", memory_ok);
    result.insert("verdict", verdict_ok);
    result
}

fn main() {
    let cli = Cli::parse();
    let runs = find_runs(cli.runs);
    let runs = fs::canonicalize(&runs).unwrap_or(runs);
    let root = cli.root.unwrap_or_else(|| {
        runs.parent()
            .map(Path::to_path_buf)
            .unwrap_or_else(|| runs.clone())
    });
    let source_before = sha256(&runs.join(SOURCE));
    let result = checks(&runs, &root);
    let passed = result.values().copied().filter(|value| *value).count();
    let mut lines = Vec::new();
    for (label, pass) in &result {
        lines.push(format!("item={} pass={}", label, pass));
    }
    let source_after = sha256(&runs.join(SOURCE));
    let source_unchanged = !source_before.is_empty() && source_before == source_after;
    let capability_pass = passed == result.len();
    let ok = capability_pass && source_unchanged;
    let mut rendered = vec![
        String::from("=== EVA report consistency audit ==="),
        format!(
            "items={} passed={}/{} source_unchanged={}",
            result.len(),
            passed,
            result.len(),
            source_unchanged
        ),
    ];
    rendered.extend(lines);
    rendered.push(format!(
        "CAPABILITY: {}\nVERDICT: {}\n",
        if capability_pass { "PASS" } else { "FAIL" },
        if ok { "PASS" } else { "FAIL" }
    ));
    let report = format!("{}\n", rendered.join("\n"));
    let report_path = runs.join("eva_report_consistency.txt");
    fs::write(&report_path, &report).ok();
    let memory_path_global = runs.join("eva_report_consistency_memory.txt");
    let run = load_count(&memory_path_global) + 1;
    fs::copy(
        &report_path,
        runs.join(format!("eva_report_consistency_report_v{}.txt", run)),
    )
    .ok();
    fs::write(
        &memory_path_global,
        format!("runs {}\nlast_ok {}\nlast_epoch {}\n", run, ok, epoch()),
    )
    .ok();
    print!("{}", report);
}
