use std::collections::BTreeSet;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use clap::Parser;

#[derive(Parser)]
#[command(
    name = "eva_claim_consistency_tamper_sweep",
    version,
    about = "Audit detection of tampered EVA numeric claims"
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
    Measured(&'static str, &'static str),
    Runs(&'static str, &'static str, &'static str),
    Source,
}

struct Target {
    label: &'static str,
    mutation: Mutation,
    expected: &'static str,
}

const SOURCE: &str = "second_world_memory_transfer.txt";
const FINAL_REPORT: &str = "eva_final_report.txt";
const FINAL_MEMORY: &str = "eva_final_report_memory.txt";
const MEASURED: &str = "MEASURED.md";
const REPORT: &str = "eva_claim_consistency_tamper_sweep.txt";
const MEMORY: &str = "eva_claim_consistency_tamper_sweep_memory.txt";
const SCRATCH: &str = "eva_claim_consistency_tamper_sweep_runs";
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
            label: "final:repro_tasks",
            mutation: Mutation::Final("eva_repro: 73 ", "eva_repro: 70 "),
            expected: "repro_tasks",
        },
        Target {
            label: "source:expected_count",
            mutation: Mutation::Runs("eva_repro_expected_count.txt", "73", "70"),
            expected: "repro_tasks",
        },
        Target {
            label: "source:final_phase",
            mutation: Mutation::Runs(FINAL_MEMORY, "last_phase 148", "last_phase 99"),
            expected: "final_phase",
        },
        Target {
            label: "final:phase_ledger_audit",
            mutation: Mutation::Final("Phase ledger audit: 135/135", "Phase ledger audit: 128/135"),
            expected: "phase_ledger_audit",
        },
        Target {
            label: "source:phase_ledger_audit",
            mutation: Mutation::Runs(
                "eva_phase_ledger_audit.txt",
                "items=135 passed=135/135",
                "items=128 passed=128/135",
            ),
            expected: "phase_ledger_audit",
        },
        Target {
            label: "final:phase_ledger_sweep",
            mutation: Mutation::Final(
                "Phase ledger tamper sweep: 137/137",
                "Phase ledger tamper sweep: 121/137",
            ),
            expected: "phase_ledger_sweep",
        },
        Target {
            label: "final:measured_evidence_audit",
            mutation: Mutation::Final(
                "Measured evidence audit: 709/709",
                "Measured evidence audit: 666/709",
            ),
            expected: "measured_evidence_audit",
        },
        Target {
            label: "final:measured_evidence_sweep",
            mutation: Mutation::Final(
                "Measured evidence tamper sweep: 707/707",
                "Measured evidence tamper sweep: 664/707",
            ),
            expected: "measured_evidence_sweep",
        },
        Target {
            label: "measured:result_binding",
            mutation: Mutation::Measured(
                "standalone audit reported `items=709 passed=709/709",
                "standalone audit reported `items=666 passed=666/709",
            ),
            expected: "measured_result_binding",
        },
        Target {
            label: "final:registry_audit",
            mutation: Mutation::Final(
                "Harness registry audit: 641/641",
                "Harness registry audit: 613/641",
            ),
            expected: "registry_audit",
        },
        Target {
            label: "source:registry_audit",
            mutation: Mutation::Runs(
                "eva_registry_audit.txt",
                "items=641 passed=641/641",
                "items=631 passed=631/641",
            ),
            expected: "registry_audit",
        },
        Target {
            label: "final:link_audit",
            mutation: Mutation::Final("Evidence link audit: 64/64", "Evidence link audit: 58/64"),
            expected: "link_audit",
        },
        Target {
            label: "final:version_history_audit",
            mutation: Mutation::Final(
                "Version history audit: 70/70",
                "Version history audit: 66/70",
            ),
            expected: "version_history_audit",
        },
        Target {
            label: "final:scope_limit_audit",
            mutation: Mutation::Final("Scope limit audit: 31/31", "Scope limit audit: 29/31"),
            expected: "scope_limit_audit",
        },
        Target {
            label: "final:report_consistency",
            mutation: Mutation::Final("Report consistency: 6/6", "Report consistency: 5/6"),
            expected: "report_consistency",
        },
        Target {
            label: "final:claim_audit",
            mutation: Mutation::Final(
                "Claim consistency audit: 16/16",
                "Claim consistency audit: 15/16",
            ),
            expected: "claim_consistency_audit",
        },
        Target {
            label: "source:claim_audit",
            mutation: Mutation::Runs(
                "eva_claim_consistency_audit.txt",
                "items=16 passed=16/16",
                "items=15 passed=15/16",
            ),
            expected: "claim_consistency_audit",
        },
        Target {
            label: "final:claim_sweep",
            mutation: Mutation::Final(
                "Claim consistency tamper sweep: 20/20",
                "Claim consistency tamper sweep: 19/20",
            ),
            expected: "claim_consistency_sweep",
        },
        Target {
            label: "source:claim_sweep",
            mutation: Mutation::Runs(
                "eva_claim_consistency_tamper_sweep.txt",
                "swept=20 rejected=20",
                "swept=19 rejected=20",
            ),
            expected: "claim_consistency_sweep",
        },
        Target {
            label: "source:source_hash",
            mutation: Mutation::Source,
            expected: "source_hash",
        },
    ]
}

