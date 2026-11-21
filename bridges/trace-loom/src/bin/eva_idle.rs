use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::thread;
use std::time::Duration;

use clap::Parser;

use trace_loom_bridge::eva::activity;
use trace_loom_bridge::eva::artifacts::ArtifactContext;
use trace_loom_bridge::eva::idle::{IdleMemory, IDLE_MEMORY_FILE};
use trace_loom_bridge::eva::memory::acquire_lock;

#[derive(Parser)]
#[command(
    name = "eva_idle",
    version,
    about = "Idle-triggered artifact supervisor for EVA"
)]
struct Cli {
    #[arg(long)]
    runs: Option<PathBuf>,
    #[arg(long, default_value_t = 10)]
    interval_secs: u64,
    #[arg(long, default_value_t = 60)]
    idle_secs: u64,
    #[arg(long, default_value_t = 3)]
    max_cycles: usize,
    #[arg(long, default_value_t = 300)]
    max_wait_secs: u64,
    #[arg(long, default_value_t = 2)]
    stop_after_failures: u64,
    #[arg(long, default_value_t = 0)]
    stagnation_limit: u64,
    #[arg(long)]
    reset_stop: bool,
    #[arg(long)]
    no_llm: bool,
    #[arg(long)]
    model: Option<String>,
}

fn find_runs(explicit: Option<PathBuf>) -> PathBuf {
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
            let runs = path.join("runs");
            if runs.join("second_world_memory_transfer.txt").exists() {
                return runs;
            }
            current = path.parent().map(Path::to_path_buf);
        }
    }
    PathBuf::from("../../runs")
}

fn main() {
    let cli = Cli::parse();
    if cli.interval_secs == 0 || cli.max_cycles == 0 {
        eprintln!("--interval-secs and --max-cycles must be greater than zero");
        std::process::exit(2);
    }
    if let Some(model) = cli.model {
        env::set_var("NEXUS_LLM_MODEL", model);
    }
    let runs = find_runs(cli.runs);
    fs::create_dir_all(&runs).ok();
    let Some(_lock) = acquire_lock(&runs.join("eva_idle.lock").to_string_lossy()) else {
        eprintln!("another eva_idle supervisor is active");
        return;
    };
    let memory_path = runs.join(IDLE_MEMORY_FILE);
    let mut idle = IdleMemory::load(&memory_path);
    if cli.reset_stop {
        let prior_reason = if idle.last_stop_reason.is_empty() {
            "none".to_string()
        } else {
            idle.last_stop_reason.clone()
        };
        idle.reset_stop();
        idle.save(&memory_path);
        println!("stop state reset: previous reason {}", prior_reason);
    } else if idle.stopped {
        let reason = if idle.last_stop_reason.is_empty() {
            "none".to_string()
        } else {
            idle.last_stop_reason.clone()
        };
        println!(
            "supervisor already stopped (reason={}); pass --reset-stop to authorize more cycles",
            reason
        );
        return;
    }
    let source = runs.join("second_world_memory_transfer.txt");
    let mut context = ArtifactContext::new(runs.clone(), source, cli.no_llm);
    println!("=== eva idle supervisor ===");
    println!(
        "Resuming {} triggers, {} cycles, {} skips, {} stops, best artifact score {:.3}.",
        idle.triggers, idle.cycles, idle.skips, idle.stops, context.memory.best_score
    );
    println!(
        "idle_secs={} interval_secs={} max_cycles={} max_wait_secs={} stop_after_failures={} stagnation_limit={} reset_stop={}",
        cli.idle_secs,
        cli.interval_secs,
        cli.max_cycles,
        cli.max_wait_secs,
        cli.stop_after_failures,
        cli.stagnation_limit,
        cli.reset_stop
    );

    let started = activity::now();
    let mut triggered = 0;
    while triggered < cli.max_cycles {
        let elapsed = activity::now().saturating_sub(started);
        if elapsed >= cli.max_wait_secs {
            println!("idle budget reached after {}s", elapsed);
            break;
        }
        let age = activity::age_secs(&runs);
        if age.map(|value| value >= cli.idle_secs).unwrap_or(true) {
            let previous_best = context.memory.best_score;
            let report = context.cycle();
            idle.record_trigger(report.cycle, activity::now(), age.unwrap_or(0));
            let reason = idle.record_outcome(
                report.pass,
                report.final_score,
                previous_best,
                cli.stop_after_failures,
                cli.stagnation_limit,
                activity::now(),
            );
            idle.save(&memory_path);
            idle.snapshot(&runs);
            triggered += 1;
            print!(
                "{}",
                report.render(&context.memory_path, &context.state_path, &context.memory)
            );
            println!(
                "Idle trigger: activity age {}s | artifact {}",
                age.unwrap_or(0),
                context
                    .runs_dir
                    .join(format!("eva_artifact_cycle_{}.txt", report.cycle))
                    .display()
            );
            if let Some(reason) = reason {
                println!("idle stop: {}", reason);
                break;
            }
        } else {
            idle.record_skip(activity::now(), age.unwrap_or(0));
            idle.save(&memory_path);
            println!(
                "waiting: activity age {}s < {}s",
                age.unwrap_or(0),
                cli.idle_secs
            );
        }
        if triggered < cli.max_cycles {
            thread::sleep(Duration::from_secs(cli.interval_secs));
        }
    }

    println!("=== eva idle summary ===");
    print!("{}", idle.render(&memory_path, &context.memory_path));
    println!("state={}", context.state_path.display());
    println!("report={}", context.report_path.display());
}
