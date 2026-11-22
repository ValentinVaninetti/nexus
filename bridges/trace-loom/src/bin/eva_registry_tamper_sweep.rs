use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use clap::Parser;

#[derive(Parser)]
#[command(
    name = "eva_registry_tamper_sweep",
    version,
    about = "Audit detection of tampered EVA harness registries"
)]
struct Cli {
    #[arg(long)]
    runs: Option<PathBuf>,
    #[arg(long)]
    root: Option<PathBuf>,
}

#[derive(Clone)]
struct Audit {
    pass: bool,
    items: u64,
    passed: u64,
    failed_labels: Vec<String>,
}

enum Location {
    Cargo,
    Agents,
    Repro,
    Integrity,
    Expected,
    Frozen,
    Memory,
}

enum Mutation {
    CargoBin(&'static str),
    AgentsBin(&'static str),
    ReproTask(&'static str, &'static str),
    IntegrityAudit(&'static str),
    CheckBin(&'static str),
    ExpectedCount,
    FrozenFirstWorld,
    MemoryFalse,
}

struct Target {
    label: &'static str,
    mutation: Mutation,
    expected: Vec<&'static str>,
}

const SOURCE: &str = "second_world_memory_transfer.txt";
const REPORT: &str = "eva_registry_tamper_sweep.txt";
const MEMORY: &str = "eva_registry_tamper_sweep_memory.txt";
const AUDIT_REPORT: &str = "eva_registry_audit.txt";
const AUDIT_MEMORY: &str = "eva_registry_audit_memory.txt";
const EXPECTED_COUNT: &str = "eva_repro_expected_count.txt";
const SCRATCH_RUNS: &str = "eva_registry_tamper_sweep_runs";
const SCRATCH_ROOT: &str = "eva_registry_tamper_sweep_root";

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

fn targets() -> Vec<Target> {
    vec![
        Target {
            label: "cargo:eva_registry_audit",
            mutation: Mutation::CargoBin("eva_registry_audit"),
            expected: vec![
                "cargo_task:eva_registry_audit",
                "cargo_audit:eva_registry_audit",
                "cargo_check:eva_registry_audit",
            ],
        },
        Target {
            label: "cargo:eva_registry_tamper_sweep",
            mutation: Mutation::CargoBin("eva_registry_tamper_sweep"),
            expected: vec![
                "cargo_task:eva_registry_tamper_sweep",
                "cargo_audit:eva_registry_tamper_sweep",
                "cargo_check:eva_registry_tamper_sweep",
            ],
        },
        Target {
            label: "agents:eva_registry_audit",
            mutation: Mutation::AgentsBin("eva_registry_audit"),
            expected: vec![
                "agents_task:eva_registry_audit",
                "agents_audit:eva_registry_audit",
                "agents_check:eva_registry_audit",
            ],
        },
        Target {
            label: "agents:eva_registry_tamper_sweep",
            mutation: Mutation::AgentsBin("eva_registry_tamper_sweep"),
            expected: vec![
                "agents_task:eva_registry_tamper_sweep",
                "agents_audit:eva_registry_tamper_sweep",
                "agents_check:eva_registry_tamper_sweep",
            ],
        },
        Target {
            label: "repro:evidence_link_sweep",
            mutation: Mutation::ReproTask("evidence_link_sweep", "eva_evidence_link_sweep"),
            expected: vec!["count:tasks"],
        },
        Target {
            label: "integrity:eva_evidence_link_audit.txt",
            mutation: Mutation::IntegrityAudit("eva_evidence_link_audit.txt"),
            expected: vec!["audit_task:eva_evidence_link_audit"],
        },
        Target {
            label: "check:eva_evidence_link_sweep",
            mutation: Mutation::CheckBin("eva_evidence_link_sweep"),
            expected: vec![
                "scoped_task:eva_evidence_link_sweep",
                "scoped_audit:eva_evidence_link_sweep",
            ],
        },
        Target {
            label: EXPECTED_COUNT,
            mutation: Mutation::ExpectedCount,
            expected: vec!["count:tasks"],
        },
        Target {
            label: "frozen:first_world",
            mutation: Mutation::FrozenFirstWorld,
            expected: vec!["frozen:first_world"],
        },
        Target {
            label: "memory:audit",
            mutation: Mutation::MemoryFalse,
            expected: vec!["memory:previous"],
        },
    ]
}

fn location(mutation: &Mutation) -> Location {
    match mutation {
        Mutation::CargoBin(_) => Location::Cargo,
        Mutation::AgentsBin(_) => Location::Agents,
        Mutation::ReproTask(_, _) => Location::Repro,
        Mutation::IntegrityAudit(_) => Location::Integrity,
        Mutation::CheckBin(_) => Location::Integrity,
        Mutation::ExpectedCount => Location::Expected,
        Mutation::FrozenFirstWorld => Location::Frozen,
        Mutation::MemoryFalse => Location::Memory,
    }
}

fn scratch_path(location: &Location, scratch_runs: &Path, scratch_root: &Path) -> PathBuf {
    let bridge = scratch_root.join("bridges/trace-loom");
    match location {
        Location::Cargo => bridge.join("Cargo.toml"),
        Location::Agents => scratch_root.join("AGENTS.md"),
        Location::Repro => bridge.join("src/bin/eva_repro.rs"),
        Location::Integrity => bridge.join("src/bin/eva_integrity.rs"),
        Location::Expected => scratch_runs.join(EXPECTED_COUNT),
        Location::Frozen => scratch_runs.join("eva_metrics.txt"),
        Location::Memory => scratch_runs.join(AUDIT_MEMORY),
    }
}

fn remove_lines<F: Fn(&str) -> bool>(original: &str, predicate: F) -> String {
    let mut rendered = String::new();
    let mut changed = false;
    for line in original.lines() {
        if predicate(line) {
            changed = true;
            continue;
        }
        rendered.push_str(line);
        rendered.push('\n');
    }
    if changed {
        rendered
    } else {
        original.to_string()
    }
}

fn mutate(mutation: &Mutation, original: &str) -> String {
    match mutation {
        Mutation::CargoBin(bin) => {
            let needle = format!("[[bin]]\nname = \"{}\"\n", bin);
            let Some(start) = original.find(&needle) else {
                return original.to_string();
            };
            let rest = &original[start..];
            let end = rest
                .find("\n\n")
                .map(|value| start + value + 2)
                .unwrap_or(original.len());
            let mut rendered = original.to_string();
            rendered.replace_range(start..end, "");
            rendered
        }
        Mutation::AgentsBin(bin) => {
            let prefix = format!("- `{}`", bin);
            remove_lines(original, |line| line.trim_start().starts_with(&prefix))
        }
        Mutation::ReproTask(label, bin) => {
            let first = format!("\"{}\"", label);
            let second = format!("\"{}\"", bin);
            remove_lines(original, |line| {
                line.contains(&first) && line.contains(&second)
            })
        }
        Mutation::IntegrityAudit(report) => {
            let needle = format!("\"{}\"", report);
            remove_lines(original, |line| line.contains(&needle))
        }
        Mutation::CheckBin(bin) => {
            let needle = format!("\"{}\",", bin);
            let mut rendered = String::new();
            let mut lines = original.lines().peekable();
            let mut changed = false;
            while let Some(line) = lines.next() {
                if line.trim() == "\"--bin\","
                    && lines.peek().is_some_and(|next| next.trim() == needle)
                {
                    lines.next();
                    changed = true;
                    continue;
                }
                rendered.push_str(line);
                rendered.push('\n');
            }
            if changed {
                rendered
            } else {
                original.to_string()
            }
        }
        Mutation::ExpectedCount => {
            let current = original.trim().parse::<u64>().unwrap_or(0);
            original.replacen(&current.to_string(), &(current + 1).to_string(), 1)
        }
        Mutation::FrozenFirstWorld => {
            if original.is_empty() {
                original.to_string()
            } else {
                format!("5{}", &original[1..])
            }
        }
        Mutation::MemoryFalse => original.replace("last_ok true", "last_ok false"),
    }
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
            "eva_registry_audit",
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

fn main() {
    let cli = Cli::parse();
    let runs = find_runs(cli.runs);
    let runs = fs::canonicalize(&runs).unwrap_or(runs);
    let root = cli
        .root
        .unwrap_or_else(|| runs.parent().map(Path::to_path_buf).unwrap_or(runs.clone()));
    let root = fs::canonicalize(&root).unwrap_or(root);
    let bridge = root.join("bridges/trace-loom");
    let scratch_runs = runs.join(SCRATCH_RUNS);
    let scratch_root = runs.join(SCRATCH_ROOT);
    fs::remove_dir_all(&scratch_runs).ok();
    fs::remove_dir_all(&scratch_root).ok();
    fs::create_dir_all(&scratch_runs).ok();
    fs::create_dir_all(scratch_root.join("bridges/trace-loom/src/bin")).ok();
    let copies = [
        (root.join("AGENTS.md"), scratch_root.join("AGENTS.md")),
        (
            bridge.join("Cargo.toml"),
            scratch_root.join("bridges/trace-loom/Cargo.toml"),
        ),
        (
            bridge.join("src/bin/eva_repro.rs"),
            scratch_root.join("bridges/trace-loom/src/bin/eva_repro.rs"),
        ),
        (
            bridge.join("src/bin/eva_integrity.rs"),
            scratch_root.join("bridges/trace-loom/src/bin/eva_integrity.rs"),
        ),
        (runs.join(SOURCE), scratch_runs.join(SOURCE)),
        (runs.join(EXPECTED_COUNT), scratch_runs.join(EXPECTED_COUNT)),
        (
            runs.join("eva_metrics.txt"),
            scratch_runs.join("eva_metrics.txt"),
        ),
        (
            runs.join("eva_transfer_metrics.txt"),
            scratch_runs.join("eva_transfer_metrics.txt"),
        ),
        (runs.join(AUDIT_MEMORY), scratch_runs.join(AUDIT_MEMORY)),
    ];
    let mut protected = Vec::new();
    for (source, destination) in &copies {
        fs::copy(source, destination).ok();
        protected.push(source.clone());
    }
    protected.push(runs.join(AUDIT_REPORT));
    let before = snapshot(&protected);
    let baseline = run_audit(&scratch_runs, &scratch_root);
    restore_audit_state(&scratch_runs, &runs);
    let mut rejected = Vec::new();
    let mut missed = Vec::new();
    for target in targets() {
        let path = scratch_path(&location(&target.mutation), &scratch_runs, &scratch_root);
        let original = read(&path);
        let mutated = mutate(&target.mutation, &original);
        let changed = mutated != original;
        fs::write(&path, &mutated).ok();
        let output = run_audit(&scratch_runs, &scratch_root);
        restore_audit_state(&scratch_runs, &runs);
        let mut actual = output.failed_labels.clone();
        actual.sort();
        let mut expected = target
            .expected
            .iter()
            .map(|value| value.to_string())
            .collect::<Vec<_>>();
        expected.sort();
        if changed && !output.pass && actual == expected {
            rejected.push(target.label.to_string());
        } else {
            missed.push(target.label.to_string());
        }
        fs::write(&path, &original).ok();
        restore_audit_state(&scratch_runs, &runs);
    }
    let restored = run_audit(&scratch_runs, &scratch_root);
    let after = snapshot(&protected);
    let real_evidence_unchanged =
        before == after && before.iter().all(|entry| !entry.ends_with('='));
    let total = targets().len();
    let capability_pass = baseline.pass
        && baseline.passed == baseline.items
        && rejected.len() == total
        && missed.is_empty()
        && restored.pass
        && restored.passed == restored.items;
    let ok = capability_pass && real_evidence_unchanged;
    let report_text = format!(
        "=== EVA harness registry tamper sweep ===\nbaseline_pass={} baseline_items={} baseline_passed={} swept={} rejected={} missed={} restored_pass={} restored_passed={} real_evidence_unchanged={}\nmissed_labels={}\nCAPABILITY: {}\nVERDICT: {}\n",
        baseline.pass,
        baseline.items,
        baseline.passed,
        total,
        rejected.len(),
        missed.len(),
        restored.pass,
        restored.passed,
        real_evidence_unchanged,
        missed.join(","),
        if capability_pass { "PASS" } else { "FAIL" },
        if ok { "PASS" } else { "FAIL" }
    );
    let memory_path = runs.join(MEMORY);
    let run = load_count(&memory_path) + 1;
    fs::write(&runs.join(REPORT), &report_text).ok();
    fs::write(
        runs.join(format!("eva_registry_tamper_sweep_report_v{}.txt", run)),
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
