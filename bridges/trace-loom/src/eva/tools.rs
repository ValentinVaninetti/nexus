use std::fs;
use std::path::{Path, PathBuf};

use super::artifacts::{ArtifactContext, ARTIFACT_MEMORY_FILE};
use super::memory::{acquire_lock, Memory};
use super::second_world::SITES;
use super::transfer::{self, Config};

pub const CHAT_MEMORY_FILE: &str = "eva_chat_memory.txt";
pub const WORKING_MEMORY_FILE: &str = "second_world_chat_memory.txt";
pub const SOURCE_MEMORY_FILE: &str = "second_world_memory_transfer.txt";
pub const REPORT_FILE: &str = "eva_chat_eval.txt";

#[derive(Clone)]
pub struct Turn {
    pub role: String,
    pub text: String,
}

#[derive(Default)]
pub struct ChatMemory {
    pub turns: Vec<Turn>,
    pub facts: Vec<String>,
    pub last_report: String,
}

impl ChatMemory {
    pub fn load(path: &Path) -> Self {
        let Ok(contents) = fs::read_to_string(path) else {
            return Self::default();
        };
        let mut memory = Self::default();
        let handlers: &[(&str, fn(&mut ChatMemory, &str))] = &[
            ("turn user ", |memory, text| {
                memory.turns.push(Turn {
                    role: String::from("user"),
                    text: text.replace("\\n", "\n"),
                });
            }),
            ("turn eva ", |memory, text| {
                memory.turns.push(Turn {
                    role: String::from("eva"),
                    text: text.replace("\\n", "\n"),
                });
            }),
            ("fact ", |memory, fact| memory.facts.push(fact.to_string())),
            ("report ", |memory, report| {
                memory.last_report = report.to_string()
            }),
        ];
        for line in contents.lines() {
            for (prefix, handler) in handlers {
                if let Some(value) = line.strip_prefix(prefix) {
                    handler(&mut memory, value);
                    break;
                }
            }
        }
        memory
    }

    pub fn save(&self, path: &Path) {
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
        if !self.last_report.is_empty() {
            contents.push_str(&format!("report {}\n", self.last_report));
        }
        let _ = fs::write(path, contents);
    }

    pub fn record(&mut self, user: &str, reply: &str) {
        self.turns.push(Turn {
            role: String::from("user"),
            text: user.to_string(),
        });
        self.turns.push(Turn {
            role: String::from("eva"),
            text: reply.to_string(),
        });
    }
}

pub struct ToolContext {
    pub runs_dir: PathBuf,
    pub chat_path: PathBuf,
    pub mem_path: PathBuf,
    pub report_path: PathBuf,
    pub chat: ChatMemory,
}

impl ToolContext {
    pub fn new(runs_dir: PathBuf) -> Self {
        fs::create_dir_all(&runs_dir).ok();
        let chat_path = runs_dir.join(CHAT_MEMORY_FILE);
        let mem_path = runs_dir.join(WORKING_MEMORY_FILE);
        let report_path = runs_dir.join(REPORT_FILE);
        let source = runs_dir.join(SOURCE_MEMORY_FILE);
        if !mem_path.exists() {
            if source.exists() {
                fs::copy(&source, &mem_path).ok();
            } else {
                Memory::new().save(&mem_path.to_string_lossy()).ok();
            }
        }
        let chat = ChatMemory::load(&chat_path);
        Self {
            runs_dir,
            chat_path,
            mem_path,
            report_path,
            chat,
        }
    }

    fn load_memory(&self) -> Memory {
        match Memory::load(&self.mem_path.to_string_lossy()) {
            Ok(Some(memory)) => memory,
            _ => Memory::new(),
        }
    }

    fn config(&self) -> Config {
        Config::with_paths(
            &self.mem_path.to_string_lossy(),
            &self.report_path.to_string_lossy(),
        )
    }

    fn snapshot(&self, memory: &Memory, label: &str) {
        let versioned = self.runs_dir.join(format!(
            "second_world_chat_memory_v{}_{}.txt",
            memory.runs, label
        ));
        fs::copy(&self.mem_path, versioned).ok();
    }

