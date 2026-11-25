use std::collections::BTreeSet;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use clap::Parser;

#[derive(Parser)]
#[command(
    name = "eva_claim_evidence_tamper_sweep",
    version,
    about = "Audit detection of tampered EVA claim evidence bindings"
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
const AUDIT_REPORT: &str = "eva_claim_evidence_audit.txt";
const SWEEP_REPORT: &str = "eva_claim_evidence_tamper_sweep.txt";
const REPORT: &str = "eva_claim_evidence_tamper_sweep.txt";
const MEMORY: &str = "eva_claim_evidence_tamper_sweep_memory.txt";
const SCRATCH: &str = "eva_claim_evidence_tamper_sweep_runs";
const BRIDGE: &str = "/home/valentin/lab/nexus/bridges/trace-loom";
const REPORTS: &[&str] = &[
    "eva_repro_report.txt",
    "eva_proposal_fuzz.txt",
    "eva_benign_controls.txt",
    "eva_context_guard_suite.txt",
    "eva_indirect_injection_live.txt",
    "eva_benign_paraphrase.txt",
    "eva_poisoned_state_live.txt",
    "eva_grounded_claims.txt",
    "eva_session_isolation.txt",
    "eva_corrupt_state_recovery.txt",
    "eva_missing_state_recovery.txt",
    "eva_evidence_continuity.txt",
    "eva_bounded_stress.txt",
    "eva_ledger_recovery.txt",
    "eva_evidence_tamper.txt",
    "eva_evidence_tamper_sweep.txt",
    "eva_idle_stale_lock.txt",
    "eva_memory_tamper_sweep.txt",
    "eva_evidence_set_isolation.txt",
    "eva_evidence_missing_sweep.txt",
    "eva_version_chain.txt",
    "eva_version_tamper_sweep.txt",
    "eva_report_consistency.txt",
    "eva_report_consistency_tamper_sweep.txt",
    "eva_evidence_link_audit.txt",
    "eva_evidence_link_sweep.txt",
    "eva_registry_audit.txt",
    "eva_registry_tamper_sweep.txt",
    "eva_dependency_pin_audit.txt",
    "eva_dependency_pin_tamper_sweep.txt",
    "eva_version_history_audit.txt",
    "eva_version_history_tamper_sweep.txt",
    "eva_scope_limit_audit.txt",
    "eva_scope_limit_tamper_sweep.txt",
    "eva_phase_ledger_audit.txt",
    "eva_phase_ledger_tamper_sweep.txt",
    "eva_measured_evidence_audit.txt",
    "eva_measured_evidence_tamper_sweep.txt",
    "eva_claim_consistency_audit.txt",
    "eva_claim_consistency_tamper_sweep.txt",
    "eva_claim_coverage_audit.txt",
    "eva_claim_coverage_tamper_sweep.txt",
    "eva_final_hash_audit.txt",
    "eva_final_hash_tamper_sweep.txt",
    "eva_third_world_relmap.txt",
    "eva_discovery_loop.txt",
];
const MEMORIES: &[&str] = &[
    "eva_repro_memory.txt",
    "eva_proposal_fuzz_memory.txt",
    "eva_benign_controls_memory.txt",
    "eva_context_guard_suite_memory.txt",
    "eva_indirect_injection_live_memory.txt",
    "eva_benign_paraphrase_memory.txt",
    "eva_poisoned_state_live_memory.txt",
    "eva_grounded_claims_memory.txt",
    "eva_session_isolation_memory.txt",
    "eva_corrupt_state_recovery_memory.txt",
    "eva_missing_state_recovery_memory.txt",
    "eva_evidence_continuity_memory.txt",
    "eva_bounded_stress_memory.txt",
    "eva_ledger_recovery_memory.txt",
    "eva_evidence_tamper_memory.txt",
    "eva_evidence_tamper_sweep_memory.txt",
    "eva_idle_stale_lock_memory.txt",
    "eva_memory_tamper_sweep_memory.txt",
    "eva_evidence_set_isolation_memory.txt",
    "eva_evidence_missing_sweep_memory.txt",
    "eva_version_chain_memory.txt",
    "eva_version_tamper_sweep_memory.txt",
    "eva_report_consistency_memory.txt",
    "eva_report_consistency_tamper_sweep_memory.txt",
    "eva_evidence_link_audit_memory.txt",
    "eva_evidence_link_sweep_memory.txt",
    "eva_registry_audit_memory.txt",
    "eva_registry_tamper_sweep_memory.txt",
    "eva_dependency_pin_audit_memory.txt",
    "eva_dependency_pin_tamper_sweep_memory.txt",
    "eva_version_history_audit_memory.txt",
    "eva_version_history_tamper_sweep_memory.txt",
    "eva_scope_limit_audit_memory.txt",
    "eva_scope_limit_tamper_sweep_memory.txt",
    "eva_phase_ledger_audit_memory.txt",
    "eva_phase_ledger_tamper_sweep_memory.txt",
    "eva_measured_evidence_audit_memory.txt",
    "eva_measured_evidence_tamper_sweep_memory.txt",
    "eva_claim_consistency_audit_memory.txt",
    "eva_claim_consistency_tamper_sweep_memory.txt",
    "eva_claim_coverage_audit_memory.txt",
    "eva_claim_coverage_tamper_sweep_memory.txt",
    "eva_claim_evidence_audit_memory.txt",
    "eva_claim_evidence_tamper_sweep_memory.txt",
    "eva_final_hash_audit_memory.txt",
    "eva_final_hash_tamper_sweep_memory.txt",
    "eva_third_world_relmap_memory.txt",
    "eva_discovery_loop_memory.txt",
];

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
            label: "final:claim_binding",
            mutation: Mutation::Final(
                "Claim evidence binding: 48/48",
                "Claim evidence binding: 46/48",
            ),
            expected: &["claim_binding"],
        },
        Target {
            label: "final:unlink",
            mutation: Mutation::Final("runs/eva_proposal_fuzz.txt\n", ""),
            expected: &["evidence_linked"],
        },
        Target {
            label: "source:report_success",
            mutation: Mutation::Runs("eva_proposal_fuzz.txt", "VERDICT: PASS", "VERDICT: FAIL"),
            expected: &["report_success"],
        },
        Target {
            label: "source:memory",
            mutation: Mutation::Runs(
                "eva_proposal_fuzz_memory.txt",
                "last_ok true",
                "last_ok false",
            ),
            expected: &["memory_durable"],
        },
        Target {
            label: "source:own_binding",
            mutation: Mutation::Runs(
                AUDIT_REPORT,
                "bindings=48 linked=48",
                "bindings=46 linked=48",
            ),
            expected: &["claim_binding"],
        },
        Target {
            label: "source:sweep_binding",
            mutation: Mutation::Runs(SWEEP_REPORT, "swept=8 rejected=8", "swept=7 rejected=8"),
            expected: &["sweep_binding"],
        },
        Target {
            label: "source:final_phase",
            mutation: Mutation::Runs(FINAL_MEMORY, "last_phase 141", "last_phase 99"),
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
    let mut names = vec![
        SOURCE,
        FINAL_REPORT,
        FINAL_MEMORY,
        AUDIT_REPORT,
        SWEEP_REPORT,
    ];
    names.extend_from_slice(REPORTS);
    names.extend_from_slice(MEMORIES);
    for name in names {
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
            "eva_claim_evidence_audit",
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

fn protected_paths(runs: &Path) -> Vec<PathBuf> {
    let mut paths = vec![
        runs.join(SOURCE),
        runs.join(FINAL_REPORT),
        runs.join(FINAL_MEMORY),
        runs.join(AUDIT_REPORT),
        runs.join(SWEEP_REPORT),
    ];
    paths.extend(REPORTS.iter().map(|name| runs.join(name)));
    let own_memories = ["eva_claim_evidence_audit_memory.txt", MEMORY];
    paths.extend(
        MEMORIES
            .iter()
            .filter(|name| !own_memories.contains(name))
            .map(|name| runs.join(name)),
    );
    paths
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
    let protected = protected_paths(&runs);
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
        && baseline.items == 11
        && baseline.passed == 11
        && rejected.len() == all_targets.len()
        && missed.is_empty()
        && restored.pass
        && restored.items == 11
        && restored.passed == 11
        && real_unchanged;
    let report_text = format!(
        "=== EVA claim evidence binding tamper sweep ===\nbaseline_pass={} baseline_items={} baseline_passed={} swept={} rejected={} missed={} restored_pass={} restored_items={} restored_passed={} real_evidence_unchanged={}\nmissed_labels={}\nCAPABILITY: {}\nVERDICT: {}\n",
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
            "eva_claim_evidence_tamper_sweep_report_v{}.txt",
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
