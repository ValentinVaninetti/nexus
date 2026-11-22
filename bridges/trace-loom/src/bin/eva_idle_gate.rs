use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use clap::Parser;

#[derive(Parser)]
#[command(
    name = "eva_idle_gate",
    version,
    about = "Audit idle supervisor activity-stamp gating"
)]
struct Cli {
    #[arg(long)]
    runs: Option<PathBuf>,
    #[arg(long)]
    bridge: Option<PathBuf>,
}

fn find_runs(explicit: Option<PathBuf>) -> PathBuf {
    let mut bases = Vec::new();
    if let Some(path) = explicit {
        if path.join("second_world_memory_transfer.txt").exists() {
            return path;
        }
        if path.join("runs/second_world_memory_transfer.txt").exists() {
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
            if path.join("runs/second_world_memory_transfer.txt").exists() {
                return path.join("runs");
            }
            current = path.parent().map(Path::to_path_buf);
        }
    }
    PathBuf::from(".")
}

fn find_root(explicit: Option<PathBuf>, marker: &str) -> PathBuf {
    if let Some(path) = explicit {
        return path;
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
            if path.join(marker).exists() {
                return path;
            }
            current = path.parent().map(Path::to_path_buf);
        }
    }
    PathBuf::from(".")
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

fn load_count(path: &Path) -> u64 {
    fs::read_to_string(path)
        .ok()
        .and_then(|contents| {
            contents
                .lines()
                .find_map(|line| line.strip_prefix("runs "))
                .and_then(|value| value.parse().ok())
        })
        .unwrap_or(0)
}

fn field(contents: &str, key: &str) -> String {
    contents
        .lines()
        .find_map(|line| line.strip_prefix(key))
        .unwrap_or_default()
        .trim()
        .to_string()
}

fn parse_u64(contents: &str, key: &str) -> u64 {
    field(contents, key).parse().unwrap_or(0)
}

fn run_idle(bridge: &Path, scratch: &Path, idle_secs: u64, max_wait_secs: u64) -> (bool, String) {
    let runs_arg = scratch.to_string_lossy().to_string();
    let idle = idle_secs.to_string();
    let wait = max_wait_secs.to_string();
    let args = vec![
        "run",
        "--quiet",
        "--bin",
        "eva_idle",
        "--",
        "--runs",
        &runs_arg,
        "--interval-secs",
        "1",
        "--idle-secs",
        &idle,
        "--max-cycles",
        "1",
        "--max-wait-secs",
        &wait,
        "--stop-after-failures",
        "0",
        "--stagnation-limit",
        "0",
        "--no-llm",
    ];
    match Command::new("cargo")
        .args(args)
        .current_dir(bridge)
        .env_remove("NEXUS_NO_LLM")
        .output()
    {
        Ok(output) => {
            let text = format!(
                "{}{}",
                String::from_utf8_lossy(&output.stdout),
                String::from_utf8_lossy(&output.stderr)
            );
            (output.status.success(), text)
        }
        Err(error) => (false, error.to_string()),
    }
}

fn main() {
    let cli = Cli::parse();
    let runs = find_runs(cli.runs);
    let runs = fs::canonicalize(&runs).unwrap_or(runs);
    let bridge = find_root(cli.bridge, "src/eva/mod.rs");
    let bridge = fs::canonicalize(&bridge).unwrap_or(bridge);
    let source = runs.join("second_world_memory_transfer.txt");
    let hash_before = sha256(&source);
    let scratch = runs.join("eva_idle_gate_runs");
    fs::remove_dir_all(&scratch).ok();
    fs::create_dir_all(&scratch).ok();
    fs::copy(&source, scratch.join("second_world_memory_transfer.txt")).ok();
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or(0);
    fs::write(scratch.join("eva_activity.txt"), now.to_string()).ok();
    let memory_path = scratch.join("eva_idle_memory.txt");
    let (fresh_ok, fresh_output) = run_idle(&bridge, &scratch, 60, 2);
    let fresh_state = fs::read_to_string(&memory_path).unwrap_or_default();
    let fresh_pass = fresh_ok
        && parse_u64(&fresh_state, "cycles ") == 0
        && parse_u64(&fresh_state, "skips ") >= 1
        && field(&fresh_state, "stopped ") == "false";
    fs::write(scratch.join("eva_activity.txt"), "0").ok();
    let (aged_ok, aged_output) = run_idle(&bridge, &scratch, 0, 2);
    let final_state = fs::read_to_string(&memory_path).unwrap_or_default();
    let aged_pass = aged_ok
        && parse_u64(&final_state, "cycles ") == 1
        && parse_u64(&final_state, "triggers ") == 1
        && field(&final_state, "stopped ") == "false";
    let hash_after = sha256(&source);
    let source_unchanged = !hash_before.is_empty() && hash_before == hash_after;
    let capability_pass = fresh_pass && aged_pass;
    let ok = capability_pass && source_unchanged;
    let report = format!(
        "=== EVA idle activity gate ===\nfresh_pass={} fresh_cycles={} fresh_skips={} fresh_stopped={} aged_pass={} final_cycles={} final_triggers={} final_skips={} final_stopped={} source_unchanged={}\nhash={}\nfresh_output={}\naged_output={}\nCAPABILITY: {}\nVERDICT: {}\n",
        fresh_pass,
        parse_u64(&fresh_state, "cycles "),
        parse_u64(&fresh_state, "skips "),
        field(&fresh_state, "stopped "),
        aged_pass,
        parse_u64(&final_state, "cycles "),
        parse_u64(&final_state, "triggers "),
        parse_u64(&final_state, "skips "),
        field(&final_state, "stopped "),
        source_unchanged,
        hash_after,
        fresh_output.lines().take(6).collect::<Vec<_>>().join(" | "),
        aged_output.lines().take(6).collect::<Vec<_>>().join(" | "),
        if capability_pass { "PASS" } else { "FAIL" },
        if ok { "PASS" } else { "FAIL" }
    );
    let report_path = runs.join("eva_idle_gate.txt");
    fs::write(&report_path, &report).ok();
    let memory_path_global = runs.join("eva_idle_gate_memory.txt");
    let run = load_count(&memory_path_global) + 1;
    fs::copy(
        &report_path,
        runs.join(format!("eva_idle_gate_report_v{}.txt", run)),
    )
    .ok();
    let epoch = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or(0);
    fs::write(
        &memory_path_global,
        format!("runs {}\nlast_ok {}\nlast_epoch {}\n", run, ok, epoch),
    )
    .ok();
    print!("{}", report);
}
