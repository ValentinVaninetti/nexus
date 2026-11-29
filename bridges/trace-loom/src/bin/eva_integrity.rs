use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use clap::Parser;

#[derive(Parser)]
#[command(
    name = "eva_integrity",
    version,
    about = "Verify the frozen EVA evidence base and private repo state"
)]
struct Cli {
    #[arg(long)]
    runs: Option<PathBuf>,
    #[arg(long)]
    bridge: Option<PathBuf>,
}

const HASHES: &[(&str, &str, &str)] = &[
    (
        "first_world_report",
        "eva_metrics.txt",
        "4f53f8fa27e7e978217da1ba5bfaa0f709638eaa6bec8f3c64bfd1b8e6e35445",
    ),
    (
        "second_world_report",
        "eva_transfer_metrics.txt",
        "49b0f9162d19680c5238420719cc70680fe11b0662e158c5e580ee1e9c08344a",
    ),
    (
        "adopted_source",
        "second_world_memory_transfer.txt",
        "7665b067d33e7c4c7f2347408b0c31faf6f08228782becaf977246372605e450",
    ),
];

const REPOS: &[(&str, &str, &str)] = &[
    ("nexus", "/home/valentin/lab/nexus", "nexus"),
    ("loom", "/home/valentin/lab/loom", "loom"),
    ("trace", "/home/valentin/lab/trace", "traza"),
];

