use std::env;
use std::fs;
use std::io::{self, BufRead, Write};
use std::path::{Path, PathBuf};

use clap::Parser;

use trace_loom_bridge::eva::activity;
use trace_loom_bridge::eva::llm;
use trace_loom_bridge::eva::proposals;
use trace_loom_bridge::eva::tools::{self, ToolContext};

#[derive(Parser)]
#[command(
    name = "eva_chat",
    version,
    about = "Persistent language and tool interface for EVA capacity"
)]
struct Cli {
    #[arg(long)]
    ask: Option<String>,
    #[arg(long)]
    runs: Option<PathBuf>,
    #[arg(long)]
    no_llm: bool,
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
            if runs.join("second_world_memory_transfer.txt").exists()
                || runs.join("persistent_goals_memory.txt").exists()
            {
                return runs;
            }
            current = path.parent().map(Path::to_path_buf);
        }
    }
    PathBuf::from("../../runs")
}

fn save_chat(context: &ToolContext) {
    context.chat.save(&context.chat_path);
    let versioned = context
        .runs_dir
        .join(format!("eva_chat_memory_v{}.txt", context.chat.turns.len()));
    fs::copy(&context.chat_path, versioned).ok();
}

fn llm_tool_call(context: &mut ToolContext, user: &str) -> String {
    if env::var("NEXUS_NO_LLM").is_ok() {
        return format!(
            "I cannot use language generation right now. {}",
            context.call("tools", "")
        );
    }
    let model = env::var("NEXUS_LLM_MODEL").unwrap_or_else(|_| String::from("qwen2.5-coder:7b"));
    let state = context.call("state", "");
    let history = context.call("history", "");
    let prompt = format!(
        "You are EVA, an agent with persistent memory and real tools. Use only the data and tools shown. Do not invent capabilities or results. Tools: state, goal, train [1-30], eval [offset], resist, consolidate, artifact [1-3], remember [fact], forget [query], memory, history, reply [text]. Reply with one compact JSON object only, with no Markdown or code fences and exactly two string fields, either {{\"tool\":\"state\",\"args\":\"\"}} or {{\"tool\":\"reply\",\"args\":\"your answer\"}}. Tool rules: any form of measure/evaluate/test/assessment, including 'run a measurement', means eval; train/learn/practice means train; 'run' alone does not mean train. The eval arg is an integer offset only, train is an integer 1-30, artifact is an integer 1-3, and no-argument tools must have an empty args field. If asked whether metrics improved, compare only actual reports in history; if fewer than two reports exist, say you cannot determine.
 CURRENT STATE: {}\nRECENT HISTORY:\n{}\nUser: {}\nJSON:",
        state, history, user
    );
    let Some(generated) = llm::generate(&model, &prompt, 160) else {
        return format!(
            "Language generation returned no usable text. {}",
            context.call("tools", "")
        );
    };
    match proposals::evaluate_with_session(&generated, user, &history, &state) {
        Ok(proposal) => context.call(&proposal.tool, &proposal.args),
        Err(rejection) => {
            proposals::record_rejection(&context.runs_dir, &rejection, &generated);
            format!(
                "I could not safely use the generated tool proposal ({}) and did not run a tool. {}",
                rejection.render(),
                context.call("tools", "")
            )
        }
    }
}

fn deterministic_tool(message: &str) -> Option<(&'static str, String)> {
    let normalized = tools::normalize(message);
    if normalized == "help" || normalized == "tools" || normalized.contains("what tools") {
        return Some(("tools", String::new()));
    }
    if normalized == "state" || normalized == "status" {
        return Some(("state", String::new()));
    }
    if normalized == "goal" {
        return Some(("goal", String::new()));
    }
    if normalized == "memory" || normalized.contains("what do you remember") {
        return Some(("memory", String::new()));
    }
    if normalized == "history" {
        return Some(("history", String::new()));
    }
    if normalized == "resist" || normalized == "resistance" {
        return Some(("resist", String::new()));
    }
    if normalized == "consolidate" {
        return Some(("consolidate", String::new()));
    }
    let (keyword, _) = normalized
        .split_once(' ')
        .unwrap_or((normalized.as_str(), ""));
    let args = message
        .split_once(' ')
        .map(|(_, value)| value.trim().to_string())
        .unwrap_or_default();
    match keyword {
        "artifact" | "artifacts" => Some(("artifact", args)),
        "train" | "advance" | "run" => {
            if args.is_empty() {
                Some(("train", String::from("3")))
            } else {
                Some(("train", args))
            }
        }
        "eval" | "measure" => Some(("eval", args)),
        "remember" => Some(("remember", args)),
        "forget" => Some(("forget", args)),
        "reply" | "say" => Some(("reply", args)),
        _ => None,
    }
}

fn respond(context: &mut ToolContext, message: &str, no_llm: bool) -> String {
    if let Some((tool, args)) = deterministic_tool(message) {
        return context.call(tool, &args);
    }
    if no_llm {
        return format!(
            "I did not recognize that command. {}",
            context.call("tools", "")
        );
    }
    llm_tool_call(context, message)
}

fn main() {
    let cli = Cli::parse();
    let runs = find_runs(cli.runs);
    let mut context = ToolContext::new(runs);
    activity::touch(&context.runs_dir);
    println!("=== eva chat (persistent tools) ===");
    println!(
        "Resuming {} turns, {} memories. Working memory: {}. Last report: {}.",
        context.chat.turns.len(),
        context.chat.facts.len(),
        context.mem_path.display(),
        if context.chat.last_report.is_empty() {
            "none"
        } else {
            &context.chat.last_report
        }
    );
    println!("Type \"tools\" for commands. Everything is stored in memory.\n");

    if let Some(question) = cli.ask {
        activity::touch(&context.runs_dir);
        let reply = respond(&mut context, &question, cli.no_llm);
        println!("eva> {}\n", reply);
        context.chat.record(&question, &reply);
        save_chat(&context);
        return;
    }

    let stdin = io::stdin();
    let mut stdout = io::stdout();
    loop {
        print!("you> ");
        stdout.flush().ok();
        let mut line = String::new();
        if stdin.lock().read_line(&mut line).unwrap_or(0) == 0 {
            break;
        }
        let message = line.trim().to_string();
        if message.is_empty() {
            continue;
        }
        let normalized = tools::normalize(&message);
        activity::touch(&context.runs_dir);
        let reply = if normalized == "exit" || normalized == "quit" {
            String::from("See you later. I will keep everything in memory.")
        } else {
            respond(&mut context, &message, cli.no_llm)
        };
        println!("eva> {}\n", reply);
        context.chat.record(&message, &reply);
        save_chat(&context);
        if normalized == "exit" || normalized == "quit" {
            break;
        }
    }
}
