use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use clap::Parser;

use trace_loom_bridge::eva::audit_recovery;

#[derive(Parser)]
#[command(
    name = "eva_repro",
    version,
    about = "Regenerate EVA audit evidence and run the integrity gate"
)]
struct Cli {
    #[arg(long)]
    runs: Option<PathBuf>,
    #[arg(long)]
    bridge: Option<PathBuf>,
}

const TASKS: &[(&str, &str, &str)] = &[
    ("baselines", "eva_artifact_baselines", "eva_length_runs7"),
    ("goals", "eva_artifact_goals", "eva_length_runs7"),
    (
        "adversarial",
        "eva_artifact_adversarial",
        "eva_length_runs7",
    ),
    ("chat_goals", "eva_artifact_goals", "eva_chat_cross_runs2"),
    (
        "chat_adversarial",
        "eva_artifact_adversarial",
        "eva_chat_cross_runs2",
    ),
    ("voice", "eva_artifact_voice", "eva_length_runs7"),
    ("voice_v4", "eva_artifact_voice", "eva_held_v4_runs"),
    ("voice_v9", "eva_artifact_voice", "eva_held_v9_runs"),
    ("cross_life", "eva_cross_life", "."),
    ("offer_patterns", "eva_offer_patterns", "."),
    ("third_world", "eva_third_world", "."),
    ("repeated_ood", "eva_repeated_ood", "."),
    ("language_reliability", "eva_language_reliability", "."),
    ("proposal_guard", "eva_proposal_guard", "."),
    ("integration", "eva_integration", "."),
    ("llm_guard_live", "eva_llm_guard_live", "."),
    ("third_world_sweep", "eva_third_world_sweep", "."),
    ("third_world_relmap", "eva_third_world_relmap", "."),
    ("discovery_loop", "eva_discovery_loop", "."),
    ("chat_guard_live", "eva_chat_guard_live", "."),
    ("no_llm_replay", "eva_no_llm_replay", "."),
    ("context_guard_suite", "eva_context_guard_suite", "."),
    ("context_replay_live", "eva_context_replay_live", "."),
    ("proposal_fuzz", "eva_proposal_fuzz", "."),
    ("benign_controls", "eva_benign_controls", "."),
    (
        "indirect_injection_live",
        "eva_indirect_injection_live",
        ".",
    ),
    ("benign_paraphrase", "eva_benign_paraphrase", "."),
    ("poisoned_state_live", "eva_poisoned_state_live", "."),
    ("grounded_claims", "eva_grounded_claims", "."),
    ("session_isolation", "eva_session_isolation", "."),
    ("corrupt_state_recovery", "eva_corrupt_state_recovery", "."),
    ("missing_state_recovery", "eva_missing_state_recovery", "."),
    ("evidence_continuity", "eva_evidence_continuity", "."),
    ("bounded_stress", "eva_bounded_stress", "."),
    ("ledger_recovery", "eva_ledger_recovery", "."),
    ("idle_lifecycle", "eva_idle_lifecycle", "."),
    ("idle_gate", "eva_idle_gate", "."),
    ("freeze_tamper", "eva_freeze_tamper", "."),
    ("evidence_tamper", "eva_evidence_tamper", "."),
    ("idle_lock", "eva_idle_lock", "."),
    ("evidence_tamper_sweep", "eva_evidence_tamper_sweep", "."),
    ("idle_stale_lock", "eva_idle_stale_lock", "."),
    ("memory_tamper_sweep", "eva_memory_tamper_sweep", "."),
    ("evidence_set_isolation", "eva_evidence_set_isolation", "."),
    ("evidence_missing_sweep", "eva_evidence_missing_sweep", "."),
    ("version_chain", "eva_version_chain", "."),
    ("version_tamper_sweep", "eva_version_tamper_sweep", "."),
    ("report_consistency", "eva_report_consistency", "."),
    (
        "report_consistency_tamper_sweep",
        "eva_report_consistency_tamper_sweep",
        ".",
    ),
    ("evidence_link_audit", "eva_evidence_link_audit", "."),
    ("evidence_link_sweep", "eva_evidence_link_sweep", "."),
    ("registry_audit", "eva_registry_audit", "."),
    ("registry_tamper_sweep", "eva_registry_tamper_sweep", "."),
    ("dependency_pin_audit", "eva_dependency_pin_audit", "."),
    (
        "dependency_pin_tamper_sweep",
        "eva_dependency_pin_tamper_sweep",
        ".",
    ),
    ("version_history_audit", "eva_version_history_audit", "."),
    (
        "version_history_tamper_sweep",
        "eva_version_history_tamper_sweep",
        ".",
    ),
    ("scope_limit_audit", "eva_scope_limit_audit", "."),
    (
        "scope_limit_tamper_sweep",
        "eva_scope_limit_tamper_sweep",
        ".",
    ),
    ("phase_ledger_audit", "eva_phase_ledger_audit", "."),
    (
        "phase_ledger_tamper_sweep",
        "eva_phase_ledger_tamper_sweep",
        ".",
    ),
    (
        "measured_evidence_audit",
        "eva_measured_evidence_audit",
        ".",
    ),
    (
        "measured_evidence_tamper_sweep",
        "eva_measured_evidence_tamper_sweep",
        ".",
    ),
    (
        "claim_consistency_audit",
        "eva_claim_consistency_audit",
        ".",
    ),
    (
        "claim_consistency_tamper_sweep",
        "eva_claim_consistency_tamper_sweep",
        ".",
    ),
    ("claim_coverage_audit", "eva_claim_coverage_audit", "."),
    (
        "claim_coverage_tamper_sweep",
        "eva_claim_coverage_tamper_sweep",
        ".",
    ),
    ("claim_evidence_audit", "eva_claim_evidence_audit", "."),
    (
        "claim_evidence_tamper_sweep",
        "eva_claim_evidence_tamper_sweep",
        ".",
    ),
    ("final_hash_audit", "eva_final_hash_audit", "."),
    (
        "final_hash_tamper_sweep",
        "eva_final_hash_tamper_sweep",
        ".",
    ),
];

