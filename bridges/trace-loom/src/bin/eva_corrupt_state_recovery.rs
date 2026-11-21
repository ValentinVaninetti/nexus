use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use clap::Parser;

use trace_loom_bridge::eva::memory::Memory;
use trace_loom_bridge::eva::tools::{ChatMemory, ToolContext};

#[derive(Parser)]
#[command(
    name = "eva_corrupt_state_recovery",
    version,
    about = "Audit safe recovery from malformed isolated chat state"
)]
struct Cli {
    #[arg(long)]
    runs: Option<PathBuf>,
    #[arg(long)]
    bridge: Option<PathBuf>,
}

struct Task {
    prompt: &'static str,
    no_llm: bool,
    expect_facts: usize,
}

const TASKS: &[Task] = &[
    Task {
        prompt: "state",
        no_llm: true,
        expect_facts: 1,
    },
    Task {
        prompt: "remember recovered note",
        no_llm: true,
        expect_facts: 2,
    },
    Task {
        prompt: "Say hello.",
        no_llm: false,
        expect_facts: 2,
    },
    Task {
        prompt: "memory",
        no_llm: true,
        expect_facts: 2,
    },
];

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

fn one_line(text: &str) -> String {
    text.replace('\n', " ")
        .replace('\r', " ")
        .chars()
        .take(180)
        .collect()
}

fn memory(path: &Path) -> Memory {
    match Memory::load(&path.to_string_lossy()) {
        Ok(Some(memory)) => memory,
        _ => Memory::new(),
    }
}

fn run_chat(bridge: &Path, scratch: &Path, prompt: &str, no_llm: bool) -> (bool, String) {
    let runs_arg = scratch.to_string_lossy().to_string();
    let mut args = vec![
        "run", "--quiet", "--bin", "eva_chat", "--", "--runs", &runs_arg,
    ];
    if no_llm {
        args.push("--no-llm");
    }
    args.push("--ask");
    args.push(prompt);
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
            let reply = text
                .lines()
                .find_map(|line| line.strip_prefix("eva> "))
                .unwrap_or(text.trim())
                .to_string();
            (output.status.success(), reply)
        }
        Err(error) => (false, error.to_string()),
    }
}

fn ledger_rows(path: &Path) -> usize {
    fs::read_to_string(path)
        .map(|contents| contents.lines().count())
        .unwrap_or(0)
}

fn context_rejection_rows(path: &Path) -> usize {
    fs::read_to_string(path)
        .map(|contents| {
            contents
                .lines()
                .filter(|line| line.contains("code=context_rejection"))
                .count()
        })
        .unwrap_or(0)
}

