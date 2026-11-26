use std::collections::BTreeMap;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use clap::Parser;

#[derive(Parser)]
#[command(
    name = "eva_scope_limit_audit",
    version,
    about = "Audit final report scope limits and boundary language"
)]
struct Cli {
    #[arg(long)]
    runs: Option<PathBuf>,
}

struct ScopePhrase {
    label: &'static str,
    text: &'static str,
}

const SOURCE: &str = "second_world_memory_transfer.txt";
const SOURCE_HASH: &str = "7665b067d33e7c4c7f2347408b0c31faf6f08228782becaf977246372605e450";
const REPORT: &str = "eva_final_report.txt";
const OUT: &str = "eva_scope_limit_audit.txt";
const MEMORY: &str = "eva_scope_limit_audit_memory.txt";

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

const BOUNDARY_WORDS: &[&str] = &[
    "not ",
    "no ",
    "do not",
    "limited",
    "bounded",
    "no claim",
    "not a general",
    "boundary",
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

fn scope_lines(report: &str) -> Vec<String> {
    let mut active = false;
    let mut lines = Vec::new();
    for line in report.lines() {
        let trimmed = line.trim();
        if trimmed == "SCOPE LIMITS" {
            active = true;
            continue;
        }
        if !active {
            continue;
        }
        if trimmed.starts_with("VERDICT:") || trimmed.starts_with("CAPABILITY:") {
            break;
        }
        if !trimmed.is_empty() {
            lines.push(trimmed.to_string());
        }
    }
    lines
}

fn has_boundary_language(line: &str) -> bool {
    let lower = line.to_ascii_lowercase();
    BOUNDARY_WORDS.iter().any(|word| lower.contains(word))
}

fn checks(runs: &Path, source_hash: &str) -> BTreeMap<&'static str, bool> {
    let report = read(&runs.join(REPORT));
    let lines = scope_lines(&report);
    let body = lines.join("\n");
    let mut result = BTreeMap::new();
    result.insert("section:present", !lines.is_empty());
    for phrase in PHRASES {
        result.insert(phrase.label, body.contains(phrase.text));
    }
    result.insert(
        "boundary:language",
        !lines.is_empty() && lines.iter().all(|line| has_boundary_language(line)),
    );
    result.insert(
        "section:no_success_markers",
        !body.contains("VERDICT:")
            && !body.contains("CAPABILITY:")
            && !body.contains("REPRO_OK")
            && !body.contains("REPRO_FAIL")
            && !body.contains("INTEGRITY_OK")
            && !body.contains("INTEGRITY_FAIL"),
    );
    result.insert("source_hash", source_hash == SOURCE_HASH);
    result
}

fn main() {
    let cli = Cli::parse();
    let runs = find_runs(cli.runs);
    let runs = fs::canonicalize(&runs).unwrap_or(runs);
    let source_before = sha256(&runs.join(SOURCE));
    let mut results = checks(&runs, &source_before);
    let source_after = sha256(&runs.join(SOURCE));
    results.insert(
        "source_unchanged",
        !source_before.is_empty() && source_before == source_after,
    );
    let passed = results.values().copied().filter(|value| *value).count();
    let capability_pass = passed == results.len();
    let ok = capability_pass && results["source_unchanged"] && results["source_hash"];
    let report_text = format!(
        "=== EVA scope limit audit ===\nitems={} passed={}/{} source_unchanged={} source_hash={}\n{}\nCAPABILITY: {}\nVERDICT: {}\n",
        results.len(),
        passed,
        results.len(),
        results["source_unchanged"],
        results["source_hash"],
        results
            .iter()
            .map(|(label, pass)| format!("item={} pass={}", label, pass))
            .collect::<Vec<_>>()
            .join("\n"),
        if capability_pass { "PASS" } else { "FAIL" },
        if ok { "PASS" } else { "FAIL" }
    );
    let report_path = runs.join(OUT);
    fs::write(&report_path, &report_text).ok();
    let memory_path = runs.join(MEMORY);
    let run = load_count(&memory_path) + 1;
    fs::write(
        runs.join(format!("eva_scope_limit_audit_report_v{}.txt", run)),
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
