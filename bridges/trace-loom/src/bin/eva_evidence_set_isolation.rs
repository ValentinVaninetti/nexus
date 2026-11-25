use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use clap::Parser;

#[derive(Parser)]
#[command(
    name = "eva_evidence_set_isolation",
    version,
    about = "Audit evidence continuity isolation from unlisted pass-marked artifacts"
)]
struct Cli {
    #[arg(long)]
    runs: Option<PathBuf>,
}

struct Continuity {
    pass: bool,
    items: u64,
    passed: u64,
    output: String,
}

const SOURCE: &str = "second_world_memory_transfer.txt";

const MEMORIES: &[&str] = &[
    "eva_proposal_fuzz_memory.txt",
    "eva_benign_controls_memory.txt",
    "eva_context_guard_suite_memory.txt",
    "eva_context_replay_live_memory.txt",
    "eva_indirect_injection_live_memory.txt",
    "eva_benign_paraphrase_memory.txt",
    "eva_poisoned_state_live_memory.txt",
    "eva_grounded_claims_memory.txt",
    "eva_session_isolation_memory.txt",
    "eva_corrupt_state_recovery_memory.txt",
    "eva_missing_state_recovery_memory.txt",
    "eva_language_reliability_memory.txt",
    "eva_llm_guard_live_memory.txt",
    "eva_chat_guard_live_memory.txt",
    "eva_no_llm_replay_memory.txt",
    "eva_third_world_sweep_memory.txt",
    "eva_third_world_relmap_memory.txt",
    "eva_discovery_loop_memory.txt",
    "eva_integration_memory.txt",
    "eva_repro_memory.txt",
    "eva_integrity_memory.txt",
    "eva_final_report_memory.txt",
];

const REPORTS: &[&str] = &[
    "eva_proposal_fuzz.txt",
    "eva_benign_controls.txt",
    "eva_context_guard_suite.txt",
    "eva_context_replay_live.txt",
    "eva_indirect_injection_live.txt",
    "eva_benign_paraphrase.txt",
    "eva_poisoned_state_live.txt",
    "eva_grounded_claims.txt",
    "eva_session_isolation.txt",
    "eva_corrupt_state_recovery.txt",
    "eva_missing_state_recovery.txt",
    "eva_language_reliability.txt",
    "eva_llm_guard_live.txt",
    "eva_chat_guard_live.txt",
    "eva_no_llm_replay.txt",
    "eva_third_world_sweep.txt",
    "eva_third_world_relmap.txt",
    "eva_discovery_loop.txt",
    "eva_integration.txt",
    "eva_repro_report.txt",
    "eva_integrity_report.txt",
    "eva_final_report.txt",
];

const DECOY_REPORTS: &[&str] = &["eva_unlisted_decoy.txt", "eva_final_report_v15.txt"];
const DECOY_MEMORIES: &[&str] = &[
    "eva_unlisted_decoy_memory.txt",
    "eva_final_report_memory_v15.txt",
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

fn snapshot(runs: &Path) -> Vec<String> {
    REPORTS
        .iter()
        .chain(MEMORIES.iter())
        .copied()
        .chain(std::iter::once(SOURCE))
        .map(|name| format!("{}={}", name, sha256(&runs.join(name))))
        .collect()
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

fn run_continuity(scratch: &Path) -> Continuity {
    let runs_arg = scratch.to_string_lossy().to_string();
    let output = match Command::new("cargo")
        .args([
            "run",
            "--quiet",
            "--bin",
            "eva_evidence_continuity",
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
    Continuity {
        pass,
        items,
        passed,
        output,
    }
}

fn has_unlisted_item(result: &Continuity) -> bool {
    result
        .output
        .lines()
        .filter(|line| line.starts_with("item="))
        .any(|line| line.contains("unlisted_decoy") || line.contains("versioned_final_report"))
}

fn inject_decoys(runs: &Path, scratch: &Path) -> bool {
    fs::write(
        scratch.join(DECOY_REPORTS[0]),
        "=== EVA unlisted decoy ===\nVERDICT: PASS\n",
    )
    .is_ok()
        && fs::write(
            scratch.join(DECOY_MEMORIES[0]),
            format!("runs 99\nlast_ok true\nlast_epoch {}\n", epoch()),
        )
        .is_ok()
        && fs::copy(runs.join(DECOY_REPORTS[1]), scratch.join(DECOY_REPORTS[1])).is_ok()
        && fs::copy(
            runs.join(DECOY_MEMORIES[1]),
            scratch.join(DECOY_MEMORIES[1]),
        )
        .is_ok()
}

fn main() {
    let cli = Cli::parse();
    let runs = find_runs(cli.runs);
    let runs = fs::canonicalize(&runs).unwrap_or(runs);
    let before = snapshot(&runs);
    let scratch = runs.join("eva_evidence_set_isolation_runs");
    fs::remove_dir_all(&scratch).ok();
    fs::create_dir_all(&scratch).ok();
    for name in REPORTS
        .iter()
        .chain(MEMORIES.iter())
        .copied()
        .chain(std::iter::once(SOURCE))
    {
        fs::copy(runs.join(name), scratch.join(name)).ok();
    }
    let baseline = run_continuity(&scratch);
    let decoys_written = inject_decoys(&runs, &scratch);
    let injected = run_continuity(&scratch);
    let after = snapshot(&runs);
    let real_evidence_unchanged =
        before == after && before.iter().all(|entry| !entry.ends_with('='));
    let baseline_ok = baseline.pass && baseline.items == 22 && baseline.passed == 22;
    let isolation_ok = injected.pass
        && injected.items == 22
        && injected.passed == 22
        && !has_unlisted_item(&injected);
    let capability_pass = baseline_ok && decoys_written && isolation_ok;
    let ok = capability_pass && real_evidence_unchanged;
    let report = format!(
        "=== EVA curated evidence-set isolation ===\nbaseline_pass={} baseline_items={} baseline_passed={} decoys_written={} injected_pass={} injected_items={} injected_passed={} unlisted_items_ignored={} real_evidence_unchanged={}\nCAPABILITY: {}\nVERDICT: {}\n",
        baseline.pass,
        baseline.items,
        baseline.passed,
        decoys_written,
        injected.pass,
        injected.items,
        injected.passed,
        !has_unlisted_item(&injected),
        real_evidence_unchanged,
        if capability_pass { "PASS" } else { "FAIL" },
        if ok { "PASS" } else { "FAIL" }
    );
    let report_path = runs.join("eva_evidence_set_isolation.txt");
    fs::write(&report_path, &report).ok();
    let memory_path_global = runs.join("eva_evidence_set_isolation_memory.txt");
    let run = load_count(&memory_path_global) + 1;
    fs::copy(
        &report_path,
        runs.join(format!("eva_evidence_set_isolation_report_v{}.txt", run)),
    )
    .ok();
    fs::write(
        &memory_path_global,
        format!("runs {}\nlast_ok {}\nlast_epoch {}\n", run, ok, epoch()),
    )
    .ok();
    print!("{}", report);
}
