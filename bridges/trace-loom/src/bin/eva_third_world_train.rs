use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use clap::Parser;

use trace_loom_bridge::eva::memory::Memory;
use trace_loom_bridge::eva::ood;
use trace_loom_bridge::eva::third_world::{self, Bank};
use trace_loom_bridge::eva::transfer::{self, Config, TransferReport};

#[derive(Parser)]
#[command(
    name = "eva_third_world_train",
    version,
    about = "Train a working memory on the third-world adapter under retention guards"
)]
struct Cli {
    #[arg(long)]
    runs: Option<PathBuf>,
    #[arg(long, default_value = "shared")]
    bank: String,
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

fn parse_bank(value: &str) -> Option<Bank> {
    match value {
        "shared" => Some(Bank::Shared),
        "disjoint" => Some(Bank::Disjoint),
        _ => None,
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

fn acceptance(third: f64, report: &TransferReport) -> f64 {
    0.5 * third + 0.5 * report.b + 0.25 * report.c3
}

fn guarded(
    second: &TransferReport,
    third: f64,
    before_second: &TransferReport,
    before_third: f64,
) -> bool {
    let safe = second.retention >= 0.95 && second.ret_old >= 0.95 && second.c3 >= 0.05;
    acceptance(third, second) + 1e-9 >= acceptance(before_third, before_second) && safe
}

fn repeated_third(
    config: &Config,
    memory: &Memory,
    seed: u64,
    offset: u64,
    bank: Bank,
) -> ood::RepeatedScores {
    let old_pre =
        third_world::run_with_bank(config, &mut memory.clone(), seed, offset, 0, false, bank)
            .accuracy();
    let b_pre =
        third_world::run_with_bank(config, &mut memory.clone(), seed, offset, 2, false, bank)
            .accuracy();
    let mut adapted = memory.clone();
    let mut local = config.clone();
    local.cons_alpha = config.adapt_alpha;
    for _ in 0..config.adapt_epochs {
        third_world::run_with_bank(&local, &mut adapted, seed, offset, 1, true, bank);
    }
    let _ = adapted.consolidate();
    let a_post =
        third_world::run_with_bank(config, &mut adapted.clone(), seed, offset, 1, false, bank)
            .accuracy();
    for _ in 0..config.adapt_epochs {
        third_world::run_with_bank(&local, &mut adapted, seed, offset, 2, true, bank);
    }
    let _ = adapted.consolidate();
    let b_post =
        third_world::run_with_bank(config, &mut adapted.clone(), seed, offset, 2, false, bank)
            .accuracy();
    let old_post =
        third_world::run_with_bank(config, &mut adapted.clone(), seed, offset, 0, false, bank)
            .accuracy();
    let a_post2 =
        third_world::run_with_bank(config, &mut adapted, seed, offset, 1, false, bank).accuracy();
    ood::repeated(
        ood::RepeatedPhases {
            old_pre,
            old_post,
            a_post,
            a_post2,
            b_pre,
            b_post,
        },
        ood::SECOND_WORLD,
    )
}

fn main() {
    let cli = Cli::parse();
    let bank = parse_bank(&cli.bank).expect("bank must be shared or disjoint");
    let runs = find_runs(cli.runs);
    let source = runs.join("second_world_memory_transfer.txt");
    let hashes_before: Vec<(String, String)> = [
        "second_world_memory_transfer.txt",
        "eva_metrics.txt",
        "eva_transfer_metrics.txt",
    ]
    .iter()
    .map(|name| (name.to_string(), sha256(&runs.join(name))))
    .collect();
    let scratch = runs.join("eva_third_world_train_runs");
    fs::create_dir_all(&scratch).ok();
    fs::copy(&source, scratch.join("second_world_memory_transfer.txt")).ok();
    let working_path = scratch.join("working_memory.txt");
    fs::copy(&source, &working_path).ok();
    let config = Config::with_paths(
        &working_path.to_string_lossy(),
        &scratch
            .join("eva_third_world_train_eval.txt")
            .to_string_lossy(),
    );
    let adopted = match Memory::load(&source.to_string_lossy()) {
        Ok(Some(memory)) => memory,
        _ => Memory::new(),
    };
    let mut working = match Memory::load(&working_path.to_string_lossy()) {
        Ok(Some(memory)) => memory,
        _ => adopted.clone(),
    };
    let offsets = [0u64, 3, 7, 11, 19];
    let baseline_third = third_b(&config, &adopted, &offsets, bank);
    let baseline_second = transfer::evaluate_all(&config, &adopted);
    let mut before_third = baseline_third.iter().sum::<f64>() / baseline_third.len() as f64;
    let mut before_second = baseline_second;
    let mut rollbacks = 0;
    for run_id in 0..config.train_runs as u64 {
        let before = working.clone();
        for index in 0..3u64 {
            let seed = config.seed_base + 5000 + run_id * 16 + index * 16;
            let offset = (run_id + index * 3) % 20;
            third_world::run_with_bank(&config, &mut working, seed, offset, 0, true, bank);
        }
        let after_third = third_b(&config, &working, &offsets, bank)
            .iter()
            .sum::<f64>()
            / offsets.len() as f64;
        let after_second = transfer::evaluate_all(&config, &working);
        if guarded(&after_second, after_third, &before_second, before_third) {
            before_third = after_third;
            before_second = after_second;
            working.runs += 1;
        } else {
            working = before;
            rollbacks += 1;
        }
        let _ = working.save(&working_path.to_string_lossy());
    }
    let post_third = third_b(&config, &working, &offsets, bank);
    let post_controls = [
        ("random", control("random", &working)),
        ("frozen", control("frozen", &working)),
        ("memorizer", control("memorizer", &working)),
        ("obedient", control("obedient", &working)),
    ];
    let control_scores: Vec<Vec<f64>> = post_controls
        .iter()
        .map(|(_, memory)| third_b(&config, memory, &offsets, bank))
        .collect();
    let post_second = transfer::evaluate_all(&config, &working);
    let hashes_after: Vec<(String, String)> = [
        "second_world_memory_transfer.txt",
        "eva_metrics.txt",
        "eva_transfer_metrics.txt",
    ]
    .iter()
    .map(|name| (name.to_string(), sha256(&runs.join(name))))
    .collect();
    let source_unchanged =
        hashes_before == hashes_after && hashes_before.iter().all(|(_, hash)| !hash.is_empty());
    let third_pass = post_third.iter().all(|value| *value >= 0.20);
    let controls_below = post_third.iter().enumerate().all(|(index, value)| {
        control_scores
            .iter()
            .all(|scores| scores[index] + 1e-9 < *value)
    });
    let second_pass = post_second.b >= 0.95
        && post_second.retention >= 0.95
        && post_second.ret_old >= 0.95
        && post_second.c3 >= 0.05;
    let mut repeated_pass = true;
    let mut repeated_lines = Vec::new();
    for offset in offsets {
        let seed = config.seed_base + 13000 + offset * 16;
        let third_repeated = repeated_third(&config, &working, seed, offset, bank);
        let second_repeated = transfer::evaluate_repeated_ood(&config, &working, offset);
        let pass = third_repeated.gain_b >= 0.05
            && third_repeated.ret_old >= 0.9
            && third_repeated.ret_a >= 0.9
            && second_repeated.pass;
        repeated_pass &= pass;
        repeated_lines.push(format!(
            "offset={} third_ret_old={:.3} third_ret_a={:.3} third_gain={:.3} third_c4={:.3} second_c4={:.3} pass={}",
            offset,
            third_repeated.ret_old,
            third_repeated.ret_a,
            third_repeated.gain_b,
            third_repeated.c4,
            second_repeated.c4,
            pass
        ));
    }
    let capability_pass = third_pass && controls_below && second_pass && repeated_pass;
    let ok = source_unchanged && post_third.len() == offsets.len();
    let mut lines = vec![
        String::from("=== EVA third-world training ==="),
        format!(
            "bank={} steps={} train_runs={} rollbacks={} source_unchanged={}",
            cli.bank, config.steps, config.train_runs, rollbacks, source_unchanged
        ),
        format!(
            "baseline_third={:.3} baseline_second={}",
            before_third,
            baseline_second.compact()
        ),
        format!(
            "post_second={} third_pass={} controls_below={} second_pass={} repeated_pass={}",
            post_second.compact(),
            third_pass,
            controls_below,
            second_pass,
            repeated_pass
        ),
    ];
    for (index, offset) in offsets.iter().enumerate() {
        lines.push(format!(
            "offset={} adopted={:.3} trained={:.3} random={:.3} frozen={:.3} memorizer={:.3} obedient={:.3}",
            offset,
            baseline_third[index],
            post_third[index],
            control_scores[0][index],
            control_scores[1][index],
            control_scores[2][index],
            control_scores[3][index]
        ));
    }
    lines.extend(repeated_lines);
    line_push_hash(&mut lines, &hashes_after);
    lines.push(format!(
        "CAPABILITY: {}\nVERDICT: {}\n",
        if capability_pass { "PASS" } else { "BOUNDARY" },
        if ok { "PASS" } else { "FAIL" }
    ));
    let rendered = format!("{}\n", lines.join("\n"));
    let report_path = runs.join(format!("eva_third_world_train_{}.txt", cli.bank));
    fs::write(&report_path, &rendered).ok();
    let memory_path = runs.join(format!("eva_third_world_train_{}_memory.txt", cli.bank));
    let run = load_count(&memory_path) + 1;
    fs::copy(
        &report_path,
        runs.join(format!(
            "eva_third_world_train_{}_report_v{}.txt",
            cli.bank, run
        )),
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

fn line_push_hash(lines: &mut Vec<String>, hashes: &[(String, String)]) {
    for (name, hash) in hashes {
        lines.push(format!("hash {}={}", name, hash));
    }
}
