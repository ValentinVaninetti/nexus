use std::collections::BTreeMap;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use clap::Parser;

#[derive(Parser)]
#[command(
    name = "eva_final_hash_audit",
    version,
    about = "Audit pinned and versioned EVA final-report hash binding"
)]
struct Cli {
    #[arg(long)]
    runs: Option<PathBuf>,
    #[arg(long)]
    root: Option<PathBuf>,
    #[arg(long)]
    measured: Option<PathBuf>,
    #[arg(long)]
    final_report: Option<PathBuf>,
    #[arg(long)]
    no_write: bool,
}

const SOURCE: &str = "second_world_memory_transfer.txt";
const SOURCE_HASH: &str = "7665b067d33e7c4c7f2347408b0c31faf6f08228782becaf977246372605e450";
const REPORT: &str = "eva_final_hash_audit.txt";
const MEMORY: &str = "eva_final_hash_audit_memory.txt";
const MEASURED: &str = "MEASURED.md";
const FINAL_REPORT: &str = "eva_final_report.txt";
const FINAL_MEMORY: &str = "eva_final_report_memory.txt";
const VERSION_PREFIX: &str = "eva_final_report_v";
const HISTORY_VERSIONS: &[u64] = &[
    1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26,
    27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45,
];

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

fn hex64(value: &str) -> bool {
    value.len() == 64 && value.chars().all(|c| c.is_ascii_hexdigit())
}

fn max_phase(text: &str) -> Option<u64> {
    text.lines()
        .filter_map(|line| line.split(')').next())
        .filter(|value| !value.is_empty() && value.chars().all(|c| c.is_ascii_digit()))
        .filter_map(|value| value.parse::<u64>().ok())
        .max()
}

fn version_path(runs: &Path, version: u64) -> PathBuf {
    runs.join(format!("{}{}.txt", VERSION_PREFIX, version))
}

fn history_pins(text: &str) -> BTreeMap<u64, String> {
    let mut pins = BTreeMap::new();
    for line in text.lines() {
        if !(line.contains("canonical and versioned v") && line.contains("hashes matched `")) {
            continue;
        }
        let Some(version) = field(line, "versioned v").and_then(|value| value.parse::<u64>().ok())
        else {
            continue;
        };
        let Some(hash) = field(line, "hashes matched `") else {
            continue;
        };
        pins.insert(version, hash);
    }
    pins
}

fn pinned_hash(text: &str) -> String {
    history_pins(text)
        .values()
        .next_back()
        .cloned()
        .unwrap_or_default()
}

fn pinned_hash_for_version(text: &str, version: u64) -> String {
    history_pins(text)
        .get(&version)
        .cloned()
        .unwrap_or_default()
}

fn pinned_version(text: &str) -> u64 {
    history_pins(text).keys().next_back().copied().unwrap_or(0)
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
    let measured_path = cli.measured.unwrap_or_else(|| root.join(MEASURED));
    let final_path = cli.final_report.unwrap_or_else(|| runs.join(FINAL_REPORT));
    let final_text = read(&final_path);
    let measured_text = read(&measured_path);
    let memory_text = read(&runs.join(FINAL_MEMORY));
    let version = field(&memory_text, "runs ")
        .and_then(|value| value.parse::<u64>().ok())
        .unwrap_or(0);
    let last_phase = field(&memory_text, "last_phase ").unwrap_or_default();
    let durable = field(&memory_text, "last_ok ").as_deref() == Some("true") && version > 0;
    let versioned_path = version_path(&runs, version);
    let pinned = pinned_hash(&measured_text);
    let canonical = sha256(&final_path);
    let versioned = sha256(&versioned_path);
    let phase = max_phase(&final_text).unwrap_or(0);
    let source_before = sha256(&runs.join(SOURCE));
    let mut results = BTreeMap::new();
    results.insert("report_exists".to_string(), final_path.is_file());
    results.insert("versioned_exists".to_string(), versioned_path.is_file());
    results.insert("measured_pin".to_string(), hex64(&pinned));
    results.insert(
        "canonical_hash".to_string(),
        hex64(&canonical) && canonical == pinned,
    );
    results.insert(
        "version_hash".to_string(),
        hex64(&versioned) && versioned == canonical,
    );
    results.insert("memory_durable".to_string(), durable);
    let expected_version = pinned_version(&measured_text);
    results.insert(
        "memory_version".to_string(),
        version > 0 && expected_version == version,
    );
    results.insert(
        "memory_phase".to_string(),
        phase > 0 && last_phase == phase.to_string(),
    );
    results.insert(
        "phase_marker".to_string(),
        phase > 0
            && version > 0
            && final_text.contains(&format!("{}) final report v{}:", phase, version)),
    );
    let source_after = sha256(&runs.join(SOURCE));
    results.insert(
        "source_unchanged".to_string(),
        !source_before.is_empty() && source_before == source_after,
    );
    results.insert("source_hash".to_string(), source_before == SOURCE_HASH);
    for version in HISTORY_VERSIONS {
        let pin = pinned_hash_for_version(&measured_text, *version);
        let path = version_path(&runs, *version);
        let hash = sha256(&path);
        results.insert(
            format!("history_v{}", version),
            hex64(&pin) && path.is_file() && hash == pin,
        );
    }

    let passed = results.values().copied().filter(|value| *value).count();
    let capability_pass = passed == results.len();
    let ok = capability_pass && results["source_unchanged"] && results["source_hash"];
    let report_text = format!(
        "=== EVA final hash binding audit ===\nitems={} passed={}/{} pinned={} canonical={} version={} phase={} source_unchanged={} source_hash={}\n{}\nCAPABILITY: {}\nVERDICT: {}\n",
        results.len(),
        passed,
        results.len(),
        pinned,
        canonical,
        version,
        phase,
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
        fs::write(runs.join(REPORT), &report_text).ok();
        let memory_path = runs.join(MEMORY);
        let run = load_count(&memory_path) + 1;
        fs::write(
            runs.join(format!("eva_final_hash_audit_report_v{}.txt", run)),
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
