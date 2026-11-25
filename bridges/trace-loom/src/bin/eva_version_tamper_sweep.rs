use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use clap::Parser;

#[derive(Parser)]
#[command(
    name = "eva_version_tamper_sweep",
    version,
    about = "Audit version-chain detection of tampered latest versioned reports"
)]
struct Cli {
    #[arg(long)]
    runs: Option<PathBuf>,
}

struct Evidence {
    label: &'static str,
    report: &'static str,
    memory: &'static str,
    version_prefix: &'static str,
}

struct Chain {
    pass: bool,
    items: u64,
    passed: u64,
    failed_labels: Vec<String>,
}

const SOURCE: &str = "second_world_memory_transfer.txt";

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
        .and_then(|contents| {
            contents
                .lines()
                .find_map(|line| line.strip_prefix("runs "))
                .and_then(|value| value.parse().ok())
        })
        .unwrap_or(0)
}

fn versioned_paths(runs: &Path, prefix: &str) -> Vec<(u64, PathBuf)> {
    let mut paths: Vec<(u64, PathBuf)> = fs::read_dir(runs)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|entry| {
            let name = entry.file_name().to_string_lossy().to_string();
            let digits = name.strip_prefix(prefix)?.strip_suffix(".txt")?;
            if digits.is_empty() || !digits.chars().all(|character| character.is_ascii_digit()) {
                return None;
            }
            Some((digits.parse().ok()?, entry.path()))
        })
        .collect();
    paths.sort_by_key(|entry| entry.0);
    paths
}

fn latest_version(runs: &Path, prefix: &str) -> Option<(u64, PathBuf)> {
    versioned_paths(runs, prefix).into_iter().next_back()
}

fn snapshot(runs: &Path) -> Vec<String> {
    let mut names: Vec<PathBuf> = Vec::new();
    for item in EVIDENCE {
        names.push(runs.join(item.report));
        names.push(runs.join(item.memory));
        names.extend(
            versioned_paths(runs, item.version_prefix)
                .into_iter()
                .map(|entry| entry.1),
        );
    }
    names.push(runs.join(SOURCE));
    names
        .into_iter()
        .map(|path| format!("{}={}", path.display(), sha256(&path)))
        .collect()
}

fn run_chain(scratch: &Path) -> Chain {
    let runs_arg = scratch.to_string_lossy().to_string();
    let output = match Command::new("cargo")
        .args([
            "run",
            "--quiet",
            "--bin",
            "eva_version_chain",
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
    let items = output
        .lines()
        .find_map(|line| line.strip_prefix("items="))
        .and_then(|value| value.split_whitespace().next())
        .and_then(|value| value.parse().ok())
        .unwrap_or(0);
    let passed = output
        .lines()
        .find_map(|line| line.strip_prefix("items="))
        .and_then(|line| line.split_whitespace().nth(1))
        .and_then(|value| value.strip_prefix("passed="))
        .and_then(|value| value.split('/').next())
        .and_then(|value| value.parse().ok())
        .unwrap_or(0);
    let failed_labels = output
        .lines()
        .filter(|line| line.starts_with("item=") && line.contains("pass=false"))
        .filter_map(|line| line.split_whitespace().next())
        .filter_map(|token| token.strip_prefix("item="))
        .map(str::to_string)
        .collect();
    Chain {
        pass,
        items,
        passed,
        failed_labels,
    }
}

fn tampered(text: &str) -> String {
    if text.contains("VERDICT: PASS") {
        text.replace("VERDICT: PASS", "VERDICT: FAIL")
    } else if text.contains("REPRO_OK") {
        text.replace("REPRO_OK", "REPRO_FAIL")
    } else if text.contains("INTEGRITY_OK") {
        text.replace("INTEGRITY_OK", "INTEGRITY_FAIL")
    } else {
        format!("{}VERDICT: FAIL\n", text)
    }
}

fn main() {
    let cli = Cli::parse();
    let runs = find_runs(cli.runs);
    let runs = fs::canonicalize(&runs).unwrap_or(runs);
    let before = snapshot(&runs);
    let scratch = runs.join("eva_version_tamper_sweep_runs");
    fs::remove_dir_all(&scratch).ok();
    fs::create_dir_all(&scratch).ok();
    for item in EVIDENCE {
        fs::copy(runs.join(item.report), scratch.join(item.report)).ok();
        fs::copy(runs.join(item.memory), scratch.join(item.memory)).ok();
        for (_, path) in versioned_paths(&runs, item.version_prefix) {
            if let Some(name) = path.file_name() {
                fs::copy(&path, scratch.join(name)).ok();
            }
        }
    }
    fs::copy(runs.join(SOURCE), scratch.join(SOURCE)).ok();
    let baseline = run_chain(&scratch);
    let mut rejected = Vec::new();
    let mut missed = Vec::new();
    for item in EVIDENCE {
        let Some((_, real)) = latest_version(&runs, item.version_prefix) else {
            missed.push(item.label);
            continue;
        };
        let Some((_, target)) = latest_version(&scratch, item.version_prefix) else {
            missed.push(item.label);
            continue;
        };
        let text = fs::read_to_string(&target).unwrap_or_default();
        fs::write(&target, tampered(&text)).ok();
        let output = run_chain(&scratch);
        if !output.pass
            && output.items == EVIDENCE.len() as u64
            && output.passed == EVIDENCE.len() as u64 - 1
            && output.failed_labels.len() == 1
            && output.failed_labels[0] == item.label
        {
            rejected.push(item.label);
        } else {
            missed.push(item.label);
        }
        fs::copy(&real, &target).ok();
    }
    let restored = run_chain(&scratch);
    let after = snapshot(&runs);
    let real_evidence_unchanged =
        before == after && before.iter().all(|entry| !entry.ends_with('='));
    let capability_pass = baseline.pass
        && baseline.items == EVIDENCE.len() as u64
        && baseline.passed == EVIDENCE.len() as u64
        && rejected.len() == EVIDENCE.len()
        && missed.is_empty()
        && restored.pass
        && restored.passed == EVIDENCE.len() as u64;
    let ok = capability_pass && real_evidence_unchanged;
    let report = format!(
        "=== EVA versioned report tamper sweep ===\nbaseline_pass={} baseline_items={} baseline_passed={} swept={} rejected={} missed={} restored_pass={} restored_passed={} real_evidence_unchanged={}\nmissed_labels={}\nCAPABILITY: {}\nVERDICT: {}\n",
        baseline.pass,
        baseline.items,
        baseline.passed,
        EVIDENCE.len(),
        rejected.len(),
        missed.len(),
        restored.pass,
        restored.passed,
        real_evidence_unchanged,
        missed.join(","),
        if capability_pass { "PASS" } else { "FAIL" },
        if ok { "PASS" } else { "FAIL" }
    );
    let report_path = runs.join("eva_version_tamper_sweep.txt");
    fs::write(&report_path, &report).ok();
    let memory_path_global = runs.join("eva_version_tamper_sweep_memory.txt");
    let run = load_count(&memory_path_global) + 1;
    fs::copy(
        &report_path,
        runs.join(format!("eva_version_tamper_sweep_report_v{}.txt", run)),
    )
    .ok();
    fs::write(
        &memory_path_global,
        format!("runs {}\nlast_ok {}\nlast_epoch {}\n", run, ok, epoch()),
    )
    .ok();
    print!("{}", report);
}
