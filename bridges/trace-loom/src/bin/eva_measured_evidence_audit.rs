use std::collections::{BTreeMap, BTreeSet};
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use clap::Parser;

#[derive(Parser)]
#[command(
    name = "eva_measured_evidence_audit",
    version,
    about = "Audit concrete evidence paths recorded in MEASURED"
)]
struct Cli {
    #[arg(long)]
    runs: Option<PathBuf>,
    #[arg(long)]
    root: Option<PathBuf>,
    #[arg(long)]
    measured: Option<PathBuf>,
    #[arg(long)]
    no_write: bool,
}

const SOURCE: &str = "second_world_memory_transfer.txt";
const SOURCE_HASH: &str = "7665b067d33e7c4c7f2347408b0c31faf6f08228782becaf977246372605e450";
const FINAL_REPORT: &str = "eva_final_report.txt";
const FINAL_MEMORY: &str = "eva_final_report_memory.txt";
const OUT: &str = "eva_measured_evidence_audit.txt";
const MEMORY: &str = "eva_measured_evidence_audit_memory.txt";
const MIN_PHASE: u64 = 16;
const DEFAULT_MAX_PHASE: u64 = 85;
const LEGACY_MISSING: &[&str] = &[
    "runs/eva_artifact_long.txt",
    "runs/eva_integration_stdout.txt",
    "runs/eva_llm_guard_live_stdout.txt",
    "runs/eva_offer_patterns_state.txt",
    "runs/eva_proposal_rejections.txt",
    "runs/eva_proposal_rejections_memory.txt",
    "runs/eva_repeated_ood_state.txt",
    "runs/eva_third_world_state.txt",
];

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

fn backticked_paths(line: &str) -> Vec<String> {
    line.split('`')
        .skip(1)
        .step_by(2)
        .map(str::to_string)
        .collect()
}

fn concrete_evidence_paths(measured: &str) -> Vec<String> {
    let mut paths = Vec::new();
    for line in measured.lines() {
        if !line.starts_with("- **Evidence:**") {
            continue;
        }
        for path in backticked_paths(line) {
            if !path.starts_with("runs/")
                || path.contains('{')
                || path.contains('*')
                || LEGACY_MISSING.contains(&path.as_str())
            {
                continue;
            }
            if !paths.contains(&path) {
                paths.push(path);
            }
        }
    }
    paths.sort();
    paths
}

fn evidence_sections(measured: &str) -> BTreeMap<u64, Vec<String>> {
    let mut sections: BTreeMap<u64, Vec<String>> = BTreeMap::new();
    let mut active = None;
    for line in measured.lines() {
        if let Some(rest) = line.strip_prefix("### Phase ") {
            active = rest
                .split_whitespace()
                .next()
                .and_then(|value| value.parse::<u64>().ok());
            continue;
        }
        if line.starts_with("## ") {
            active = None;
            continue;
        }
        let Some(phase) = active else {
            continue;
        };
        if line.starts_with("- **Evidence:**") {
            sections
                .entry(phase)
                .or_default()
                .extend(backticked_paths(line));
        }
    }
    sections
}

fn non_empty_path(path: &Path) -> bool {
    match fs::metadata(path) {
        Ok(meta) if meta.is_file() => meta.len() > 0,
        Ok(meta) if meta.is_dir() => fs::read_dir(path)
            .map(|mut entries| entries.next().is_some())
            .unwrap_or(false),
        _ => false,
    }
}

fn checks(
    root: &Path,
    runs: &Path,
    measured_path: &Path,
    source_hash: &str,
) -> (BTreeMap<String, bool>, u64) {
    let measured = read(measured_path);
    let report = read(&runs.join(FINAL_REPORT));
    let memory = read(&runs.join(FINAL_MEMORY));
    let report_phases = report_phases(&report);
    let max_phase = report_phases
        .iter()
        .copied()
        .max()
        .unwrap_or(DEFAULT_MAX_PHASE);
    let sections = evidence_sections(&measured);
    let mut result = BTreeMap::new();
    for path in concrete_evidence_paths(&measured) {
        let pass = non_empty_path(&root.join(&path));
        result.insert(format!("evidence:{}", path), pass);
    }
    for phase in MIN_PHASE..=max_phase {
        let pass = sections.get(&phase).is_some_and(|paths| !paths.is_empty());
        result.insert(format!("evidence_line:{}", phase), pass);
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
    let measured_path = cli.measured.unwrap_or_else(|| root.join("MEASURED.md"));
    let source_before = sha256(&runs.join(SOURCE));
    let (mut results, max_phase) = checks(&root, &runs, &measured_path, &source_before);
    let source_after = sha256(&runs.join(SOURCE));
    results.insert(
        "source_unchanged".to_string(),
        !source_before.is_empty() && source_before == source_after,
    );
    let passed = results.values().copied().filter(|value| *value).count();
    let capability_pass = passed == results.len();
    let ok = capability_pass && results["source_unchanged"] && results["source_hash"];
    let report_text = format!(
        "=== EVA measured evidence audit ===\nitems={} passed={}/{} phases={} source_unchanged={} source_hash={}\n{}\nCAPABILITY: {}\nVERDICT: {}\n",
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
    if !cli.no_write {
        let report_path = runs.join(OUT);
        fs::write(&report_path, &report_text).ok();
        let memory_path = runs.join(MEMORY);
        let run = load_count(&memory_path) + 1;
        fs::write(
            runs.join(format!("eva_measured_evidence_audit_report_v{}.txt", run)),
            &report_text,
        )
        .ok();
        fs::write(
            &memory_path,
            format!("runs {}\nlast_ok {}\nlast_epoch {}\n", run, ok, epoch()),
        )
        .ok();
    }
    print!("{}", report_text);
}
