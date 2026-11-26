use std::collections::BTreeSet;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use clap::Parser;

#[derive(Parser)]
#[command(
    name = "eva_claim_coverage_tamper_sweep",
    version,
    about = "Audit detection of tampered EVA claim coverage"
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

enum Mutation {
    Final(&'static str, &'static str),
    Runs(&'static str, &'static str, &'static str),
    Source,
}

struct Target {
    label: &'static str,
    mutation: Mutation,
    expected: &'static [&'static str],
}

const SOURCE: &str = "second_world_memory_transfer.txt";
const FINAL_REPORT: &str = "eva_final_report.txt";
const FINAL_MEMORY: &str = "eva_final_report_memory.txt";
const AUDIT_REPORT: &str = "eva_claim_coverage_audit.txt";
const SWEEP_REPORT: &str = "eva_claim_coverage_tamper_sweep.txt";
const REPORT: &str = "eva_claim_coverage_tamper_sweep.txt";
const MEMORY: &str = "eva_claim_coverage_tamper_sweep_memory.txt";
const SCRATCH: &str = "eva_claim_coverage_tamper_sweep_runs";
const BRIDGE: &str = "/home/valentin/lab/nexus/bridges/trace-loom";

fn find_runs(explicit: Option<PathBuf>) -> PathBuf {
    if let Some(path) = explicit {
        if path.join(SOURCE).exists() {
            return path;
        }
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
            if runs.join(SOURCE).exists() {
                return runs;
            }
            current = path.parent().map(Path::to_path_buf);
        }
    }
    PathBuf::from("../../runs")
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

fn targets() -> Vec<Target> {
    vec![
        Target {
            label: "final:unknown_marker",
            mutation: Mutation::Final(
                "Claim coverage tamper sweep: 10/10",
                "Claim coverage tamper sweep: 10/10\nOrphan audit: 1/1 passed.\n",
            ),
            expected: &["coverage_count", "marker_coverage"],
        },
        Target {
            label: "final:missing_marker",
            mutation: Mutation::Final(
                "Claim consistency audit: 16/16 numeric claim items matched exact source fields across final report, MEASURED, stable reports, memory, and frozen source.\n",
                "",
            ),
            expected: &["coverage_count", "marker_presence", "numeric_shape"],
        },
        Target {
            label: "final:duplicate_marker",
            mutation: Mutation::Final(
                "Phase ledger audit: 135/135 ledger items passed across PLAN, MEASURED, final report, final memory, and frozen source.\n",
                "Phase ledger audit: 135/135 ledger items passed across PLAN, MEASURED, final report, final memory, and frozen source.\nPhase ledger audit: 135/135 ledger items passed across PLAN, MEASURED, final report, final memory, and frozen source.\n",
            ),
            expected: &["coverage_count", "marker_presence"],
        },
        Target {
            label: "final:unexpected_numeric",
            mutation: Mutation::Final(
                "Scoped cargo check: passed for all audited binaries.",
                "Scoped cargo check: passed for 1 audited binary.",
            ),
            expected: &["coverage_count", "numeric_shape"],
        },
        Target {
            label: "final:claim_binding",
            mutation: Mutation::Final(
                "Claim coverage audit: 49/49",
                "Claim coverage audit: 48/49",
            ),
            expected: &["claim_binding"],
        },
        Target {
            label: "source:claim_binding",
            mutation: Mutation::Runs(
                AUDIT_REPORT,
                "numeric_lines=49 covered=49",
                "numeric_lines=48 covered=49",
            ),
            expected: &["claim_binding"],
        },
        Target {
            label: "final:sweep_binding",
            mutation: Mutation::Final(
                "Claim coverage tamper sweep: 10/10",
                "Claim coverage tamper sweep: 9/10",
            ),
            expected: &["sweep_binding"],
        },
        Target {
            label: "source:sweep_binding",
            mutation: Mutation::Runs(SWEEP_REPORT, "swept=10 rejected=10", "swept=9 rejected=10"),
            expected: &["sweep_binding"],
        },
        Target {
            label: "source:final_phase",
            mutation: Mutation::Runs(FINAL_MEMORY, "last_phase 147", "last_phase 99"),
            expected: &["final_phase"],
        },
        Target {
            label: "source:source_hash",
            mutation: Mutation::Source,
            expected: &["source_hash"],
        },
    ]
}

