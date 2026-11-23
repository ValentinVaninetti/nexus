use std::collections::BTreeMap;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use clap::Parser;

#[derive(Parser)]
#[command(
    name = "eva_dependency_pin_audit",
    version,
    about = "Audit EVA dependency pins against source and repository state"
)]
struct Cli {
    #[arg(long)]
    runs: Option<PathBuf>,
    #[arg(long)]
    root: Option<PathBuf>,
}

const SOURCE: &str = "second_world_memory_transfer.txt";
const REPORT: &str = "eva_dependency_pin_audit.txt";
const MEMORY: &str = "eva_dependency_pin_audit_memory.txt";
const PINS: &[(&str, &str, &str, &str)] = &[
    (
        "loom",
        "a76b87a61d0147cf0599aed2e10eb914fcb619d4",
        "~/lab/loom",
        "../../../loom",
    ),
    (
        "trace",
        "ada27ef48f174c167e1f5cc0b2e49ba3c36d7c30",
        "~/lab/trace",
        "../../../trace",
    ),
];
const DEPS: &[(&str, &str)] = &[("telar", "loom"), ("traza", "trace")];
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

fn repo_path(location: &str) -> PathBuf {
    if let Some(rest) = location.strip_prefix("~/") {
        if let Ok(home) = env::var("HOME") {
            return PathBuf::from(home).join(rest);
        }
    }
    PathBuf::from(location)
}

fn agent_entry(agents: &str, key: &str) -> Option<(String, String)> {
    let marker = format!("- `{}`: `", key);
    let line = agents.lines().find(|line| line.starts_with(&marker))?;
    let parts: Vec<&str> = line.split('`').collect();
    if parts.len() < 6 {
        return None;
    }
    Some((parts[3].to_string(), parts[5].to_string()))
}

fn cargo_dep(cargo: &str, name: &str) -> Option<String> {
    let marker = format!("{} = {{ path = \"", name);
    cargo.lines().find_map(|line| {
        line.trim()
            .strip_prefix(&marker)
            .and_then(|value| value.split('"').next())
            .map(str::to_string)
    })
}

fn git_output(path: &Path, args: &[&str]) -> (bool, String) {
    let path_arg = path.to_string_lossy().to_string();
    let mut command = Command::new("git");
    command.arg("-C").arg(path_arg).args(args);
    match command.output() {
        Ok(output) => (
            output.status.success(),
            String::from_utf8_lossy(&output.stdout).trim().to_string(),
        ),
        Err(error) => (false, error.to_string()),
    }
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
    let agents = read(&root.join("AGENTS.md"));
    let cargo = read(&root.join("bridges/trace-loom/Cargo.toml"));
    let source_before = sha256(&runs.join(SOURCE));
    let mut results = BTreeMap::new();
    for (key, expected_pin, expected_location, _expected_path) in PINS {
        let entry = agent_entry(&agents, key);
        results.insert(
            format!("agents_pin:{}", key),
            entry.as_ref().is_some_and(|value| value.0 == *expected_pin),
        );
        results.insert(
            format!("agents_path:{}", key),
            entry
                .as_ref()
                .is_some_and(|value| value.1 == *expected_location),
        );
        let path = repo_path(expected_location);
        let head = git_output(&path, &["rev-parse", "HEAD"]);
        results.insert(format!("head:{}", key), head.0 && head.1 == *expected_pin);
        let status = git_output(&path, &["status", "--porcelain"]);
        results.insert(format!("clean:{}", key), status.0 && status.1.is_empty());
        results.insert(format!("dep_exists:{}", key), path.join(".git").exists());
    }
    for (name, key) in DEPS {
        let Some((_pin, _location, expected_path)) = PINS
            .iter()
            .find(|pin| pin.0 == *key)
            .map(|pin| (pin.1, pin.2, pin.3))
        else {
            continue;
        };
        results.insert(
            format!("cargo_dep:{}", name),
            cargo
                .lines()
                .any(|line| line.trim_start().starts_with(&format!("{} =", name))),
        );
        results.insert(
            format!("cargo_path:{}", name),
            cargo_dep(&cargo, name).as_deref() == Some(expected_path),
        );
    }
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
        String::from("=== EVA dependency pin audit ==="),
        format!(
            "items={} passed={}/{} source_unchanged={} pins={} deps={}",
            results.len(),
            passed,
            results.len(),
            source_unchanged,
            PINS.len(),
            DEPS.len()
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
        runs.join(format!("eva_dependency_pin_audit_report_v{}.txt", run)),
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
