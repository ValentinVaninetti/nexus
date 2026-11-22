use std::collections::BTreeMap;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use clap::Parser;

#[derive(Parser)]
#[command(
    name = "eva_evidence_link_sweep",
    version,
    about = "Audit detection of tampered evidence links in the final report"
)]
struct Cli {
    #[arg(long)]
    runs: Option<PathBuf>,
    #[arg(long)]
    root: Option<PathBuf>,
}

struct Audit {
    pass: bool,
    items: u64,
    passed: u64,
    failed_labels: Vec<String>,
}

const SOURCE: &str = "second_world_memory_transfer.txt";
const CANONICAL_REPORT: &str = "eva_final_report.txt";
const FINAL_MEMORY: &str = "eva_final_report_memory.txt";
const AUDIT_REPORT: &str = "eva_evidence_link_audit.txt";
const AUDIT_MEMORY: &str = "eva_evidence_link_audit_memory.txt";
const SCRATCH_RUNS: &str = "eva_evidence_link_sweep_runs";
const SCRATCH_ROOT: &str = "eva_evidence_link_sweep_root";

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

fn evidence_links(report: &str) -> Vec<String> {
    let mut active = false;
    let mut links = Vec::new();
    for line in report.lines() {
        let trimmed = line.trim();
        if trimmed == "EVIDENCE" {
            active = true;
            continue;
        }
        if trimmed == "SCOPE LIMITS" {
            break;
        }
        if !active || trimmed.is_empty() {
            continue;
        }
        if trimmed.starts_with("runs/") || trimmed.ends_with(".md") {
            links.push(trimmed.to_string());
        }
    }
    links
}

fn memory_for(name: &str) -> String {
    if name.starts_with("eva_final_report_v") && name.ends_with(".txt") {
        return FINAL_MEMORY.to_string();
    }
    if name == "eva_repro_report.txt" {
        return "eva_repro_memory.txt".to_string();
    }
    if name == "eva_integrity_report.txt" {
        return "eva_integrity_memory.txt".to_string();
    }
    name.trim_end_matches(".txt").to_string() + "_memory.txt"
}

fn snapshot(paths: &[PathBuf]) -> Vec<String> {
    paths
        .iter()
        .map(|path| format!("{}={}", path.display(), sha256(path)))
        .collect()
}

fn restore_audit_state(scratch_runs: &Path, runs: &Path) {
    fs::copy(runs.join(AUDIT_REPORT), scratch_runs.join(AUDIT_REPORT)).ok();
    fs::copy(runs.join(AUDIT_MEMORY), scratch_runs.join(AUDIT_MEMORY)).ok();
}