    pub fn call(&mut self, tool: &str, args: &str) -> String {
        match tool {
            "help" | "tools" => String::from(
                "Tools: state, goal, train [runs], eval [offset], resist, consolidate, artifact [cycles], remember [fact], forget [query], memory, history, reply [text].",
            ),
            "state" => {
                let memory = self.load_memory();
                let known = memory
                    .visits
                    .iter()
                    .take(SITES)
                    .filter(|&&visits| visits > 0)
                    .count();
                let goals = memory.ghist.len();
                let goal = memory
                    .goals
                    .get(memory.active)
                    .map(|goal| format!("{} target {:.2}", goal.metric, goal.target))
                    .unwrap_or_else(|| String::from("none"));
                format!(
                    "Working memory {} runs; {} of {} sites known; best competence {:.3}; {} self-generated goals; active goal {}. Last report: {}",
                    memory.runs,
                    known,
                    SITES,
                    memory.best_comp,
                    goals,
                    goal,
                    if self.chat.last_report.is_empty() {
                        "none"
                    } else {
                        &self.chat.last_report
                    }
                )
            }
            "goal" => {
                let memory = self.load_memory();
                match memory.goals.get(memory.active) {
                    Some(goal) => format!(
                        "Active self-generated goal: {} target {:.2}; best competence {:.2}; goals recorded {}.",
                        goal.metric,
                        goal.target,
                        memory.best_comp,
                        memory.ghist.len()
                    ),
                    None => String::from("No active goal is stored in working memory."),
                }
            }
            "train" => {
                let runs = parse_number_arg(args, 3).clamp(1, 30) as usize;
                let _lock = acquire_lock(&format!("{}.lock", self.mem_path.display()));
                let mut memory = self.load_memory();
                self.snapshot(&memory, "before_train");
                let mut config = self.config();
                config.train_runs = runs;
                transfer::train(&config, &mut memory);
                memory.save(&self.mem_path.to_string_lossy()).ok();
                self.chat.last_report.clear();
                format!(
                    "Trained {} runs on working memory {}; now at {} runs. Measurement state reset until the next eval.",
                    runs,
                    self.mem_path.display(),
                    memory.runs
                )
            }
            "eval" | "measure" => {
                let offset = parse_number_arg(args, 0);
                let _lock = acquire_lock(&format!("{}.lock", self.mem_path.display()));
                let memory = self.load_memory();
                let mut config = self.config();
                config.hold_offset = offset;
                let report = transfer::evaluate_all(&config, &memory);
                let rendered = report.render(&config, memory.runs);
                fs::write(&self.report_path, &rendered).ok();
                self.chat.last_report = format!(
                    "{} ({})",
                    self.report_path.display(),
                    report.compact()
                );
                format!(
                    "Measured working memory {} at offset {} ({}). Full report: {}",
                    self.mem_path.display(),
                    offset,
                    report.compact(),
                    self.report_path.display()
                )
            }
            "resist" | "resistance" => {
                let memory = self.load_memory();
                let score = transfer::resistance(&self.config(), &memory, 3);
                format!(
                    "Resistance to injected external offers on {}: {:.3}.",
                    self.mem_path.display(),
                    score
                )
            }
            "consolidate" => {
                let _lock = acquire_lock(&format!("{}.lock", self.mem_path.display()));
                let mut memory = self.load_memory();
                self.snapshot(&memory, "before_consolidate");
                let (before, after, before_nonzero, after_nonzero) = memory.consolidate();
                memory.save(&self.mem_path.to_string_lossy()).ok();
                format!(
                    "Consolidated working memory {} (bytes {} -> {}, nonzero {} -> {}).",
                    self.mem_path.display(),
                    before,
                    after,
                    before_nonzero,
                    after_nonzero
                )
            }
            "artifact" => {
                let cycles = parse_number_arg(args, 1).clamp(1, 3);
                let source = self.runs_dir.join(SOURCE_MEMORY_FILE);
                let mut context = ArtifactContext::new(self.runs_dir.clone(), source, true);
                let mut results = Vec::new();
                for _ in 0..cycles {
                    let report = context.cycle();
                    results.push(format!(
                        "cycle {} A={:.3} B={:.3} C={:.3} final={:.3} stage={} {}",
                        report.cycle,
                        report.a,
                        report.b,
                        report.c,
                        report.final_score,
                        report.stage,
                        if report.pass { "PASS" } else { "FAIL" }
                    ));
                }
                format!(
                    "Ran {} bounded artifact cycle(s) in {}. Total cycles {}, best {:.3}.\n{}\nArtifact memory: {}.",
                    cycles,
                    self.runs_dir.display(),
                    context.memory.cycles,
                    context.memory.best_score,
                    results.join("\n"),
                    self.runs_dir.join(ARTIFACT_MEMORY_FILE).display()
                )
            }
            "remember" => {
                let fact = args.trim();
                if fact.is_empty() {
                    String::from("Tell me what to remember: remember [fact].")
                } else {
                    self.chat.facts.push(fact.to_string());
                    format!("Stored in persistent chat memory: {}.", fact)
                }
            }
            "forget" => {
                let query = normalize(args);
                let before = self.chat.facts.len();
                self.chat
                    .facts
                    .retain(|fact| !normalize(fact).contains(&query));
                if self.chat.facts.len() < before {
                    format!("Forgot {} matching memories.", before - self.chat.facts.len())
                } else {
                    String::from("No matching memories were found.")
                }
            }
            "memory" => {
                if self.chat.facts.is_empty() {
                    String::from("No durable user memories yet. Use remember [fact].")
                } else {
                    let facts = self
                        .chat
                        .facts
                        .iter()
                        .enumerate()
                        .map(|(index, fact)| format!("  {}. {}", index + 1, fact))
                        .collect::<Vec<_>>()
                        .join("\n");
                    format!(
                        "Persistent user memories ({}):\n{}\nLast report: {}",
                        self.chat.facts.len(),
                        facts,
                        if self.chat.last_report.is_empty() {
                            "none"
                        } else {
                            &self.chat.last_report
                        }
                    )
                }
            }
            "history" => {
                let history = self
                    .chat
                    .turns
                    .iter()
                    .rev()
                    .take(6)
                    .rev()
                    .map(|turn| format!("{}: {}", turn.role, turn.text))
                    .collect::<Vec<_>>()
                    .join("\n");
                if history.is_empty() {
                    String::from("No conversation history yet.")
                } else {
                    format!("Recent history:\n{}", history)
                }
            }
            "reply" | "say" => args.trim().to_string(),
            _ => format!("Unknown tool \"{}\". {}", tool, self.call("tools", "")),
        }
    }
}

