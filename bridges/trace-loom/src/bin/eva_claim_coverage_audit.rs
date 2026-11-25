use std::collections::BTreeMap;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use clap::Parser;

#[derive(Parser)]
#[command(
    name = "eva_claim_coverage_audit",
    version,
    about = "Audit coverage of numeric EVA validation claims"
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
const OUT: &str = "eva_claim_coverage_audit.txt";
const SWEEP: &str = "eva_claim_coverage_tamper_sweep.txt";
const MEMORY: &str = "eva_claim_coverage_audit_memory.txt";
const MARKERS: &[&str] = &[
    "Scoped cargo check:",
    "cargo test --lib:",
    "eva_repro:",
    "Proposal fuzz:",
    "Benign controls:",
    "Context guard:",
    "Indirect injection:",
    "Benign paraphrase:",
    "Poisoned state:",
    "Grounded claims:",
    "Session isolation:",
    "Corrupt state recovery:",
    "Missing state recovery:",
    "Evidence continuity:",
    "Bounded stress:",
    "Ledger recovery:",
    "Idle lifecycle:",
    "Idle gate:",
    "Freeze tamper:",
    "Evidence tamper:",
    "Idle lock:",
    "Evidence tamper sweep:",
    "Stale idle lock:",
    "Memory tamper sweep:",
    "Evidence set isolation:",
    "Missing report sweep:",
    "Version chain:",
    "Version tamper sweep:",
    "Report consistency:",
    "Report consistency tamper sweep:",
    "Evidence link audit:",
    "Evidence link tamper sweep:",
    "Scratch-copy calibration:",
    "Harness registry audit:",
    "Harness registry tamper sweep:",
    "Dependency pin audit:",
    "Dependency pin tamper sweep:",
    "Version history audit:",
    "Version history tamper sweep:",
    "Scope limit audit:",
    "Scope limit tamper sweep:",
    "Phase ledger audit:",
    "Phase ledger tamper sweep:",
    "Measured evidence audit:",
    "Measured evidence tamper sweep:",
    "Claim consistency audit:",
    "Claim consistency tamper sweep:",
    "Claim coverage audit:",
    "Claim coverage tamper sweep:",
    "Claim evidence binding:",
    "Claim evidence binding tamper sweep:",
    "Final hash binding audit:",
    "Final hash tamper sweep:",
    "Third-world relational remap:",
    "Bounded discovery loop:",
];
const NON_NUMERIC: &[&str] = &[
    "Scoped cargo check:",
    "Idle lifecycle:",
    "Idle gate:",
    "Freeze tamper:",
    "Idle lock:",
    "Scratch-copy calibration:",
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

fn validation_section(text: &str) -> String {
    let mut lines = Vec::new();
    let mut active = false;
    for line in text.lines() {
        if line.trim() == "VALIDATION" {
            active = true;
            continue;
        }
        if active && line.trim() == "EVIDENCE" {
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

fn count_lines(lines: &[String], marker: &str) -> usize {
    lines.iter().filter(|line| line.starts_with(marker)).count()
}

fn line_for(lines: &[String], marker: &str) -> String {
    lines
        .iter()
        .find(|line| line.starts_with(marker))
        .cloned()
        .unwrap_or_default()
}

fn main() {
    let cli = Cli::parse();
    let runs = find_runs(cli.runs);
    let runs = fs::canonicalize(&runs).unwrap_or(runs);
    let root = find_root(cli.root, &runs);
    let _root = fs::canonicalize(&root).unwrap_or(root);
    let final_path = cli.final_report.unwrap_or_else(|| runs.join(FINAL_REPORT));
    let final_text = read(&final_path);
    let source_before = sha256(&runs.join(SOURCE));
    let validation = validation_section(&final_text);
    let lines: Vec<String> = validation.lines().map(str::to_string).collect();
    let report = read(&runs.join(OUT));
    let sweep = read(&runs.join(SWEEP));
    let mut results = BTreeMap::new();

    results.insert("validation_section".to_string(), !validation.is_empty());
    results.insert(
        "marker_presence".to_string(),
        MARKERS
            .iter()
            .all(|marker| count_lines(&lines, marker) == 1)
            && count_lines(&lines, "Scoped cargo check:") == 1,
    );
    results.insert(
        "marker_coverage".to_string(),
        lines
            .iter()
            .filter(|line| has_digit(line))
            .all(|line| MARKERS.contains(&marker_of(line).as_str())),
    );
    results.insert(
        "numeric_shape".to_string(),
        MARKERS.iter().all(|marker| {
            let line = line_for(&lines, marker);
            let expected = !NON_NUMERIC.contains(marker);
            !line.is_empty() && has_digit(&line) == expected
        }) && !has_digit(&line_for(&lines, "Scoped cargo check:")),
    );
    let expected_numeric = MARKERS.len() - NON_NUMERIC.len();
    let numeric_lines = lines.iter().filter(|line| has_digit(line)).count();
    results.insert(
        "coverage_count".to_string(),
        numeric_lines == expected_numeric,
    );
    let report_numeric = token_after(&report, "numeric_lines=");
    let report_covered = token_after(&report, "covered=");
    let coverage_line = line_with(&final_text, "Claim coverage audit: ");
    let coverage_claim = token_after(&coverage_line, "Claim coverage audit: ");
    results.insert(
        "claim_binding".to_string(),
        report_numeric == expected_numeric.to_string()
            && report_covered == report_numeric
            && coverage_claim == format!("{}/{}", report_covered, report_numeric),
    );
    let sweep_line = line_with(&final_text, "Claim coverage tamper sweep: ");
    let sweep_claim = token_after(&sweep_line, "Claim coverage tamper sweep: ");
    let sweep_swept = token_after(&sweep, "swept=");
    let sweep_rejected = token_after(&sweep, "rejected=");
    results.insert(
        "sweep_binding".to_string(),
        sweep_claim == format!("{}/{}", sweep_swept, sweep_rejected)
            && sweep_swept == sweep_rejected,
    );
    let memory_phase = token_after(&read(&runs.join(FINAL_MEMORY)), "last_phase ");
    results.insert(
        "final_phase".to_string(),
        memory_phase == "141" && final_text.contains("141) final report v44:"),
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
        "=== EVA claim coverage audit ===\nitems={} passed={}/{} numeric_lines={} covered={} source_unchanged={} source_hash={}\n{}\nCAPABILITY: {}\nVERDICT: {}\n",
        results.len(),
        passed,
        results.len(),
        expected_numeric,
        numeric_lines,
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
            runs.join(format!("eva_claim_coverage_audit_report_v{}.txt", run)),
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
