use std::collections::BTreeMap;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use clap::Parser;

#[derive(Parser)]
#[command(
    name = "eva_claim_consistency_audit",
    version,
    about = "Audit numeric EVA claims against their source evidence"
)]
struct Cli {
    #[arg(long)]
    runs: Option<PathBuf>,
    #[arg(long)]
    root: Option<PathBuf>,
    #[arg(long)]
    final_report: Option<PathBuf>,
    #[arg(long)]
    measured: Option<PathBuf>,
    #[arg(long)]
    no_write: bool,
}

const SOURCE: &str = "second_world_memory_transfer.txt";
const SOURCE_HASH: &str = "7665b067d33e7c4c7f2347408b0c31faf6f08228782becaf977246372605e450";
const FINAL_REPORT: &str = "eva_final_report.txt";
const MEASURED: &str = "MEASURED.md";
const EXPECTED_COUNT: &str = "eva_repro_expected_count.txt";
const OUT: &str = "eva_claim_consistency_audit.txt";
const MEMORY: &str = "eva_claim_consistency_audit_memory.txt";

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

fn find_root(explicit: Option<PathBuf>, runs: &Path) -> PathBuf {
    if let Some(path) = explicit {
        return path;
    }
    runs.parent()
        .map(Path::to_path_buf)
        .unwrap_or_else(|| runs.to_path_buf())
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

fn token_after(text: &str, marker: &str) -> String {
    text.find(marker)
        .and_then(|index| {
            text[index + marker.len()..]
                .split_whitespace()
                .next()
                .map(|value| {
                    value
                        .trim_matches(|c| matches!(c, ',' | '.' | ';' | ':' | '`' | '(' | ')'))
                        .to_string()
                })
        })
        .unwrap_or_default()
}

fn line_with(text: &str, marker: &str) -> String {
    text.lines()
        .find(|line| line.starts_with(marker))
        .unwrap_or_default()
        .to_string()
}

fn section_line(text: &str, heading: &str, marker: &str) -> String {
    let mut active = false;
    for line in text.lines() {
        if line.starts_with(heading) {
            active = true;
            continue;
        }
        if active && (line.starts_with("### ") || line.starts_with("## ")) {
            break;
        }
        if active && line.contains(marker) {
            return line.to_string();
        }
    }
    String::new()
}

fn segment(line: &str, start: &str, end: &str) -> String {
    let after = match line.find(start) {
        Some(index) => &line[index + start.len()..],
        None => return String::new(),
    };
    match after.find(end) {
        Some(index) => after[..index].trim().to_string(),
        None => after.trim().to_string(),
    }
}

fn number(value: &str) -> u64 {
    value.parse().unwrap_or(0)
}

fn numerator(value: &str) -> &str {
    value.split('/').next().unwrap_or_default()
}

fn task_count(text: &str) -> u64 {
    text.lines()
        .filter(|line| line.contains(": OK bin=") || line.contains(": FAIL bin="))
        .count() as u64
}

fn max_phase(text: &str) -> u64 {
    text.lines()
        .filter_map(|line| line.split(')').next())
        .filter_map(|value| value.trim().parse().ok())
        .max()
        .unwrap_or(0)
}

fn fraction(passed: &str, total: &str) -> String {
    format!("{}/{}", passed, total)
}

fn checks(
    runs: &Path,
    root: &Path,
    final_path: &Path,
    measured_path: &Path,
) -> BTreeMap<String, bool> {
    let final_text = read(final_path);
    let measured_text = read(measured_path);
    let expected_count = read(&runs.join(EXPECTED_COUNT)).trim().to_string();
    let repro_report = read(&runs.join("eva_repro_report.txt"));
    let final_memory = read(&runs.join("eva_final_report_memory.txt"));
    let ledger_audit = read(&runs.join("eva_phase_ledger_audit.txt"));
    let ledger_sweep = read(&runs.join("eva_phase_ledger_tamper_sweep.txt"));
    let measured_audit = read(&runs.join("eva_measured_evidence_audit.txt"));
    let measured_sweep = read(&runs.join("eva_measured_evidence_tamper_sweep.txt"));
    let registry_audit = read(&runs.join("eva_registry_audit.txt"));
    let link_audit = read(&runs.join("eva_evidence_link_audit.txt"));
    let version_history = read(&runs.join("eva_version_history_audit.txt"));
    let scope_audit = read(&runs.join("eva_scope_limit_audit.txt"));
    let report_consistency = read(&runs.join("eva_report_consistency.txt"));
    let claim_audit = read(&runs.join("eva_claim_consistency_audit.txt"));
    let claim_sweep = read(&runs.join("eva_claim_consistency_tamper_sweep.txt"));
    let mut result = BTreeMap::new();

    let repro_line = line_with(&final_text, "eva_repro: ");
    let repro_claim = token_after(&repro_line, "eva_repro: ");
    result.insert(
        "repro_tasks".to_string(),
        repro_claim == expected_count && task_count(&repro_report).to_string() == expected_count,
    );

    let memory_phase = number(&token_after(&final_memory, "last_phase "));
    let report_phase = max_phase(&final_text);
    let scope_phase = number(&token_after(
        &final_text,
        "Phase ledger audits cover phases 16-",
    ));
    result.insert(
        "final_phase".to_string(),
        memory_phase > 0 && memory_phase == report_phase && report_phase == scope_phase,
    );

    let ledger_line = line_with(&final_text, "Phase ledger audit: ");
    let ledger_claim = token_after(&ledger_line, "Phase ledger audit: ");
    let ledger_items = token_after(&ledger_audit, "items=");
    let ledger_passed = token_after(&ledger_audit, "passed=");
    result.insert(
        "phase_ledger_audit".to_string(),
        ledger_claim == ledger_passed && numerator(&ledger_passed) == ledger_items,
    );

    let ledger_sweep_line = line_with(&final_text, "Phase ledger tamper sweep: ");
    let ledger_sweep_claim = token_after(&ledger_sweep_line, "Phase ledger tamper sweep: ");
    let ledger_sweep_restored = token_after(&ledger_sweep_line, "restored ");
    let ledger_swept = token_after(&ledger_sweep, "swept=");
    let ledger_rejected = token_after(&ledger_sweep, "rejected=");
    let ledger_restored = token_after(&ledger_sweep, "restored_passed=");
    result.insert(
        "phase_ledger_sweep".to_string(),
        ledger_sweep_claim == fraction(&ledger_swept, &ledger_rejected)
            && ledger_sweep_restored == fraction(&ledger_restored, &ledger_restored),
    );

    let measured_line = line_with(&final_text, "Measured evidence audit: ");
    let measured_claim = token_after(&measured_line, "Measured evidence audit: ");
    let measured_items = token_after(&measured_audit, "items=");
    let measured_passed = token_after(&measured_audit, "passed=");
    result.insert(
        "measured_evidence_audit".to_string(),
        measured_claim == measured_passed && numerator(&measured_passed) == measured_items,
    );

    let measured_sweep_line = line_with(&final_text, "Measured evidence tamper sweep: ");
    let measured_sweep_claim =
        token_after(&measured_sweep_line, "Measured evidence tamper sweep: ");
    let measured_restored = token_after(&measured_sweep_line, "restored inputs passed ");
    let measured_swept = token_after(&measured_sweep, "swept=");
    let measured_rejected = token_after(&measured_sweep, "rejected=");
    let measured_restored_source = token_after(&measured_sweep, "restored_passed=");
    result.insert(
        "measured_evidence_sweep".to_string(),
        measured_sweep_claim == fraction(&measured_swept, &measured_rejected)
            && measured_restored == fraction(&measured_restored_source, &measured_restored_source),
    );

    let measured_result_line = section_line(
        &measured_text,
        "### Phase 83 measured evidence audit",
        "standalone audit reported `items=",
    );
    let measured_result_items = token_after(&measured_result_line, "reported `items=");
    let measured_result_passed = token_after(&measured_result_line, "passed=");
    result.insert(
        "measured_result_binding".to_string(),
        measured_result_items == measured_items && measured_result_passed == measured_passed,
    );

    let registry_line = line_with(&final_text, "Harness registry audit: ");
    let registry_claim = token_after(&registry_line, "Harness registry audit: ");
    let registry_items = token_after(&registry_audit, "items=");
    let registry_passed = token_after(&registry_audit, "passed=");
    let registry_tasks = token_after(&registry_audit, "tasks=");
    let registry_audits = token_after(&registry_audit, "audits=");
    let registry_checks = token_after(&registry_audit, "checks=");
    let registry_meta = segment(&registry_line, "passed with ", " across");
    result.insert(
        "registry_audit".to_string(),
        registry_claim == registry_passed
            && numerator(&registry_passed) == registry_items
            && registry_meta
                == format!(
                    "tasks={} audits={} checks={}",
                    registry_tasks, registry_audits, registry_checks
                ),
    );

    let link_line = line_with(&final_text, "Evidence link audit: ");
    let link_claim = token_after(&link_line, "Evidence link audit: ");
    let link_items = token_after(&link_audit, "items=");
    let link_passed = token_after(&link_audit, "passed=");
    result.insert(
        "link_audit".to_string(),
        link_claim == link_passed && numerator(&link_passed) == link_items,
    );

    let version_line = line_with(&final_text, "Version history audit: ");
    let version_claim = token_after(&version_line, "Version history audit: ");
    let version_items = token_after(&version_history, "items=");
    let version_passed = token_after(&version_history, "passed=");
    result.insert(
        "version_history_audit".to_string(),
        version_claim == version_passed && numerator(&version_passed) == version_items,
    );

    let scope_line = line_with(&final_text, "Scope limit audit: ");
    let scope_claim = token_after(&scope_line, "Scope limit audit: ");
    let scope_items = token_after(&scope_audit, "items=");
    let scope_passed = token_after(&scope_audit, "passed=");
    result.insert(
        "scope_limit_audit".to_string(),
        scope_claim == scope_passed && numerator(&scope_passed) == scope_items,
    );

    let consistency_line = line_with(&final_text, "Report consistency: ");
    let consistency_claim = token_after(&consistency_line, "Report consistency: ");
    let consistency_items = token_after(&report_consistency, "items=");
    let consistency_passed = token_after(&report_consistency, "passed=");
    result.insert(
        "report_consistency".to_string(),
        consistency_claim == consistency_passed
            && numerator(&consistency_passed) == consistency_items,
    );

    let claim_audit_line = line_with(&final_text, "Claim consistency audit: ");
    let claim_audit_claim = token_after(&claim_audit_line, "Claim consistency audit: ");
    let claim_audit_items = token_after(&claim_audit, "items=");
    let claim_audit_passed = token_after(&claim_audit, "passed=");
    result.insert(
        "claim_consistency_audit".to_string(),
        claim_audit_claim == claim_audit_passed
            && numerator(&claim_audit_passed) == claim_audit_items,
    );

    let claim_sweep_line = line_with(&final_text, "Claim consistency tamper sweep: ");
    let claim_sweep_claim = token_after(&claim_sweep_line, "Claim consistency tamper sweep: ");
    let claim_sweep_swept = token_after(&claim_sweep, "swept=");
    let claim_sweep_rejected = token_after(&claim_sweep, "rejected=");
    result.insert(
        "claim_consistency_sweep".to_string(),
        claim_sweep_claim == fraction(&claim_sweep_swept, &claim_sweep_rejected),
    );

    let _ = root;
    result
}

fn main() {
    let cli = Cli::parse();
    let runs = find_runs(cli.runs);
    let runs = fs::canonicalize(&runs).unwrap_or(runs);
    let root = find_root(cli.root, &runs);
    let root = fs::canonicalize(&root).unwrap_or(root);
    let final_path = cli.final_report.unwrap_or_else(|| runs.join(FINAL_REPORT));
    let measured_path = cli.measured.unwrap_or_else(|| root.join(MEASURED));
    let source_before = sha256(&runs.join(SOURCE));
    let mut results = checks(&runs, &root, &final_path, &measured_path);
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
        "=== EVA claim consistency audit ===\nitems={} passed={}/{} source_unchanged={} source_hash={}\n{}\nCAPABILITY: {}\nVERDICT: {}\n",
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
    if !cli.no_write {
        fs::write(runs.join(OUT), &report_text).ok();
        let memory_path = runs.join(MEMORY);
        let run = load_count(&memory_path) + 1;
        fs::write(
            runs.join(format!("eva_claim_consistency_audit_report_v{}.txt", run)),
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
