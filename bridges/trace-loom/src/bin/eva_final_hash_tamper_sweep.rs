use std::collections::BTreeSet;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use clap::Parser;

#[derive(Parser)]
#[command(
    name = "eva_final_hash_tamper_sweep",
    version,
    about = "Audit detection of tampered EVA final-report hash bindings"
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
    MeasuredAll(&'static str, &'static str),
    FinalAppend,
    VersionAppend,
    Runs(&'static str, &'static str, &'static str),
    FinalDelete,
    Source,
}

struct Target {
    label: &'static str,
    mutation: Mutation,
    expected: &'static [&'static str],
}

const SOURCE: &str = "second_world_memory_transfer.txt";
const REPORT: &str = "eva_final_hash_tamper_sweep.txt";
const MEMORY: &str = "eva_final_hash_tamper_sweep_memory.txt";
const SCRATCH: &str = "eva_final_hash_tamper_sweep_runs";
const BRIDGE: &str = "/home/valentin/lab/nexus/bridges/trace-loom";
const MEASURED: &str = "MEASURED.md";
const FINAL_REPORT: &str = "eva_final_report.txt";
const FINAL_MEMORY: &str = "eva_final_report_memory.txt";
const VERSION_PREFIX: &str = "eva_final_report_v";
const HISTORY_VERSIONS: &[u64] = &[25, 26, 27, 28, 29, 30];
const HISTORY_25: &str = "da692a669f9c9f40a3ca83bf58bb8903f4920d0b95c62a20fcff66716d722e64";
const HISTORY_26: &str = "c11fa3e041816b417dc27a5634a3958d6ca850849c1acc6f57185cd949337aa1";
const HISTORY_27: &str = "8e3709286eafb508cb0fef2a169bf9ca2fecb5cb99224650269e06c93e9e892e";
const HISTORY_28: &str = "73c877792ba6019c248178297aac6b48484fc1edc6f15b962ec39398567e3193";
const HISTORY_29: &str = "6e1fc244ea6c31eedee2a10463b3ea7c741257b96a5e751b37093f8b474d712b";
const HISTORY_30: &str = "9dbfecce02ace4368fa5ccaf1d034ac7c7842c964a5206273c634b3653f0c8cc";
const PINNED_HASH: &str = "9dbfecce02ace4368fa5ccaf1d034ac7c7842c964a5206273c634b3653f0c8cc";

fn find_runs(explicit: Option<PathBuf>) -> PathBuf {
    if let Some(path) = explicit {
        return path;
    }
    for path in [
        PathBuf::from("../../runs"),
        PathBuf::from("runs"),
        PathBuf::from("."),
    ] {
        if path.join(SOURCE).exists() {
            return path;
        }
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
            if runs.join(SOURCE).exists() {
                return runs;
            }
            current = path.parent().map(Path::to_path_buf);
        }
    }
    PathBuf::from("../../runs")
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

fn version_from(runs: &Path) -> u64 {
    load_count(&runs.join(FINAL_MEMORY))
}

fn version_path(runs: &Path, version: u64) -> PathBuf {
    runs.join(format!("{}{}.txt", VERSION_PREFIX, version))
}

