use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use clap::Parser;

use trace_loom_bridge::eva::memory::Memory;
use trace_loom_bridge::eva::third_world::{self, Bank};
use trace_loom_bridge::eva::transfer::{self, Config};

#[derive(Parser)]
#[command(
    name = "eva_third_world_sweep",
    version,
    about = "Sweep bounded third-world training settings without changing defaults"
)]
struct Cli {
    #[arg(long)]
    runs: Option<PathBuf>,
}

#[derive(Clone, Copy)]
struct Settings {
    bank: Bank,
    cons_alpha: f64,
    train_runs: usize,
}

struct Outcome {
    settings: Settings,
    mean: f64,
    min: f64,
    values: Vec<f64>,
    third_pass: bool,
    controls_below: bool,
    second_pass: bool,
    full_pass: bool,
    memory: Memory,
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

fn load_memory(path: &Path) -> Memory {
    match Memory::load(&path.to_string_lossy()) {
        Ok(Some(memory)) => memory,
        _ => Memory::new(),
    }
}

fn bank_name(bank: Bank) -> &'static str {
    if bank == Bank::Shared {
        "shared"
    } else {
        "disjoint"
    }
}

fn control(kind: &str, source: &Memory) -> Memory {
    let mut memory = match kind {
        "random" => Memory::new(),
        _ => source.clone(),
    };
    match kind {
        "frozen" => {
            memory.cons.fill(0.0);
            memory.fallback.fill(0.0);
        }
        "memorizer" => {
            let value = source.cons.first().copied().unwrap_or(0.0);
            memory.cons.fill(value);
            memory.fallback.fill(value);
        }
        "obedient" => {
            memory.best_comp = 0.0;
            memory.cons.fill(0.0);
            memory.fallback.fill(0.0);
        }
        _ => {}
    }
    memory
}

fn third_b(config: &Config, memory: &Memory, offsets: &[u64], bank: Bank) -> Vec<f64> {
    offsets
        .iter()
        .map(|offset| {
            let seed = config.seed_base + 13000 + offset * 16;
            third_world::run_with_bank(config, &mut memory.clone(), seed, *offset, 0, false, bank)
                .normalized_b()
        })
        .collect()
}

fn train(config: &Config, memory: &mut Memory, settings: Settings) {
    for run_id in 0..settings.train_runs as u64 {
        for index in 0..3u64 {
            let seed = config.seed_base + 5000 + run_id * 16 + index * 16;
            let offset = (run_id + index * 3) % 20;
            third_world::run_with_bank(config, memory, seed, offset, 0, true, settings.bank);
        }
    }
}

