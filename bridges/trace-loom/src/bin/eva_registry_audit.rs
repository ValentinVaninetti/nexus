use std::collections::BTreeMap;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use clap::Parser;

#[derive(Parser)]
#[command(
    name = "eva_registry_audit",
    version,
    about = "Audit EVA harness registry closure"
)]
struct Cli {
    #[arg(long)]
    runs: Option<PathBuf>,
    #[arg(long)]
    root: Option<PathBuf>,
}

const SOURCE: &str = "second_world_memory_transfer.txt";
const REPORT: &str = "eva_registry_audit.txt";
const MEMORY: &str = "eva_registry_audit_memory.txt";
const EXPECTED_COUNT: &str = "eva_repro_expected_count.txt";
const HASHES: &[(&str, &str, &str)] = &[
    (
        "first_world",
        "eva_metrics.txt",
        "4f53f8fa27e7e978217da1ba5bfaa0f709638eaa6bec8f3c64bfd1b8e6e35445",
    ),
    (
        "second_world",
        "eva_transfer_metrics.txt",
        "49b0f9162d19680c5238420719cc70680fe11b0662e158c5e580ee1e9c08344a",
    ),
    (
        "adopted_source",
        SOURCE,
        "7665b067d33e7c4c7f2347408b0c31faf6f08228782becaf977246372605e450",
    ),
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

fn section(contents: &str, start: &str) -> String {
    let Some(from) = contents.find(start) else {
        return String::new();
    };
    let rest = &contents[from..];
    let Some(end) = [rest.find("\n];"), rest.find("\n    ];")]
        .into_iter()
        .flatten()
        .min()
    else {
        return String::new();
    };
    rest[..end].to_string()
}

fn quoted(contents: &str) -> Vec<String> {
    let mut values = Vec::new();
    let mut current = String::new();
    let mut active = false;
    for character in contents.chars() {
        if character == '"' {
            if active {
                values.push(std::mem::take(&mut current));
            }
            active = !active;
        } else if active {
            current.push(character);
        }
    }
    values
}

fn cargo_bins(cargo: &str) -> Vec<String> {
    let mut values = Vec::new();
    let mut active = false;
    for line in cargo.lines() {
        let trimmed = line.trim();
        if trimmed == "[[bin]]" {
            active = true;
            continue;
        }
        if !active {
            continue;
        }
        if let Some(name) = trimmed.strip_prefix("name = \"") {
            if let Some(value) = name.strip_suffix('"') {
                values.push(value.to_string());
            }
            active = false;
        }
    }
    values
}

fn repro_tasks(repro: &str) -> Vec<(String, String)> {
    let mut values = Vec::new();
    for chunk in quoted(&section(repro, "const TASKS:")).chunks(3) {
        if chunk.len() == 3 {
            values.push((chunk[0].clone(), chunk[1].clone()));
        }
    }
    for chunk in quoted(&section(repro, "const ARG_TASKS:")).chunks(4) {
        if chunk.len() == 4 {
            values.push((chunk[0].clone(), chunk[1].clone()));
        }
    }
    values
}

fn scoped_bins(integrity: &str) -> Vec<String> {
    let source = section(integrity, "let check_args = [");
    let values = quoted(&source);
    values
        .windows(2)
        .filter(|pair| pair[0] == "--bin")
        .map(|pair| pair[1].clone())
        .collect()
}

fn report_alias(path: &str) -> String {
    let name = path.rsplit('/').next().unwrap_or(path);
    let stem = name.strip_suffix(".txt").unwrap_or(name);
    if let Some(value) = stem.strip_suffix("_shared") {
        return value.to_string();
    }
    if let Some(value) = stem.strip_suffix("_disjoint") {
        return value.to_string();
    }
    stem.to_string()
}

fn bin_alias(name: &str) -> String {
    if let Some(value) = name.strip_suffix("_shared") {
        return value.to_string();
    }
    if let Some(value) = name.strip_suffix("_disjoint") {
        return value.to_string();
    }
    name.to_string()
}

fn unique(values: &[String]) -> Vec<String> {
    let mut seen = BTreeMap::new();
    for value in values {
        seen.insert(value.clone(), ());
    }
    seen.keys().cloned().collect()
}

fn documented(agents: &str, name: &str) -> bool {
    agents.contains(&format!("`{}`", name))
}

fn memory_ok(path: &Path) -> bool {
    if !path.exists() {
        return true;
    }
    let contents = read(path);
    let runs = field(&contents, "runs ")
        .and_then(|value| value.parse::<u64>().ok())
        .unwrap_or(0);
    field(&contents, "last_ok ").as_deref() == Some("true") && runs > 0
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
    let cargo = read(&bridge.join("Cargo.toml"));
    let repro = read(&bridge.join("src/bin/eva_repro.rs"));
    let integrity = read(&bridge.join("src/bin/eva_integrity.rs"));
    let agents = read(&root.join("AGENTS.md"));
    let cargo_values = unique(&cargo_bins(&cargo));
    let cargo_set: BTreeMap<String, ()> = cargo_values
        .iter()
        .map(|value| (value.clone(), ()))
        .collect();
    let tasks = repro_tasks(&repro);
    let labels: Vec<String> = tasks.iter().map(|task| task.0.clone()).collect();
    let task_bins = unique(&tasks.iter().map(|task| task.1.clone()).collect::<Vec<_>>());
    let check_values = unique(&scoped_bins(&integrity));
    let check_set: BTreeMap<String, ()> = check_values
        .iter()
        .map(|value| (value.clone(), ()))
        .collect();
    let reports = quoted(&section(&integrity, "const AUDITS:"));
    let report_aliases: Vec<String> = reports.iter().map(|value| report_alias(value)).collect();
    let alias_values = unique(&report_aliases);
    let alias_set: BTreeMap<String, ()> = alias_values
        .iter()
        .map(|value| (value.clone(), ()))
        .collect();
    let expected = read(&runs.join(EXPECTED_COUNT))
        .trim()
        .parse::<u64>()
        .unwrap_or(0);
    let source_before = sha256(&runs.join(SOURCE));
    let mut results = BTreeMap::new();
    for bin in &task_bins {
        let alias = bin_alias(bin);
        results.insert(format!("cargo_task:{}", bin), cargo_set.contains_key(bin));
        results.insert(format!("agents_task:{}", bin), documented(&agents, bin));
        results.insert(format!("scoped_task:{}", bin), check_set.contains_key(bin));
        results.insert(
            format!("audit_task:{}", bin),
            alias_set.contains_key(&alias),
        );
    }
    for alias in &alias_values {
        results.insert(
            format!("cargo_audit:{}", alias),
            cargo_set.contains_key(alias),
        );
        results.insert(
            format!("agents_audit:{}", alias),
            documented(&agents, alias),
        );
        results.insert(
            format!("scoped_audit:{}", alias),
            check_set.contains_key(alias),
        );
    }
    for bin in &check_values {
        results.insert(format!("cargo_check:{}", bin), cargo_set.contains_key(bin));
        results.insert(format!("agents_check:{}", bin), documented(&agents, bin));
    }
    results.insert("count:tasks".to_string(), tasks.len() as u64 == expected);
    results.insert(
        "unique:tasks".to_string(),
        labels.len() == unique(&labels).len(),
    );
    results.insert(
        "unique:audits".to_string(),
        reports.len() == unique(&reports).len(),
    );
    results.insert(
        "unique:checks".to_string(),
        check_values.len() == check_set.len(),
    );
    results.insert("memory:previous".to_string(), memory_ok(&runs.join(MEMORY)));
    for (label, file, hash) in HASHES {
        results.insert(
            format!("frozen:{}", label),
            sha256(&runs.join(file)) == *hash,
        );
    }
    let source_after = sha256(&runs.join(SOURCE));
    let source_unchanged = !source_before.is_empty() && source_before == source_after;
    let passed = results.values().copied().filter(|value| *value).count();
    let capability_pass = !results.is_empty() && passed == results.len();
    let ok = capability_pass && source_unchanged;
    let mut rendered = vec![
        String::from("=== EVA harness registry audit ==="),
        format!(
            "items={} passed={}/{} source_unchanged={} tasks={} audits={} checks={}",
            results.len(),
            passed,
            results.len(),
            source_unchanged,
            tasks.len(),
            reports.len(),
            check_values.len()
        ),
    ];
    for (label, pass) in &results {
        rendered.push(format!("item={} pass={}", label, pass));
    }
    rendered.push(format!(
        "CAPABILITY: {}\nVERDICT: {}\n",
        if capability_pass { "PASS" } else { "FAIL" },
        if ok { "PASS" } else { "FAIL" }
    ));
    let report_text = format!("{}\n", rendered.join("\n"));
    let memory_path = runs.join(MEMORY);
    let run = load_count(&memory_path) + 1;
    fs::write(&runs.join(REPORT), &report_text).ok();
    fs::write(
        runs.join(format!("eva_registry_audit_report_v{}.txt", run)),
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
