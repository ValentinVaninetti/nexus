use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use clap::Parser;

#[derive(Parser)]
#[command(
    name = "eva_report_consistency_tamper_sweep",
    version,
    about = "Audit consistency detection of tampered report inputs"
)]
struct Cli {
    #[arg(long)]
    runs: Option<PathBuf>,
    #[arg(long)]
    root: Option<PathBuf>,
}

struct Consistency {
    pass: bool,
    items: u64,
    passed: u64,
    failed_labels: Vec<String>,
}

const SOURCE: &str = "second_world_memory_transfer.txt";

const DOCS: &[&str] = &["PLAN.md", "AGENTS.md", "MEASURED.md"];

const FROZEN_FILES: &[&str] = &[
    "eva_metrics.txt",
    "eva_transfer_metrics.txt",
    "second_world_memory_transfer.txt",
];

const TARGETS: &[&str] = &[
    "version",
    "frozen_hashes",
    "repro_count",
    "phase_marker",
    "memory_binding",
    "verdict",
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

fn read(path: &Path) -> String {
    fs::read_to_string(path).unwrap_or_default()
}

fn field(contents: &str, key: &str) -> Option<String> {
    contents
        .lines()
        .find_map(|line| line.strip_prefix(key))
        .map(|value| value.trim().to_string())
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
    read(path)
        .lines()
        .find_map(|line| line.strip_prefix("runs "))
        .and_then(|value| value.parse().ok())
        .unwrap_or(0)
}

fn snapshot(paths: &[PathBuf]) -> Vec<String> {
    paths
        .iter()
        .map(|path| format!("{}={}", path.display(), sha256(path)))
        .collect()
}

fn run_consistency(scratch: &Path) -> Consistency {
    let runs_arg = scratch.to_string_lossy().to_string();
    let root_arg = scratch.to_string_lossy().to_string();
    let output = match Command::new("cargo")
        .args([
            "run",
            "--quiet",
            "--bin",
            "eva_report_consistency",
            "--",
            "--runs",
            &runs_arg,
            "--root",
            &root_arg,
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
    Consistency {
        pass,
        items,
        passed,
        failed_labels,
    }
}

fn mutate_reports(scratch: &Path, version: u64, target: &str) -> bool {
    let canonical = scratch.join("eva_final_report.txt");
    let versioned = scratch.join(format!("eva_final_report_v{}.txt", version));
    let original = read(&canonical);
    let mutated = match target {
        "version" => original.replace(
            &format!("Final Report v{}", version),
            &format!("Final Report v{}", version + 1000),
        ),
        "frozen_hashes" => original.replace(
            &format!("runs/{}=", FROZEN_FILES[0]),
            &format!(
                "runs/{}=0000000000000000000000000000000000000000000000000000000000000000",
                FROZEN_FILES[0]
            ),
        ),
        "repro_count" => {
            let declared = field(&original, "eva_repro: ")
                .and_then(|value| value.split_whitespace().next().map(str::to_string))
                .and_then(|value| value.parse::<u64>().ok())
                .unwrap_or(0);
            original.replace(
                &format!("eva_repro: {} task reports OK", declared),
                &format!("eva_repro: {} task reports OK", declared + 1),
            )
        }
        _ => original.clone(),
    };
    if mutated == original {
        return false;
    }
    fs::write(&canonical, &mutated).is_ok() && fs::write(&versioned, &mutated).is_ok()
}

fn mutate_target(scratch: &Path, version: u64, phase: u64, target: &str) -> bool {
    match target {
        "version" | "frozen_hashes" | "repro_count" => mutate_reports(scratch, version, target),
        "phase_marker" => {
            let path = scratch.join("AGENTS.md");
            let original = read(&path);
            let mutated = original.replace(
                &format!("phase 0-{}", phase),
                &format!("phase 0-{}", phase + 1000),
            );
            mutated != original && fs::write(&path, &mutated).is_ok()
        }
        "memory_binding" => {
            let path = scratch.join("eva_final_report_memory.txt");
            let original = read(&path);
            let mutated = original.replace("last_ok true", "last_ok false");
            mutated != original && fs::write(&path, &mutated).is_ok()
        }
        "verdict" => {
            let path = scratch.join("eva_repro_stdout.txt");
            let original = read(&path);
            let mutated = original.replace("REPRO_OK", "REPRO_FAIL");
            mutated != original && fs::write(&path, &mutated).is_ok()
        }
        _ => false,
    }
}

fn restore_target(scratch: &Path, root: &Path, version: u64, target: &str) {
    match target {
        "version" | "frozen_hashes" | "repro_count" => {
            fs::copy(
                root.join("runs/eva_final_report.txt"),
                scratch.join("eva_final_report.txt"),
            )
            .ok();
            fs::copy(
                root.join(format!("runs/eva_final_report_v{}.txt", version)),
                scratch.join(format!("eva_final_report_v{}.txt", version)),
            )
            .ok();
        }
        "phase_marker" => {
            fs::copy(root.join("AGENTS.md"), scratch.join("AGENTS.md")).ok();
        }
        "memory_binding" => {
            fs::copy(
                root.join("runs/eva_final_report_memory.txt"),
                scratch.join("eva_final_report_memory.txt"),
            )
            .ok();
        }
        "verdict" => {
            fs::copy(
                root.join("runs/eva_repro_stdout.txt"),
                scratch.join("eva_repro_stdout.txt"),
            )
            .ok();
        }
        _ => {}
    }
}

fn main() {
    let cli = Cli::parse();
    let runs = find_runs(cli.runs);
    let runs = fs::canonicalize(&runs).unwrap_or(runs);
    let root = cli
        .root
        .unwrap_or_else(|| runs.parent().map(Path::to_path_buf).unwrap_or(runs.clone()));
    let root = fs::canonicalize(&root).unwrap_or(root);
    let memory = read(&runs.join("eva_final_report_memory.txt"));
    let version = field(&memory, "runs ")
        .and_then(|value| value.parse().ok())
        .unwrap_or(0);
    let phase = field(&memory, "last_phase ")
        .and_then(|value| value.parse().ok())
        .unwrap_or(0);
    let mut protected = Vec::new();
    for name in DOCS {
        protected.push(root.join(name));
    }
    for name in [
        "eva_final_report.txt",
        "eva_final_report_memory.txt",
        "eva_repro_stdout.txt",
        "eva_repro_expected_count.txt",
        "eva_integrity_report.txt",
        SOURCE,
    ] {
        protected.push(runs.join(name));
    }
    for name in FROZEN_FILES {
        protected.push(runs.join(name));
    }
    protected.push(runs.join(format!("eva_final_report_v{}.txt", version)));
    let before = snapshot(&protected);
    let scratch = runs.join("eva_report_consistency_tamper_sweep_runs");
    fs::remove_dir_all(&scratch).ok();
    fs::create_dir_all(&scratch).ok();
    for name in DOCS {
        fs::copy(root.join(name), scratch.join(name)).ok();
    }
    for name in [
        "eva_final_report.txt",
        "eva_final_report_memory.txt",
        "eva_repro_stdout.txt",
        "eva_repro_expected_count.txt",
        "eva_integrity_report.txt",
        SOURCE,
    ] {
        fs::copy(runs.join(name), scratch.join(name)).ok();
    }
    for name in FROZEN_FILES {
        fs::copy(runs.join(name), scratch.join(name)).ok();
    }
    fs::copy(
        runs.join(format!("eva_final_report_v{}.txt", version)),
        scratch.join(format!("eva_final_report_v{}.txt", version)),
    )
    .ok();
    let baseline = run_consistency(&scratch);
    let mut rejected = Vec::new();
    let mut missed = Vec::new();
    for target in TARGETS {
        let mutated = mutate_target(&scratch, version, phase, target);
        let output = run_consistency(&scratch);
        if mutated
            && !output.pass
            && output.items == TARGETS.len() as u64
            && output.passed == TARGETS.len() as u64 - 1
            && output.failed_labels.len() == 1
            && output.failed_labels[0] == *target
        {
            rejected.push(*target);
        } else {
            missed.push(*target);
        }
        restore_target(&scratch, &root, version, target);
    }
    let restored = run_consistency(&scratch);
    let after = snapshot(&protected);
    let real_evidence_unchanged =
        before == after && before.iter().all(|entry| !entry.ends_with('='));
    let capability_pass = baseline.pass
        && baseline.items == TARGETS.len() as u64
        && baseline.passed == TARGETS.len() as u64
        && rejected.len() == TARGETS.len()
        && missed.is_empty()
        && restored.pass
        && restored.passed == TARGETS.len() as u64;
    let ok = capability_pass && real_evidence_unchanged;
    let report = format!(
        "=== EVA report consistency tamper sweep ===\nbaseline_pass={} baseline_items={} baseline_passed={} swept={} rejected={} missed={} restored_pass={} restored_passed={} real_evidence_unchanged={}\nmissed_labels={}\nCAPABILITY: {}\nVERDICT: {}\n",
        baseline.pass,
        baseline.items,
        baseline.passed,
        TARGETS.len(),
        rejected.len(),
        missed.len(),
        restored.pass,
        restored.passed,
        real_evidence_unchanged,
        missed.join(","),
        if capability_pass { "PASS" } else { "FAIL" },
        if ok { "PASS" } else { "FAIL" }
    );
    let report_path = runs.join("eva_report_consistency_tamper_sweep.txt");
    fs::write(&report_path, &report).ok();
    let memory_path_global = runs.join("eva_report_consistency_tamper_sweep_memory.txt");
    let run = load_count(&memory_path_global) + 1;
    fs::copy(
        &report_path,
        runs.join(format!(
            "eva_report_consistency_tamper_sweep_report_v{}.txt",
            run
        )),
    )
    .ok();
    fs::write(
        &memory_path_global,
        format!("runs {}\nlast_ok {}\nlast_epoch {}\n", run, ok, epoch()),
    )
    .ok();
    print!("{}", report);
}
