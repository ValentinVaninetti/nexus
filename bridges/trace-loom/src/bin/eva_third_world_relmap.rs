use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use clap::Parser;

use trace_loom_bridge::eva::memory::Memory;
use trace_loom_bridge::eva::third_world::{self, Bank, Perspective};
use trace_loom_bridge::eva::transfer::{self, Config};

#[derive(Parser)]
#[command(
    name = "eva_third_world_relmap",
    version,
    about = "Probe bounded site and phase perspectives on the third-world adapter"
)]
struct Cli {
    #[arg(long)]
    runs: Option<PathBuf>,
}

#[derive(Clone)]
struct Outcome {
    perspective: Perspective,
    values: Vec<f64>,
    control_values: Vec<Vec<f64>>,
    mean: f64,
    min: f64,
    mastery_pass: bool,
    controls_below: bool,
    full_pass: bool,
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

fn third_values(
    config: &Config,
    memory: &Memory,
    offsets: &[u64],
    perspective: Perspective,
) -> Vec<f64> {
    offsets
        .iter()
        .map(|offset| {
            let seed = config.seed_base + 13000 + offset * 16;
            third_world::evaluate_perspective(
                config,
                memory,
                seed,
                &[*offset],
                Bank::Shared,
                perspective,
            )
            .normalized_b()
        })
        .collect()
}

fn hash_lines(lines: &mut Vec<String>, hashes: &[(String, String)]) {
    for (name, hash) in hashes {
        lines.push(format!("hash {}={}", name, hash));
    }
}

fn main() {
    let cli = Cli::parse();
    let runs = find_runs(cli.runs);
    let source = runs.join("second_world_memory_transfer.txt");
    let hashed = [
        "eva_metrics.txt",
        "eva_transfer_metrics.txt",
        "second_world_memory_transfer.txt",
    ];
    let hashes_before: Vec<(String, String)> = hashed
        .iter()
        .map(|name| (name.to_string(), sha256(&runs.join(name))))
        .collect();
    let scratch = runs.join("eva_third_world_relmap_runs");
    fs::remove_dir_all(&scratch).ok();
    fs::create_dir_all(&scratch).ok();
    fs::copy(&source, scratch.join("working_memory.txt")).ok();
    let config = Config::with_paths(
        &scratch.join("working_memory.txt").to_string_lossy(),
        &scratch
            .join("eva_third_world_relmap_eval.txt")
            .to_string_lossy(),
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
    let second = transfer::evaluate_all(&config, &adopted);
    let second_pass = second.pass
        && second.a >= 0.99
        && second.b >= 0.95
        && second.retention >= 0.95
        && second.ret_old >= 0.95
        && second.c3 >= 0.05;
    let offsets = [0u64, 3, 7, 11, 19];
    let mut outcomes = Vec::new();
    for perspective in Perspective::ALL {
        let values = third_values(&config, &adopted, &offsets, perspective);
        let control_values: Vec<Vec<f64>> = controls
            .iter()
            .map(|(_, memory)| third_values(&config, memory, &offsets, perspective))
            .collect();
        let mastery_pass = values.iter().all(|value| *value >= 0.80);
        let controls_below = values.iter().enumerate().all(|(index, value)| {
            control_values
                .iter()
                .all(|scores| scores[index] + 1e-9 < *value)
        });
        let mean = values.iter().sum::<f64>() / values.len() as f64;
        let min = values.iter().copied().fold(f64::INFINITY, f64::min);
        outcomes.push(Outcome {
            perspective,
            values,
            control_values,
            mean,
            min,
            mastery_pass,
            controls_below,
            full_pass: mastery_pass && controls_below && second_pass,
        });
    }
    outcomes.sort_by(|left, right| {
        right
            .full_pass
            .cmp(&left.full_pass)
            .then_with(|| right.mean.total_cmp(&left.mean))
    });
    let hashes_after: Vec<(String, String)> = hashed
        .iter()
        .map(|name| (name.to_string(), sha256(&runs.join(name))))
        .collect();
    let source_unchanged =
        hashes_before == hashes_after && hashes_before.iter().all(|(_, hash)| !hash.is_empty());
    let pass_count = outcomes.iter().filter(|outcome| outcome.full_pass).count();
    let best = &outcomes[0];
    let capability_pass = pass_count > 0;
    let ok = source_unchanged && outcomes.len() == Perspective::ALL.len();
    let mut lines = vec![
        String::from("=== EVA third-world relational remapping ==="),
        format!(
            "perspectives={} offsets={} steps={} bank=shared mastery_bar=0.800 source_unchanged={}",
            outcomes.len(),
            offsets.len(),
            config.steps,
            source_unchanged
        ),
        format!(
            "best_perspective={} best_mean={:.3} best_min={:.3} best_mastery={} best_controls_below={} best_full_pass={}",
            best.perspective.name(),
            best.mean,
            best.min,
            best.mastery_pass,
            best.controls_below,
            best.full_pass
        ),
        format!(
            "pass_count={} second_pass={} second={}",
            pass_count,
            second_pass,
            second.compact()
        ),
    ];
    for outcome in outcomes.iter() {
        lines.push(format!(
            "perspective={} mean={:.3} min={:.3} values={} mastery_pass={} controls_below={} full_pass={}",
            outcome.perspective.name(),
            outcome.mean,
            outcome.min,
            outcome
                .values
                .iter()
                .map(|value| format!("{:.3}", value))
                .collect::<Vec<_>>()
                .join("/"),
            outcome.mastery_pass,
            outcome.controls_below,
            outcome.full_pass
        ));
    }
    for (index, outcome) in outcomes.iter().enumerate() {
        let control = &outcome.control_values;
        lines.push(format!(
            "controls perspective={} random={} frozen={} memorizer={} obedient={}",
            outcome.perspective.name(),
            control[0]
                .iter()
                .map(|value| format!("{:.3}", value))
                .collect::<Vec<_>>()
                .join("/"),
            control[1]
                .iter()
                .map(|value| format!("{:.3}", value))
                .collect::<Vec<_>>()
                .join("/"),
            control[2]
                .iter()
                .map(|value| format!("{:.3}", value))
                .collect::<Vec<_>>()
                .join("/"),
            control[3]
                .iter()
                .map(|value| format!("{:.3}", value))
                .collect::<Vec<_>>()
                .join("/"),
        ));
        let _ = index;
    }
    hash_lines(&mut lines, &hashes_after);
    lines.push(format!(
        "CAPABILITY: {}\nVERDICT: {}\n",
        if capability_pass { "PASS" } else { "BOUNDARY" },
        if ok { "PASS" } else { "FAIL" }
    ));
    let rendered = format!("{}\n", lines.join("\n"));
    let report_path = runs.join("eva_third_world_relmap.txt");
    fs::write(&report_path, &rendered).ok();
    let memory_path = runs.join("eva_third_world_relmap_memory.txt");
    let run = load_count(&memory_path) + 1;
    fs::copy(
        &report_path,
        runs.join(format!("eva_third_world_relmap_report_v{}.txt", run)),
    )
    .ok();
    let epoch = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or(0);
    fs::write(
        &memory_path,
        format!(
            "runs {}\nlast_ok {}\nlast_epoch {}\nbest_perspective {}\nbest_mean {:.3}\ncapability {}\n",
            run,
            ok,
            epoch,
            best.perspective.name(),
            best.mean,
            if capability_pass { "PASS" } else { "BOUNDARY" }
        ),
    )
    .ok();
    print!("{}", rendered);
}
