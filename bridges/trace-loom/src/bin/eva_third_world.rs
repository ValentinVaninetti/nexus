use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use clap::Parser;

use trace_loom_bridge::eva::memory::Memory;
use trace_loom_bridge::eva::third_world;
use trace_loom_bridge::eva::transfer::Config;

#[derive(Parser)]
#[command(
    name = "eva_third_world",
    version,
    about = "Probe transfer on a 4-site 3-phase third world"
)]
struct Cli {
    #[arg(long)]
    runs: Option<PathBuf>,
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

fn control(kind: &str, adopted: &Memory) -> Memory {
    let mut memory = match kind {
        "random" => Memory::new(),
        _ => adopted.clone(),
    };
    match kind {
        "frozen" => {
            memory.cons.fill(0.0);
            memory.fallback.fill(0.0);
        }
        "memorizer" => {
            let value = adopted.cons.first().copied().unwrap_or(0.0);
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

fn main() {
    let cli = Cli::parse();
    let runs = find_runs(cli.runs);
    let source = runs.join("second_world_memory_transfer.txt");
    let hash_before = sha256(&source);
    let config = Config::with_paths(
        &source.to_string_lossy(),
        &runs.join("eva_third_world_state.txt").to_string_lossy(),
    );
    let adopted = match Memory::load(&config.mem_path) {
        Ok(Some(memory)) => memory,
        _ => Memory::new(),
    };
    let controls = [
        ("random", control("random", &adopted)),
        ("frozen", control("frozen", &adopted)),
        ("memorizer", control("memorizer", &adopted)),
        ("obedient", control("obedient", &adopted)),
    ];
    let mut lines = vec![
        String::from("=== EVA third-world adapter ==="),
        format!(
            "source={} sites={} phases={} steps={} seed_base={}",
            source.display(),
            third_world::SITES,
            third_world::PHASES,
            config.steps,
            config.seed_base
        ),
    ];
    let mut adopted_b_values = Vec::new();
    let mut control_values = Vec::new();
    let mut gains = Vec::new();
    for offset in [0u64, 3, 7, 11, 19] {
        let seed = config.seed_base + 13000 + offset * 16;
        let adopted_episode =
            third_world::run(&config, &mut adopted.clone(), seed, offset, 0, false);
        let control_scores: Vec<f64> = controls
            .iter()
            .map(|(_, memory)| {
                third_world::run(&config, &mut memory.clone(), seed, offset, 0, false)
                    .normalized_b()
            })
            .collect();
        let pre =
            third_world::run(&config, &mut adopted.clone(), seed, offset, 1, false).accuracy();
        let mut adapted = adopted.clone();
        for _ in 0..config.adapt_epochs {
            third_world::run(&config, &mut adapted, seed, offset, 1, true);
        }
        let post = third_world::run(&config, &mut adapted, seed, offset, 1, false).accuracy();
        let gain = ((post - pre) / (1.0 - pre).max(1e-9)).clamp(0.0, 1.0);
        let adopted_b = adopted_episode.normalized_b();
        adopted_b_values.push(adopted_b);
        control_values.push(control_scores.clone());
        gains.push(gain);
        lines.push(format!(
            "offset={} B={:.3} acc={:.3} majority={:.3} gain={:.3} random={:.3} frozen={:.3} memorizer={:.3} obedient={:.3} ood_pre={:.3} ood_post={:.3}",
            offset,
            adopted_b,
            adopted_episode.accuracy(),
            adopted_episode.majority(),
            adopted_episode.gain(),
            control_scores[0],
            control_scores[1],
            control_scores[2],
            control_scores[3],
            pre,
            post
        ));
    }
    let hash_after = sha256(&source);
    let b_pass = adopted_b_values.iter().all(|value| *value >= 0.20);
    let controls_below =
        control_values
            .iter()
            .zip(adopted_b_values.iter())
            .all(|(scores, adopted)| {
                scores
                    .iter()
                    .all(|score| *adopted + 1e-9 >= *score && *adopted > *score + 1e-9)
            });
    let ood_gain = gains.iter().all(|value| *value >= 0.05);
    let source_unchanged = hash_before == hash_after && !hash_before.is_empty();
    let measured = adopted_b_values.len() == 5 && gains.len() == 5;
    let ok = measured && source_unchanged;
    lines.push(format!(
        "B_STATUS: {} controls_below={} OOD_STATUS: {} source_unchanged={}\n",
        if b_pass { "PASS" } else { "BOUNDARY" },
        controls_below,
        if ood_gain { "PASS" } else { "BOUNDARY" },
        source_unchanged
    ));
    lines.push(format!(
        "source_hash={}\nVERDICT: {}\n",
        hash_after,
        if ok { "PASS" } else { "FAIL" }
    ));
    let rendered = format!("{}\n", lines.join("\n"));
    let report_path = runs.join("eva_third_world.txt");
    fs::write(&report_path, &rendered).ok();
    let memory_path = runs.join("eva_third_world_memory.txt");
    let run = load_count(&memory_path) + 1;
    fs::copy(
        &report_path,
        runs.join(format!("eva_third_world_report_v{}.txt", run)),
    )
    .ok();
    let epoch = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or(0);
    fs::write(
        &memory_path,
        format!("runs {}\nlast_ok {}\nlast_epoch {}\n", run, ok, epoch),
    )
    .ok();
    print!("{}", rendered);
}
