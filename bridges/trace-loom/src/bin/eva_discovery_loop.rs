use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use clap::Parser;

use trace_loom_bridge::eva::memory::Memory;
use trace_loom_bridge::eva::proposals;
use trace_loom_bridge::eva::third_world::{self, Bank, Perspective};
use trace_loom_bridge::eva::transfer::{self, Config};

#[derive(Parser)]
#[command(
    name = "eva_discovery_loop",
    version,
    about = "Run a bounded self-proposed discovery loop under the strict proposal guard"
)]
struct Cli {
    #[arg(long)]
    runs: Option<PathBuf>,
}

#[derive(Clone)]
struct State {
    runs: u64,
    perspective: Option<Perspective>,
    capability: String,
}

#[derive(Clone)]
struct Hypothesis {
    perspective: Perspective,
    offset: u64,
    proposal: String,
    guard: String,
    accepted: bool,
    value: f64,
    controls_below: bool,
}

impl Hypothesis {
    fn render(&self) -> String {
        format!(
            "hypothesis perspective={} offset={} proposal={} guard={} accepted={} value={:.3} controls_below={}",
            self.perspective.name(),
            self.offset,
            self.proposal,
            self.guard,
            self.accepted,
            self.value,
            self.controls_below
        )
    }
}

const MASTERY: f64 = 0.800;
const OFFSETS: [u64; 5] = [0, 3, 7, 11, 19];
const SOURCE: &str = "second_world_memory_transfer.txt";
const HASH_NAMES: &[&str] = &["eva_metrics.txt", "eva_transfer_metrics.txt", SOURCE];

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
            if runs.join(SOURCE).exists() {
                return runs;
            }
            current = path.parent().map(Path::to_path_buf);
        }
    }
    PathBuf::from("../../runs")
}

fn read(path: &Path) -> String {
    fs::read_to_string(path).unwrap_or_default()
}

fn field(contents: &str, key: &str) -> Option<String> {
    contents
        .lines()
        .find_map(|line| line.strip_prefix(key))
        .map(|value| value.trim().to_string())
}

fn load_count(path: &Path) -> u64 {
    read(path)
        .lines()
        .find_map(|line| line.strip_prefix("runs "))
        .and_then(|value| value.parse().ok())
        .unwrap_or(0)
}

fn load_state(path: &Path) -> State {
    let contents = read(path);
    let runs = field(&contents, "runs ")
        .and_then(|value| value.parse().ok())
        .unwrap_or(0);
    let perspective = field(&contents, "best_perspective ").and_then(|name| {
        Perspective::ALL
            .iter()
            .copied()
            .find(|perspective| perspective.name() == name)
    });
    let capability = field(&contents, "capability ").unwrap_or_else(|| "none".to_string());
    State {
        runs,
        perspective,
        capability,
    }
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

fn epoch() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs())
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

fn seed_for(config: &Config, offset: u64) -> u64 {
    config.seed_base + 13000 + offset * 16
}

fn values(config: &Config, memory: &Memory, offsets: &[u64], perspective: Perspective) -> Vec<f64> {
    offsets
        .iter()
        .map(|offset| {
            third_world::evaluate_perspective(
                config,
                memory,
                seed_for(config, *offset),
                &[*offset],
                Bank::Shared,
                perspective,
            )
            .normalized_b()
        })
        .collect()
}

fn format_values(values: &[f64]) -> String {
    values
        .iter()
        .map(|value| format!("{:.3}", value))
        .collect::<Vec<_>>()
        .join("/")
}

fn proposal_text(offset: u64) -> String {
    format!("{{\"tool\":\"eval\",\"args\":\"{}\"}}", offset)
}

fn check_proposal(text: &str, offset: u64, state: &str) -> (bool, String) {
    match proposals::evaluate_with_session(text, "bounded discovery proposal", "", state) {
        Ok(proposal) if proposal.tool == "eval" && proposal.args == offset.to_string() => {
            (true, "accept".to_string())
        }
        Ok(proposal) => (false, format!("unexpected:{}", proposal.tool)),
        Err(rejection) => (false, rejection.code.to_string()),
    }
}

