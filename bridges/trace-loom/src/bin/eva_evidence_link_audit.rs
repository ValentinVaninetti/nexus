use std::collections::BTreeMap;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use clap::Parser;

#[derive(Parser)]
#[command(
    name = "eva_evidence_link_audit",
    version,
    about = "Audit evidence links listed in the final report"
)]
struct Cli {
    #[arg(long)]
    runs: Option<PathBuf>,
    #[arg(long)]
    root: Option<PathBuf>,
}

struct Memory {
    runs: u64,
    last_phase: u64,
}

const SOURCE: &str = "second_world_memory_transfer.txt";
const CANONICAL_REPORT: &str = "eva_final_report.txt";
const FINAL_MEMORY: &str = "eva_final_report_memory.txt";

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

fn load_memory(runs: &Path) -> Memory {
    let contents = read(&runs.join(FINAL_MEMORY));
    Memory {
        runs: field(&contents, "runs ")
            .and_then(|value| value.parse().ok())
            .unwrap_or(0),
        last_phase: field(&contents, "last_phase ")
            .and_then(|value| value.parse().ok())
            .unwrap_or(0),
    }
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

fn success_marker(contents: &str) -> bool {
    if let Some(verdict) = field(contents, "VERDICT: ") {
        return verdict == "PASS";
    }
    if contents.contains("REPRO_OK") {
        return !contents.contains("REPRO_FAIL");
    }
    if contents.contains("INTEGRITY_OK") {
        return !contents.contains("INTEGRITY_FAIL");
    }
    false
}

fn versioned_final(name: &str) -> Option<u64> {
    let stem = name.strip_prefix("runs/eva_final_report_v")?;
    stem.strip_suffix(".txt")?.parse().ok()
}

fn link_check(runs: &Path, root: &Path, link: &str, report: &str, memory: &Memory) -> bool {
    if let Some(name) = link.strip_prefix("runs/") {
        let path = runs.join(name);
        if !path.exists() {
            return false;
        }
        let contents = read(&path);
        if !success_marker(&contents) {
            return false;
        }
        let memory_path = runs.join(memory_for(name));
        if memory_path.exists() {
            let memory_contents = read(&memory_path);
            let runs_ok = field(&memory_contents, "runs ")
                .and_then(|value| value.parse::<u64>().ok())
                .unwrap_or(0)
                > 0;
            let last_ok = field(&memory_contents, "last_ok ").as_deref() == Some("true");
            if !runs_ok || !last_ok {
                return false;
            }
        }
        if let Some(version) = versioned_final(link) {
            let canonical = runs.join(CANONICAL_REPORT);
            return version == memory.runs
                && sha256(&canonical) == sha256(&path)
                && report.contains(&format!(
                    "=== EVA Capability Roadmap Final Report v{} ===",
                    version
                ));
        }
        true
    } else {
        let path = root.join(link);
        path.exists() && read(&path).contains(&format!("Phase {}", memory.last_phase))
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
    let report = read(&runs.join(CANONICAL_REPORT));
    let memory = load_memory(&runs);
    let source_before = sha256(&runs.join(SOURCE));
    let links = evidence_links(&report);
    let mut results = BTreeMap::new();
    for link in &links {
        results.insert(
            link.clone(),
            link_check(&runs, &root, link, &report, &memory),
        );
    }
    let source_after = sha256(&runs.join(SOURCE));
    let source_unchanged = !source_before.is_empty() && source_before == source_after;
    let passed = results.values().copied().filter(|value| *value).count();
    let capability_pass = !links.is_empty() && passed == links.len();
    let ok = capability_pass && source_unchanged;
    let mut rendered = vec![
        String::from("=== EVA evidence link audit ==="),
        format!(
            "items={} passed={}/{} source_unchanged={}",
            links.len(),
            passed,
            links.len(),
            source_unchanged
        ),
    ];
    for (link, pass) in &results {
        rendered.push(format!("item={} pass={}", link, pass));
    }
    rendered.push(format!(
        "CAPABILITY: {}\nVERDICT: {}\n",
        if capability_pass { "PASS" } else { "FAIL" },
        if ok { "PASS" } else { "FAIL" }
    ));
    let report_text = format!("{}\n", rendered.join("\n"));
    let report_path = runs.join("eva_evidence_link_audit.txt");
    fs::write(&report_path, &report_text).ok();
    let memory_path = runs.join("eva_evidence_link_audit_memory.txt");
    let run = load_count(&memory_path) + 1;
    fs::write(
        runs.join(format!("eva_evidence_link_audit_report_v{}.txt", run)),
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
