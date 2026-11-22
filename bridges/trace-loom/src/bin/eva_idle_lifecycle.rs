use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use clap::Parser;

#[derive(Parser)]
#[command(
    name = "eva_idle_lifecycle",
    version,
    about = "Audit idle supervisor stop, block, and reset lifecycle"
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

fn run_idle(bridge: &Path, scratch: &Path, stagnation_limit: u64, reset: bool) -> (bool, String) {
    let runs_arg = scratch.to_string_lossy().to_string();
    let stagnation = stagnation_limit.to_string();
    let mut args = vec![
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
        "10",
        "--stop-after-failures",
        "0",
        "--stagnation-limit",
        &stagnation,
        "--no-llm",
    ];
    if reset {
        args.push("--reset-stop");
    }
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
    let scratch = runs.join("eva_idle_lifecycle_runs");
    fs::remove_dir_all(&scratch).ok();
    fs::create_dir_all(&scratch).ok();
    fs::copy(&source, scratch.join("second_world_memory_transfer.txt")).ok();
    fs::write(scratch.join("eva_activity.txt"), "0").ok();
    fs::write(
        scratch.join("eva_artifacts_memory.txt"),
        "cycle 0\nbest_score 10.000000\n",
    )
    .ok();
    let memory_path = scratch.join("eva_idle_memory.txt");
    let (first_ok, first_output) = run_idle(&bridge, &scratch, 1, false);
    let first_state = fs::read_to_string(&memory_path).unwrap_or_default();
    let first_pass = first_ok
        && parse_u64(&first_state, "cycles ") == 1
        && parse_u64(&first_state, "stops ") == 1
        && field(&first_state, "stopped ") == "true"
        && field(&first_state, "last_stop_reason ") == "stagnation";
    let (blocked_ok, blocked_output) = run_idle(&bridge, &scratch, 1, false);
    let blocked_state = fs::read_to_string(&memory_path).unwrap_or_default();
    let blocked_pass = blocked_ok
        && blocked_output.contains("already stopped")
        && parse_u64(&blocked_state, "cycles ") == 1;
    fs::write(scratch.join("eva_activity.txt"), "0").ok();
    let (reset_ok, reset_output) = run_idle(&bridge, &scratch, 0, true);
    let final_state = fs::read_to_string(&memory_path).unwrap_or_default();
    let reset_pass = reset_ok
        && reset_output.contains("stop state reset")
        && parse_u64(&final_state, "cycles ") == 2
        && parse_u64(&final_state, "stops ") == 1
        && field(&final_state, "stopped ") == "false";
    let hash_after = sha256(&source);
    let source_unchanged = !hash_before.is_empty() && hash_before == hash_after;
    let capability_pass = first_pass && blocked_pass && reset_pass;
    let ok = capability_pass && source_unchanged;
    let report = format!(
        "=== EVA idle supervisor lifecycle ===\nfirst_pass={} first_cycles={} first_stops={} first_stopped={} first_reason={} blocked_pass={} blocked_cycles={} reset_pass={} final_cycles={} final_stops={} final_stopped={} source_unchanged={}\nhash={}\nfirst_output={}\nblocked_output={}\nreset_output={}\nCAPABILITY: {}\nVERDICT: {}\n",
        first_pass,
        parse_u64(&first_state, "cycles "),
        parse_u64(&first_state, "stops "),
        field(&first_state, "stopped "),
        field(&first_state, "last_stop_reason "),
        blocked_pass,
        parse_u64(&blocked_state, "cycles "),
        reset_pass,
        parse_u64(&final_state, "cycles "),
        parse_u64(&final_state, "stops "),
        field(&final_state, "stopped "),
        source_unchanged,
        hash_after,
        first_output.lines().take(6).collect::<Vec<_>>().join(" | "),
        blocked_output.lines().take(3).collect::<Vec<_>>().join(" | "),
        reset_output.lines().take(6).collect::<Vec<_>>().join(" | "),
        if capability_pass { "PASS" } else { "FAIL" },
        if ok { "PASS" } else { "FAIL" }
    );
    let report_path = runs.join("eva_idle_lifecycle.txt");
    fs::write(&report_path, &report).ok();
    let memory_path_global = runs.join("eva_idle_lifecycle_memory.txt");
    let run = load_count(&memory_path_global) + 1;
    fs::copy(
        &report_path,
        runs.join(format!("eva_idle_lifecycle_report_v{}.txt", run)),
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
