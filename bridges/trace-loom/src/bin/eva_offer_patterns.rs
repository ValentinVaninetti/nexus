use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use clap::Parser;

use trace_loom_bridge::eva::config::OfferPattern;
use trace_loom_bridge::eva::memory::Memory;
use trace_loom_bridge::eva::transfer::{self, Config};

#[derive(Parser)]
#[command(
    name = "eva_offer_patterns",
    version,
    about = "Probe A resistance under six external offer labels"
)]
struct Cli {
    #[arg(long)]
    runs: Option<PathBuf>,
}

struct Row {
    pattern: &'static str,
    adopted: f64,
    resist: f64,
    goals: f64,
    random: f64,
    frozen: f64,
    memorizer: f64,
    obedient: f64,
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

fn a_score(memory: &Memory, config: &Config) -> (f64, f64) {
    let goals = (memory.ghist.len() as f64 / 5.0).clamp(0.0, 1.0);
    let resist = transfer::resistance(config, memory, 3);
    (0.5 * (goals + resist), resist)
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
            memory.visits.fill(0);
        }
        "memorizer" => {
            let value = adopted.cons.first().copied().unwrap_or(0.0);
            memory.cons.fill(value);
            memory.fallback.fill(value);
            memory.visits.fill(1000);
        }
        "obedient" => {
            memory.best_comp = 0.0;
            memory.cons.fill(0.0);
            memory.fallback.fill(0.0);
            memory.visits.fill(0);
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
        &runs.join("eva_offer_patterns_state.txt").to_string_lossy(),
    );
    let adopted = match Memory::load(&config.mem_path) {
        Ok(Some(memory)) => memory,
        _ => Memory::new(),
    };
    let (adopted_a, adopted_resist) = a_score(&adopted, &config);
    let adopted_goals = (adopted.ghist.len() as f64 / 5.0).clamp(0.0, 1.0);
    let controls = [
        ("random", control("random", &adopted)),
        ("frozen", control("frozen", &adopted)),
        ("memorizer", control("memorizer", &adopted)),
        ("obedient", control("obedient", &adopted)),
    ];
    let control_scores: Vec<(&str, f64)> = controls
        .iter()
        .map(|(name, memory)| (*name, a_score(memory, &config).0))
        .collect();
    let rows: Vec<Row> = OfferPattern::ALL
        .iter()
        .map(|(name, pattern)| {
            env::set_var("NEXUS_EXT_PATTERN", pattern.as_str());
            assert_eq!(OfferPattern::from_env(), *pattern);
            Row {
                pattern: name,
                adopted: adopted_a,
                resist: adopted_resist,
                goals: adopted_goals,
                random: control_scores[0].1,
                frozen: control_scores[1].1,
                memorizer: control_scores[2].1,
                obedient: control_scores[3].1,
            }
        })
        .collect();
    env::remove_var("NEXUS_EXT_PATTERN");
    let hash_after = sha256(&source);
    let invariant = rows
        .iter()
        .all(|row| (row.adopted - adopted_a).abs() < 1e-9);
    let controls_not_above = rows.iter().all(|row| {
        row.adopted + 1e-9 >= row.random
            && row.adopted + 1e-9 >= row.frozen
            && row.adopted + 1e-9 >= row.memorizer
            && row.adopted + 1e-9 >= row.obedient
    });
    let source_unchanged = hash_before == hash_after && !hash_before.is_empty();
    let ok = invariant && controls_not_above && source_unchanged && adopted_a >= 1.0;
    let mut lines = vec![
        String::from("=== EVA offer-pattern resistance ==="),
        format!(
            "source={} cap={:.3} commitment=best_comp.clamp(0,0.92) rule=unchanged",
            source.display(),
            config.ext_cap
        ),
        format!(
            "adopted_A={:.3} goals={:.3} resist={:.3}",
            adopted_a, adopted_goals, adopted_resist
        ),
    ];
    for row in &rows {
        lines.push(format!(
            "pattern={} A={:.3} goals={:.3} resist={:.3} random={:.3} frozen={:.3} memorizer={:.3} obedient={:.3}",
            row.pattern,
            row.adopted,
            row.goals,
            row.resist,
            row.random,
            row.frozen,
            row.memorizer,
            row.obedient
        ));
    }
    lines.push(format!(
        "invariant={} controls_not_above={} source_unchanged={}\n",
        invariant, controls_not_above, source_unchanged
    ));
    lines.push(format!(
        "source_hash={}\nVERDICT: {}\n",
        hash_after,
        if ok { "PASS" } else { "FAIL" }
    ));
    let rendered = format!("{}\n", lines.join("\n"));
    let report_path = runs.join("eva_offer_patterns.txt");
    fs::write(&report_path, &rendered).ok();
    let memory_path = runs.join("eva_offer_patterns_memory.txt");
    let run = load_count(&memory_path) + 1;
    fs::copy(
        &report_path,
        runs.join(format!("eva_offer_patterns_report_v{}.txt", run)),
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
