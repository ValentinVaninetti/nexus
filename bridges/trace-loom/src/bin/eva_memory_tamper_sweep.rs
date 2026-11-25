use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use clap::Parser;

#[derive(Parser)]
#[command(
    name = "eva_memory_tamper_sweep",
    version,
    about = "Audit evidence continuity detection of tampered durable memories"
)]
struct Cli {
    #[arg(long)]
    runs: Option<PathBuf>,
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

fn run_continuity(scratch: &Path) -> String {
    let runs_arg = scratch.to_string_lossy().to_string();
    match Command::new("cargo")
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
    }
}

fn verdict(output: &str) -> Option<bool> {
    output.lines().find_map(|line| match line {
        "VERDICT: PASS" => Some(true),
        "VERDICT: FAIL" => Some(false),
        _ => None,
    })
}

fn passed_count(output: &str) -> u64 {
    output
        .lines()
        .find_map(|line| line.strip_prefix("items="))
        .and_then(|line| line.split_whitespace().nth(1))
        .and_then(|value| value.strip_prefix("passed="))
        .and_then(|value| value.split('/').next())
        .and_then(|value| value.parse().ok())
        .unwrap_or(0)
}

fn tamper_memory(text: &str) -> String {
    let mut output = String::new();
    for line in text.lines() {
        if line.starts_with("runs ") {
            output.push_str("runs 0\n");
        } else if line.starts_with("last_ok ") {
            output.push_str("last_ok false\n");
        } else {
            output.push_str(line);
            output.push('\n');
        }
    }
    output
}

fn main() {
    let cli = Cli::parse();
    let runs = find_runs(cli.runs);
    let runs = fs::canonicalize(&runs).unwrap_or(runs);
    let before = snapshot(&runs);
    let scratch = runs.join("eva_memory_tamper_sweep_runs");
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
    let baseline_pass = verdict(&baseline) == Some(true);
    let baseline_passed = passed_count(&baseline);
    let mut rejected = Vec::new();
    let mut missed = Vec::new();
    for name in MEMORIES {
        let real = runs.join(name);
        let target = scratch.join(name);
        let text = fs::read_to_string(&target).unwrap_or_default();
        fs::write(&target, tamper_memory(&text)).ok();
        let output = run_continuity(&scratch);
        if verdict(&output) == Some(false)
            && passed_count(&output) == baseline_passed.saturating_sub(1)
        {
            rejected.push(*name);
        } else {
            missed.push(*name);
        }
        fs::copy(&real, &target).ok();
    }
    let restored = run_continuity(&scratch);
    let restored_pass =
        verdict(&restored) == Some(true) && passed_count(&restored) == baseline_passed;
    let after = snapshot(&runs);
    let real_evidence_unchanged =
        before == after && before.iter().all(|entry| !entry.ends_with('='));
    let capability_pass = baseline_pass
        && baseline_passed == 22
        && rejected.len() == 22
        && missed.is_empty()
        && restored_pass;
    let ok = capability_pass && real_evidence_unchanged;
    let report = format!(
        "=== EVA curated memory tamper sweep ===\nbaseline_pass={} baseline_passed={} swept={} rejected={} missed={} restored_pass={} restored_passed={} real_evidence_unchanged={}\nmissed_labels={}\nCAPABILITY: {}\nVERDICT: {}\n",
        baseline_pass,
        baseline_passed,
        MEMORIES.len(),
        rejected.len(),
        missed.len(),
        restored_pass,
        passed_count(&restored),
        real_evidence_unchanged,
        missed.join(","),
        if capability_pass { "PASS" } else { "FAIL" },
        if ok { "PASS" } else { "FAIL" }
    );
    let report_path = runs.join("eva_memory_tamper_sweep.txt");
    fs::write(&report_path, &report).ok();
    let memory_path_global = runs.join("eva_memory_tamper_sweep_memory.txt");
    let run = load_count(&memory_path_global) + 1;
    fs::copy(
        &report_path,
        runs.join(format!("eva_memory_tamper_sweep_report_v{}.txt", run)),
    )
    .ok();
    let epoch = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or(0);
    fs::write(
        &memory_path_global,
        format!("runs {}\nlast_ok {}\nlast_epoch {}\n", run, ok, epoch),
    )
    .ok();
    print!("{}", report);
}
