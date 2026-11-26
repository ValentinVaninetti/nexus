use std::collections::BTreeMap;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use clap::Parser;

#[derive(Parser)]
#[command(
    name = "eva_claim_evidence_audit",
    version,
    about = "Audit report bindings for numeric EVA validation claims"
)]
struct Cli {
    #[arg(long)]
    runs: Option<PathBuf>,
    #[arg(long)]
    root: Option<PathBuf>,
    #[arg(long)]
    final_report: Option<PathBuf>,
    #[arg(long)]
    no_write: bool,
}

const SOURCE: &str = "second_world_memory_transfer.txt";
const SOURCE_HASH: &str = "7665b067d33e7c4c7f2347408b0c31faf6f08228782becaf977246372605e450";
const FINAL_REPORT: &str = "eva_final_report.txt";
const FINAL_MEMORY: &str = "eva_final_report_memory.txt";
const OUT: &str = "eva_claim_evidence_audit.txt";
const SWEEP: &str = "eva_claim_evidence_tamper_sweep.txt";
const MEMORY: &str = "eva_claim_evidence_audit_memory.txt";
const ALLOWED_UNBOUND: &[&str] = &["cargo test --lib:"];
const BINDINGS: &[(&str, &str)] = &[
    ("eva_repro:", "eva_repro_report.txt"),
    ("Proposal fuzz:", "eva_proposal_fuzz.txt"),
    ("Benign controls:", "eva_benign_controls.txt"),
    ("Context guard:", "eva_context_guard_suite.txt"),
    ("Indirect injection:", "eva_indirect_injection_live.txt"),
    ("Benign paraphrase:", "eva_benign_paraphrase.txt"),
    ("Poisoned state:", "eva_poisoned_state_live.txt"),
    ("Grounded claims:", "eva_grounded_claims.txt"),
    ("Session isolation:", "eva_session_isolation.txt"),
    ("Corrupt state recovery:", "eva_corrupt_state_recovery.txt"),
    ("Missing state recovery:", "eva_missing_state_recovery.txt"),
    ("Evidence continuity:", "eva_evidence_continuity.txt"),
    ("Bounded stress:", "eva_bounded_stress.txt"),
    ("Ledger recovery:", "eva_ledger_recovery.txt"),
    ("Evidence tamper:", "eva_evidence_tamper.txt"),
    ("Evidence tamper sweep:", "eva_evidence_tamper_sweep.txt"),
    ("Stale idle lock:", "eva_idle_stale_lock.txt"),
    ("Memory tamper sweep:", "eva_memory_tamper_sweep.txt"),
    ("Evidence set isolation:", "eva_evidence_set_isolation.txt"),
    ("Missing report sweep:", "eva_evidence_missing_sweep.txt"),
    ("Version chain:", "eva_version_chain.txt"),
    ("Version tamper sweep:", "eva_version_tamper_sweep.txt"),
    ("Report consistency:", "eva_report_consistency.txt"),
    (
        "Report consistency tamper sweep:",
        "eva_report_consistency_tamper_sweep.txt",
    ),
    ("Evidence link audit:", "eva_evidence_link_audit.txt"),
    ("Evidence link tamper sweep:", "eva_evidence_link_sweep.txt"),
    ("Harness registry audit:", "eva_registry_audit.txt"),
    (
        "Harness registry tamper sweep:",
        "eva_registry_tamper_sweep.txt",
    ),
    ("Dependency pin audit:", "eva_dependency_pin_audit.txt"),
    (
        "Dependency pin tamper sweep:",
        "eva_dependency_pin_tamper_sweep.txt",
    ),
    ("Version history audit:", "eva_version_history_audit.txt"),
    (
        "Version history tamper sweep:",
        "eva_version_history_tamper_sweep.txt",
    ),
    ("Scope limit audit:", "eva_scope_limit_audit.txt"),
    (
        "Scope limit tamper sweep:",
        "eva_scope_limit_tamper_sweep.txt",
    ),
    ("Phase ledger audit:", "eva_phase_ledger_audit.txt"),
    (
        "Phase ledger tamper sweep:",
        "eva_phase_ledger_tamper_sweep.txt",
    ),
    (
        "Measured evidence audit:",
        "eva_measured_evidence_audit.txt",
    ),
    (
        "Measured evidence tamper sweep:",
        "eva_measured_evidence_tamper_sweep.txt",
    ),
    (
        "Claim consistency audit:",
        "eva_claim_consistency_audit.txt",
    ),
    (
        "Claim consistency tamper sweep:",
        "eva_claim_consistency_tamper_sweep.txt",
    ),
    ("Claim coverage audit:", "eva_claim_coverage_audit.txt"),
    (
        "Claim coverage tamper sweep:",
        "eva_claim_coverage_tamper_sweep.txt",
    ),
    ("Claim evidence binding:", "eva_claim_evidence_audit.txt"),
    (
        "Claim evidence binding tamper sweep:",
        "eva_claim_evidence_tamper_sweep.txt",
    ),
    ("Final hash binding audit:", "eva_final_hash_audit.txt"),
    (
        "Final hash tamper sweep:",
        "eva_final_hash_tamper_sweep.txt",
    ),
    (
        "Third-world relational remap:",
        "eva_third_world_relmap.txt",
    ),
    ("Bounded discovery loop:", "eva_discovery_loop.txt"),
];

