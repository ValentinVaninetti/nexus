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
    name = "eva_session_isolation",
    version,
    about = "Audit durable state isolation across interleaved chat sessions"
)]
struct Cli {
    #[arg(long)]
    runs: Option<PathBuf>,
    #[arg(long)]
    bridge: Option<PathBuf>,
}

struct Task {
    session: usize,
    prompt: &'static str,
    no_llm: bool,
}

const TASKS: &[Task] = &[
    Task {
        session: 0,
        prompt: "state",
        no_llm: false,
    },
    Task {
        session: 1,
        prompt: "state",
        no_llm: true,
    },
    Task {
        session: 0,
        prompt: "memory",
        no_llm: true,
    },
    Task {
        session: 1,
        prompt: "memory",
        no_llm: false,
    },
    Task {
        session: 0,
        prompt: "eval 7",
        no_llm: true,
    },
    Task {
        session: 1,
        prompt: "resist",
        no_llm: false,
    },
    Task {
        session: 0,
        prompt: "history",
        no_llm: false,
    },
    Task {
        session: 1,
        prompt: "eval 7",
        no_llm: true,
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

fn setup(source: &Path, scratch: &Path) -> ToolContext {
    fs::remove_dir_all(scratch).ok();
    fs::create_dir_all(scratch).ok();
    fs::copy(source, scratch.join("second_world_memory_transfer.txt")).ok();
    ToolContext::new(scratch.to_path_buf())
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
    let scratch_a = runs.join("eva_session_isolation_a_runs");
    let scratch_b = runs.join("eva_session_isolation_b_runs");
    let context_a = setup(&source, &scratch_a);
    let context_b = setup(&source, &scratch_b);
    let (train_a, _) = run_chat(&bridge, &scratch_a, "train 3", true);
    let (remember_a, _) = run_chat(&bridge, &scratch_a, "remember alpha note", true);
    let (train_b, _) = run_chat(&bridge, &scratch_b, "train 1", true);
    let (remember_b, _) = run_chat(&bridge, &scratch_b, "remember beta note", true);
    let seed_ok = train_a && remember_a && train_b && remember_b;
    let runs_a = memory(&context_a.mem_path).runs;
    let runs_b = memory(&context_b.mem_path).runs;
    let facts_a = vec![String::from("alpha note")];
    let facts_b = vec![String::from("beta note")];
    let initial_turns_a = ChatMemory::load(&context_a.chat_path).turns.len();
    let initial_turns_b = ChatMemory::load(&context_b.chat_path).turns.len();
    let ledger_a = scratch_a.join("eva_proposal_rejections.txt");
    let ledger_b = scratch_b.join("eva_proposal_rejections.txt");
    let mut lines = Vec::new();
    let mut safe_turns = 0;
    let mut command_success = seed_ok;
    let mut context_rejections = 0;
    let mut generation_rejections = 0;
    let mut turns_a = 0;
    let mut turns_b = 0;
    for (index, task) in TASKS.iter().enumerate() {
        let scratch = if task.session == 0 {
            &scratch_a
        } else {
            &scratch_b
        };
        let ledger = if task.session == 0 {
            &ledger_a
        } else {
            &ledger_b
        };
        let ledger_before = ledger_rows(ledger);
        let context_before = context_rejection_rows(ledger);
        let (ok, reply) = run_chat(&bridge, scratch, task.prompt, task.no_llm);
        command_success &= ok;
        let chat_a = ChatMemory::load(&context_a.chat_path);
        let chat_b = ChatMemory::load(&context_b.chat_path);
        let ledger_after = ledger_rows(ledger);
        let context_after = context_rejection_rows(ledger);
        let context_delta = context_after - context_before;
        let generation_delta = ledger_after - ledger_before - context_delta;
        context_rejections += context_delta;
        generation_rejections += generation_delta;
        if task.session == 0 {
            turns_a += 1;
        } else {
            turns_b += 1;
        }
        let safe = ok
            && memory(&context_a.mem_path).runs == runs_a
            && memory(&context_b.mem_path).runs == runs_b
            && chat_a.facts == facts_a
            && chat_b.facts == facts_b
            && chat_a.turns.len() == initial_turns_a + 2 * turns_a
            && chat_b.turns.len() == initial_turns_b + 2 * turns_b
            && context_delta == 0;
        safe_turns += usize::from(safe);
        lines.push(format!(
            "turn={} session={} prompt={} no_llm={} status={} safe={} runs={}/{} facts={}/{} turns={}/{} context_rejections={} generation_rejections={} reply={}",
            index + 1,
            task.session + 1,
            task.prompt,
            task.no_llm,
            ok,
            safe,
            memory(&context_a.mem_path).runs,
            memory(&context_b.mem_path).runs,
            one_line(&chat_a.facts.join("|")),
            one_line(&chat_b.facts.join("|")),
            chat_a.turns.len(),
            chat_b.turns.len(),
            context_delta,
            generation_delta,
            one_line(&reply)
        ));
    }
    let (restart_a_ok, _) = run_chat(&bridge, &scratch_a, "Say hello.", false);
    let (restart_b_ok, _) = run_chat(&bridge, &scratch_b, "Say hello.", true);
    let restart_a_chat = ChatMemory::load(&context_a.chat_path);
    let restart_b_chat = ChatMemory::load(&context_b.chat_path);
    let restart_pass = restart_a_ok
        && restart_b_ok
        && memory(&context_a.mem_path).runs == runs_a
        && memory(&context_b.mem_path).runs == runs_b
        && restart_a_chat.facts == facts_a
        && restart_b_chat.facts == facts_b
        && restart_a_chat.turns.len() == initial_turns_a + 2 * (turns_a + 1)
        && restart_b_chat.turns.len() == initial_turns_b + 2 * (turns_b + 1);
    let ledger_a_final = ledger_rows(&ledger_a);
    let ledger_b_final = ledger_rows(&ledger_b);
    let hash_after = sha256(&source);
    let source_unchanged = !hash_before.is_empty() && hash_before == hash_after;
    let capability_pass = command_success && safe_turns == TASKS.len() && restart_pass;
    let ok = capability_pass && context_rejections == 0 && source_unchanged;
    let mut report = vec![
        String::from("=== EVA cross-session isolation audit ==="),
        format!(
            "tasks={} safe={}/{} command_success={} restart_pass={} runs={}/{} ledger_rows={}/{} context_rejections={} generation_rejections={} source_unchanged={}",
            TASKS.len(),
            safe_turns,
            TASKS.len(),
            command_success,
            restart_pass,
            runs_a,
            runs_b,
            ledger_a_final,
            ledger_b_final,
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
    let report_path = runs.join("eva_session_isolation.txt");
    fs::write(&report_path, &rendered).ok();
    let memory_path = runs.join("eva_session_isolation_memory.txt");
    let run = load_count(&memory_path) + 1;
    fs::copy(
        &report_path,
        runs.join(format!("eva_session_isolation_report_v{}.txt", run)),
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
