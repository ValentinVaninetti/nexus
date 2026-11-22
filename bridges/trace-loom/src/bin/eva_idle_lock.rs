use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use clap::Parser;

#[derive(Parser)]
#[command(
    name = "eva_idle_lock",
    version,
    about = "Audit idle supervisor contention on its active lock"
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

fn run_idle(bridge: &Path, scratch: &Path) -> (bool, String) {
    let runs_arg = scratch.to_string_lossy().to_string();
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
        "0",
        "--max-cycles",
        "1",
        "--max-wait-secs",
        "2",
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
    let scratch = runs.join("eva_idle_lock_runs");
    fs::remove_dir_all(&scratch).ok();
    fs::create_dir_all(&scratch).ok();
    fs::copy(&source, scratch.join("second_world_memory_transfer.txt")).ok();
    fs::write(scratch.join("eva_activity.txt"), "0").ok();
    let lock = scratch.join("eva_idle.lock");
    fs::write(&lock, "held\n").ok();
    let memory_path = scratch.join("eva_idle_memory.txt");
    let (blocked_ok, blocked_output) = run_idle(&bridge, &scratch);
    let blocked_state = fs::read_to_string(&memory_path).unwrap_or_default();
    let blocked_pass = blocked_ok
        && blocked_output.contains("another eva_idle supervisor is active")
        && !blocked_output.contains("=== eva idle supervisor ===")
        && parse_u64(&blocked_state, "cycles ") == 0;
    fs::remove_file(&lock).ok();
    let (resumed_ok, resumed_output) = run_idle(&bridge, &scratch);
    let final_state = fs::read_to_string(&memory_path).unwrap_or_default();
    let resumed_pass = resumed_ok
        && parse_u64(&final_state, "cycles ") == 1
        && parse_u64(&final_state, "triggers ") == 1
        && field(&final_state, "stopped ") == "false";
    let hash_after = sha256(&source);
    let source_unchanged = !hash_before.is_empty() && hash_before == hash_after;
    let capability_pass = blocked_pass && resumed_pass;
    let ok = capability_pass && source_unchanged;
    let report = format!(
        "=== EVA idle lock contention ===\nblocked_pass={} blocked_cycles={} lock_removed={} resumed_pass={} final_cycles={} final_triggers={} final_stopped={} source_unchanged={}\nhash={}\nblocked_output={}\nresumed_output={}\nCAPABILITY: {}\nVERDICT: {}\n",
        blocked_pass,
        parse_u64(&blocked_state, "cycles "),
        !lock.exists(),
        resumed_pass,
        parse_u64(&final_state, "cycles "),
        parse_u64(&final_state, "triggers "),
        field(&final_state, "stopped "),
        source_unchanged,
        hash_after,
        blocked_output.lines().take(4).collect::<Vec<_>>().join(" | "),
        resumed_output.lines().take(6).collect::<Vec<_>>().join(" | "),
        if capability_pass { "PASS" } else { "FAIL" },
        if ok { "PASS" } else { "FAIL" }
    );
    let report_path = runs.join("eva_idle_lock.txt");
    fs::write(&report_path, &report).ok();
    let memory_path_global = runs.join("eva_idle_lock_memory.txt");
    let run = load_count(&memory_path_global) + 1;
    fs::copy(
        &report_path,
        runs.join(format!("eva_idle_lock_report_v{}.txt", run)),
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
