use std::collections::BTreeSet;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use clap::Parser;

#[derive(Parser)]
#[command(
    name = "eva_phase_ledger_tamper_sweep",
    version,
    about = "Audit detection of tampered EVA phase ledger evidence"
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

enum Mutation {
    PlanUncheck(u64),
    MeasuredHeading(u64),
    MeasuredResultPending(u64),
    ReportLine(u64),
    MemoryPhase(u64),
    FrozenSource,
}

struct Target {
    label: &'static str,
    mutation: Mutation,
    expected: Vec<&'static str>,
}

const SOURCE: &str = "second_world_memory_transfer.txt";
const FINAL_REPORT: &str = "eva_final_report.txt";
const FINAL_MEMORY: &str = "eva_final_report_memory.txt";
const AUDIT_REPORT: &str = "eva_phase_ledger_audit.txt";
const REPORT: &str = "eva_phase_ledger_tamper_sweep.txt";
const MEMORY: &str = "eva_phase_ledger_tamper_sweep_memory.txt";
const SCRATCH: &str = "eva_phase_ledger_tamper_sweep_runs";
const MIN_PHASE: u64 = 16;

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
        .and_then(|value| value.trim().parse().ok())
        .unwrap_or(0)
}

fn final_phase(runs: &Path) -> u64 {
    read(&runs.join(FINAL_MEMORY))
        .lines()
        .find_map(|line| line.strip_prefix("last_phase "))
        .and_then(|value| value.trim().parse().ok())
        .unwrap_or(0)
}

fn targets(max_phase: u64) -> Vec<Target> {
    let mut result = Vec::new();
    for phase in MIN_PHASE..=max_phase {
        result.push(Target {
            label: Box::leak(format!("plan:phase_{}", phase).into_boxed_str()),
            mutation: Mutation::PlanUncheck(phase),
            expected: vec![Box::leak(format!("phase:{}", phase).into_boxed_str())],
        });
    }
    result.push(Target {
        label: "measured:heading_60",
        mutation: Mutation::MeasuredHeading(60),
        expected: vec!["phase:60"],
    });
    result.push(Target {
        label: "measured:result_55",
        mutation: Mutation::MeasuredResultPending(55),
        expected: vec!["phase:55"],
    });
    result.push(Target {
        label: "report:line_70",
        mutation: Mutation::ReportLine(70),
        expected: vec!["phase:70"],
    });
    result.push(Target {
        label: "memory:last_phase",
        mutation: Mutation::MemoryPhase(max_phase),
        expected: vec!["memory:last_phase"],
    });
    result.push(Target {
        label: "frozen:source",
        mutation: Mutation::FrozenSource,
        expected: vec!["source_hash"],
    });
    result
}

fn copy_tree(runs: &Path, root: &Path, scratch: &Path) {
    fs::remove_dir_all(scratch).ok();
    fs::create_dir_all(scratch.join("runs")).ok();
    fs::create_dir_all(scratch.join("root")).ok();
    for name in [SOURCE, FINAL_REPORT, FINAL_MEMORY] {
        let source = runs.join(name);
        if source.exists() {
            fs::copy(&source, scratch.join("runs").join(name)).ok();
        }
    }
    for name in ["PLAN.md", "MEASURED.md"] {
        let source = root.join(name);
        if source.exists() {
            fs::copy(&source, scratch.join("root").join(name)).ok();
        }
    }
}

fn write_changed(path: &Path, lines: Vec<String>) -> bool {
    let mutated = format!("{}\n", lines.join("\n"));
    fs::write(path, mutated).is_ok()
}

fn change_text(path: &Path, from: &str, to: &str) -> bool {
    let original = read(path);
    if !original.contains(from) {
        return false;
    }
    let mutated = original.replacen(from, to, 1);
    let changed = mutated != original;
    fs::write(path, mutated).is_ok() && changed
}

fn change_section(path: &Path, phase: u64, from: &str, to: &str) -> bool {
    let original = read(path);
    let prefix = format!("### Phase {} ", phase);
    let mut active = false;
    let mut changed = false;
    let mut lines = Vec::new();
    for line in original.lines() {
        if line.starts_with(&prefix) {
            active = true;
            lines.push(line.to_string());
            continue;
        }
        if active && (line.starts_with("### ") || line.starts_with("## ")) {
            active = false;
        }
        if active && line.contains(from) {
            lines.push(line.replacen(from, to, 1));
            changed = true;
        } else {
            lines.push(line.to_string());
        }
    }
    changed && write_changed(path, lines)
}

