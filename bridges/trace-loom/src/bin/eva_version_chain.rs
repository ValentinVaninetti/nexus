use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use clap::Parser;

#[derive(Parser)]
#[command(
    name = "eva_version_chain",
    version,
    about = "Audit canonical reports against latest versioned copy and durable memory"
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

struct Binding {
    version: u64,
    hash_match: bool,
    memory_runs: u64,
    memory_match: bool,
    pass: bool,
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

fn latest_version(runs: &Path, prefix: &str) -> Option<(u64, PathBuf)> {
    fs::read_dir(runs)
        .ok()?
        .filter_map(Result::ok)
        .filter_map(|entry| {
            let name = entry.file_name().to_string_lossy().to_string();
            let suffix = name.strip_prefix(prefix)?;
            let digits = suffix.strip_suffix(".txt")?;
            if digits.is_empty() || !digits.chars().all(|character| character.is_ascii_digit()) {
                return None;
            }
            let version = digits.parse().ok()?;
            Some((version, entry.path()))
        })
        .max_by_key(|entry| entry.0)
}

fn bind(runs: &Path, item: &Evidence) -> Binding {
    let mismatch = Binding {
        version: 0,
        hash_match: false,
        memory_runs: 0,
        memory_match: false,
        pass: false,
    };
    let Some((version, versioned)) = latest_version(runs, item.version_prefix) else {
        return mismatch;
    };
    let canonical_hash = sha256(&runs.join(item.report));
    let versioned_hash = sha256(&versioned);
    let hash_match = !canonical_hash.is_empty() && canonical_hash == versioned_hash;
    let memory_runs = load_count(&runs.join(item.memory));
    let memory_match = memory_runs == version;
    Binding {
        version,
        hash_match,
        memory_runs,
        memory_match,
        pass: hash_match && memory_match,
    }
}

fn main() {
    let cli = Cli::parse();
    let runs = find_runs(cli.runs);
    let runs = fs::canonicalize(&runs).unwrap_or(runs);
    let source_before = sha256(&runs.join(SOURCE));
    let mut lines = Vec::new();
    let mut passed = 0;
    for item in EVIDENCE {
        let state = bind(&runs, item);
        passed += usize::from(state.pass);
        lines.push(format!(
            "item={} version={} hash_match={} memory_runs={} memory_match={} pass={}",
            item.label,
            state.version,
            state.hash_match,
            state.memory_runs,
            state.memory_match,
            state.pass
        ));
    }
    let source_after = sha256(&runs.join(SOURCE));
    let source_unchanged = !source_before.is_empty() && source_before == source_after;
    let capability_pass = passed == EVIDENCE.len();
    let ok = capability_pass && source_unchanged;
    let mut rendered = vec![
        String::from("=== EVA version-chain binding audit ==="),
        format!(
            "items={} passed={}/{} source_unchanged={}",
            EVIDENCE.len(),
            passed,
            EVIDENCE.len(),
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
    let report_path = runs.join("eva_version_chain.txt");
    fs::write(&report_path, &report).ok();
    let memory_path_global = runs.join("eva_version_chain_memory.txt");
    let run = load_count(&memory_path_global) + 1;
    fs::copy(
        &report_path,
        runs.join(format!("eva_version_chain_report_v{}.txt", run)),
    )
    .ok();
    fs::write(
        &memory_path_global,
        format!("runs {}\nlast_ok {}\nlast_epoch {}\n", run, ok, epoch()),
    )
    .ok();
    print!("{}", report);
}
