use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use clap::Parser;

#[derive(Parser)]
#[command(
    name = "eva_evidence_tamper",
    version,
    about = "Audit evidence continuity detection of tampered reports"
)]
struct Cli {
    #[arg(long)]
    runs: Option<PathBuf>,
}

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

fn copy_tree(source: &Path, dest: &Path, exclude: &Path) {
    if source.strip_prefix(exclude).is_ok() {
        return;
    }
    if source.is_dir() {
        fs::create_dir_all(dest).ok();
        if let Ok(entries) = fs::read_dir(source) {
            for entry in entries.flatten() {
                let name = entry.file_name();
                copy_tree(&entry.path(), &dest.join(name), exclude);
            }
        }
        return;
    }
    if let Some(parent) = dest.parent() {
        fs::create_dir_all(parent).ok();
    }
    fs::copy(source, dest).ok();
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

fn summary_line(output: &str) -> &str {
    output
        .lines()
        .find(|line| line.starts_with("items="))
        .unwrap_or_default()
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

fn main() {
    let cli = Cli::parse();
    let runs = find_runs(cli.runs);
    let runs = fs::canonicalize(&runs).unwrap_or(runs);
    let audit = runs.join("eva_grounded_claims.txt");
    let hash_before = sha256(&audit);
    let scratch = runs.join("eva_evidence_tamper_runs");
    fs::remove_dir_all(&scratch).ok();
    copy_tree(&runs, &scratch, &scratch);
    let baseline = run_continuity(&scratch);
    let baseline_pass = verdict(&baseline) == Some(true);
    let baseline_passed = passed_count(&baseline);
    let scratch_audit = scratch.join(audit.file_name().unwrap_or_default());
    let audit_text = fs::read_to_string(&scratch_audit).unwrap_or_default();
    fs::write(
        &scratch_audit,
        audit_text.replace("VERDICT: PASS", "VERDICT: FAIL"),
    )
    .ok();
    let tampered = run_continuity(&scratch);
    let tamper_detected =
        verdict(&tampered) == Some(false) && passed_count(&tampered) < baseline_passed;
    let tampered_passed = passed_count(&tampered);
    fs::copy(&audit, &scratch_audit).ok();
    let restored = run_continuity(&scratch);
    let restored_pass = verdict(&restored) == Some(true);
    let hash_after = sha256(&audit);
    let real_evidence_unchanged = !hash_before.is_empty() && hash_before == hash_after;
    let capability_pass =
        baseline_pass && baseline_passed == 20 && tamper_detected && restored_pass;
    let ok = capability_pass && real_evidence_unchanged;
    let report = format!(
        "=== EVA evidence tamper detection ===\nbaseline_pass={} baseline_passed={} tamper_detected={} tampered_passed={} restored_pass={} real_evidence_unchanged={}\nbaseline_evidence={}\ntampered_evidence={}\nhash={}\nCAPABILITY: {}\nVERDICT: {}\n",
        baseline_pass,
        baseline_passed,
        tamper_detected,
        tampered_passed,
        restored_pass,
        real_evidence_unchanged,
        summary_line(&baseline),
        summary_line(&tampered),
        hash_after,
        if capability_pass { "PASS" } else { "FAIL" },
        if ok { "PASS" } else { "FAIL" }
    );
    let report_path = runs.join("eva_evidence_tamper.txt");
    fs::write(&report_path, &report).ok();
    let memory_path = runs.join("eva_evidence_tamper_memory.txt");
    let run = load_count(&memory_path) + 1;
    fs::copy(
        &report_path,
        runs.join(format!("eva_evidence_tamper_report_v{}.txt", run)),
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
