use std::collections::{BTreeMap, BTreeSet};
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use clap::Parser;

#[derive(Parser)]
#[command(
    name = "eva_phase_ledger_audit",
    version,
    about = "Audit EVA phase coverage across tracked docs and final report"
)]
struct Cli {
    #[arg(long)]
    runs: Option<PathBuf>,
    #[arg(long)]
    root: Option<PathBuf>,
}

const SOURCE: &str = "second_world_memory_transfer.txt";
const SOURCE_HASH: &str = "7665b067d33e7c4c7f2347408b0c31faf6f08228782becaf977246372605e450";
const FINAL_REPORT: &str = "eva_final_report.txt";
const FINAL_MEMORY: &str = "eva_final_report_memory.txt";
const OUT: &str = "eva_phase_ledger_audit.txt";
const MEMORY: &str = "eva_phase_ledger_audit_memory.txt";
const MIN_PHASE: u64 = 16;
const DEFAULT_MAX_PHASE: u64 = 82;

fn find_runs(explicit: Option<PathBuf>) -> PathBuf {
    let mut bases = Vec::new();
    if let Some(path) = explicit {
        if path.join(SOURCE).exists() {
            return path;
        }
        if path.join("runs").join(SOURCE).exists() {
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
            if path.join("runs").join(SOURCE).exists() {
                return path.join("runs");
            }
            current = path.parent().map(Path::to_path_buf);
        }
    }
    PathBuf::from(".")
}

fn read(path: &Path) -> String {
    fs::read_to_string(path).unwrap_or_default()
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
    read(path)
        .lines()
        .find_map(|line| line.strip_prefix("runs "))
        .and_then(|value| value.trim().parse().ok())
        .unwrap_or(0)
}

fn labeled_value(section: &str, label: &str) -> Option<String> {
    section
        .lines()
        .find_map(|line| line.strip_prefix(label))
        .map(|value| value.trim().to_string())
}

fn report_phases(report: &str) -> BTreeSet<u64> {
    let mut phases = BTreeSet::new();
    for line in report.lines() {
        let Some(prefix) = line.split(')').next() else {
            continue;
        };
        if let Ok(phase) = prefix.parse::<u64>() {
            if line.starts_with(&format!("{})", phase)) {
                phases.insert(phase);
            }
        }
    }
    phases
}

fn measured_section(measured: &str, phase: u64) -> String {
    let prefix = format!("### Phase {} ", phase);
    let mut active = false;
    let mut lines = Vec::new();
    for line in measured.lines() {
        if line.starts_with(&prefix) {
            active = true;
            lines.push(line.to_string());
            continue;
        }
        if active && (line.starts_with("### ") || line.starts_with("## ")) {
            break;
        }
        if active {
            lines.push(line.to_string());
        }
    }
    lines.join("\n")
}

fn checks(root: &Path, runs: &Path, source_hash: &str) -> (BTreeMap<String, bool>, u64) {
    let plan = read(&root.join("PLAN.md"));
    let measured = read(&root.join("MEASURED.md"));
    let report = read(&runs.join(FINAL_REPORT));
    let memory = read(&runs.join(FINAL_MEMORY));
    let report_phases = report_phases(&report);
    let max_phase = report_phases
        .iter()
        .copied()
        .max()
        .unwrap_or(DEFAULT_MAX_PHASE);
    let mut result = BTreeMap::new();
    for phase in MIN_PHASE..=max_phase {
        let section = measured_section(&measured, phase);
        let plan_ok = plan
            .lines()
            .any(|line| line.starts_with(&format!("- [x] Phase {} ", phase)));
        let result_value = labeled_value(&section, "- **Result:**");
        let judgment_value = labeled_value(&section, "- **Judgment:**");
        let measured_ok = result_value
            .as_deref()
            .is_some_and(|value| !value.is_empty() && !value.starts_with("pending"))
            && judgment_value
                .as_deref()
                .is_some_and(|value| !value.is_empty() && !value.starts_with("pending"));
        let report_ok = report_phases.contains(&phase);
        result.insert(
            format!("phase:{}", phase),
            plan_ok && measured_ok && report_ok,
        );
    }
    let memory_phase = field(&memory, "last_phase ")
        .and_then(|value| value.parse::<u64>().ok())
        .unwrap_or(0);
    result.insert("memory:last_phase".to_string(), memory_phase == max_phase);
    result.insert("source_hash".to_string(), source_hash == SOURCE_HASH);
    (result, max_phase)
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
    let root = fs::canonicalize(&root).unwrap_or(root);
    let source_before = sha256(&runs.join(SOURCE));
    let (mut results, max_phase) = checks(&root, &runs, &source_before);
    let source_after = sha256(&runs.join(SOURCE));
    results.insert(
        "source_unchanged".to_string(),
        !source_before.is_empty() && source_before == source_after,
    );
    let passed = results.values().copied().filter(|value| *value).count();
    let capability_pass = passed == results.len();
    let ok = capability_pass && results["source_unchanged"] && results["source_hash"];
    let report_text = format!(
        "=== EVA phase ledger audit ===\nitems={} passed={}/{} phases={} source_unchanged={} source_hash={}\n{}\nCAPABILITY: {}\nVERDICT: {}\n",
        results.len(),
        passed,
        results.len(),
        max_phase - MIN_PHASE + 1,
        results["source_unchanged"],
        results["source_hash"],
        results
            .iter()
            .map(|(label, pass)| format!("item={} pass={}", label, pass))
            .collect::<Vec<_>>()
            .join("\n"),
        if capability_pass { "PASS" } else { "FAIL" },
        if ok { "PASS" } else { "FAIL" }
    );
    let report_path = runs.join(OUT);
    fs::write(&report_path, &report_text).ok();
    let memory_path = runs.join(MEMORY);
    let run = load_count(&memory_path) + 1;
    fs::write(
        runs.join(format!("eva_phase_ledger_audit_report_v{}.txt", run)),
        &report_text,
    )
    .ok();
    fs::write(
        &memory_path,
        format!("runs {}\nlast_ok {}\nlast_epoch {}\n", run, ok, epoch()),
    )
    .ok();
    print!("{}", report_text);
}