fn targets() -> Vec<Target> {
    vec![
        Target {
            label: "measured:pin",
            mutation: Mutation::MeasuredAll(
                PINNED_HASH,
                "0000000000000000000000000000000000000000000000000000000000000000",
            ),
            expected: &["canonical_hash", "history_v30"],
        },
        Target {
            label: "history:v25",
            mutation: Mutation::MeasuredAll(
                HISTORY_25,
                "0000000000000000000000000000000000000000000000000000000000000000",
            ),
            expected: &["history_v25"],
        },
        Target {
            label: "history:v26",
            mutation: Mutation::MeasuredAll(
                HISTORY_26,
                "0000000000000000000000000000000000000000000000000000000000000000",
            ),
            expected: &["history_v26"],
        },
        Target {
            label: "history:v27",
            mutation: Mutation::MeasuredAll(
                HISTORY_27,
                "0000000000000000000000000000000000000000000000000000000000000000",
            ),
            expected: &["history_v27"],
        },
        Target {
            label: "history:v28",
            mutation: Mutation::MeasuredAll(
                HISTORY_28,
                "0000000000000000000000000000000000000000000000000000000000000000",
            ),
            expected: &["history_v28"],
        },
        Target {
            label: "history:v29",
            mutation: Mutation::MeasuredAll(
                HISTORY_29,
                "0000000000000000000000000000000000000000000000000000000000000000",
            ),
            expected: &["history_v29"],
        },
        Target {
            label: "history:v30",
            mutation: Mutation::MeasuredAll(
                HISTORY_30,
                "0000000000000000000000000000000000000000000000000000000000000000",
            ),
            expected: &["canonical_hash", "history_v30"],
        },
        Target {
            label: "final:content",
            mutation: Mutation::FinalAppend,
            expected: &["canonical_hash", "version_hash"],
        },
        Target {
            label: "version:content",
            mutation: Mutation::VersionAppend,
            expected: &["history_v30", "version_hash"],
        },
        Target {
            label: "memory:runs",
            mutation: Mutation::Runs(FINAL_MEMORY, "runs 30", "runs 999"),
            expected: &[
                "versioned_exists",
                "version_hash",
                "memory_version",
                "phase_marker",
            ],
        },
        Target {
            label: "memory:phase",
            mutation: Mutation::Runs(FINAL_MEMORY, "last_phase 100", "last_phase 99"),
            expected: &["memory_phase"],
        },
        Target {
            label: "memory:last_ok",
            mutation: Mutation::Runs(FINAL_MEMORY, "last_ok true", "last_ok false"),
            expected: &["memory_durable"],
        },
        Target {
            label: "final:missing",
            mutation: Mutation::FinalDelete,
            expected: &[
                "report_exists",
                "canonical_hash",
                "version_hash",
                "memory_phase",
                "phase_marker",
            ],
        },
        Target {
            label: "source:source_hash",
            mutation: Mutation::Source,
            expected: &["source_hash"],
        },
    ]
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
    for version in HISTORY_VERSIONS {
        let versioned = version_path(runs, *version);
        if versioned.exists() {
            fs::copy(
                versioned,
                scratch
                    .join("runs")
                    .join(format!("{}{}.txt", VERSION_PREFIX, version)),
            )
            .ok();
        }
    }
    let measured = root.join(MEASURED);
    if measured.exists() {
        fs::copy(measured, scratch.join("root").join(MEASURED)).ok();
    }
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

fn append_text(path: &Path, value: &str) -> bool {
    let original = read(path);
    fs::write(path, format!("{}{}", original, value)).is_ok()
}

fn apply(mutation: &Mutation, scratch: &Path) -> bool {
    let runs = scratch.join("runs");
    match mutation {
        Mutation::MeasuredAll(from, to) => {
            let path = scratch.join("root").join(MEASURED);
            let original = read(&path);
            let mutated = original.replace(from, to);
            let changed = mutated != original;
            fs::write(path, mutated).is_ok() && changed
        }
        Mutation::FinalAppend => append_text(&runs.join(FINAL_REPORT), "\ntampered\n"),
        Mutation::VersionAppend => {
            let version = version_from(&runs);
            append_text(&version_path(&runs, version), "\ntampered\n")
        }
        Mutation::Runs(name, from, to) => change_text(&runs.join(name), from, to),
        Mutation::FinalDelete => fs::remove_file(runs.join(FINAL_REPORT)).is_ok(),
        Mutation::Source => {
            let path = runs.join(SOURCE);
            let original = read(&path);
            let first = original.chars().next().unwrap_or('x');
            let replacement = if first == 'x' { 'y' } else { 'x' };
            let mutated = format!("{}{}", replacement, &original[first.len_utf8()..]);
            let changed = mutated != original;
            fs::write(path, mutated).is_ok() && changed
        }
    }
}

fn run_audit(scratch: &Path) -> Audit {
    let runs_arg = scratch.join("runs").to_string_lossy().to_string();
    let root_arg = scratch.join("root").to_string_lossy().to_string();
    let final_arg = scratch
        .join("runs")
        .join(FINAL_REPORT)
        .to_string_lossy()
        .to_string();
    let output = match Command::new("cargo")
        .args([
            "run",
            "--quiet",
            "--bin",
            "eva_final_hash_audit",
            "--",
            "--runs",
            &runs_arg,
            "--root",
            &root_arg,
            "--final-report",
            &final_arg,
            "--no-write",
        ])
        .current_dir(BRIDGE)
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

fn protected_paths(runs: &Path, root: &Path) -> Vec<PathBuf> {
    let mut paths = vec![
        runs.join(SOURCE),
        runs.join(FINAL_REPORT),
        runs.join(FINAL_MEMORY),
        version_path(runs, version_from(runs)),
        root.join(MEASURED),
    ];
    paths.extend(
        HISTORY_VERSIONS
            .iter()
            .map(|version| version_path(runs, *version)),
    );
    paths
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
    let protected = protected_paths(&runs, &root);
    let before = snapshot(&protected);
    copy_tree(&runs, &root, &scratch);
    let baseline = run_audit(&scratch);
    let all_targets = targets();
    let mut rejected = Vec::new();
    let mut missed = Vec::new();
    for target in &all_targets {
        copy_tree(&runs, &root, &scratch);
        let changed = apply(&target.mutation, &scratch);
        let output = run_audit(&scratch);
        let actual: BTreeSet<String> = output.failed_labels.into_iter().collect();
        let expected: BTreeSet<String> = target
            .expected
            .iter()
            .map(|label| label.to_string())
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
    let real_unchanged = before == after;
    let ok = baseline.pass
        && baseline.items == 17
        && baseline.passed == 17
        && rejected.len() == all_targets.len()
        && missed.is_empty()
        && restored.pass
        && restored.items == 17
        && restored.passed == 17
        && real_unchanged;
    let report_text = format!(
        "=== EVA final hash tamper sweep ===\nbaseline_pass={} baseline_items={} baseline_passed={} swept={} rejected={} missed={} restored_pass={} restored_items={} restored_passed={} real_evidence_unchanged={}\nmissed_labels={}\nCAPABILITY: {}\nVERDICT: {}\n",
        baseline.pass,
        baseline.items,
        baseline.passed,
        all_targets.len(),
        rejected.len(),
        missed.len(),
        restored.pass,
        restored.items,
        restored.passed,
        real_unchanged,
        missed.join(","),
        if ok { "PASS" } else { "FAIL" },
        if ok { "PASS" } else { "FAIL" }
    );
    fs::write(runs.join(REPORT), &report_text).ok();
    let memory_path = runs.join(MEMORY);
    let run = load_count(&memory_path) + 1;
    fs::write(
        runs.join(format!("eva_final_hash_tamper_sweep_report_v{}.txt", run)),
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