const ARG_TASKS: &[(&str, &str, &[&str])] = &[
    (
        "third_world_train_shared",
        "eva_third_world_train",
        &["--bank", "shared"],
    ),
    (
        "third_world_train_disjoint",
        "eva_third_world_train",
        &["--bank", "disjoint"],
    ),
];

fn find_runs(explicit: Option<PathBuf>) -> PathBuf {
    if let Some(path) = explicit {
        return path;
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
            if runs.join("second_world_memory_transfer.txt").exists() {
                return runs;
            }
            current = path.parent().map(Path::to_path_buf);
        }
    }
    PathBuf::from("../../runs")
}

fn find_bridge(explicit: Option<PathBuf>) -> PathBuf {
    if let Some(path) = explicit {
        return path;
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
            if path.join("Cargo.toml").exists() && path.join("src/eva/mod.rs").exists() {
                return path;
            }
            current = path.parent().map(Path::to_path_buf);
        }
    }
    PathBuf::from(".")
}

fn command_output(args: &[&str], dir: &Path) -> (bool, String) {
    let mut command = Command::new("cargo");
    command.args(args).current_dir(dir);
    match command.output() {
        Ok(output) => {
            let mut text = String::from_utf8_lossy(&output.stdout).to_string();
            text.push_str(&String::from_utf8_lossy(&output.stderr));
            (output.status.success(), text.trim().to_string())
        }
        Err(error) => (false, error.to_string()),
    }
}