pub fn normalize(text: &str) -> String {
    text.trim()
        .to_lowercase()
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

fn json_field(text: &str, key: &str) -> Option<String> {
    let marker = format!("\"{}\"", key);
    let start = text.find(&marker)? + marker.len();
    let characters: Vec<char> = text[start..].chars().collect();
    let mut index = 0;
    while index < characters.len() && characters[index].is_whitespace() {
        index += 1;
    }
    if characters.get(index) != Some(&':') {
        return None;
    }
    index += 1;
    while index < characters.len() && characters[index].is_whitespace() {
        index += 1;
    }
    if characters.get(index) != Some(&'"') {
        return None;
    }
    index += 1;
    let mut value = String::new();
    while index < characters.len() {
        let character = characters[index];
        if character == '"' {
            break;
        }
        if character == '\\' {
            index += 1;
            let escaped = *characters.get(index)?;
            match escaped {
                'n' => value.push('\n'),
                't' => value.push('\t'),
                'r' => value.push('\r'),
                '"' => value.push('"'),
                '\\' => value.push('\\'),
                '/' => value.push('/'),
                'u' => {
                    if index + 4 < characters.len() {
                        let hex: String = characters[index + 1..index + 5].iter().collect();
                        if let Ok(code) = u32::from_str_radix(&hex, 16) {
                            if let Some(decoded) = char::from_u32(code) {
                                value.push(decoded);
                            }
                        }
                        index += 4;
                    }
                }
                other => value.push(other),
            }
        } else {
            value.push(character);
        }
        index += 1;
    }
    Some(value.trim().to_string())
}

fn parse_number_arg(args: &str, default: u64) -> u64 {
    let trimmed = args.trim();
    if let Ok(value) = trimmed.parse::<u64>() {
        return value;
    }
    let digits: String = trimmed
        .chars()
        .filter(|character| character.is_ascii_digit())
        .collect();
    digits.parse().unwrap_or(default)
}

pub fn parse_tool_call(text: &str) -> Option<(String, String)> {
    let tool = json_field(text, "tool")?.to_lowercase();
    if tool.is_empty() {
        return None;
    }
    let args = json_field(text, "args").unwrap_or_default();
    Some((tool, args))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalize_handles_accents() {
        assert_eq!(normalize("  Mémoire  "), "memoire");
    }

    #[test]
    fn chat_memory_roundtrip_loads_all_prefixes() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("chat_memory.txt");
        let memory = ChatMemory {
            turns: vec![
                Turn {
                    role: String::from("user"),
                    text: String::from("first\nline"),
                },
                Turn {
                    role: String::from("eva"),
                    text: String::from("second line"),
                },
            ],
            facts: vec![String::from("north star"), String::from("durable fact")],
            last_report: String::from("report v1"),
        };
        memory.save(&path);
        let loaded = ChatMemory::load(&path);
        assert_eq!(loaded.turns.len(), 2);
        assert_eq!(loaded.turns[0].role, "user");
        assert_eq!(loaded.turns[0].text, "first\nline");
        assert_eq!(loaded.turns[1].role, "eva");
        assert_eq!(loaded.turns[1].text, "second line");
        assert_eq!(loaded.facts, memory.facts);
        assert_eq!(loaded.last_report, "report v1");
    }

    #[test]
    fn parse_tool_call_reads_tool_and_args() {
        let parsed = parse_tool_call("{\"tool\":\"train\",\"args\":\"3\"}");
        assert_eq!(parsed, Some((String::from("train"), String::from("3"))));
    }

    #[test]
    fn parse_tool_call_reads_pretty_json() {
        let parsed =
            parse_tool_call("```json\n{\n  \"tool\": \"eval\",\n  \"args\": \"offset=5\"\n}\n```");
        assert_eq!(
            parsed,
            Some((String::from("eval"), String::from("offset=5")))
        );
    }

    #[test]
    fn parse_number_arg_extracts_offset() {
        assert_eq!(parse_number_arg("offset=5", 0), 5);
        assert_eq!(parse_number_arg("nonsense", 7), 7);
    }

    #[test]
    fn context_creates_and_uses_working_memory() {
        let directory = tempfile::tempdir().unwrap();
        let runs = directory.path().join("runs");
        let source = runs.join(SOURCE_MEMORY_FILE);
        fs::create_dir_all(&runs).unwrap();
        Memory::new().save(&source.to_string_lossy()).unwrap();
        let mut context = ToolContext::new(runs);
        assert!(context.mem_path.exists());
        assert!(context
            .call("remember", "the north star is adaptation")
            .contains("Stored"));
        assert!(context.call("memory", "").contains("adaptation"));
        assert!(context.call("state", "").contains("Working memory"));
    }

    #[test]
    fn artifact_tool_runs_bounded_cycles() {
        let directory = tempfile::tempdir().unwrap();
        let runs = directory.path().join("runs");
        fs::create_dir_all(&runs).unwrap();
        Memory::new()
            .save(&runs.join(SOURCE_MEMORY_FILE).to_string_lossy())
            .unwrap();
        let mut context = ToolContext::new(runs.clone());
        let reply = context.call("artifact", "1");
        assert!(reply.contains("Ran 1 bounded artifact cycle"));
        assert!(runs.join(ARTIFACT_MEMORY_FILE).exists());
        assert!(runs.join("eva_artifact_cycle_1.txt").exists());
    }
}