fn copy_tree(runs: &Path, _root: &Path, scratch: &Path) {
    fs::remove_dir_all(scratch).ok();
    fs::create_dir_all(scratch.join("runs")).ok();
    fs::create_dir_all(scratch.join("root")).ok();
    for name in [
        SOURCE,
        FINAL_REPORT,
        FINAL_MEMORY,
        AUDIT_REPORT,
        SWEEP_REPORT,
    ] {
        let source = runs.join(name);
        if source.exists() {
            fs::copy(&source, scratch.join("runs").join(name)).ok();
        }
    }
}

fn change_text(path: &Path, from: &str, to: &str) -> bool {
    let original = read(path);
    if !original.contains(from) {
        return false;
    }
    let mutated = original.replacen(from, to, 1);
    let changed = mutated != original;
    fs::write(path, mutated).is_ok() && changed
}

fn apply(mutation: &Mutation, scratch: &Path) -> bool {
    let runs = scratch.join("runs");
    match mutation {
        Mutation::Final(from, to) => change_text(&runs.join(FINAL_REPORT), from, to),
        Mutation::Runs(name, from, to) => change_text(&runs.join(name), from, to),
        Mutation::Source => {
            let path = runs.join(SOURCE);
            let original = read(&path);
            let first = original.chars().next().unwrap_or('x');
            let replacement = if first == 'x' { 'y' } else { 'x' };
            let mutated = format!("{}{}", replacement, &original[first.len_utf8()..]);
            let changed = mutated != original;
            fs::write(path, mutated).is_ok() && changed
        }
    }
}

fn run_audit(scratch: &Path) -> Audit {
    let runs_arg = scratch.join("runs").to_string_lossy().to_string();
    let root_arg = scratch.join("root").to_string_lossy().to_string();
    let final_arg = scratch
        .join("runs")
        .join(FINAL_REPORT)
        .to_string_lossy()
        .to_string();
    let output = match Command::new("cargo")
        .args([
            "run",
            "--quiet",
            "--bin",
            "eva_claim_coverage_audit",
            "--",
            "--runs",
            &runs_arg,
            "--root",
            &root_arg,
            "--final-report",
            &final_arg,
            "--no-write",
        ])
        .current_dir(BRIDGE)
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
    let protected = vec![
        runs.join(SOURCE),
        runs.join(FINAL_REPORT),
        runs.join(FINAL_MEMORY),
        runs.join(AUDIT_REPORT),
        runs.join(SWEEP_REPORT),
    ];
    let before = snapshot(&protected);
    copy_tree(&runs, &root, &scratch);
    let baseline = run_audit(&scratch);
    let all_targets = targets();
    let mut rejected = Vec::new();
    let mut missed = Vec::new();
    for target in &all_targets {
        copy_tree(&runs, &root, &scratch);
        let changed = apply(&target.mutation, &scratch);
        let output = run_audit(&scratch);
        let actual: BTreeSet<String> = output.failed_labels.into_iter().collect();
        let expected: BTreeSet<String> = target
            .expected
            .iter()
            .map(|label| label.to_string())
            .collect();
        if changed && !output.pass && actual == expected {
            rejected.push(target.label.to_string());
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
    copy_tree(&runs, &root, &scratch);
    let restored = run_audit(&scratch);
    let after = snapshot(&protected);
    let real_unchanged = before == after;
    let ok = baseline.pass
        && baseline.items == 10
        && baseline.passed == 10
        && rejected.len() == all_targets.len()
        && missed.is_empty()
        && restored.pass
        && restored.items == 10
        && restored.passed == 10
        && real_unchanged;
    let report_text = format!(
        "=== EVA claim coverage tamper sweep ===\nbaseline_pass={} baseline_items={} baseline_passed={} swept={} rejected={} missed={} restored_pass={} restored_items={} restored_passed={} real_evidence_unchanged={}\nmissed_labels={}\nCAPABILITY: {}\nVERDICT: {}\n",
        baseline.pass,
        baseline.items,
        baseline.passed,
        all_targets.len(),
        rejected.len(),
        missed.len(),
        restored.pass,
        restored.items,
        restored.passed,
        real_unchanged,
        missed.join(","),
        if ok { "PASS" } else { "FAIL" },
        if ok { "PASS" } else { "FAIL" }
    );
    fs::write(runs.join(REPORT), &report_text).ok();
    let memory_path = runs.join(MEMORY);
    let run = load_count(&memory_path) + 1;
    fs::write(
        runs.join(format!(
            "eva_claim_coverage_tamper_sweep_report_v{}.txt",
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