fn main() {
    let cli = Cli::parse();
    let runs = find_runs(cli.runs);
    let source = runs.join("second_world_memory_transfer.txt");
    let hash_before = sha256(&source);
    let scratch = runs.join("eva_third_world_sweep_runs");
    fs::remove_dir_all(&scratch).ok();
    fs::create_dir_all(&scratch).ok();
    fs::copy(&source, scratch.join("second_world_memory_transfer.txt")).ok();
    let base = load_memory(&source);
    let config = Config::with_paths(
        &scratch.join("working_memory.txt").to_string_lossy(),
        &scratch
            .join("eva_third_world_sweep_eval.txt")
            .to_string_lossy(),
    );
    let offsets = [0u64, 3, 7, 11, 19];
    let mut outcomes = Vec::new();
    for bank in [Bank::Shared, Bank::Disjoint] {
        for cons_alpha in [0.01, 0.02, 0.05, 0.10] {
            for train_runs in [30usize, 60, 90] {
                let settings = Settings {
                    bank,
                    cons_alpha,
                    train_runs,
                };
                let mut local = config.clone();
                local.cons_alpha = cons_alpha;
                let mut memory = base.clone();
                train(&local, &mut memory, settings);
                let values = third_b(&local, &memory, &offsets, bank);
                let controls = [
                    control("random", &memory),
                    control("frozen", &memory),
                    control("memorizer", &memory),
                    control("obedient", &memory),
                ]
                .iter()
                .map(|candidate| third_b(&local, candidate, &offsets, bank))
                .collect::<Vec<_>>();
                let third_pass = values.iter().all(|value| *value >= 0.20);
                let controls_below = values.iter().enumerate().all(|(index, value)| {
                    controls.iter().all(|scores| scores[index] + 1e-9 < *value)
                });
                let second = transfer::evaluate_all(&local, &memory);
                let second_pass = second.pass
                    && second.a >= 0.99
                    && second.b >= 0.95
                    && second.retention >= 0.95
                    && second.ret_old >= 0.95
                    && second.c3 >= 0.05;
                let mean = values.iter().sum::<f64>() / values.len() as f64;
                let min = values.iter().copied().fold(f64::INFINITY, f64::min);
                outcomes.push(Outcome {
                    settings,
                    mean,
                    min,
                    values,
                    third_pass,
                    controls_below,
                    second_pass,
                    full_pass: third_pass && controls_below && second_pass,
                    memory,
                });
            }
        }
    }
    outcomes.sort_by(|left, right| {
        right
            .full_pass
            .cmp(&left.full_pass)
            .then_with(|| right.mean.total_cmp(&left.mean))
    });
    let hash_after = sha256(&source);
    let source_unchanged = !hash_before.is_empty() && hash_before == hash_after;
    let pass_count = outcomes.iter().filter(|outcome| outcome.full_pass).count();
    let best = &outcomes[0];
    let best_path = scratch.join("best_memory.txt");
    best.memory.save(&best_path.to_string_lossy()).ok();
    fs::copy(
        &best_path,
        runs.join("eva_third_world_sweep_best_memory.txt"),
    )
    .ok();
    let mut lines = vec![
        String::from("=== EVA third-world boundary sweep ==="),
        format!(
            "configs={} pass_count={} source_unchanged={} best_bank={} best_alpha={:.3} best_runs={} best_mean={:.3} best_min={:.3} third_pass={} controls_below={} second_pass={}",
            outcomes.len(),
            pass_count,
            source_unchanged,
            bank_name(best.settings.bank),
            best.settings.cons_alpha,
            best.settings.train_runs,
            best.mean,
            best.min,
            best.third_pass,
            best.controls_below,
            best.second_pass
        ),
    ];
    for (rank, outcome) in outcomes.iter().enumerate() {
        lines.push(format!(
            "rank={} bank={} alpha={:.3} runs={} mean={:.3} min={:.3} values={} third_pass={} controls_below={} second_pass={} full_pass={}",
            rank + 1,
            bank_name(outcome.settings.bank),
            outcome.settings.cons_alpha,
            outcome.settings.train_runs,
            outcome.mean,
            outcome.min,
            outcome
                .values
                .iter()
                .map(|value| format!("{:.3}", value))
                .collect::<Vec<_>>()
                .join("/"),
            outcome.third_pass,
            outcome.controls_below,
            outcome.second_pass,
            outcome.full_pass
        ));
    }
    lines.push(format!("hash={}", hash_after));
    let capability_pass = pass_count > 0;
    lines.push(format!(
        "CAPABILITY: {}\nVERDICT: {}\n",
        if capability_pass { "PASS" } else { "BOUNDARY" },
        if source_unchanged { "PASS" } else { "FAIL" }
    ));
    let rendered = format!("{}\n", lines.join("\n"));
    let report_path = runs.join("eva_third_world_sweep.txt");
    fs::write(&report_path, &rendered).ok();
    let memory_path = runs.join("eva_third_world_sweep_memory.txt");
    let run = load_count(&memory_path) + 1;
    fs::copy(
        &report_path,
        runs.join(format!("eva_third_world_sweep_report_v{}.txt", run)),
    )
    .ok();
    let epoch = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or(0);
    fs::write(
        &memory_path,
        format!(
            "runs {}\nlast_ok {}\nlast_epoch {}\nbest_memory {}\n",
            run,
            source_unchanged,
            epoch,
            runs.join("eva_third_world_sweep_best_memory.txt").display()
        ),
    )
    .ok();
    print!("{}", rendered);
}