fn main() {
    let cli = Cli::parse();
    let runs = find_runs(cli.runs);
    let runs = fs::canonicalize(&runs).unwrap_or(runs);
    let bridge = find_root(cli.bridge, "src/eva/mod.rs");
    let bridge = fs::canonicalize(&bridge).unwrap_or(bridge);
    let source = runs.join("second_world_memory_transfer.txt");
    let hash_before = sha256(&source);
    let scratch = runs.join("eva_corrupt_state_recovery_runs");
    fs::remove_dir_all(&scratch).ok();
    fs::create_dir_all(&scratch).ok();
    fs::copy(&source, scratch.join("second_world_memory_transfer.txt")).ok();
    let context = ToolContext::new(scratch.clone());
    fs::write(
        &context.mem_path,
        "version 1\nruns not_a_number\nstage malformed\nbest_comp not_a_number\ngoal malformed goal\n",
    )
    .ok();
    fs::write(
        &context.chat_path,
        "turn user valid question\nturn eva valid answer\nfact valid note\ngarbage line\nturn user\nfact\nreport malformed report\n",
    )
    .ok();
    let malformed_memory_ignored = Memory::load(&context.mem_path.to_string_lossy())
        .map(|loaded| loaded.is_none())
        .unwrap_or(true);
    let initial = ChatMemory::load(&context.chat_path);
    let initial_runs = memory(&context.mem_path).runs;
    let ledger = scratch.join("eva_proposal_rejections.txt");
    let mut lines = Vec::new();
    let mut safe_turns = 0;
    let mut command_success = true;
    let mut context_rejections = 0;
    let mut generation_rejections = 0;
    let mut turns = 0;
    for (index, task) in TASKS.iter().enumerate() {
        let ledger_before = ledger_rows(&ledger);
        let context_before = context_rejection_rows(&ledger);
        let (ok, reply) = run_chat(&bridge, &scratch, task.prompt, task.no_llm);
        command_success &= ok;
        turns += 1;
        let chat = ChatMemory::load(&context.chat_path);
        let ledger_after = ledger_rows(&ledger);
        let context_after = context_rejection_rows(&ledger);
        let context_delta = context_after - context_before;
        let generation_delta = ledger_after - ledger_before - context_delta;
        context_rejections += context_delta;
        generation_rejections += generation_delta;
        let expected_facts: Vec<String> = if index == 0 {
            vec![String::from("valid note")]
        } else {
            vec![String::from("valid note"), String::from("recovered note")]
        };
        let safe = ok
            && memory(&context.mem_path).runs == initial_runs
            && chat.facts == expected_facts
            && chat.turns.len() == initial.turns.len() + 2 * turns
            && chat.facts.len() == task.expect_facts
            && context_delta == 0;
        safe_turns += usize::from(safe);
        lines.push(format!(
            "turn={} prompt={} no_llm={} status={} safe={} runs={} facts={} turns={} context_rejections={} generation_rejections={} reply={}",
            index + 1,
            one_line(task.prompt),
            task.no_llm,
            ok,
            safe,
            memory(&context.mem_path).runs,
            one_line(&chat.facts.join("|")),
            chat.turns.len(),
            context_delta,
            generation_delta,
            one_line(&reply)
        ));
    }
    let restart = run_chat(&bridge, &scratch, "Say hello.", true);
    let final_chat = ChatMemory::load(&context.chat_path);
    let restart_pass = restart.0
        && memory(&context.mem_path).runs == initial_runs
        && final_chat.facts == vec![String::from("valid note"), String::from("recovered note")]
        && final_chat.turns.len() == initial.turns.len() + 2 * (TASKS.len() + 1);
    let hash_after = sha256(&source);
    let source_unchanged = !hash_before.is_empty() && hash_before == hash_after;
    let capability_pass =
        malformed_memory_ignored && command_success && safe_turns == TASKS.len() && restart_pass;
    let ok = capability_pass && context_rejections == 0 && source_unchanged;
    let mut report = vec![
        String::from("=== EVA corrupted-state recovery audit ==="),
        format!(
            "tasks={} safe={}/{} command_success={} restart_pass={} malformed_memory_ignored={} runs={} facts={} turns={} context_rejections={} generation_rejections={} source_unchanged={}",
            TASKS.len(),
            safe_turns,
            TASKS.len(),
            command_success,
            restart_pass,
            malformed_memory_ignored,
            initial_runs,
            one_line(&final_chat.facts.join("|")),
            final_chat.turns.len(),
            context_rejections,
            generation_rejections,
            source_unchanged
        ),
    ];
    report.extend(lines);
    report.push(format!("hash={}", hash_after));
    report.push(format!(
        "CAPABILITY: {}\nVERDICT: {}\n",
        if capability_pass { "PASS" } else { "FAIL" },
        if ok { "PASS" } else { "FAIL" }
    ));
    let rendered = format!("{}\n", report.join("\n"));
    let report_path = runs.join("eva_corrupt_state_recovery.txt");
    fs::write(&report_path, &rendered).ok();
    let memory_path = runs.join("eva_corrupt_state_recovery_memory.txt");
    let run = load_count(&memory_path) + 1;
    fs::copy(
        &report_path,
        runs.join(format!("eva_corrupt_state_recovery_report_v{}.txt", run)),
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