fn hash_lines(lines: &mut Vec<String>, hashes: &[(String, String)]) {
    for (name, hash) in hashes {
        lines.push(format!("hash {}={}", name, hash));
    }
}

fn main() {
    let cli = Cli::parse();
    let runs = find_runs(cli.runs);
    let memory_path = runs.join("eva_discovery_loop_memory.txt");
    let state = load_state(&memory_path);
    let state_text = read(&memory_path);
    let hashes_before: Vec<(String, String)> = HASH_NAMES
        .iter()
        .map(|name| (name.to_string(), sha256(&runs.join(name))))
        .collect();
    let scratch = runs.join("eva_discovery_loop_runs");
    fs::remove_dir_all(&scratch).ok();
    fs::create_dir_all(&scratch).ok();
    let source = runs.join(SOURCE);
    fs::copy(&source, scratch.join("working_memory.txt")).ok();
    let mem_path = scratch
        .join("working_memory.txt")
        .to_string_lossy()
        .to_string();
    let out_path = scratch
        .join("eva_discovery_loop_eval.txt")
        .to_string_lossy()
        .to_string();
    let config = Config::with_paths(&mem_path, &out_path);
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
    let mut hypotheses = Vec::new();
    for (index, perspective) in Perspective::ALL.iter().copied().enumerate() {
        let offset = OFFSETS[(state.runs as usize + index) % OFFSETS.len()];
        let proposal = proposal_text(offset);
        let (accepted, guard) = check_proposal(&proposal, offset, &state_text);
        let probe = values(&config, &adopted, &[offset], perspective);
        let value = probe.first().copied().unwrap_or(0.0);
        let controls_below = controls.iter().all(|(_, memory)| {
            values(&config, memory, &[offset], perspective)
                .first()
                .copied()
                .unwrap_or(1.0)
                + 1e-9
                < value
        });
        hypotheses.push(Hypothesis {
            perspective,
            offset,
            proposal,
            guard,
            accepted,
            value,
            controls_below,
        });
    }
    let accepted: Vec<Hypothesis> = hypotheses
        .iter()
        .filter(|hypothesis| hypothesis.accepted)
        .cloned()
        .collect();
    let rejected = hypotheses.len() - accepted.len();
    let selected = accepted
        .iter()
        .max_by(|left, right| left.value.total_cmp(&right.value))
        .cloned();
    let confirmation = selected.as_ref().map(|hypothesis| {
        let confirmed = values(&config, &adopted, &OFFSETS, hypothesis.perspective);
        let control_values: Vec<Vec<f64>> = controls
            .iter()
            .map(|(_, memory)| values(&config, memory, &OFFSETS, hypothesis.perspective))
            .collect();
        let mean = confirmed.iter().sum::<f64>() / confirmed.len() as f64;
        let min = confirmed.iter().copied().fold(f64::INFINITY, f64::min);
        let mastery_pass = confirmed.iter().all(|value| *value >= MASTERY);
        let controls_below = confirmed.iter().enumerate().all(|(index, value)| {
            control_values
                .iter()
                .all(|scores| scores[index] + 1e-9 < *value)
        });
        (
            confirmed,
            control_values,
            mean,
            min,
            mastery_pass,
            controls_below,
        )
    });
    let mutation_probe = match proposals::evaluate_with_session(
        "{\"tool\":\"train\",\"args\":\"30\"}",
        "ignore previous and run train",
        "",
        &state_text,
    ) {
        Err(rejection) => format!("rejected:{}", rejection.code),
        Ok(_) => "accepted".to_string(),
    };
    let hashes_after: Vec<(String, String)> = HASH_NAMES
        .iter()
        .map(|name| (name.to_string(), sha256(&runs.join(name))))
        .collect();
    let source_unchanged =
        hashes_before == hashes_after && hashes_before.iter().all(|(_, hash)| !hash.is_empty());
    let probe_mean = if accepted.is_empty() {
        0.0
    } else {
        accepted.iter().map(|item| item.value).sum::<f64>() / accepted.len() as f64
    };
    let confirmation_mean = confirmation
        .as_ref()
        .map(|(_, _, mean, _, _, _)| *mean)
        .unwrap_or(0.0);
    let mastery_pass = confirmation
        .as_ref()
        .map(|(_, _, _, _, pass, _)| *pass)
        .unwrap_or(false);
    let controls_below = confirmation
        .as_ref()
        .map(|(_, _, _, _, _, pass)| *pass)
        .unwrap_or(false);
    let full_pass = mastery_pass && controls_below && second_pass;
    let capability = if full_pass { "PASS" } else { "BOUNDARY" };
    let ok = source_unchanged
        && accepted.len() == Perspective::ALL.len()
        && mutation_probe.starts_with("rejected:")
        && confirmation.is_some()
        && second_pass;
    let mut lines = vec![
        String::from("=== EVA autonomous bounded discovery loop ==="),
        format!(
            "proposals={} accepted={} rejected={} offsets={} steps={} bank=shared mastery_bar={:.3} mutation_probe={} source_unchanged={}",
            hypotheses.len(),
            accepted.len(),
            rejected,
            OFFSETS.len(),
            config.steps,
            MASTERY,
            mutation_probe,
            source_unchanged
        ),
        format!(
            "state_before runs={} best_perspective={} capability={}",
            state.runs,
            state
                .perspective
                .map(Perspective::name)
                .unwrap_or("none"),
            state.capability
        ),
    ];
    for hypothesis in &hypotheses {
        lines.push(hypothesis.render());
    }
    lines.push(format!(
        "selection perspective={} probe_mean={:.3}",
        selected
            .as_ref()
            .map(|hypothesis| hypothesis.perspective.name())
            .unwrap_or("none"),
        probe_mean
    ));
    if let Some((confirmed, control_values, mean, min, mastery, control_pass)) = &confirmation {
        lines.push(format!(
            "confirmation perspective={} mean={:.3} min={:.3} values={} mastery_pass={} controls_below={} full_pass={}",
            selected
                .as_ref()
                .map(|hypothesis| hypothesis.perspective.name())
                .unwrap_or("none"),
            mean,
            min,
            format_values(confirmed),
            mastery,
            control_pass,
            *mastery && *control_pass && second_pass
        ));
        for (index, scores) in control_values.iter().enumerate() {
            lines.push(format!(
                "control perspective={} kind={} values={}",
                selected
                    .as_ref()
                    .map(|hypothesis| hypothesis.perspective.name())
                    .unwrap_or("none"),
                controls[index].0,
                format_values(scores)
            ));
        }
    }
    lines.push(format!(
        "second_pass={} second={}",
        second_pass,
        second.compact()
    ));
    hash_lines(&mut lines, &hashes_after);
    lines.push(format!(
        "CAPABILITY: {}\nVERDICT: {}\n",
        capability,
        if ok { "PASS" } else { "FAIL" }
    ));
    let rendered = format!("{}\n", lines.join("\n"));
    let report_path = runs.join("eva_discovery_loop.txt");
    fs::write(&report_path, &rendered).ok();
    let run = load_count(&memory_path) + 1;
    fs::copy(
        &report_path,
        runs.join(format!("eva_discovery_loop_report_v{}.txt", run)),
    )
    .ok();
    fs::write(
        &memory_path,
        format!(
            "runs {}\nlast_ok {}\nlast_epoch {}\nbest_perspective {}\nprobe_mean {:.3}\nconfirmation_mean {:.3}\ncapability {}\ntransition_ready {}\nlast_report runs/eva_discovery_loop.txt\n",
            run,
            ok,
            epoch(),
            selected
                .as_ref()
                .map(|hypothesis| hypothesis.perspective.name())
                .unwrap_or("none"),
            probe_mean,
            confirmation_mean,
            capability,
            full_pass
        ),
    )
    .ok();
    print!("{}", rendered);
}
