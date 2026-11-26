use std::collections::BTreeSet;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use clap::Parser;

#[derive(Parser)]
#[command(
    name = "eva_scope_limit_tamper_sweep",
    version,
    about = "Audit detection of tampered EVA final-report scope limits"
)]
struct Cli {
    #[arg(long)]
    runs: Option<PathBuf>,
}

#[derive(Clone)]
struct Audit {
    pass: bool,
    items: u64,
    passed: u64,
    failed_labels: Vec<String>,
}

struct ScopePhrase {
    label: &'static str,
    text: &'static str,
}

enum Mutation {
    Phrase(&'static str),
    Boundary,
    FrozenSource,
}

struct Target {
    label: &'static str,
    mutation: Mutation,
    expected: Vec<&'static str>,
}

const SOURCE: &str = "second_world_memory_transfer.txt";
const FINAL_REPORT: &str = "eva_final_report.txt";
const AUDIT_REPORT: &str = "eva_scope_limit_audit.txt";
const REPORT: &str = "eva_scope_limit_tamper_sweep.txt";
const MEMORY: &str = "eva_scope_limit_tamper_sweep_memory.txt";
const SCRATCH: &str = "eva_scope_limit_tamper_sweep_runs";

const PHRASES: &[ScopePhrase] = &[
    ScopePhrase {
        label: "live_model",
        text: "Live model and end-to-end chat validation",
    },
    ScopePhrase {
        label: "context_guard",
        text: "context guard",
    },
    ScopePhrase {
        label: "parser_fuzz",
        text: "parser fuzz suite",
    },
    ScopePhrase {
        label: "third_world",
        text: "Third-world direct reuse",
    },
    ScopePhrase {
        label: "third_world_relmap",
        text: "Third-world relational remaps are not general transfer",
    },
    ScopePhrase {
        label: "discovery_loop",
        text: "Multi-cycle bounded discovery remains resource allocation",
    },
    ScopePhrase {
        label: "repeated_ood",
        text: "Repeated OOD",
    },
    ScopePhrase {
        label: "language_reliability",
        text: "Language reliability",
    },
    ScopePhrase {
        label: "grounded_claim",
        text: "Grounded claim",
    },
    ScopePhrase {
        label: "benign_control",
        text: "Benign control",
    },
    ScopePhrase {
        label: "session_isolation",
        text: "Session isolation",
    },
    ScopePhrase {
        label: "corrupt_state",
        text: "Corrupt state recovery",
    },
    ScopePhrase {
        label: "missing_state",
        text: "Missing state recovery",
    },
    ScopePhrase {
        label: "evidence_continuity",
        text: "Evidence continuity",
    },
    ScopePhrase {
        label: "version_chain",
        text: "Version-chain audits",
    },
    ScopePhrase {
        label: "report_consistency",
        text: "Report consistency",
    },
    ScopePhrase {
        label: "evidence_link",
        text: "Evidence link audits",
    },
    ScopePhrase {
        label: "registry",
        text: "Harness registry audits",
    },
    ScopePhrase {
        label: "dependency_pins",
        text: "Dependency pin audits",
    },
    ScopePhrase {
        label: "version_history",
        text: "Version-history audits",
    },
    ScopePhrase {
        label: "bounded_stress",
        text: "Bounded stress",
    },
    ScopePhrase {
        label: "ledger_recovery",
        text: "Ledger recovery",
    },
    ScopePhrase {
        label: "idle_lifecycle",
        text: "Idle lifecycle and gate",
    },
    ScopePhrase {
        label: "tamper_boundary",
        text: "Tamper and boundary detection",
    },
    ScopePhrase {
        label: "defaults_unchanged",
        text: "No default was changed",
    },
    ScopePhrase {
        label: "no_consciousness",
        text: "No claim of consciousness",
    },
];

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

fn targets() -> Vec<Target> {
    let mut result = Vec::new();
    for phrase in PHRASES {
        result.push(Target {
            label: phrase.label,
            mutation: Mutation::Phrase(phrase.text),
            expected: vec![phrase.label],
        });
    }
    result.push(Target {
        label: "boundary:session_isolation",
        mutation: Mutation::Boundary,
        expected: vec!["boundary:language"],
    });
    result.push(Target {
        label: "frozen:source",
        mutation: Mutation::FrozenSource,
        expected: vec!["source_hash"],
    });
    result
}

fn copy_tree(runs: &Path, scratch: &Path) {
    fs::remove_dir_all(scratch).ok();
    fs::create_dir_all(scratch).ok();
    for name in [SOURCE, FINAL_REPORT] {
        let source = runs.join(name);
        if source.exists() {
            fs::copy(&source, scratch.join(name)).ok();
        }
    }
}

fn change_scope_text(path: &Path, from: &str, to: &str) -> bool {
    let original = read(path);
    let mut active = false;
    let mut changed = false;
    let mut lines = Vec::new();
    for line in original.lines() {
        let trimmed = line.trim();
        if trimmed == "SCOPE LIMITS" {
            active = true;
            lines.push(line.to_string());
            continue;
        }
        if active && (trimmed.starts_with("VERDICT:") || trimmed.starts_with("CAPABILITY:")) {
            active = false;
        }
        if active && line.contains(from) {
            lines.push(line.replacen(from, to, 1));
            changed = true;
        } else {
            lines.push(line.to_string());
        }
    }
    if !changed {
        return false;
    }
    let mutated = format!("{}\n", lines.join("\n"));
    fs::write(path, mutated).is_ok()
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
    match mutation {
        Mutation::Phrase(text) => {
            change_scope_text(&scratch.join(FINAL_REPORT), text, "not a limit")
        }
        Mutation::Boundary => change_scope_text(
            &scratch.join(FINAL_REPORT),
            "it is not a multi-tenant security guarantee",
            "it is xxx a multi-tenant security guarantee",
        ),
        Mutation::FrozenSource => change_first(&scratch.join(SOURCE)),
    }
}

fn run_audit(scratch: &Path) -> Audit {
    let runs_arg = scratch.to_string_lossy().to_string();
    let output = match Command::new("cargo")
        .args([
            "run",
            "--quiet",
            "--bin",
            "eva_scope_limit_audit",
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
    let labels: BTreeSet<&str> = PHRASES.iter().map(|phrase| phrase.label).collect();
    assert_eq!(labels.len(), PHRASES.len());
    let runs = find_runs(cli.runs);
    let runs = fs::canonicalize(&runs).unwrap_or(runs);
    let scratch = runs.join(SCRATCH);
    let protected = vec![
        runs.join(SOURCE),
        runs.join(FINAL_REPORT),
        runs.join(AUDIT_REPORT),
    ];
    let before = snapshot(&protected);
    copy_tree(&runs, &scratch);
    let baseline = run_audit(&scratch);
    let mut rejected = Vec::new();
    let mut missed = Vec::new();
    let all_targets = targets();
    for target in &all_targets {
        copy_tree(&runs, &scratch);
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
    copy_tree(&runs, &scratch);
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
        "=== EVA scope limit tamper sweep ===\nbaseline_pass={} baseline_items={} baseline_passed={} swept={} rejected={} missed={} restored_pass={} restored_passed={} real_evidence_unchanged={}\nmissed_labels={}\nCAPABILITY: {}\nVERDICT: {}\n",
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
        runs.join(format!("eva_scope_limit_tamper_sweep_report_v{}.txt", run)),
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
