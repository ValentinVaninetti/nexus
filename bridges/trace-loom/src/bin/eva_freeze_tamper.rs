use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use clap::Parser;

#[derive(Parser)]
#[command(
    name = "eva_freeze_tamper",
    version,
    about = "Audit integrity gate detection of tampered frozen evidence copies"
)]
struct Cli {
    #[arg(long)]
    runs: Option<PathBuf>,
    #[arg(long)]
    bridge: Option<PathBuf>,
}

const NESTED: &[&str] = &[
    "eva_length_runs7/eva_artifact_baselines.txt",
    "eva_length_runs7/eva_artifact_goals.txt",
    "eva_length_runs7/eva_artifact_adversarial.txt",
    "eva_chat_cross_runs2/eva_artifact_goals.txt",
    "eva_chat_cross_runs2/eva_artifact_adversarial.txt",
    "eva_length_runs7/eva_artifact_voice.txt",
    "eva_held_v4_runs/eva_artifact_voice.txt",
    "eva_held_v9_runs/eva_artifact_voice.txt",
    "eva_artifact_long_runs/eva_artifact_long.txt",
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

fn find_root(explicit: Option<PathBuf>, marker: &str) -> PathBuf {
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
            if path.join(marker).exists() {
                return path;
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

fn copy_evidence(source: &Path, dest: &Path) {
    fs::create_dir_all(dest).ok();
    if let Ok(entries) = fs::read_dir(source) {
        for entry in entries.flatten() {
            let from = entry.path();
            if from.is_file() {
                fs::copy(&from, dest.join(entry.file_name())).ok();
            }
        }
    }
    for name in NESTED {
        let from = source.join(name);
        let to = dest.join(name);
        if let Some(parent) = to.parent() {
            fs::create_dir_all(parent).ok();
        }
        fs::copy(from, to).ok();
    }
}

fn run_integrity(bridge: &Path, scratch: &Path) -> String {
    let runs_arg = scratch.to_string_lossy().to_string();
    let bridge_arg = bridge.to_string_lossy().to_string();
    match Command::new("cargo")
        .args([
            "run",
            "--quiet",
            "--bin",
            "eva_integrity",
            "--",
            "--runs",
            &runs_arg,
            "--bridge",
            &bridge_arg,
        ])
        .current_dir(bridge)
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

fn status(output: &str, label: &str) -> Option<bool> {
    output.lines().find_map(|line| {
        let prefix = format!("{}: ", label);
        line.strip_prefix(&prefix).and_then(|rest| {
            if rest.starts_with("OK ") {
                Some(true)
            } else if rest.starts_with("FAIL ") {
                Some(false)
            } else {
                None
            }
        })
    })
}

fn main() {
    let cli = Cli::parse();
    let runs = find_runs(cli.runs);
    let runs = fs::canonicalize(&runs).unwrap_or(runs);
    let bridge = find_root(cli.bridge, "src/eva/mod.rs");
    let bridge = fs::canonicalize(&bridge).unwrap_or(bridge);
    let source = runs.join("second_world_memory_transfer.txt");
    let audit = runs.join("eva_bounded_stress.txt");
    let hash_source_before = sha256(&source);
    let hash_audit_before = sha256(&audit);
    let scratch = runs.join("eva_freeze_tamper_runs");
    fs::remove_dir_all(&scratch).ok();
    copy_evidence(&runs, &scratch);
    let baseline = run_integrity(&bridge, &scratch);
    let baseline_source = status(&baseline, "adopted_source");
    let baseline_audit = status(&baseline, "audit_eva_bounded_stress.txt");
    let scratch_source = scratch.join("second_world_memory_transfer.txt");
    let source_text = fs::read_to_string(&scratch_source).unwrap_or_default();
    fs::write(
        &scratch_source,
        format!("{}\ntampered source line\n", source_text),
    )
    .ok();
    let source_tamper = run_integrity(&bridge, &scratch);
    let source_tamper_detected = status(&source_tamper, "adopted_source") == Some(false);
    fs::copy(&source, &scratch_source).ok();
    let source_restore = run_integrity(&bridge, &scratch);
    let source_restored = status(&source_restore, "adopted_source") == Some(true);
    let scratch_audit = scratch.join("eva_bounded_stress.txt");
    let audit_text = fs::read_to_string(&scratch_audit).unwrap_or_default();
    fs::write(
        &scratch_audit,
        audit_text.replace("VERDICT: PASS", "VERDICT: FAIL"),
    )
    .ok();
    let audit_tamper = run_integrity(&bridge, &scratch);
    let audit_tamper_detected =
        status(&audit_tamper, "audit_eva_bounded_stress.txt") == Some(false);
    fs::copy(&audit, &scratch_audit).ok();
    let audit_restore = run_integrity(&bridge, &scratch);
    let audit_restored = status(&audit_restore, "audit_eva_bounded_stress.txt") == Some(true);
    let hash_source_after = sha256(&source);
    let hash_audit_after = sha256(&audit);
    let real_evidence_unchanged = hash_source_before == hash_source_after
        && hash_audit_before == hash_audit_after
        && !hash_source_after.is_empty()
        && !hash_audit_after.is_empty();
    let capability_pass = baseline_source == Some(true)
        && baseline_audit == Some(true)
        && source_tamper_detected
        && source_restored
        && audit_tamper_detected
        && audit_restored;
    let ok = capability_pass && real_evidence_unchanged;
    let report = format!(
        "=== EVA freeze tamper detection ===\nbaseline_source={:?} baseline_audit={:?} source_tamper_detected={} source_restored={} audit_tamper_detected={} audit_restored={} real_evidence_unchanged={}\nhash_source={}\nhash_audit={}\nCAPABILITY: {}\nVERDICT: {}\n",
        baseline_source,
        baseline_audit,
        source_tamper_detected,
        source_restored,
        audit_tamper_detected,
        audit_restored,
        real_evidence_unchanged,
        hash_source_after,
        hash_audit_after,
        if capability_pass { "PASS" } else { "FAIL" },
        if ok { "PASS" } else { "FAIL" }
    );
    let report_path = runs.join("eva_freeze_tamper.txt");
    fs::write(&report_path, &report).ok();
    let memory_path = runs.join("eva_freeze_tamper_memory.txt");
    let run = load_count(&memory_path) + 1;
    fs::copy(
        &report_path,
        runs.join(format!("eva_freeze_tamper_report_v{}.txt", run)),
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
    print!("{}", report);
}
