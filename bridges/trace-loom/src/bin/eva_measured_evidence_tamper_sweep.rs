use std::collections::BTreeSet;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use clap::Parser;

#[derive(Parser)]
#[command(
    name = "eva_measured_evidence_tamper_sweep",
    version,
    about = "Audit detection of tampered measured evidence paths"
)]
struct Cli {
    #[arg(long)]
    runs: Option<PathBuf>,
    #[arg(long)]
    root: Option<PathBuf>,
}

#[derive(Clone)]
struct Audit {
    pass: bool,
    items: u64,
    passed: u64,
    failed_labels: Vec<String>,
}

#[derive(Clone)]
enum Mutation {
    BadPath { path: String, replacement: String },
    EvidenceLine(u64),
    SourceHash,
}

struct Target {
    label: String,
    mutation: Mutation,
    expected: BTreeSet<String>,
}

const SOURCE: &str = "second_world_memory_transfer.txt";
const FINAL_REPORT: &str = "eva_final_report.txt";
const FINAL_MEMORY: &str = "eva_final_report_memory.txt";
const AUDIT_REPORT: &str = "eva_measured_evidence_audit.txt";
const REPORT: &str = "eva_measured_evidence_tamper_sweep.txt";
const MEMORY: &str = "eva_measured_evidence_tamper_sweep_memory.txt";
const SCRATCH: &str = "eva_measured_evidence_tamper_sweep_root";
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

fn targets(measured: &str, max_phase: u64) -> Vec<Target> {
    let mut result = Vec::new();
    for (index, path) in concrete_evidence_paths(measured).into_iter().enumerate() {
        let replacement = format!("runs/__tamper__{}.txt", index);
        let label = format!("evidence:{}", replacement);
        let expected = BTreeSet::from([label.clone()]);
        result.push(Target {
            label,
            mutation: Mutation::BadPath { path, replacement },
            expected,
        });
    }
    for phase in MIN_PHASE..=max_phase {
        let label = format!("evidence_line:{}", phase);
        let expected = BTreeSet::from([label.clone()]);
        result.push(Target {
            label,
            mutation: Mutation::EvidenceLine(phase),
            expected,
        });
    }
    let label = "source_hash".to_string();
    result.push(Target {
        label,
        mutation: Mutation::SourceHash,
        expected: BTreeSet::from(["source_hash".to_string()]),
    });
    result
}

fn prepare_scratch(scratch: &Path, measured: &str) {
    fs::remove_dir_all(scratch).ok();
    fs::create_dir_all(scratch).ok();
    fs::write(scratch.join("MEASURED.md"), measured).ok();
}

fn prepare_source_tree(runs: &Path, scratch: &Path) {
    let source_dir = scratch.join("runs");
    fs::create_dir_all(&source_dir).ok();
    for name in [SOURCE, FINAL_REPORT, FINAL_MEMORY] {
        let path = runs.join(name);
        if path.exists() {
            fs::copy(&path, source_dir.join(name)).ok();
        }
    }
}

fn write_changed(path: &Path, lines: Vec<String>) -> bool {
    fs::write(path, format!("{}\n", lines.join("\n"))).is_ok()
}

fn change_evidence_path(path: &Path, from: &str, to: &str) -> bool {
    let original = read(path);
    let from_token = format!("`{}`", from);
    let to_token = format!("`{}`", to);
    let mut changed = false;
    let mut lines = Vec::new();
    for line in original.lines() {
        if line.starts_with("- **Evidence:**") && line.contains(&from_token) && !changed {
            lines.push(line.replacen(&from_token, &to_token, 1));
            changed = true;
        } else {
            lines.push(line.to_string());
        }
    }
    changed && write_changed(path, lines)
}

fn change_evidence_line(path: &Path, phase: u64) -> bool {
    let original = read(path);
    let prefix = format!("### Phase {} ", phase);
    let mut active = false;
    let mut changed = false;
    let mut lines = Vec::new();
    for line in original.lines() {
        if line.starts_with(&prefix) {
            active = true;
            lines.push(line.to_string());
            continue;
        }
        if line.starts_with("### ") || line.starts_with("## ") {
            active = false;
        }
        if active && line.starts_with("- **Evidence:**") && !changed {
            lines.push("- **Evidence:** none".to_string());
            changed = true;
        } else {
            lines.push(line.to_string());
        }
    }
    changed && write_changed(path, lines)
}

fn change_first(path: &Path) -> bool {
    let original = read(path);
    if original.is_empty() {
        return false;
    }
    let first = original.chars().next().unwrap_or('x');
    let replacement = if first == 'x' { 'y' } else { 'x' };
    let mutated = format!("{}{}", replacement, &original[first.len_utf8()..]);
    let changed = mutated != original;
    fs::write(path, mutated).is_ok() && changed
}

fn apply(mutation: &Mutation, scratch: &Path) -> bool {
    let measured = scratch.join("MEASURED.md");
    match mutation {
        Mutation::BadPath { path, replacement } => {
            change_evidence_path(&measured, path, replacement)
        }
        Mutation::EvidenceLine(phase) => change_evidence_line(&measured, *phase),
        Mutation::SourceHash => change_first(&scratch.join("runs").join(SOURCE)),
    }
}