fn copy_tree(runs: &Path, root: &Path, scratch: &Path) {
    fs::remove_dir_all(scratch).ok();
    fs::create_dir_all(scratch.join("runs")).ok();
    fs::create_dir_all(scratch.join("root")).ok();
    for name in [
        SOURCE,
        FINAL_REPORT,
        FINAL_MEMORY,
        "eva_repro_expected_count.txt",
        "eva_repro_report.txt",
        "eva_phase_ledger_audit.txt",
        "eva_phase_ledger_tamper_sweep.txt",
        "eva_measured_evidence_audit.txt",
        "eva_measured_evidence_tamper_sweep.txt",
        "eva_registry_audit.txt",
        "eva_evidence_link_audit.txt",
        "eva_version_history_audit.txt",
        "eva_scope_limit_audit.txt",
        "eva_report_consistency.txt",
        "eva_claim_consistency_audit.txt",
        "eva_claim_consistency_tamper_sweep.txt",
    ] {
        let source = runs.join(name);
        if source.exists() {
            fs::copy(&source, scratch.join("runs").join(name)).ok();
        }
    }
    let measured = root.join(MEASURED);
    if measured.exists() {
        fs::copy(measured, scratch.join("root").join(MEASURED)).ok();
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
    let root = scratch.join("root");
    match mutation {
        Mutation::Final(from, to) => change_text(&runs.join(FINAL_REPORT), from, to),
        Mutation::Measured(from, to) => change_text(&root.join(MEASURED), from, to),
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
    let measured_arg = scratch
        .join("root")
        .join(MEASURED)
        .to_string_lossy()
        .to_string();
    let output = match Command::new("cargo")
        .args([
            "run",
            "--quiet",
            "--bin",
            "eva_claim_consistency_audit",
            "--",
            "--runs",
            &runs_arg,
            "--root",
            &root_arg,
            "--final-report",
            &final_arg,
            "--measured",
            &measured_arg,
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
        runs.join("eva_repro_expected_count.txt"),
        runs.join("eva_repro_report.txt"),
        runs.join("eva_phase_ledger_audit.txt"),
        runs.join("eva_phase_ledger_tamper_sweep.txt"),
        runs.join("eva_measured_evidence_audit.txt"),
        runs.join("eva_measured_evidence_tamper_sweep.txt"),
        runs.join("eva_registry_audit.txt"),
        runs.join("eva_evidence_link_audit.txt"),
        runs.join("eva_version_history_audit.txt"),
        runs.join("eva_scope_limit_audit.txt"),
        runs.join("eva_report_consistency.txt"),
        runs.join("eva_claim_consistency_audit.txt"),
        runs.join("eva_claim_consistency_tamper_sweep.txt"),
        root.join(MEASURED),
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
        let expected: BTreeSet<String> = [target.expected.to_string()].into_iter().collect();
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
        "=== EVA claim consistency tamper sweep ===\nbaseline_pass={} baseline_items={} baseline_passed={} swept={} rejected={} missed={} restored_pass={} restored_passed={} real_evidence_unchanged={}\nmissed_labels={}\nCAPABILITY: {}\nVERDICT: {}\n",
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
    fs::write(runs.join(REPORT), &report_text).ok();
    let memory_path = runs.join(MEMORY);
    let run = load_count(&memory_path) + 1;
    fs::write(
        runs.join(format!(
            "eva_claim_consistency_tamper_sweep_report_v{}.txt",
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
