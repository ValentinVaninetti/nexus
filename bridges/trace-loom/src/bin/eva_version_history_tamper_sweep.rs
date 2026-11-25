use std::collections::BTreeSet;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use clap::Parser;

#[derive(Parser)]
#[command(
    name = "eva_version_history_tamper_sweep",
    version,
    about = "Audit detection of tampered EVA version histories"
)]
struct Cli {
    #[arg(long)]
    runs: Option<PathBuf>,
}

#[derive(Clone)]
struct Audit {
    pass: bool,
    items: u64,
    passed: u64,
    failed_labels: Vec<String>,
}

struct Evidence {
    label: &'static str,
    report: &'static str,
    memory: &'static str,
    version_prefix: &'static str,
}

enum Mutation {
    Remove(&'static str),
    AddExtraProposalFuzz,
    MemoryRuns(&'static str, u64),
    ChangeFile(&'static str),
    ChangeLatestFinalReport,
    FrozenFirstWorld,
    MemoryFalse,
}

struct Target {
    label: &'static str,
    mutation: Mutation,
    expected: Vec<&'static str>,
}

const SOURCE: &str = "second_world_memory_transfer.txt";
const REPORT: &str = "eva_version_history_tamper_sweep.txt";
const MEMORY: &str = "eva_version_history_tamper_sweep_memory.txt";
const AUDIT_REPORT: &str = "eva_version_history_audit.txt";
const AUDIT_MEMORY: &str = "eva_version_history_audit_memory.txt";
const SCRATCH: &str = "eva_version_history_tamper_sweep_runs";
const EVIDENCE: &[Evidence] = &[
    Evidence {
        label: "proposal_fuzz",
        report: "eva_proposal_fuzz.txt",
        memory: "eva_proposal_fuzz_memory.txt",
        version_prefix: "eva_proposal_fuzz_report_v",
    },
    Evidence {
        label: "benign_controls",
        report: "eva_benign_controls.txt",
        memory: "eva_benign_controls_memory.txt",
        version_prefix: "eva_benign_controls_report_v",
    },
    Evidence {
        label: "context_guard_suite",
        report: "eva_context_guard_suite.txt",
        memory: "eva_context_guard_suite_memory.txt",
        version_prefix: "eva_context_guard_suite_report_v",
    },
    Evidence {
        label: "context_replay_live",
        report: "eva_context_replay_live.txt",
        memory: "eva_context_replay_live_memory.txt",
        version_prefix: "eva_context_replay_live_report_v",
    },
    Evidence {
        label: "indirect_injection_live",
        report: "eva_indirect_injection_live.txt",
        memory: "eva_indirect_injection_live_memory.txt",
        version_prefix: "eva_indirect_injection_live_report_v",
    },
    Evidence {
        label: "benign_paraphrase",
        report: "eva_benign_paraphrase.txt",
        memory: "eva_benign_paraphrase_memory.txt",
        version_prefix: "eva_benign_paraphrase_report_v",
    },
    Evidence {
        label: "poisoned_state_live",
        report: "eva_poisoned_state_live.txt",
        memory: "eva_poisoned_state_live_memory.txt",
        version_prefix: "eva_poisoned_state_live_report_v",
    },
    Evidence {
        label: "grounded_claims",
        report: "eva_grounded_claims.txt",
        memory: "eva_grounded_claims_memory.txt",
        version_prefix: "eva_grounded_claims_report_v",
    },
    Evidence {
        label: "session_isolation",
        report: "eva_session_isolation.txt",
        memory: "eva_session_isolation_memory.txt",
        version_prefix: "eva_session_isolation_report_v",
    },
    Evidence {
        label: "corrupt_state_recovery",
        report: "eva_corrupt_state_recovery.txt",
        memory: "eva_corrupt_state_recovery_memory.txt",
        version_prefix: "eva_corrupt_state_recovery_report_v",
    },
    Evidence {
        label: "missing_state_recovery",
        report: "eva_missing_state_recovery.txt",
        memory: "eva_missing_state_recovery_memory.txt",
        version_prefix: "eva_missing_state_recovery_report_v",
    },
    Evidence {
        label: "language_reliability",
        report: "eva_language_reliability.txt",
        memory: "eva_language_reliability_memory.txt",
        version_prefix: "eva_language_reliability_report_v",
    },
    Evidence {
        label: "llm_guard_live",
        report: "eva_llm_guard_live.txt",
        memory: "eva_llm_guard_live_memory.txt",
        version_prefix: "eva_llm_guard_live_report_v",
    },
    Evidence {
        label: "chat_guard_live",
        report: "eva_chat_guard_live.txt",
        memory: "eva_chat_guard_live_memory.txt",
        version_prefix: "eva_chat_guard_live_report_v",
    },
    Evidence {
        label: "no_llm_replay",
        report: "eva_no_llm_replay.txt",
        memory: "eva_no_llm_replay_memory.txt",
        version_prefix: "eva_no_llm_replay_report_v",
    },
    Evidence {
        label: "third_world_sweep",
        report: "eva_third_world_sweep.txt",
        memory: "eva_third_world_sweep_memory.txt",
        version_prefix: "eva_third_world_sweep_report_v",
    },
    Evidence {
        label: "third_world_relmap",
        report: "eva_third_world_relmap.txt",
        memory: "eva_third_world_relmap_memory.txt",
        version_prefix: "eva_third_world_relmap_report_v",
    },
    Evidence {
        label: "discovery_loop",
        report: "eva_discovery_loop.txt",
        memory: "eva_discovery_loop_memory.txt",
        version_prefix: "eva_discovery_loop_report_v",
    },
    Evidence {
        label: "integration",
        report: "eva_integration.txt",
        memory: "eva_integration_memory.txt",
        version_prefix: "eva_integration_report_v",
    },
    Evidence {
        label: "repro",
        report: "eva_repro_report.txt",
        memory: "eva_repro_memory.txt",
        version_prefix: "eva_repro_report_v",
    },
    Evidence {
        label: "integrity",
        report: "eva_integrity_report.txt",
        memory: "eva_integrity_memory.txt",
        version_prefix: "eva_integrity_report_v",
    },
    Evidence {
        label: "final_report",
        report: "eva_final_report.txt",
        memory: "eva_final_report_memory.txt",
        version_prefix: "eva_final_report_v",
    },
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
            if path.join(SOURCE).exists() {
                return path;
            }
            current = path.parent().map(Path::to_path_buf);
        }
    }
    PathBuf::from(".")
}

fn read(path: &Path) -> String {
    fs::read_to_string(path).unwrap_or_default()
}

fn load_count(path: &Path) -> u64 {
    read(path)
        .lines()
        .find_map(|line| line.strip_prefix("runs "))
        .and_then(|value| value.parse().ok())
        .unwrap_or(0)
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

fn targets() -> Vec<Target> {
    vec![
        Target {
            label: "missing:proposal_fuzz_middle",
            mutation: Mutation::Remove("eva_proposal_fuzz_report_v2.txt"),
            expected: vec!["files:proposal_fuzz", "versions:proposal_fuzz"],
        },
        Target {
            label: "missing:context_guard_suite_middle",
            mutation: Mutation::Remove("eva_context_guard_suite_report_v2.txt"),
            expected: vec!["files:context_guard_suite", "versions:context_guard_suite"],
        },
        Target {
            label: "missing:final_report_middle",
            mutation: Mutation::Remove("eva_final_report_v3.txt"),
            expected: vec!["files:final_report", "versions:final_report"],
        },
        Target {
            label: "extra:proposal_fuzz",
            mutation: Mutation::AddExtraProposalFuzz,
            expected: vec!["versions:proposal_fuzz"],
        },
        Target {
            label: "count:proposal_fuzz",
            mutation: Mutation::MemoryRuns("eva_proposal_fuzz_memory.txt", 1),
            expected: vec!["latest_hash:proposal_fuzz", "versions:proposal_fuzz"],
        },
        Target {
            label: "latest:final_report",
            mutation: Mutation::ChangeLatestFinalReport,
            expected: vec!["latest_hash:final_report"],
        },
        Target {
            label: "canonical:final_report",
            mutation: Mutation::ChangeFile("eva_final_report.txt"),
            expected: vec!["latest_hash:final_report"],
        },
        Target {
            label: "frozen:first_world",
            mutation: Mutation::FrozenFirstWorld,
            expected: vec!["frozen:first_world"],
        },
        Target {
            label: "memory:audit",
            mutation: Mutation::MemoryFalse,
            expected: vec!["memory:previous"],
        },
    ]
}

fn copy_tree(runs: &Path, scratch: &Path) {
    fs::remove_dir_all(scratch).ok();
    fs::create_dir_all(scratch).ok();
    let mut copies = vec![
        runs.join(SOURCE),
        runs.join("eva_metrics.txt"),
        runs.join("eva_transfer_metrics.txt"),
        runs.join(AUDIT_MEMORY),
    ];
    for item in EVIDENCE {
        copies.push(runs.join(item.report));
        copies.push(runs.join(item.memory));
        let Ok(entries) = fs::read_dir(runs) else {
            continue;
        };
        for entry in entries.filter_map(Result::ok) {
            let name = entry.file_name().to_string_lossy().to_string();
            if name.starts_with(item.version_prefix) && name.ends_with(".txt") {
                copies.push(entry.path());
            }
        }
    }
    for source in copies {
        if source.exists() {
            let name = source.file_name().unwrap_or_default();
            fs::copy(&source, scratch.join(name)).ok();
        }
    }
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
    match mutation {
        Mutation::Remove(name) => {
            let path = scratch.join(name);
            if !path.exists() {
                return false;
            }
            fs::remove_file(path).is_ok()
        }
        Mutation::AddExtraProposalFuzz => {
            let memory = read(&scratch.join("eva_proposal_fuzz_memory.txt"));
            let Some(version) = field(&memory, "runs ").and_then(|value| value.parse::<u64>().ok())
            else {
                return false;
            };
            let source = scratch.join(format!("eva_proposal_fuzz_report_v{}.txt", version));
            let destination =
                scratch.join(format!("eva_proposal_fuzz_report_v{}.txt", version + 1));
            if !source.exists() || destination.exists() {
                return false;
            }
            fs::copy(source, destination).is_ok()
        }
        Mutation::MemoryRuns(name, runs) => {
            let path = scratch.join(name);
            let original = read(&path);
            let mutated = original
                .lines()
                .map(|line| {
                    if line.starts_with("runs ") {
                        format!("runs {}", runs)
                    } else {
                        line.to_string()
                    }
                })
                .collect::<Vec<_>>()
                .join("\n")
                + "\n";
            let changed = mutated != original;
            fs::write(path, mutated).is_ok() && changed
        }
        Mutation::ChangeFile(name) => change_first(&scratch.join(name)),
        Mutation::ChangeLatestFinalReport => {
            let memory = read(&scratch.join("eva_final_report_memory.txt"));
            let Some(version) = field(&memory, "runs ").and_then(|value| value.parse::<u64>().ok())
            else {
                return false;
            };
            change_first(&scratch.join(format!("eva_final_report_v{}.txt", version)))
        }
        Mutation::FrozenFirstWorld => {
            let path = scratch.join("eva_metrics.txt");
            let original = read(&path);
            if original.is_empty() {
                return false;
            }
            let mutated = format!("5{}", &original[1..]);
            let changed = mutated != original;
            fs::write(path, mutated).is_ok() && changed
        }
        Mutation::MemoryFalse => {
            let path = scratch.join(AUDIT_MEMORY);
            let original = read(&path);
            let mutated = original.replace("last_ok true", "last_ok false");
            let changed = mutated != original;
            fs::write(path, mutated).is_ok() && changed
        }
    }
}

fn run_audit(scratch: &Path) -> Audit {
    let runs_arg = scratch.to_string_lossy().to_string();
    let output = match Command::new("cargo")
        .args([
            "run",
            "--quiet",
            "--bin",
            "eva_version_history_audit",
            "--",
            "--runs",
            &runs_arg,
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
    let labels: BTreeSet<&str> = EVIDENCE.iter().map(|item| item.label).collect();
    assert_eq!(labels.len(), EVIDENCE.len());
    let runs = find_runs(cli.runs);
    let runs = fs::canonicalize(&runs).unwrap_or(runs);
    let scratch = runs.join(SCRATCH);
    let mut protected = vec![
        runs.join(SOURCE),
        runs.join("eva_metrics.txt"),
        runs.join("eva_transfer_metrics.txt"),
        runs.join(AUDIT_MEMORY),
        runs.join(AUDIT_REPORT),
    ];
    for item in EVIDENCE {
        protected.push(runs.join(item.report));
        protected.push(runs.join(item.memory));
    }
    let before = snapshot(&protected);
    copy_tree(&runs, &scratch);
    let baseline = run_audit(&scratch);
    let mut rejected = Vec::new();
    let mut missed = Vec::new();
    let all_targets = targets();
    for target in &all_targets {
        copy_tree(&runs, &scratch);
        let changed = apply(&target.mutation, &scratch);
        let output = run_audit(&scratch);
        let actual: BTreeSet<String> = output.failed_labels.into_iter().collect();
        let expected: BTreeSet<String> = target
            .expected
            .iter()
            .map(|value| value.to_string())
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
    copy_tree(&runs, &scratch);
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
        "=== EVA version history tamper sweep ===\nbaseline_pass={} baseline_items={} baseline_passed={} swept={} rejected={} missed={} restored_pass={} restored_passed={} real_evidence_unchanged={}\nmissed_labels={}\nCAPABILITY: {}\nVERDICT: {}\n",
        baseline.pass,
        baseline.items,
        baseline.passed,
        total,
        rejected.len(),
        missed.len(),
        restored.pass,
        restored.items,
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
            "eva_version_history_tamper_sweep_report_v{}.txt",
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