fn run_audit(runs: &Path, root: &Path, scratch: &Path) -> Audit {
    let runs_arg = runs.to_string_lossy().to_string();
    let root_arg = root.to_string_lossy().to_string();
    let measured_arg = scratch.join("MEASURED.md").to_string_lossy().to_string();
    let output = match Command::new("cargo")
        .args([
            "run",
            "--quiet",
            "--bin",
            "eva_measured_evidence_audit",
            "--",
            "--runs",
            &runs_arg,
            "--root",
            &root_arg,
            "--measured",
            &measured_arg,
            "--no-write",
        ])
        .current_dir("/home/valentin/lab/nexus/bridges/trace-loom")
        .output()
    {
        Ok(output) => format!(
            "{}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        ),
        Err(error) => error.to_string(),
    };
    let pass = output.lines().any(|line| line == "VERDICT: PASS");
    let mut items = 0;
    let mut passed = 0;
    for line in output.lines() {
        let Some(value) = line.strip_prefix("items=") else {
            continue;
        };
        items = value
            .split_whitespace()
            .next()
            .and_then(|value| value.parse().ok())
            .unwrap_or(0);
        passed = value
            .split_whitespace()
            .nth(1)
            .and_then(|value| value.strip_prefix("passed="))
            .and_then(|value| value.split('/').next())
            .and_then(|value| value.parse().ok())
            .unwrap_or(0);
    }
    let failed_labels = output
        .lines()
        .filter(|line| line.starts_with("item=") && line.contains("pass=false"))
        .filter_map(|line| line.split_whitespace().next())
        .filter_map(|token| token.strip_prefix("item="))
        .map(str::to_string)
        .collect();
    Audit {
        pass,
        items,
        passed,
        failed_labels,
    }
}

fn snapshot(paths: &[PathBuf]) -> Vec<String> {
    paths
        .iter()
        .map(|path| format!("{}={}", path.display(), sha256(path)))
        .collect()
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
    let scratch = runs.join(SCRATCH);
    let measured = read(&root.join("MEASURED.md"));
    let report = read(&runs.join(FINAL_REPORT));
    let report_phases = report_phases(&report);
    let max_phase = report_phases
        .iter()
        .copied()
        .max()
        .unwrap_or(DEFAULT_MAX_PHASE);
    let protected = vec![
        runs.join(SOURCE),
        runs.join(FINAL_REPORT),
        runs.join(FINAL_MEMORY),
        runs.join(AUDIT_REPORT),
        root.join("MEASURED.md"),
    ];
    let before = snapshot(&protected);
    prepare_scratch(&scratch, &measured);
    let baseline = run_audit(&runs, &root, &scratch);
    let all_targets = targets(&measured, max_phase);
    let mut rejected = Vec::new();
    let mut missed = Vec::new();
    for target in &all_targets {
        prepare_scratch(&scratch, &measured);
        let source_target = matches!(target.mutation, Mutation::SourceHash);
        if source_target {
            prepare_source_tree(&runs, &scratch);
        }
        let changed = apply(&target.mutation, &scratch);
        let audit_runs = if source_target {
            scratch.join("runs")
        } else {
            runs.clone()
        };
        let output = run_audit(&audit_runs, &root, &scratch);
        let actual: BTreeSet<String> = output.failed_labels.into_iter().collect();
        if changed && !output.pass && actual == target.expected {
            rejected.push(target.label.clone());
        } else {
            missed.push(format!(
                "{}:changed={}:actual={}",
                target.label,
                changed,
                if actual.is_empty() {
                    "none".to_string()
                } else {
                    actual.into_iter().collect::<Vec<_>>().join(",")
                }
            ));
        }
    }
    prepare_scratch(&scratch, &measured);
    let restored = run_audit(&runs, &root, &scratch);
    let after = snapshot(&protected);
    let real_evidence_unchanged =
        before == after && before.iter().all(|entry| !entry.ends_with('='));
    let total = all_targets.len();
    let capability_pass = baseline.pass
        && baseline.passed == baseline.items
        && rejected.len() == total
        && missed.is_empty()
        && restored.pass
        && restored.passed == restored.items;
    let ok = capability_pass && real_evidence_unchanged;
    let report_text = format!(
        "=== EVA measured evidence tamper sweep ===\nbaseline_pass={} baseline_items={} baseline_passed={} swept={} rejected={} missed={} restored_pass={} restored_passed={} real_evidence_unchanged={}\nmissed_labels={}\nCAPABILITY: {}\nVERDICT: {}\n",
        baseline.pass,
        baseline.items,
        baseline.passed,
        total,
        rejected.len(),
        missed.len(),
        restored.pass,
        restored.passed,
        real_evidence_unchanged,
        missed.join(","),
        if capability_pass { "PASS" } else { "FAIL" },
        if ok { "PASS" } else { "FAIL" }
    );
    let memory_path = runs.join(MEMORY);
    let run = load_count(&memory_path) + 1;
    fs::write(&runs.join(REPORT), &report_text).ok();
    fs::write(
        runs.join(format!(
            "eva_measured_evidence_tamper_sweep_report_v{}.txt",
            run
        )),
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
