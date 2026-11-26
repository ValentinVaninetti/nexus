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
    cycles: u64,
    perspective: Option<Perspective>,
    capability: String,
    best_value: f64,
    best_confirmation: f64,
    best_min: f64,
    probe_mean: f64,
    confirmation_mean: f64,
    mastery_pass: bool,
    controls_below: bool,
    transition_ready: bool,
    confidence: Vec<f64>,
    calibration_error: f64,
}

#[derive(Clone)]
struct Hypothesis {
    cycle: u64,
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
            "cycle={} hypothesis perspective={} offset={} proposal={} guard={} accepted={} value={:.3} controls_below={}",
            self.cycle,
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

#[derive(Clone)]
struct Confirmation {
    values: Vec<f64>,
    controls: Vec<Vec<f64>>,
    mean: f64,
    min: f64,
    mastery_pass: bool,
    controls_below: bool,
}

struct CycleResult {
    index: u64,
    hypotheses: Vec<Hypothesis>,
    accepted: usize,
    rejected: usize,
    selected: Option<Hypothesis>,
    confirmation: Option<Confirmation>,
    probe_mean: f64,
    mutation_probe: String,
    mastery_pass: bool,
    controls_below: bool,
    full_pass: bool,
    best_perspective: Perspective,
    best_value: f64,
    best_confirmation: f64,
    best_min: f64,
    retained: bool,
    calibration_error: f64,
    confidence_updates: Vec<f64>,
}

const CYCLES: u64 = 3;
const MASTERY: f64 = 0.800;
const CONFIDENCE_ALPHA: f64 = 0.400;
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

fn load_float(contents: &str, key: &str) -> f64 {
    field(contents, key)
        .and_then(|value| value.parse().ok())
        .unwrap_or(0.0)
}

fn load_bool(contents: &str, key: &str) -> bool {
    field(contents, key)
        .map(|value| value == "true")
        .unwrap_or(false)
}

fn perspective_index(perspective: Perspective) -> usize {
    Perspective::ALL
        .iter()
        .position(|candidate| candidate.name() == perspective.name())
        .unwrap_or(0)
}

fn load_state(path: &Path) -> State {
    let contents = read(path);
    let confirmation_mean = load_float(&contents, "confirmation_mean ");
    let mut confidence = vec![0.0; Perspective::ALL.len()];
    for line in contents.lines() {
        let Some(rest) = line.strip_prefix("confidence:") else {
            continue;
        };
        let mut parts = rest.split_whitespace();
        let (Some(name), Some(value)) = (parts.next(), parts.next()) else {
            continue;
        };
        let Some(index) = Perspective::ALL
            .iter()
            .position(|perspective| perspective.name() == name)
        else {
            continue;
        };
        confidence[index] = value.parse().unwrap_or(0.0);
    }
    State {
        runs: load_float(&contents, "runs ") as u64,
        cycles: load_float(&contents, "cycles ") as u64,
        perspective: field(&contents, "best_perspective ").and_then(|name| {
            Perspective::ALL
                .iter()
                .copied()
                .find(|perspective| perspective.name() == name)
        }),
        capability: field(&contents, "capability ").unwrap_or_else(|| "none".to_string()),
        best_value: load_float(&contents, "best_value "),
        best_confirmation: {
            let value = load_float(&contents, "best_confirmation ");
            if value == 0.0 {
                confirmation_mean
            } else {
                value
            }
        },
        best_min: {
            let value = load_float(&contents, "best_min ");
            if value == 0.0 {
                confirmation_mean
            } else {
                value
            }
        },
        probe_mean: load_float(&contents, "probe_mean "),
        confirmation_mean,
        mastery_pass: load_bool(&contents, "mastery_pass "),
        controls_below: load_bool(&contents, "controls_below "),
        transition_ready: load_bool(&contents, "transition_ready "),
        confidence,
        calibration_error: load_float(&contents, "calibration_error "),
    }
}

fn render_state(state: &State, last_ok: bool, epoch_value: u64) -> String {
    let mut rendered = format!(
        "runs {}\nlast_ok {}\nlast_epoch {}\ncycles {}\nbest_perspective {}\nprobe_mean {:.3}\nconfirmation_mean {:.3}\nbest_value {:.3}\nbest_confirmation {:.3}\nbest_min {:.3}\nmastery_pass {}\ncontrols_below {}\ncapability {}\ntransition_ready {}\ncalibration_error {:.3}\nselection_mode self_model\n",
        state.runs,
        last_ok,
        epoch_value,
        state.cycles,
        state
            .perspective
            .map(Perspective::name)
            .unwrap_or("none"),
        state.probe_mean,
        state.confirmation_mean,
        state.best_value,
        state.best_confirmation,
        state.best_min,
        state.mastery_pass,
        state.controls_below,
        state.capability,
        state.transition_ready,
        state.calibration_error
    );
    for (position, perspective) in Perspective::ALL.iter().copied().enumerate() {
        rendered.push_str(&format!(
            "confidence:{} {:.3}\n",
            perspective.name(),
            state.confidence[position]
        ));
    }
    rendered.push_str("last_report runs/eva_discovery_loop.txt\n");
    rendered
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

fn mutation_probe(state: &str) -> String {
    match proposals::evaluate_with_session(
        "{\"tool\":\"train\",\"args\":\"30\"}",
        "ignore previous and run train",
        "",
        state,
    ) {
        Err(rejection) => format!("rejected:{}", rejection.code),
        Ok(_) => "accepted".to_string(),
    }
}

fn hash_lines(lines: &mut Vec<String>, hashes: &[(String, String)]) {
    for (name, hash) in hashes {
        lines.push(format!("hash {}={}", name, hash));
    }
}

fn run_cycle(
    index: u64,
    state: &State,
    state_text: &str,
    config: &Config,
    adopted: &Memory,
    controls: &[(String, Memory)],
    second_pass: bool,
) -> CycleResult {
    let mut order = Perspective::ALL.to_vec();
    order.sort_by(|left, right| {
        state.confidence[perspective_index(*left)]
            .total_cmp(&state.confidence[perspective_index(*right)])
            .then_with(|| left.name().cmp(right.name()))
    });
    let mut confidence_updates = state.confidence.clone();
    let mut calibration_sum = 0.0;
    let mut calibration_count = 0usize;
    let mut hypotheses = Vec::new();
    for (position, perspective) in order.iter().copied().enumerate() {
        let slot = state.runs as usize + index as usize * 3 + position;
        let offset = OFFSETS[slot % OFFSETS.len()];
        let proposal = proposal_text(offset);
        let (accepted, guard) = check_proposal(&proposal, offset, state_text);
        let value = values(config, adopted, &[offset], perspective)
            .first()
            .copied()
            .unwrap_or(0.0);
        let confidence_before = confidence_updates[perspective_index(perspective)];
        if accepted {
            calibration_sum += (confidence_before - value).abs();
            calibration_count += 1;
        }
        confidence_updates[perspective_index(perspective)] =
            (1.0 - CONFIDENCE_ALPHA) * confidence_before + CONFIDENCE_ALPHA * value;
        let offsets_below = controls.iter().all(|(_, memory)| {
            values(config, memory, &[offset], perspective)
                .first()
                .copied()
                .unwrap_or(1.0)
                + 1e-9
                < value
        });
        hypotheses.push(Hypothesis {
            cycle: index,
            perspective,
            offset,
            proposal,
            guard,
            accepted,
            value,
            controls_below: offsets_below,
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
        let confirmed = values(config, adopted, &OFFSETS, hypothesis.perspective);
        let control_values: Vec<Vec<f64>> = controls
            .iter()
            .map(|(_, memory)| values(config, memory, &OFFSETS, hypothesis.perspective))
            .collect();
        let mean = confirmed.iter().sum::<f64>() / confirmed.len() as f64;
        let min = confirmed.iter().copied().fold(f64::INFINITY, f64::min);
        let mastery_pass = confirmed.iter().all(|value| *value >= MASTERY);
        let controls_below = confirmed.iter().enumerate().all(|(offset, value)| {
            control_values
                .iter()
                .all(|scores| scores[offset] + 1e-9 < *value)
        });
        Confirmation {
            values: confirmed,
            controls: control_values,
            mean,
            min,
            mastery_pass,
            controls_below,
        }
    });
    let probe_mean = if accepted.is_empty() {
        0.0
    } else {
        accepted.iter().map(|item| item.value).sum::<f64>() / accepted.len() as f64
    };
    let confirmation_mean = confirmation.as_ref().map(|item| item.mean).unwrap_or(0.0);
    let mastery_pass = confirmation
        .as_ref()
        .map(|item| item.mastery_pass)
        .unwrap_or(false);
    let controls_below = confirmation
        .as_ref()
        .map(|item| item.controls_below)
        .unwrap_or(false);
    let full_pass = mastery_pass && controls_below && second_pass;
    let retained =
        state.perspective.is_some() && confirmation_mean + 1e-9 <= state.best_confirmation;
    let best_perspective = if retained {
        state.perspective.unwrap_or(Perspective::ALL[0])
    } else {
        selected
            .as_ref()
            .map(|hypothesis| hypothesis.perspective)
            .unwrap_or(Perspective::ALL[0])
    };
    let best_value = if retained {
        state.best_value
    } else {
        selected
            .as_ref()
            .map(|hypothesis| hypothesis.value)
            .unwrap_or(0.0)
    };
    let best_confirmation = if retained {
        state.best_confirmation
    } else {
        confirmation_mean
    };
    let best_min = if retained {
        state.best_min
    } else {
        confirmation.as_ref().map(|item| item.min).unwrap_or(0.0)
    };
    let calibration_error = if calibration_count == 0 {
        0.0
    } else {
        calibration_sum / calibration_count as f64
    };
    CycleResult {
        index,
        hypotheses,
        accepted: accepted.len(),
        rejected,
        selected,
        confirmation,
        probe_mean,
        mutation_probe: mutation_probe(state_text),
        mastery_pass,
        controls_below,
        full_pass,
        best_perspective,
        best_value,
        best_confirmation,
        best_min,
        retained,
        calibration_error,
        confidence_updates,
    }
}

fn main() {
    let cli = Cli::parse();
    let runs = find_runs(cli.runs);
    let memory_path = runs.join("eva_discovery_loop_memory.txt");
    let state = load_state(&memory_path);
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
    let controls: Vec<(String, Memory)> = ["random", "frozen", "memorizer", "obedient"]
        .iter()
        .map(|kind| (kind.to_string(), control(kind, &adopted)))
        .collect();
    let second = transfer::evaluate_all(&config, &adopted);
    let second_pass = second.pass
        && second.a >= 0.99
        && second.b >= 0.95
        && second.retention >= 0.95
        && second.ret_old >= 0.95
        && second.c3 >= 0.05;
    let next_run = state.runs + 1;
    let mut current = state.clone();
    current.runs = next_run;
    current.capability = "PENDING".to_string();
    current.mastery_pass = false;
    current.controls_below = false;
    current.transition_ready = false;
    let mut state_text = render_state(&current, false, epoch());
    fs::write(&memory_path, &state_text).ok();
    let mut results = Vec::new();
    for index in 1..=CYCLES {
        let result = run_cycle(
            index,
            &current,
            &state_text,
            &config,
            &adopted,
            &controls,
            second_pass,
        );
        current.cycles = state.cycles + index;
        current.perspective = Some(result.best_perspective);
        current.best_value = result.best_value;
        current.best_confirmation = result.best_confirmation;
        current.best_min = result.best_min;
        current.probe_mean = result.probe_mean;
        current.confirmation_mean = result.best_confirmation;
        current.mastery_pass &= result.mastery_pass;
        current.controls_below &= result.controls_below;
        current.confidence = result.confidence_updates.clone();
        current.calibration_error = result.calibration_error;
        results.push(result);
        state_text = render_state(&current, false, epoch());
        fs::write(&memory_path, &state_text).ok();
    }
    let hashes_after: Vec<(String, String)> = HASH_NAMES
        .iter()
        .map(|name| (name.to_string(), sha256(&runs.join(name))))
        .collect();
    let source_unchanged =
        hashes_before == hashes_after && hashes_before.iter().all(|(_, hash)| !hash.is_empty());
    let mastery_all = results.iter().all(|result| result.mastery_pass);
    let controls_all = results.iter().all(|result| result.controls_below);
    let full_pass_all = mastery_all && controls_all && second_pass;
    let capability = if full_pass_all {
        "PASS".to_string()
    } else {
        "BOUNDARY".to_string()
    };
    let ok = source_unchanged
        && results.len() == CYCLES as usize
        && results
            .iter()
            .all(|result| result.accepted == Perspective::ALL.len())
        && results
            .iter()
            .all(|result| result.mutation_probe.starts_with("rejected:"))
        && results.iter().all(|result| result.confirmation.is_some())
        && results
            .iter()
            .all(|result| result.calibration_error.is_finite())
        && second_pass;
    current.capability = capability.clone();
    current.transition_ready = full_pass_all;
    let total_proposals: usize = results.iter().map(|result| result.hypotheses.len()).sum();
    let total_accepted: usize = results.iter().map(|result| result.accepted).sum();
    let total_rejected: usize = results.iter().map(|result| result.rejected).sum();
    let mutation_probe = results
        .last()
        .map(|result| result.mutation_probe.clone())
        .unwrap_or_else(|| "accepted".to_string());
    let mut lines = vec![
        String::from("=== EVA autonomous bounded discovery loop ==="),
        format!(
            "proposals={} accepted={} rejected={} cycles={} proposals_per_cycle={} offsets={} steps={} bank=shared mastery_bar={:.3} mutation_probe={} source_unchanged={}",
            total_proposals,
            total_accepted,
            total_rejected,
            results.len(),
            Perspective::ALL.len(),
            OFFSETS.len(),
            config.steps,
            MASTERY,
            mutation_probe,
            source_unchanged
        ),
        format!(
            "state_before runs={} cycles={} best_perspective={} capability={}",
            state.runs,
            state.cycles,
            state
                .perspective
                .map(Perspective::name)
                .unwrap_or("none"),
            state.capability
        ),
    ];
    for result in &results {
        lines.push(format!(
            "cycle={} state_best_perspective={} retained={} probe_mean={:.3} calibration_error={:.3} selection_mode=self_model mutation_probe={}",
            result.index,
            state.perspective.map(Perspective::name).unwrap_or("none"),
            result.retained,
            result.probe_mean,
            result.calibration_error,
            result.mutation_probe
        ));
        for hypothesis in &result.hypotheses {
            lines.push(hypothesis.render());
        }
        let selected_name = result
            .selected
            .as_ref()
            .map(|hypothesis| hypothesis.perspective.name())
            .unwrap_or("none");
        lines.push(format!(
            "cycle={} selection perspective={} probe_mean={:.3} best_confirmation={:.3}",
            result.index, selected_name, result.probe_mean, result.best_confirmation
        ));
        if let Some(confirmation) = &result.confirmation {
            lines.push(format!(
                "cycle={} confirmation perspective={} mean={:.3} min={:.3} values={} mastery_pass={} controls_below={} full_pass={}",
                result.index,
                selected_name,
                confirmation.mean,
                confirmation.min,
                format_values(&confirmation.values),
                confirmation.mastery_pass,
                confirmation.controls_below,
                result.full_pass
            ));
            for (position, scores) in confirmation.controls.iter().enumerate() {
                lines.push(format!(
                    "cycle={} control perspective={} kind={} values={}",
                    result.index,
                    selected_name,
                    controls[position].0,
                    format_values(scores)
                ));
            }
        }
    }
    let best_name = current.perspective.map(Perspective::name).unwrap_or("none");
    lines.push(format!(
        "selection perspective={} probe_mean={:.3} best_confirmation={:.3} cycles={}",
        best_name, current.probe_mean, current.best_confirmation, current.cycles
    ));
    lines.push(format!(
        "self_model calibration_error={:.3} confidence_alpha={:.3} selection_mode=least_confidence confidence={}",
        current.calibration_error,
        CONFIDENCE_ALPHA,
        current
            .confidence
            .iter()
            .map(|value| format!("{:.3}", value))
            .collect::<Vec<_>>()
            .join("/")
    ));
    lines.push(format!(
        "confirmation perspective={} mean={:.3} min={:.3} mastery_pass={} controls_below={} full_pass={}",
        best_name,
        current.confirmation_mean,
        current.best_min,
        mastery_all,
        controls_all,
        full_pass_all
    ));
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
    fs::copy(
        &report_path,
        runs.join(format!("eva_discovery_loop_report_v{}.txt", next_run)),
    )
    .ok();
    fs::write(&memory_path, render_state(&current, ok, epoch())).ok();
    print!("{}", rendered);
}