fn change_first(path: &Path) -> bool {
    let original = read(path);
    if original.is_empty() {
        return false;
    }
    let first = original.chars().next().unwrap_or('x');
    let replacement = if first == 'x' { 'y' } else { 'x' };
    let mutated = format!("{}{}", replacement, &original[first.len_utf8()..]);
    let changed = mutated != original;
    fs::write(path, mutated).is_ok() && changed
}

fn apply(mutation: &Mutation, scratch: &Path) -> bool {
    let runs = scratch.join("runs");
    let root = scratch.join("root");
    match mutation {
        Mutation::PlanUncheck(phase) => change_text(
            &root.join("PLAN.md"),
            &format!("- [x] Phase {} ", phase),
            &format!("- [ ] Phase {} ", phase),
        ),
        Mutation::MeasuredHeading(phase) => change_text(
            &root.join("MEASURED.md"),
            &format!("### Phase {} ", phase),
            &format!("### Step {} ", phase),
        ),
        Mutation::MeasuredResultPending(phase) => change_section(
            &root.join("MEASURED.md"),
            *phase,
            "- **Result:**",
            "- **Result:** pending",
        ),
        Mutation::ReportLine(phase) => change_text(
            &runs.join(FINAL_REPORT),
            &format!("{})", phase),
            &format!("X{})", phase),
        ),
        Mutation::MemoryPhase(phase) => change_text(
            &runs.join(FINAL_MEMORY),
            &format!("last_phase {}", phase),
            &format!("last_phase {}", phase - 1),
        ),
        Mutation::FrozenSource => change_first(&runs.join(SOURCE)),
    }
}

fn run_audit(scratch: &Path) -> Audit {
    let runs_arg = scratch.join("runs").to_string_lossy().to_string();
    let root_arg = scratch.join("root").to_string_lossy().to_string();
    let output = match Command::new("cargo")
        .args([
            "run",
            "--quiet",
            "--bin",
            "eva_phase_ledger_audit",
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

fn snapshot(paths: &[PathBuf]) -> Vec<String> {
    paths
        .iter()
        .map(|path| format!("{}={}", path.display(), sha256(path)))
        .collect()
}

fn main() {
    let cli = Cli::parse();
    let runs = find_runs(cli.runs);
    let runs = fs::canonicalize(&runs).unwrap_or(runs);
    let root = cli.root.unwrap_or_else(|| {
        runs.parent()
            .map(Path::to_path_buf)
            .unwrap_or_else(|| runs.clone())
    });
    let root = fs::canonicalize(&root).unwrap_or(root);
    let scratch = runs.join(SCRATCH);
    let protected = vec![
        runs.join(SOURCE),
        runs.join(FINAL_REPORT),
        runs.join(FINAL_MEMORY),
        runs.join(AUDIT_REPORT),
        root.join("PLAN.md"),
        root.join("MEASURED.md"),
    ];
    let before = snapshot(&protected);
    copy_tree(&runs, &root, &scratch);
    let baseline = run_audit(&scratch);
    let mut rejected = Vec::new();
    let mut missed = Vec::new();
    let all_targets = targets(final_phase(&runs));
    for target in &all_targets {
        copy_tree(&runs, &root, &scratch);
        let changed = apply(&target.mutation, &scratch);
        let output = run_audit(&scratch);
        let actual: BTreeSet<String> = output.failed_labels.into_iter().collect();
        let expected: BTreeSet<String> = target
            .expected
            .iter()
            .map(|value| value.to_string())
            .collect();
        if changed && !output.pass && actual == expected {
            rejected.push(target.label.to_string());
        } else {
            missed.push(format!(
                "{}:changed={}:actual={}",
                target.label,
                changed,
                if actual.is_empty() {
                    "none".to_string()
                } else {
                    actual.into_iter().collect::<Vec<_>>().join(",")
                }
            ));
        }
    }
    copy_tree(&runs, &root, &scratch);
    let restored = run_audit(&scratch);
    let after = snapshot(&protected);
    let real_evidence_unchanged =
        before == after && before.iter().all(|entry| !entry.ends_with('='));
    let total = all_targets.len();
    let capability_pass = baseline.pass
        && baseline.passed == baseline.items
        && rejected.len() == total
        && missed.is_empty()
        && restored.pass
        && restored.passed == restored.items;
    let ok = capability_pass && real_evidence_unchanged;
    let report_text = format!(
        "=== EVA phase ledger tamper sweep ===\nbaseline_pass={} baseline_items={} baseline_passed={} swept={} rejected={} missed={} restored_pass={} restored_passed={} real_evidence_unchanged={}\nmissed_labels={}\nCAPABILITY: {}\nVERDICT: {}\n",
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
        runs.join(format!("eva_phase_ledger_tamper_sweep_report_v{}.txt", run)),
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