const AUDITS: &[&str] = &[
    "eva_length_runs7/eva_artifact_baselines.txt",
    "eva_length_runs7/eva_artifact_goals.txt",
    "eva_length_runs7/eva_artifact_adversarial.txt",
    "eva_chat_cross_runs2/eva_artifact_goals.txt",
    "eva_chat_cross_runs2/eva_artifact_adversarial.txt",
    "eva_length_runs7/eva_artifact_voice.txt",
    "eva_held_v4_runs/eva_artifact_voice.txt",
    "eva_held_v9_runs/eva_artifact_voice.txt",
    "eva_artifact_long_runs/eva_artifact_long.txt",
    "eva_cross_life.txt",
    "eva_offer_patterns.txt",
    "eva_third_world.txt",
    "eva_third_world_train_shared.txt",
    "eva_third_world_train_disjoint.txt",
    "eva_repeated_ood.txt",
    "eva_language_reliability.txt",
    "eva_proposal_guard.txt",
    "eva_integration.txt",
    "eva_llm_guard_live.txt",
    "eva_third_world_sweep.txt",
    "eva_third_world_relmap.txt",
    "eva_discovery_loop.txt",
    "eva_chat_guard_live.txt",
    "eva_no_llm_replay.txt",
    "eva_context_guard_suite.txt",
    "eva_context_replay_live.txt",
    "eva_proposal_fuzz.txt",
    "eva_benign_controls.txt",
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
    "eva_idle_lifecycle.txt",
    "eva_idle_gate.txt",
    "eva_freeze_tamper.txt",
    "eva_evidence_tamper.txt",
    "eva_idle_lock.txt",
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
    "eva_claim_evidence_audit.txt",
    "eva_claim_evidence_tamper_sweep.txt",
    "eva_final_hash_audit.txt",
    "eva_final_hash_tamper_sweep.txt",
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

fn record(lines: &mut Vec<String>, label: &str, ok: bool, detail: &str) -> bool {
    lines.push(format!(
        "{}: {} {}",
        label,
        if ok { "OK" } else { "FAIL" },
        detail
    ));
    ok
}

fn command_output(program: &str, args: &[&str], dir: Option<&Path>) -> (bool, String) {
    let mut command = Command::new(program);
    command.args(args);
    if let Some(path) = dir {
        command.current_dir(path);
    }
    match command.output() {
        Ok(output) => {
            let mut text = String::from_utf8_lossy(&output.stdout).to_string();
            text.push_str(&String::from_utf8_lossy(&output.stderr));
            (output.status.success(), text.trim().to_string())
        }
        Err(error) => (false, error.to_string()),
    }
}

fn gh_repo_private(name: &str) -> (bool, String) {
    let mut last = (false, String::new());
    for attempt in 0..4 {
        last = command_output(
            "gh",
            &[
                "repo",
                "view",
                name,
                "--json",
                "isPrivate",
                "--jq",
                ".isPrivate",
            ],
            None,
        );
        if last.0 && last.1 == "true" {
            return last;
        }
        if attempt < 3 {
            std::thread::sleep(std::time::Duration::from_millis(250));
        }
    }
    last
}

fn sha256(path: &Path) -> Option<String> {
    let (ok, text) = command_output("sha256sum", &[path.to_string_lossy().as_ref()], None);
    if !ok {
        return None;
    }
    text.split_whitespace().next().map(str::to_string)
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
    let mut lines = vec![
        String::from("=== EVA integrity gate ==="),
        format!("runs={}", runs.display()),
        format!("bridge={}", bridge.display()),
    ];
    let mut ok = true;

    let (tests_ok, tests_text) =
        command_output("cargo", &["test", "--lib", "--quiet"], Some(&bridge));
    ok &= record(
        &mut lines,
        "library_tests",
        tests_ok,
        if tests_ok { "PASS" } else { &tests_text },
    );

    let check_args = [
        "check",
        "--message-format=short",
        "--lib",
        "--bin",
        "eva_integrity",
        "--bin",
        "eva_repro",
        "--bin",
        "eva_chat",
        "--bin",
        "eva_artifact_adversarial",
        "--bin",
        "eva_artifact_goals",
        "--bin",
        "eva_artifact_baselines",
        "--bin",
        "eva_artifact_long",
        "--bin",
        "eva_artifact_voice",
        "--bin",
        "eva_cross_life",
        "--bin",
        "eva_offer_patterns",
        "--bin",
        "eva_third_world",
        "--bin",
        "eva_third_world_train",
        "--bin",
        "eva_repeated_ood",
        "--bin",
        "eva_language_reliability",
        "--bin",
        "eva_proposal_guard",
        "--bin",
        "eva_integration",
        "--bin",
        "eva_llm_guard_live",
        "--bin",
        "eva_third_world_sweep",
        "--bin",
        "eva_third_world_relmap",
        "--bin",
        "eva_discovery_loop",
        "--bin",
        "eva_chat_guard_live",
        "--bin",
        "eva_no_llm_replay",
        "--bin",
        "eva_context_guard_suite",
        "--bin",
        "eva_context_replay_live",
        "--bin",
        "eva_proposal_fuzz",
        "--bin",
        "eva_benign_controls",
        "--bin",
        "eva_indirect_injection_live",
        "--bin",
        "eva_benign_paraphrase",
        "--bin",
        "eva_poisoned_state_live",
        "--bin",
        "eva_grounded_claims",
        "--bin",
        "eva_session_isolation",
        "--bin",
        "eva_corrupt_state_recovery",
        "--bin",
        "eva_missing_state_recovery",
        "--bin",
        "eva_evidence_continuity",
        "--bin",
        "eva_bounded_stress",
        "--bin",
        "eva_ledger_recovery",
        "--bin",
        "eva_idle_lifecycle",
        "--bin",
        "eva_idle_gate",
        "--bin",
        "eva_freeze_tamper",
        "--bin",
        "eva_evidence_tamper",
        "--bin",
        "eva_idle_lock",
        "--bin",
        "eva_evidence_tamper_sweep",
        "--bin",
        "eva_idle_stale_lock",
        "--bin",
        "eva_memory_tamper_sweep",
        "--bin",
        "eva_evidence_set_isolation",
        "--bin",
        "eva_evidence_missing_sweep",
        "--bin",
        "eva_version_chain",
        "--bin",
        "eva_version_tamper_sweep",
        "--bin",
        "eva_report_consistency",
        "--bin",
        "eva_report_consistency_tamper_sweep",
        "--bin",
        "eva_evidence_link_audit",
        "--bin",
        "eva_evidence_link_sweep",
        "--bin",
        "eva_registry_audit",
        "--bin",
        "eva_registry_tamper_sweep",
        "--bin",
        "eva_dependency_pin_audit",
        "--bin",
        "eva_dependency_pin_tamper_sweep",
        "--bin",
        "eva_version_history_audit",
        "--bin",
        "eva_version_history_tamper_sweep",
        "--bin",
        "eva_scope_limit_audit",
        "--bin",
        "eva_scope_limit_tamper_sweep",
        "--bin",
        "eva_phase_ledger_audit",
        "--bin",
        "eva_phase_ledger_tamper_sweep",
        "--bin",
        "eva_measured_evidence_audit",
        "--bin",
        "eva_measured_evidence_tamper_sweep",
        "--bin",
        "eva_claim_consistency_audit",
        "--bin",
        "eva_claim_consistency_tamper_sweep",
        "--bin",
        "eva_claim_coverage_audit",
        "--bin",
        "eva_claim_coverage_tamper_sweep",
        "--bin",
        "eva_claim_evidence_audit",
        "--bin",
        "eva_claim_evidence_tamper_sweep",
        "--bin",
        "eva_final_hash_audit",
        "--bin",
        "eva_final_hash_tamper_sweep",
        "--bin",
        "eva_write",
        "--bin",
        "eva_idle",
        "--bin",
        "eva_metrics",
        "--bin",
        "eva_transfer",
        "--bin",
        "camina_persistent_goals",
    ];
    let (check_ok, check_text) = command_output("cargo", &check_args, Some(&bridge));
    ok &= record(
        &mut lines,
        "scoped_check",
        check_ok,
        if check_ok { "PASS" } else { &check_text },
    );

    for (label, file, expected) in HASHES {
        let path = runs.join(file);
        let actual = sha256(&path);
        let matched = actual.as_deref() == Some(*expected);
        ok &= record(
            &mut lines,
            label,
            matched,
            &format!(
                "expected={} actual={}",
                expected,
                actual.unwrap_or_default()
            ),
        );
    }

    for (name, root, gh_name) in REPOS {
        let path = PathBuf::from(root);
        let head = command_output("git", &["-C", root, "rev-parse", "HEAD"], None);
        let upstream = command_output("git", &["-C", root, "rev-parse", "@{u}"], None);
        let status = command_output("git", &["-C", root, "status", "--porcelain"], None);
        let private = gh_repo_private(&format!("ValentinVaninetti/{}", gh_name));
        let clean = status.1.is_empty();
        let matched = head.0 && upstream.0 && head.1 == upstream.1;
        let is_private = private.0 && private.1 == "true";
        let repo_ok = clean && matched && is_private;
        ok &= record(
            &mut lines,
            &format!("repo_{}", name),
            repo_ok,
            &format!(
                "path={} clean={} head_matches_upstream={} private={}",
                path.display(),
                clean,
                matched,
                is_private
            ),
        );
    }

    for relative in AUDITS {
        let path = runs.join(relative);
        let contents = fs::read_to_string(&path).unwrap_or_default();
        let passed = contents.contains("VERDICT: PASS");
        ok &= record(
            &mut lines,
            &format!("audit_{}", relative),
            passed,
            &format!("path={}", path.display()),
        );
    }

    let memory_path = runs.join("eva_integrity_memory.txt");
    let report_path = runs.join("eva_integrity_report.txt");
    let run = load_count(&memory_path) + 1;
    lines.push(format!("INTEGRITY_{}", if ok { "OK" } else { "FAIL" }));
    let rendered = format!("{}\n", lines.join("\n"));
    fs::write(&report_path, &rendered).ok();
    fs::copy(
        &report_path,
        runs.join(format!("eva_integrity_report_v{}.txt", run)),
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
