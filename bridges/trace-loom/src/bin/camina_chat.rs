use std::fs;
use std::io::{self, BufRead, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use telar::house::COUNT;

const HISTORY_LIMIT: usize = 6;

fn normalize(text: &str) -> String {
    text.to_lowercase()
        .chars()
        .map(|character| match character {
            'á' | 'à' | 'ä' => 'a',
            'é' | 'è' | 'ë' => 'e',
            'í' | 'ì' | 'ï' => 'i',
            'ó' | 'ò' | 'ö' => 'o',
            'ú' | 'ù' | 'ü' => 'u',
            'ñ' => 'n',
            _ => character,
        })
        .collect()
}

fn find_runs() -> PathBuf {
    let mut bases = Vec::new();
    if let Ok(current) = std::env::current_dir() {
        bases.push(current);
    }
    if let Ok(executable) = std::env::current_exe() {
        if let Some(parent) = executable.parent() {
            bases.push(parent.to_path_buf());
        }
    }
    for base in bases {
        let mut current = Some(base);
        while let Some(path) = current {
            let runs = path.join("runs");
            if runs.join("persistent_goals_memory.txt").exists()
                || runs.join("trace_crystals.json").exists()
            {
                return runs;
            }
            current = path.parent().map(Path::to_path_buf);
        }
    }
    PathBuf::from("../../runs")
}

fn crate_dir() -> Option<PathBuf> {
    let executable = std::env::current_exe().ok()?;
    let directory = executable.parent()?.parent()?.parent()?;
    directory
        .join("Cargo.toml")
        .exists()
        .then(|| directory.to_path_buf())
}

#[derive(Default)]
struct Aggregate {
    count: u64,
    action: f64,
    consequence: f64,
    surprise: f64,
    top: f64,
}

impl Aggregate {
    fn mean(&self, value: f64) -> f64 {
        if self.count > 0 {
            value / self.count as f64
        } else {
            0.0
        }
    }
}

struct State {
    runs: u64,
    stage: u64,
    visits: [u64; COUNT],
    goal_metric: String,
    goal_target: f64,
    active_goal: usize,
    aggregate: Aggregate,
    bytes: u64,
}

impl State {
    fn read(path: &Path) -> Self {
        let mut state = Self {
            runs: 0,
            stage: 0,
            visits: [0; COUNT],
            goal_metric: String::from("coverage"),
            goal_target: 1.0,
            active_goal: 0,
            aggregate: Aggregate::default(),
            bytes: 0,
        };
        let Ok(contents) = fs::read_to_string(path) else {
            return state;
        };
        state.bytes = contents.len() as u64;
        let mut goals = Vec::new();
        for line in contents.lines() {
            let fields: Vec<&str> = line.split_whitespace().collect();
            let Some(keyword) = fields.first() else {
                continue;
            };
            match *keyword {
                "runs" => state.runs = fields.get(1).and_then(|x| x.parse().ok()).unwrap_or(0),
                "stage" => state.stage = fields.get(1).and_then(|x| x.parse().ok()).unwrap_or(0),
                "visits" => {
                    for (index, value) in fields[1..].iter().enumerate().take(COUNT) {
                        state.visits[index] = value.parse().unwrap_or(0);
                    }
                }
                "agg" => {
                    if fields.len() >= 6 {
                        state.aggregate.count = fields[1].parse().unwrap_or(0);
                        state.aggregate.action = fields[2].parse().unwrap_or(0.0);
                        state.aggregate.consequence = fields[3].parse().unwrap_or(0.0);
                        state.aggregate.surprise = fields[4].parse().unwrap_or(0.0);
                        state.aggregate.top = fields[5].parse().unwrap_or(0.0);
                    }
                }
                "active" => {
                    state.active_goal = fields.get(1).and_then(|x| x.parse().ok()).unwrap_or(0)
                }
                "goal" => {
                    if fields.len() >= 4 {
                        if let (Ok(id), Ok(target)) =
                            (fields[1].parse::<u64>(), fields[3].parse::<f64>())
                        {
                            goals.push((id, fields[2].to_string(), target));
                        }
                    }
                }
                _ => {}
            }
        }
        if !goals.is_empty() {
            let index = state.active_goal.min(goals.len() - 1);
            state.goal_metric = goals[index].1.clone();
            state.goal_target = goals[index].2;
        }
        state
    }

    fn known(&self) -> usize {
        self.visits.iter().filter(|&&visits| visits > 0).count()
    }

    fn coverage(&self) -> f64 {
        self.known() as f64 / COUNT as f64
    }

    fn competence(&self) -> f64 {
        if self.aggregate.count == 0 {
            0.0
        } else {
            0.7 * self.aggregate.mean(self.aggregate.action)
                + 0.3 * self.aggregate.mean(self.aggregate.consequence)
        }
    }

    fn surprise(&self) -> f64 {
        if self.aggregate.count == 0 {
            1.0
        } else {
            self.aggregate.mean(self.aggregate.surprise)
        }
    }

    fn balance(&self) -> f64 {
        if self.aggregate.count == 0 {
            0.0
        } else {
            let top = self.aggregate.mean(self.aggregate.top);
            (1.0 - ((top - 0.22).max(0.0) / 0.5)).clamp(0.0, 1.0)
        }
    }

    fn progress(&self) -> f64 {
        match self.goal_metric.as_str() {
            "coverage" => self.coverage(),
            "competence" => self.competence(),
            "low_surprise" => 1.0 - self.surprise(),
            "balance" => self.balance(),
            _ => 0.0,
        }
    }

    fn action(&self) -> f64 {
        self.aggregate.mean(self.aggregate.action)
    }

    fn consequence(&self) -> f64 {
        self.aggregate.mean(self.aggregate.consequence)
    }
}

fn state_reply(state: &State) -> String {
    format!(
        "I have lived through {} experiences (curriculum stage {}). I know {}/{} rooms ({:.0}%). My active goal is \"{}\" with target {:.2} and progress {:.2}.\nLong term: action {:.2}, consequence {:.2}, surprise {:.2}, balance~{:.2}. Memory: {} bytes.",
        state.runs,
        state.stage,
        state.known(),
        COUNT,
        state.coverage() * 100.0,
        state.goal_metric,
        state.goal_target,
        state.progress(),
        state.action(),
        state.consequence(),
        state.surprise(),
        state.balance(),
        state.bytes
    )
}

fn spawn_agent(agent: &Path, args: &[&str]) -> String {
    let mut command = Command::new(agent);
    command.args(args);
    if let Some(directory) = crate_dir() {
        command.current_dir(directory);
    }
    match command.output() {
        Ok(output) => {
            let text = String::from_utf8_lossy(&output.stdout);
            let prefixes = [
                "run ",
                "REVISE",
                "CURRICULUM",
                "ACTIVE GOAL",
                "METRICS",
                "LONGTERM",
                "CONSOLIDATE",
                "GOALS history",
            ];
            let kept: Vec<&str> = text
                .lines()
                .map(str::trim_start)
                .filter(|line| prefixes.iter().any(|prefix| line.starts_with(prefix)))
                .collect();
            if kept.is_empty() {
                String::from("I ran the agent, but its output was unexpected.")
            } else {
                kept[kept.len().saturating_sub(7)..].join("\n")
            }
        }
        Err(error) => format!(
            "I could not run the agent ({}). Build it with: cargo build --release --bin camina_persistent_goals",
            error
        ),
    }
}

fn escape_json(text: &str) -> String {
    let mut escaped = String::new();
    for character in text.chars() {
        match character {
            '"' => escaped.push_str("\\\""),
            '\\' => escaped.push_str("\\\\"),
            '\n' => escaped.push_str("\\n"),
            '\r' => escaped.push_str("\\r"),
            '\t' => escaped.push_str("\\t"),
            character if (character as u32) < 0x20 => {
                escaped.push_str(&format!("\\u{:04x}", character as u32))
            }
            _ => escaped.push(character),
        }
    }
    escaped
}

fn response_from_json(text: &str) -> Option<String> {
    let key = "\"response\":\"";
    let start = text.find(key)? + key.len();
    let characters: Vec<char> = text[start..].chars().collect();
    let mut response = String::new();
    let mut index = 0;
    while index < characters.len() {
        let character = characters[index];
        if character == '"' {
            break;
        }
        if character == '\\' {
            index += 1;
            let Some(escaped) = characters.get(index) else {
                break;
            };
            match escaped {
                'n' => response.push('\n'),
                't' => response.push('\t'),
                'r' => response.push('\r'),
                '"' => response.push('"'),
                '\\' => response.push('\\'),
                '/' => response.push('/'),
                'u' => {
                    if index + 4 < characters.len() {
                        let hex: String = characters[index + 1..index + 5].iter().collect();
                        if let Ok(code) = u32::from_str_radix(&hex, 16) {
                            if let Some(character) = char::from_u32(code) {
                                response.push(character);
                            }
                        }
                        index += 4;
                    }
                }
                other => response.push(*other),
            }
        } else {
            response.push(character);
        }
        index += 1;
    }
    let response = response.trim().to_string();
    (!response.is_empty()).then_some(response)
}

fn llm_reply(state: &State, facts: &[String], turns: &[Turn], user: &str) -> Option<String> {
    if std::env::var("NEXUS_NO_LLM").is_ok() {
        return None;
    }
    let model =
        std::env::var("NEXUS_LLM_MODEL").unwrap_or_else(|_| String::from("qwen2.5-coder:7b"));
    let mut history = String::new();
    for turn in turns.iter().rev().take(HISTORY_LIMIT).rev() {
        history.push_str(&format!(
            "{}: {}\n",
            if turn.role == "user" {
                "user"
            } else {
                "camina"
            },
            turn.text
        ));
    }
    let memories = if facts.is_empty() {
        String::from("none")
    } else {
        facts.join("; ")
    };
    let prompt = format!(
        "You are Camina. You are not an assistant or a chatbot: you are an agent living in a virtual house, learning from experience and pursuing a competence goal that you set and revise yourself. Never offer help, never call yourself an assistant or chatbot, and do not end with service questions.\nVoice: first person, natural, warm, concrete, 2-3 sentences.\nYOUR REAL DATA (do not invent anything else): {} experiences; you know {}/{} rooms; active goal: {} (progress {:.2} of {:.2}); action {:.2}; consequence {:.2}; surprise {:.2}.\nUSER MEMORIES: {}.\nRECENT HISTORY:\n{}\nUse those data and memories; if you do not know something, say so; do not mention commands or code.\nUser: {}\nCamina:",
        state.runs,
        state.known(),
        COUNT,
        state.goal_metric,
        state.progress(),
        state.goal_target,
        state.action(),
        state.consequence(),
        state.surprise(),
        memories,
        history,
        user
    );
    let body = format!(
        "{{\"model\":\"{}\",\"prompt\":\"{}\",\"stream\":false,\"options\":{{\"temperature\":0.6,\"num_predict\":160}}}}",
        escape_json(&model),
        escape_json(&prompt)
    );
    let mut child = Command::new("curl")
        .args([
            "-s",
            "--max-time",
            "90",
            "-X",
            "POST",
            "http://localhost:11434/api/generate",
            "-H",
            "Content-Type: application/json",
            "--data-binary",
            "@-",
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .ok()?;
    {
        let mut stdin = child.stdin.take()?;
        stdin.write_all(body.as_bytes()).ok()?;
    }
    let output = child.wait_with_output().ok()?;
    if !output.status.success() {
        return None;
    }
    response_from_json(&String::from_utf8_lossy(&output.stdout))
}

struct Turn {
    role: String,
    text: String,
}

#[derive(Default)]
struct ChatMemory {
    turns: Vec<Turn>,
    facts: Vec<String>,
}

impl ChatMemory {
    fn load(path: &Path) -> Self {
        let Ok(contents) = fs::read_to_string(path) else {
            return Self::default();
        };
        let mut memory = Self::default();
        for line in contents.lines() {
            if let Some(text) = line.strip_prefix("turn user ") {
                memory.turns.push(Turn {
                    role: String::from("user"),
                    text: text.to_string(),
                });
            } else if let Some(text) = line.strip_prefix("turn bot ") {
                memory.turns.push(Turn {
                    role: String::from("bot"),
                    text: text.replace("\\n", "\n"),
                });
            } else if let Some(fact) = line.strip_prefix("fact ") {
                memory.facts.push(fact.to_string());
            }
        }
        memory
    }

    fn save(&self, path: &Path) {
        let mut contents = String::new();
        for turn in &self.turns {
            contents.push_str(&format!(
                "turn {} {}\n",
                turn.role,
                turn.text.replace('\n', "\\n")
            ));
        }
        for fact in &self.facts {
            contents.push_str(&format!("fact {}\n", fact));
        }
        let _ = fs::write(path, contents);
    }

    fn record(&mut self, user: &str, bot: &str) {
        self.turns.push(Turn {
            role: String::from("user"),
            text: user.to_string(),
        });
        self.turns.push(Turn {
            role: String::from("bot"),
            text: bot.to_string(),
        });
    }
}

fn is_exit(text: &str) -> bool {
    text.contains("salir") || text.contains("adios") || text == "exit" || text == "quit"
}

fn is_help(text: &str) -> bool {
    text.contains("ayuda") || text.contains("help")
}

fn is_remember(text: &str) -> bool {
    ["recuerda ", "apunta ", "memoriza ", "guarda ", "remember "]
        .iter()
        .any(|prefix| text.starts_with(prefix))
}

fn is_forget(text: &str) -> bool {
    text.starts_with("olvida ") || text.starts_with("forget ")
}

fn is_memory(text: &str) -> bool {
    [
        "que recuerdas",
        "memoria",
        "que sabes de mi",
        "what do you remember",
        "memory",
    ]
    .iter()
    .any(|needle| text.contains(needle))
}

fn is_consolidate(text: &str) -> bool {
    text.contains("consolida") || text.contains("consolidate")
}

fn is_reset(text: &str) -> bool {
    text.contains("reset") || text.contains("reinicia")
}

fn is_run(text: &str) -> bool {
    [
        "corre", "ejecuta", "entrena", "avanza", "sigue", "advance", "train", "run",
    ]
    .iter()
    .any(|needle| text.contains(needle))
}

fn is_state(text: &str) -> bool {
    text == "estado"
        || text == "status"
        || text == "state"
        || text.contains("dame el estado")
        || text.contains("estado exacto")
}

fn is_goal(text: &str) -> bool {
    text == "meta" || text == "objetivo" || text == "goal" || text.contains("meta activa")
}

fn main() {
    let runs = find_runs();
    let memory_path = runs.join("persistent_goals_memory.txt");
    let chat_path = runs.join("chat_memory.txt");
    let agent = std::env::current_exe()
        .ok()
        .map(|executable| executable.with_file_name("camina_persistent_goals"))
        .unwrap_or_else(|| PathBuf::from("camina_persistent_goals"));
    fs::create_dir_all(&runs).ok();

    let mut memory = ChatMemory::load(&chat_path);
    let state = State::read(&memory_path);
    println!("=== chat with the agent (persistent memory) ===");
    println!(
        "Resuming {} previous turns and {} memories. State: {} experiences, goal \"{}\" ({:.2}/{:.2}).",
        memory.turns.len(),
        memory.facts.len(),
        state.runs,
        state.goal_metric,
        state.progress(),
        state.goal_target
    );
    println!("Type \"help\" to see what I can do. Everything is stored in memory.\n");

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
        let normalized = normalize(&message);
        let mut reply = String::new();
        if is_exit(&normalized) {
            reply.push_str("See you later. I will keep everything in memory for next time.");
            memory.record(&message, &reply);
            memory.save(&chat_path);
            println!("eva> {}\n", reply);
            break;
        } else if is_help(&normalized) {
            reply.push_str(
                "I can: \"state\", \"goal\", \"run\" (advance 3 experiences), \"remember ...\", \"forget ...\", \"what do you remember\", \"consolidate\", \"reset\", \"exit\".",
            );
        } else if is_remember(&normalized) {
            let fact = message
                .splitn(2, ' ')
                .nth(1)
                .unwrap_or_default()
                .trim()
                .to_string();
            if fact.is_empty() {
                reply.push_str("Tell me what to remember: \"remember that ...\".");
            } else {
                memory.facts.push(fact.clone());
                reply = format!(
                    "Stored in persistent memory: \"{}\". I will remember it in future sessions.",
                    fact
                );
            }
        } else if is_forget(&normalized) {
            let query = normalize(message.splitn(2, ' ').nth(1).unwrap_or_default());
            let before = memory.facts.len();
            memory
                .facts
                .retain(|fact| !normalize(fact).contains(&query));
            if memory.facts.len() < before {
                reply = format!(
                    "Done: forgot {} matching memories.",
                    before - memory.facts.len()
                );
            } else {
                reply.push_str("I found no matching memories.");
            }
        } else if is_memory(&normalized) {
            if memory.facts.is_empty() {
                reply.push_str(
                    "You have not asked me to remember anything yet. Try: \"remember that ...\".",
                );
            } else {
                reply.push_str(&format!("Persistent memories ({}):\n", memory.facts.len()));
                for (index, fact) in memory.facts.iter().enumerate() {
                    reply.push_str(&format!("  {}. {}\n", index + 1, fact));
                }
                reply.push_str(&format!(
                    "Stored conversation turns: {}.",
                    memory.turns.len() + 1
                ));
            }
        } else if is_consolidate(&normalized) {
            reply.push_str("Consolidating memory...\n");
            reply.push_str(&spawn_agent(&agent, &["consolidate"]));
        } else if is_reset(&normalized) {
            reply.push_str("Resetting agent memory...\n");
            reply.push_str(&spawn_agent(&agent, &["reset"]));
        } else if is_run(&normalized) {
            reply.push_str("Advancing 3 new experiences...\n");
            reply.push_str(&spawn_agent(&agent, &[]));
        } else if is_state(&normalized) {
            let current = State::read(&memory_path);
            reply.push_str(&state_reply(&current));
        } else if is_goal(&normalized) {
            let current = State::read(&memory_path);
            reply = format!(
                "Active goal \"{}\" target {:.2}; current progress {:.2}. Goals are revised from my own state and persisted in memory.",
                current.goal_metric,
                current.goal_target,
                current.progress()
            );
        } else {
            let current = State::read(&memory_path);
            match llm_reply(&current, &memory.facts, &memory.turns, &message) {
                Some(response) => reply.push_str(&response),
                None => reply.push_str(
                    "I cannot generate free language right now (Ollama is not responding). I can do: state, goal, run, remember ..., what do you remember, consolidate, reset, exit.",
                ),
            }
        }
        memory.record(&message, &reply);
        memory.save(&chat_path);
        println!("eva> {}\n", reply);
    }
    memory.save(&chat_path);
}
