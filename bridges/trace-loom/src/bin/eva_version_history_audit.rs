use std::collections::{BTreeMap, BTreeSet};
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use clap::Parser;

#[derive(Parser)]
#[command(
    name = "eva_version_history_audit",
    version,
    about = "Audit contiguous EVA versioned report histories"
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

const SOURCE: &str = "second_world_memory_transfer.txt";
const REPORT: &str = "eva_version_history_audit.txt";
const MEMORY: &str = "eva_version_history_audit_memory.txt";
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
const HASHES: &[(&str, &str, &str)] = &[
    (
        "first_world",
        "eva_metrics.txt",
        "4f53f8fa27e7e978217da1ba5bfaa0f709638eaa6bec8f3c64bfd1b8e6e35445",
    ),
    (
        "second_world",
        "eva_transfer_metrics.txt",
        "49b0f9162d19680c5238420719cc70680fe11b0662e158c5e580ee1e9c08344a",
    ),
    (
        "adopted_source",
        SOURCE,
        "7665b067d33e7c4c7f2347408b0c31faf6f08228782becaf977246372605e450",
    ),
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

fn field(contents: &str, key: &str) -> Option<String> {
    contents
        .lines()
        .find_map(|line| line.strip_prefix(key))
        .map(|value| value.trim().to_string())
}

fn load_count(path: &Path) -> u64 {
    field(&read(path), "runs ")
        .and_then(|value| value.parse().ok())
        .unwrap_or(0)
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

fn version_path(runs: &Path, prefix: &str, version: u64) -> PathBuf {
    runs.join(format!("{}{}.txt", prefix, version))
}

fn versions(runs: &Path, prefix: &str) -> BTreeSet<u64> {
    let Ok(entries) = fs::read_dir(runs) else {
        return BTreeSet::new();
    };
    entries
        .filter_map(Result::ok)
        .filter_map(|entry| {
            let name = entry.file_name().to_string_lossy().to_string();
            let stem = name.strip_prefix(prefix)?.strip_suffix(".txt")?;
            stem.parse::<u64>().ok()
        })
        .collect()
}

fn memory_ok(path: &Path) -> bool {
    if !path.exists() {
        return true;
    }
    let contents = read(path);
    let runs = field(&contents, "runs ")
        .and_then(|value| value.parse::<u64>().ok())
        .unwrap_or(0);
    field(&contents, "last_ok ").as_deref() == Some("true") && runs > 0
}

fn main() {
    let cli = Cli::parse();
    let runs = find_runs(cli.runs);
    let runs = fs::canonicalize(&runs).unwrap_or(runs);
    let source_before = sha256(&runs.join(SOURCE));
    let mut results = BTreeMap::new();
    for item in EVIDENCE {
        let count = load_count(&runs.join(item.memory));
        let expected: BTreeSet<u64> = (1..=count).collect();
        let actual = versions(&runs, item.version_prefix);
        results.insert(
            format!("versions:{}", item.label),
            count > 0 && actual == expected,
        );
        let canonical = runs.join(item.report);
        let canonical_nonempty = fs::metadata(&canonical)
            .map(|metadata| metadata.len() > 0)
            .unwrap_or(false);
        let versions_nonempty = expected.iter().all(|version| {
            fs::metadata(version_path(&runs, item.version_prefix, *version))
                .map(|metadata| metadata.len() > 0)
                .unwrap_or(false)
        });
        results.insert(
            format!("files:{}", item.label),
            canonical_nonempty && versions_nonempty,
        );
        let canonical_hash = sha256(&canonical);
        let latest_hash = if count == 0 {
            String::new()
        } else {
            sha256(&version_path(&runs, item.version_prefix, count))
        };
        results.insert(
            format!("latest_hash:{}", item.label),
            !canonical_hash.is_empty() && canonical_hash == latest_hash,
        );
    }
    results.insert("memory:previous".to_string(), memory_ok(&runs.join(MEMORY)));
    for (label, file, hash) in HASHES {
        results.insert(
            format!("frozen:{}", label),
            sha256(&runs.join(file)) == *hash,
        );
    }
    let source_after = sha256(&runs.join(SOURCE));
    let source_unchanged = !source_before.is_empty() && source_before == source_after;
    let passed = results.values().copied().filter(|value| *value).count();
    let capability_pass = passed == results.len();
    let ok = capability_pass && source_unchanged;
    let report_text = format!(
        "=== EVA version history audit ===\nitems={} passed={}/{} source_unchanged={} histories={}\n{}\nCAPABILITY: {}\nVERDICT: {}\n",
        results.len(),
        passed,
        results.len(),
        source_unchanged,
        EVIDENCE.len(),
        results
            .iter()
            .map(|(label, pass)| format!("item={} pass={}", label, pass))
            .collect::<Vec<_>>()
            .join("\n"),
        if capability_pass { "PASS" } else { "FAIL" },
        if ok { "PASS" } else { "FAIL" }
    );
    let memory_path = runs.join(MEMORY);
    let run = load_count(&memory_path) + 1;
    fs::write(&runs.join(REPORT), &report_text).ok();
    fs::write(
        runs.join(format!("eva_version_history_audit_report_v{}.txt", run)),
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