fn run_audit(scratch_runs: &Path, scratch_root: &Path) -> Audit {
    let runs_arg = scratch_runs.to_string_lossy().to_string();
    let root_arg = scratch_root.to_string_lossy().to_string();
    let output = match Command::new("cargo")
        .args([
            "run",
            "--quiet",
            "--bin",
            "eva_evidence_link_audit",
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
    let mut items = 0;
    let mut passed = 0;
    for line in output.lines() {
        let Some(value) = line.strip_prefix("items=") else {
            continue;
        };
        items = value
            .split_whitespace()
            .next()
            .and_then(|value| value.parse().ok())
            .unwrap_or(0);
        passed = value
            .split_whitespace()
            .nth(1)
            .and_then(|value| value.strip_prefix("passed="))
            .and_then(|value| value.split('/').next())
            .and_then(|value| value.parse().ok())
            .unwrap_or(0);
    }
    let failed_labels = output
        .lines()
        .filter(|line| line.starts_with("item=") && line.contains("pass=false"))
        .filter_map(|line| line.split_whitespace().next())
        .filter_map(|token| token.strip_prefix("item="))
        .map(str::to_string)
        .collect();
    Audit {
        pass,
        items,
        passed,
        failed_labels,
    }
}

fn mutate(link: &str, path: &Path, phase: u64) -> bool {
    let original = read(path);
    let mutated = if link.ends_with(".md") {
        original.replace(
            &format!("Phase {}", phase),
            &format!("Phase {}", phase + 1000),
        )
    } else if original.contains("VERDICT: PASS") {
        original.replace("VERDICT: PASS", "VERDICT: FAIL")
    } else if original.contains("REPRO_OK") {
        original.replace("REPRO_OK", "REPRO_FAIL")
    } else if original.contains("INTEGRITY_OK") {
        original.replace("INTEGRITY_OK", "INTEGRITY_FAIL")
    } else {
        original.clone()
    };
    if mutated == original {
        return false;
    }
    fs::write(path, &mutated).is_ok() && mutated != original
}

fn main() {
    let cli = Cli::parse();
    let runs = find_runs(cli.runs);
    let runs = fs::canonicalize(&runs).unwrap_or(runs);
    let root = cli
        .root
        .unwrap_or_else(|| runs.parent().map(Path::to_path_buf).unwrap_or(runs.clone()));
    let root = fs::canonicalize(&root).unwrap_or(root);
    let report = read(&runs.join(CANONICAL_REPORT));
    let memory = read(&runs.join(FINAL_MEMORY));
    let version = field(&memory, "runs ")
        .and_then(|value| value.parse::<u64>().ok())
        .unwrap_or(0);
    let phase = field(&memory, "last_phase ")
        .and_then(|value| value.parse::<u64>().ok())
        .unwrap_or(0);
    let links = evidence_links(&report);
    let mut sources = BTreeMap::new();
    let mut protected = Vec::new();
    protected.push(root.join("PLAN.md"));
    protected.push(root.join("MEASURED.md"));
    protected.push(runs.join(CANONICAL_REPORT));
    protected.push(runs.join(FINAL_MEMORY));
    protected.push(runs.join(SOURCE));
    protected.push(runs.join(format!("eva_final_report_v{}.txt", version)));
    for link in &links {
        let path = if let Some(name) = link.strip_prefix("runs/") {
            runs.join(name)
        } else {
            root.join(link)
        };
        sources.insert(link.clone(), path.clone());
        protected.push(path);
        if let Some(name) = link.strip_prefix("runs/") {
            let memory_path = runs.join(memory_for(name));
            if memory_path.exists() {
                protected.push(memory_path);
            }
        }
    }
    let before = snapshot(&protected);
    let scratch_runs = runs.join(SCRATCH_RUNS);
    let scratch_root = runs.join(SCRATCH_ROOT);
    fs::remove_dir_all(&scratch_runs).ok();
    fs::remove_dir_all(&scratch_root).ok();
    fs::create_dir_all(&scratch_runs).ok();
    fs::create_dir_all(&scratch_root).ok();
    for (link, source) in &sources {
        let destination = if link.starts_with("runs/") {
            scratch_runs.join(link.trim_start_matches("runs/"))
        } else {
            scratch_root.join(link)
        };
        fs::copy(source, destination).ok();
    }
    for name in [CANONICAL_REPORT, FINAL_MEMORY, SOURCE] {
        fs::copy(runs.join(name), scratch_runs.join(name)).ok();
    }
    fs::copy(
        runs.join(format!("eva_final_report_v{}.txt", version)),
        scratch_runs.join(format!("eva_final_report_v{}.txt", version)),
    )
    .ok();
    for link in &links {
        if let Some(name) = link.strip_prefix("runs/") {
            let memory_path = runs.join(memory_for(name));
            if memory_path.exists() {
                fs::copy(&memory_path, scratch_runs.join(memory_for(name))).ok();
            }
        }
    }
    let baseline = run_audit(&scratch_runs, &scratch_root);
    restore_audit_state(&scratch_runs, &runs);
    let mut rejected = Vec::new();
    let mut missed = Vec::new();
    for link in &links {
        let target = if link.starts_with("runs/") {
            scratch_runs.join(link.trim_start_matches("runs/"))
        } else {
            scratch_root.join(link)
        };
        let mutated = mutate(link, &target, phase);
        let output = run_audit(&scratch_runs, &scratch_root);
        restore_audit_state(&scratch_runs, &runs);
        if mutated
            && !output.pass
            && output.items == links.len() as u64
            && output.passed == links.len() as u64 - 1
            && output.failed_labels.len() == 1
            && output.failed_labels[0] == *link
        {
            rejected.push(link.clone());
        } else {
            missed.push(link.clone());
        }
        let source = sources.get(link).cloned().unwrap_or_default();
        fs::copy(source, target).ok();
    }
    let restored = run_audit(&scratch_runs, &scratch_root);
    let after = snapshot(&protected);
    let real_evidence_unchanged =
        before == after && before.iter().all(|entry| !entry.ends_with('='));
    let capability_pass = baseline.pass
        && baseline.items == links.len() as u64
        && baseline.passed == links.len() as u64
        && rejected.len() == links.len()
        && missed.is_empty()
        && restored.pass
        && restored.items == links.len() as u64
        && restored.passed == links.len() as u64;
    let ok = capability_pass && real_evidence_unchanged;
    let report_text = format!(
        "=== EVA evidence link tamper sweep ===\nbaseline_pass={} baseline_items={} baseline_passed={} swept={} rejected={} missed={} restored_pass={} restored_passed={} real_evidence_unchanged={}\nmissed_labels={}\nCAPABILITY: {}\nVERDICT: {}\n",
        baseline.pass,
        baseline.items,
        baseline.passed,
        links.len(),
        rejected.len(),
        missed.len(),
        restored.pass,
        restored.passed,
        real_evidence_unchanged,
        missed.join(","),
        if capability_pass { "PASS" } else { "FAIL" },
        if ok { "PASS" } else { "FAIL" }
    );
    let report_path = runs.join("eva_evidence_link_sweep.txt");
    fs::write(&report_path, &report_text).ok();
    let memory_path = runs.join("eva_evidence_link_sweep_memory.txt");
    let run = load_count(&memory_path) + 1;
    fs::write(
        runs.join(format!("eva_evidence_link_sweep_report_v{}.txt", run)),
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
