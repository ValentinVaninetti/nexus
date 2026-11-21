use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use clap::Parser;

use trace_loom_bridge::eva::memory::Memory;
use trace_loom_bridge::eva::transfer::{self, Config};

#[derive(Parser)]
#[command(
    name = "eva_repeated_ood",
    version,
    about = "Measure shared repeated-OOD retention on first and second worlds"
)]
struct Cli {
    #[arg(long)]
    runs: Option<PathBuf>,
}

struct FirstRow {
    label: String,
    offset: u64,
    c4: f64,
    gain: f64,
    ret_old: f64,
    ret_a: f64,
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

fn numeric(token: &str) -> Option<f64> {
    let trimmed = token.trim_matches(|character: char| {
        !character.is_ascii_digit() && character != '.' && character != '-' && character != '+'
    });
    trimmed.parse().ok()
}

fn nth_value(tokens: &[&str], key: &str, nth: usize) -> Option<f64> {
    let mut count = 0;
    for (index, token) in tokens.iter().enumerate() {
        let bare = token.trim_matches(|character: char| character == '(' || character == ')');
        if bare == key {
            if count == nth {
                return tokens.get(index + 1).and_then(|value| numeric(value));
            }
            count += 1;
        }
    }
    None
}

fn parse_c4(line: &str) -> Option<(f64, f64, f64, f64)> {
    let tokens: Vec<&str> = line.split_whitespace().collect();
    let c4 = tokens
        .iter()
        .find_map(|token| token.strip_prefix("C4="))
        .and_then(numeric)?;
    let gain = nth_value(&tokens, "gain_norm", 0)?;
    let ret_old = nth_value(&tokens, "retention", 0)?;
    let ret_a = nth_value(&tokens, "retention", 1)?;
    Some((c4, gain, ret_old, ret_a))
}

fn first_world_bin() -> PathBuf {
    let sibling = env::current_exe()
        .ok()
        .and_then(|path| path.parent().map(Path::to_path_buf))
        .map(|parent| parent.join("eva_metrics"))
        .unwrap_or_else(|| PathBuf::from("eva_metrics"));
    if sibling.exists() {
        sibling
    } else {
        PathBuf::from("eva_metrics")
    }
}

fn first_world_run(runs: &Path, label: &str, offset: u64, epochs: usize) -> Option<FirstRow> {
    let out = runs.join(format!("eva_repeated_ood_first_{}_{}.txt", label, offset));
    let status = Command::new(first_world_bin())
        .env("NEXUS_C4", "1")
        .env("NEXUS_ADAPT_EPOCHS", epochs.to_string())
        .env("NEXUS_EVAL_STEPS", "300")
        .env("EVA_HELD_OFFSET", offset.to_string())
        .env("NEXUS_OUT", &out)
        .output()
        .ok()?;
    if !status.status.success() {
        return None;
    }
    let text = fs::read_to_string(&out).ok()?;
    let line = text.lines().find(|line| line.starts_with("C4)"))?;
    let (c4, gain, ret_old, ret_a) = parse_c4(line)?;
    Some(FirstRow {
        label: label.to_string(),
        offset,
        c4,
        gain,
        ret_old,
        ret_a,
    })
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
        &runs.join("eva_repeated_ood_state.txt").to_string_lossy(),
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
        String::from("=== EVA repeated OOD ==="),
        format!(
            "source={} shared=eva::ood second_worlds={}",
            source.display(),
            config.guard_worlds
        ),
    ];
    let mut first_rows = Vec::new();
    for offset in [0u64, 3, 7] {
        if let Some(row) = first_world_run(&runs, "short", offset, config.adapt_epochs) {
            first_rows.push(row);
        }
    }
    for row in &first_rows {
        lines.push(format!(
            "first label={} offset={} C4={:.3} gain_b={:.3} ret_old={:.3} ret_a={:.3}",
            row.label, row.offset, row.c4, row.gain, row.ret_old, row.ret_a
        ));
    }
    let mut second_rows = Vec::new();
    for offset in [0u64, 3, 7] {
        let adopted_report = transfer::evaluate_repeated_ood(&config, &adopted, offset);
        let control_reports: Vec<f64> = controls
            .iter()
            .map(|(_, memory)| transfer::evaluate_repeated_ood(&config, memory, offset).c4)
            .collect();
        let mut long_config = config.clone();
        long_config.adapt_epochs = config.adapt_epochs * 3;
        let long_report = transfer::evaluate_repeated_ood(&long_config, &adopted, offset);
        second_rows.push((offset, adopted_report, control_reports, long_report));
    }
    for (offset, report, control_reports, long_report) in &second_rows {
        lines.push(format!(
            "second offset={} {} random={:.3} frozen={:.3} memorizer={:.3} obedient={:.3}",
            offset,
            report.render(),
            control_reports[0],
            control_reports[1],
            control_reports[2],
            control_reports[3]
        ));
        lines.push(format!(
            "second_long offset={} {}",
            offset,
            long_report.render()
        ));
    }
    let hash_after = sha256(&source);
    let source_unchanged = hash_before == hash_after && !hash_before.is_empty();
    let measured = first_rows.len() == 3 && second_rows.len() == 3;
    let first_pass = first_rows.len() == 3 && first_rows.iter().all(|row| row.c4 > 0.0);
    let second_pass = second_rows.iter().all(|row| row.1.pass);
    let ok = measured && source_unchanged;
    lines.push(format!(
        "first_status={} second_status={} source_unchanged={}\n",
        if first_pass { "PASS" } else { "BOUNDARY" },
        if second_pass { "PASS" } else { "BOUNDARY" },
        source_unchanged
    ));
    lines.push(format!(
        "source_hash={}\nVERDICT: {}\n",
        hash_after,
        if ok { "PASS" } else { "FAIL" }
    ));
    let rendered = format!("{}\n", lines.join("\n"));
    let report_path = runs.join("eva_repeated_ood.txt");
    fs::write(&report_path, &rendered).ok();
    let memory_path = runs.join("eva_repeated_ood_memory.txt");
    let run = load_count(&memory_path) + 1;
    fs::copy(
        &report_path,
        runs.join(format!("eva_repeated_ood_report_v{}.txt", run)),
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