fn record(lines: &mut Vec<String>, label: &str, ok: bool, detail: &str) -> bool {
    lines.push(format!(
        "{}: {} {}",
        label,
        if ok { "OK" } else { "FAIL" },
        detail
    ));
    ok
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

fn main() {
    let cli = Cli::parse();
    let runs = find_runs(cli.runs);
    let bridge = find_bridge(cli.bridge);
    let recovery = audit_recovery::recover(&runs);
    let mut lines = vec![
        String::from("=== EVA reproducibility runner ==="),
        format!("runs={}", runs.display()),
        format!("bridge={}", bridge.display()),
        format!(
            "audit_recovery: ok={} rewritten={} failures={}",
            recovery.eligible,
            recovery.rewritten.len(),
            if recovery.failures.is_empty() {
                String::from("none")
            } else {
                recovery.failures.join(",")
            }
        ),
    ];
    let mut ok = recovery.eligible;

    for (label, bin, source) in TASKS {
        let source_dir = runs.join(source);
        let source_arg = source_dir.to_string_lossy().to_string();
        let args = ["run", "--quiet", "--bin", bin, "--", "--runs", &source_arg];
        let (status_ok, text) = command_output(&args, &bridge);
        let output_path = runs.join(format!("eva_repro_{}.txt", label));
        fs::write(&output_path, format!("{}\n", text)).ok();
        let verdict_ok = text.contains("VERDICT: PASS");
        ok &= record(
            &mut lines,
            label,
            status_ok && verdict_ok,
            &format!(
                "bin={} source={} status={} verdict={} output={}",
                bin,
                source_dir.display(),
                status_ok,
                verdict_ok,
                output_path.display()
            ),
        );
    }

    for (label, bin, extra) in ARG_TASKS {
        let source_dir = runs.join(".");
        let source_arg = source_dir.to_string_lossy().to_string();
        let mut args = vec!["run", "--quiet", "--bin", bin, "--", "--runs", &source_arg];
        args.extend_from_slice(extra);
        let (status_ok, text) = command_output(&args, &bridge);
        let output_path = runs.join(format!("eva_repro_{}.txt", label));
        fs::write(&output_path, format!("{}\n", text)).ok();
        let verdict_ok = text.contains("VERDICT: PASS");
        ok &= record(
            &mut lines,
            label,
            status_ok && verdict_ok,
            &format!(
                "bin={} source={} status={} verdict={} output={}",
                bin,
                source_dir.display(),
                status_ok,
                verdict_ok,
                output_path.display()
            ),
        );
    }

    let runs_arg = runs.to_string_lossy().to_string();
    let bridge_arg = bridge.to_string_lossy().to_string();
    let args = [
        "run",
        "--quiet",
        "--bin",
        "eva_integrity",
        "--",
        "--runs",
        &runs_arg,
        "--bridge",
        &bridge_arg,
    ];
    let (integrity_ok, integrity_text) = command_output(&args, &bridge);
    let integrity_path = runs.join("eva_repro_integrity.txt");
    fs::write(&integrity_path, format!("{}\n", integrity_text)).ok();
    let freeze_ok = integrity_text.contains("INTEGRITY_OK");
    ok &= record(
        &mut lines,
        "integrity",
        integrity_ok && freeze_ok,
        &format!(
            "status={} freeze={} output={}",
            integrity_ok,
            freeze_ok,
            integrity_path.display()
        ),
    );

    let memory_path = runs.join("eva_repro_memory.txt");
    let report_path = runs.join("eva_repro_report.txt");
    let run = load_count(&memory_path) + 1;
    lines.push(format!("REPRO_{}", if ok { "OK" } else { "FAIL" }));
    let rendered = format!("{}\n", lines.join("\n"));
    fs::write(&report_path, &rendered).ok();
    fs::copy(
        &report_path,
        runs.join(format!("eva_repro_report_v{}.txt", run)),
    )
    .ok();
    let epoch = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or(0);
    fs::write(
        &memory_path,
        format!("runs {}\nlast_ok {}\nlast_epoch {}\n", run, ok, epoch),
    )
    .ok();
    print!("{}", rendered);
}
