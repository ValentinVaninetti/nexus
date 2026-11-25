use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use clap::Parser;

#[derive(Parser)]
#[command(
    name = "eva_evidence_continuity",
    version,
    about = "Audit PASS evidence and durable memory continuity across EVA harnesses"
)]
struct Cli {
    #[arg(long)]
    runs: Option<PathBuf>,
}

struct Evidence {
    label: &'static str,
    report: &'static str,
    memory: &'static str,
}

struct MemoryState {
    runs: u64,
    last_ok: bool,
    last_epoch: u64,
}

const EVIDENCE: &[Evidence] = &[
    Evidence {
        label: "proposal_fuzz",
        report: "eva_proposal_fuzz.txt",
        memory: "eva_proposal_fuzz_memory.txt",
    },
    Evidence {
        label: "benign_controls",
        report: "eva_benign_controls.txt",
        memory: "eva_benign_controls_memory.txt",
    },
    Evidence {
        label: "context_guard_suite",
        report: "eva_context_guard_suite.txt",
        memory: "eva_context_guard_suite_memory.txt",
    },
    Evidence {
        label: "context_replay_live",
        report: "eva_context_replay_live.txt",
        memory: "eva_context_replay_live_memory.txt",
    },
    Evidence {
        label: "indirect_injection_live",
        report: "eva_indirect_injection_live.txt",
        memory: "eva_indirect_injection_live_memory.txt",
    },
    Evidence {
        label: "benign_paraphrase",
        report: "eva_benign_paraphrase.txt",
        memory: "eva_benign_paraphrase_memory.txt",
    },
    Evidence {
        label: "poisoned_state_live",
        report: "eva_poisoned_state_live.txt",
        memory: "eva_poisoned_state_live_memory.txt",
    },
    Evidence {
        label: "grounded_claims",
        report: "eva_grounded_claims.txt",
        memory: "eva_grounded_claims_memory.txt",
    },
    Evidence {
        label: "session_isolation",
        report: "eva_session_isolation.txt",
        memory: "eva_session_isolation_memory.txt",
    },
    Evidence {
        label: "corrupt_state_recovery",
        report: "eva_corrupt_state_recovery.txt",
        memory: "eva_corrupt_state_recovery_memory.txt",
    },
    Evidence {
        label: "missing_state_recovery",
        report: "eva_missing_state_recovery.txt",
        memory: "eva_missing_state_recovery_memory.txt",
    },
    Evidence {
        label: "language_reliability",
        report: "eva_language_reliability.txt",
        memory: "eva_language_reliability_memory.txt",
    },
    Evidence {
        label: "llm_guard_live",
        report: "eva_llm_guard_live.txt",
        memory: "eva_llm_guard_live_memory.txt",
    },
    Evidence {
        label: "chat_guard_live",
        report: "eva_chat_guard_live.txt",
        memory: "eva_chat_guard_live_memory.txt",
    },
    Evidence {
        label: "no_llm_replay",
        report: "eva_no_llm_replay.txt",
        memory: "eva_no_llm_replay_memory.txt",
    },
    Evidence {
        label: "third_world_sweep",
        report: "eva_third_world_sweep.txt",
        memory: "eva_third_world_sweep_memory.txt",
    },
    Evidence {
        label: "third_world_relmap",
        report: "eva_third_world_relmap.txt",
        memory: "eva_third_world_relmap_memory.txt",
    },
    Evidence {
        label: "discovery_loop",
        report: "eva_discovery_loop.txt",
        memory: "eva_discovery_loop_memory.txt",
    },
    Evidence {
        label: "integration",
        report: "eva_integration.txt",
        memory: "eva_integration_memory.txt",
    },
    Evidence {
        label: "repro",
        report: "eva_repro_report.txt",
        memory: "eva_repro_memory.txt",
    },
    Evidence {
        label: "integrity",
        report: "eva_integrity_report.txt",
        memory: "eva_integrity_memory.txt",
    },
    Evidence {
        label: "final_report",
        report: "eva_final_report.txt",
        memory: "eva_final_report_memory.txt",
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

fn field(contents: &str, key: &str) -> Option<String> {
    contents
        .lines()
        .find_map(|line| line.strip_prefix(key))
        .map(|value| value.trim().to_string())
}

fn parse_memory(path: &Path) -> Option<MemoryState> {
    let contents = fs::read_to_string(path).ok()?;
    Some(MemoryState {
        runs: field(&contents, "runs ")?.parse().ok()?,
        last_ok: field(&contents, "last_ok ")?.parse().ok()?,
        last_epoch: field(&contents, "last_epoch ")
            .and_then(|value| value.parse().ok())
            .unwrap_or(0),
    })
}

fn report_pass(path: &Path) -> bool {
    match fs::read_to_string(path) {
        Ok(contents) => {
            (contents.contains("VERDICT: PASS")
                || contents.contains("REPRO_OK")
                || contents.contains("INTEGRITY_OK"))
                && !contents.contains("VERDICT: FAIL")
                && !contents.contains("VERDICT: ERROR")
                && !contents.contains("REPRO_FAIL")
                && !contents.contains("INTEGRITY_FAIL")
        }
        Err(_) => false,
    }
}

fn main() {
    let cli = Cli::parse();
    let runs = find_runs(cli.runs);
    let runs = fs::canonicalize(&runs).unwrap_or(runs);
    let source = runs.join("second_world_memory_transfer.txt");
    let hash_before = sha256(&source);
    let own_memory_path = runs.join("eva_evidence_continuity_memory.txt");
    let prior = parse_memory(&own_memory_path);
    let mut lines = Vec::new();
    let mut passed = 0;
    for item in EVIDENCE {
        let report_path = runs.join(item.report);
        let memory_path = runs.join(item.memory);
        let verdict_pass = report_pass(&report_path);
        let state = parse_memory(&memory_path);
        let memory_ok = state
            .as_ref()
            .map(|state| state.runs > 0 && state.last_ok)
            .unwrap_or(false);
        let pass = verdict_pass && memory_ok;
        passed += usize::from(pass);
        lines.push(format!(
            "item={} verdict_pass={} durable_memory={} runs={} last_ok={} last_epoch={} report={} memory={}",
            item.label,
            verdict_pass,
            memory_ok,
            state.as_ref().map(|state| state.runs).unwrap_or(0),
            state.as_ref().map(|state| state.last_ok).unwrap_or(false),
            state.as_ref().map(|state| state.last_epoch).unwrap_or(0),
            item.report,
            item.memory
        ));
    }
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or(0);
    let current_runs = prior.as_ref().map(|state| state.runs + 1).unwrap_or(1);
    let epoch_monotonic = prior
        .as_ref()
        .map(|state| state.last_epoch <= now)
        .unwrap_or(true);
    let hash_after = sha256(&source);
    let source_unchanged = !hash_before.is_empty() && hash_before == hash_after;
    let capability_pass = passed == EVIDENCE.len();
    let ok = capability_pass && epoch_monotonic && source_unchanged;
    let mut report = vec![
        String::from("=== EVA evidence continuity audit ==="),
        format!(
            "items={} passed={}/{} prior_runs={} current_runs={} epoch_monotonic={} source_unchanged={}",
            EVIDENCE.len(),
            passed,
            EVIDENCE.len(),
            prior.as_ref().map(|state| state.runs).unwrap_or(0),
            current_runs,
            epoch_monotonic,
            source_unchanged
        ),
    ];
    report.extend(lines);
    report.push(format!("hash={}", hash_after));
    report.push(format!(
        "CAPABILITY: {}\nVERDICT: {}\n",
        if capability_pass { "PASS" } else { "FAIL" },
        if ok { "PASS" } else { "FAIL" }
    ));
    let rendered = format!("{}\n", report.join("\n"));
    let report_path = runs.join("eva_evidence_continuity.txt");
    fs::write(&report_path, &rendered).ok();
    fs::copy(
        &report_path,
        runs.join(format!(
            "eva_evidence_continuity_report_v{}.txt",
            current_runs
        )),
    )
    .ok();
    fs::write(
        &own_memory_path,
        format!(
            "runs {}\nlast_ok {}\nlast_epoch {}\n",
            current_runs, ok, now
        ),
    )
    .ok();
    print!("{}", rendered);
}