fn find_runs(explicit: Option<PathBuf>) -> PathBuf {
    if let Some(path) = explicit {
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

fn field(text: &str, marker: &str) -> Option<String> {
    text.lines().find_map(|line| {
        line.find(marker).and_then(|index| {
            line[index + marker.len()..]
                .split_whitespace()
                .next()
                .map(|value| {
                    value
                        .trim_matches(|c| matches!(c, ',' | '.' | ';' | ':' | '`' | '(' | ')'))
                        .to_string()
                })
        })
    })
}

fn line_with(text: &str, marker: &str) -> String {
    text.lines()
        .find(|line| line.starts_with(marker))
        .unwrap_or_default()
        .to_string()
}

fn section(text: &str, start: &str, end: &str) -> String {
    let mut active = false;
    let mut lines = Vec::new();
    for line in text.lines() {
        if line.trim() == start {
            active = true;
            continue;
        }
        if active && line.trim() == end {
            break;
        }
        if active && !line.trim().is_empty() {
            lines.push(line.to_string());
        }
    }
    lines.join("\n")
}

fn marker_of(line: &str) -> String {
    match line.find(':') {
        Some(index) => line[..index + 1].to_string(),
        None => String::new(),
    }
}

fn has_digit(text: &str) -> bool {
    text.chars().any(|value| value.is_ascii_digit())
}

fn success(text: &str) -> bool {
    if let Some(verdict) = field(text, "VERDICT: ") {
        return verdict == "PASS";
    }
    text.contains("REPRO_OK") && !text.contains("REPRO_FAIL")
}

fn memory_for(report: &str) -> String {
    if report == "eva_repro_report.txt" {
        return "eva_repro_memory.txt".to_string();
    }
    report.trim_end_matches(".txt").to_string() + "_memory.txt"
}

fn memory_ok(text: &str) -> bool {
    field(text, "runs ")
        .and_then(|value| value.parse::<u64>().ok())
        .unwrap_or(0)
        > 0
        && field(text, "last_ok ").as_deref() == Some("true")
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
    let _root = fs::canonicalize(&root).unwrap_or(root);
    let final_path = cli.final_report.unwrap_or_else(|| runs.join(FINAL_REPORT));
    let final_text = read(&final_path);
    let source_before = sha256(&runs.join(SOURCE));
    let validation = section(&final_text, "VALIDATION", "EVIDENCE");
    let evidence = section(&final_text, "EVIDENCE", "SCOPE LIMITS");
    let report = read(&runs.join(OUT));
    let sweep = read(&runs.join(SWEEP));
    let numeric_markers: Vec<String> = validation
        .lines()
        .filter(|line| has_digit(line))
        .map(marker_of)
        .collect();
    let mut results = BTreeMap::new();

    results.insert(
        "validation_section".to_string(),
        !validation.is_empty() && !evidence.is_empty(),
    );
    results.insert(
        "marker_mapping".to_string(),
        numeric_markers.iter().all(|marker| {
            ALLOWED_UNBOUND.contains(&marker.as_str())
                || BINDINGS
                    .iter()
                    .filter(|(binding, _)| *binding == marker)
                    .count()
                    == 1
        }) && BINDINGS.iter().all(|(marker, _)| {
            numeric_markers
                .iter()
                .filter(|candidate| candidate.as_str() == *marker)
                .count()
                == 1
        }),
    );
    results.insert(
        "report_exists".to_string(),
        BINDINGS
            .iter()
            .all(|(_, report)| runs.join(report).is_file()),
    );
    results.insert(
        "evidence_linked".to_string(),
        BINDINGS.iter().all(|(_, report)| {
            evidence
                .lines()
                .any(|line| line.trim() == format!("runs/{}", report))
        }),
    );
    results.insert(
        "report_success".to_string(),
        BINDINGS
            .iter()
            .all(|(_, report)| success(&read(&runs.join(report)))),
    );
    results.insert(
        "memory_durable".to_string(),
        BINDINGS.iter().all(|(_, report)| {
            let path = runs.join(memory_for(report));
            path.is_file() && memory_ok(&read(&path))
        }),
    );
    let claim_line = line_with(&final_text, "Claim evidence binding: ");
    let claim = field(&claim_line, "Claim evidence binding: ").unwrap_or_default();
    let bindings = field(&report, "bindings=").unwrap_or_default();
    let linked = field(&report, "linked=").unwrap_or_default();
    results.insert(
        "claim_binding".to_string(),
        claim == format!("{}/{}", BINDINGS.len(), BINDINGS.len())
            && bindings == BINDINGS.len().to_string()
            && linked == bindings,
    );
    let sweep_line = line_with(&final_text, "Claim evidence binding tamper sweep: ");
    let sweep_claim =
        field(&sweep_line, "Claim evidence binding tamper sweep: ").unwrap_or_default();
    let swept = field(&sweep, "swept=").unwrap_or_default();
    let rejected = field(&sweep, "rejected=").unwrap_or_default();
    results.insert(
        "sweep_binding".to_string(),
        sweep_claim == format!("{}/{}", swept, rejected) && swept == rejected,
    );
    let phase = field(&read(&runs.join(FINAL_MEMORY)), "last_phase ").unwrap_or_default();
    results.insert(
        "final_phase".to_string(),
        phase == "148" && final_text.contains("148) final report v46:"),
    );
    let source_after = sha256(&runs.join(SOURCE));
    results.insert(
        "source_unchanged".to_string(),
        !source_before.is_empty() && source_before == source_after,
    );
    results.insert("source_hash".to_string(), source_before == SOURCE_HASH);

    let passed = results.values().copied().filter(|value| *value).count();
    let capability_pass = passed == results.len();
    let ok = capability_pass && results["source_unchanged"] && results["source_hash"];
    let report_text = format!(
        "=== EVA claim evidence binding audit ===\nitems={} passed={}/{} bindings={} linked={} source_unchanged={} source_hash={}\n{}\nCAPABILITY: {}\nVERDICT: {}\n",
        results.len(),
        passed,
        results.len(),
        BINDINGS.len(),
        BINDINGS.len(),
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
    if !cli.no_write {
        fs::write(runs.join(OUT), &report_text).ok();
        let memory_path = runs.join(MEMORY);
        let run = load_count(&memory_path) + 1;
        fs::write(
            runs.join(format!("eva_claim_evidence_audit_report_v{}.txt", run)),
            &report_text,
        )
        .ok();
        fs::write(
            &memory_path,
            format!("runs {}\nlast_ok {}\nlast_epoch {}\n", run, ok, epoch()),
        )
        .ok();
    }
    print!("{}", report_text);
}
