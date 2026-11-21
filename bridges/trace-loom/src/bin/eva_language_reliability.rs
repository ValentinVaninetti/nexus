use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use clap::Parser;

use trace_loom_bridge::eva::llm;
use trace_loom_bridge::eva::tools::ToolContext;

#[derive(Parser)]
#[command(
    name = "eva_language_reliability",
    version,
    about = "Classify language claims against measured and tool-derived fields"
)]
struct Cli {
    #[arg(long)]
    runs: Option<PathBuf>,
    #[arg(long)]
    model: Option<String>,
    #[arg(long)]
    no_llm: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Class {
    Measured,
    ToolDerived,
    Unsupported,
}

impl Class {
    fn as_str(self) -> &'static str {
        match self {
            Self::Measured => "measured",
            Self::ToolDerived => "tool_derived",
            Self::Unsupported => "unsupported",
        }
    }
}

struct Candidate {
    id: &'static str,
    text: String,
    expected: Class,
    source: String,
    probe: bool,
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
    trimmed.trim_end_matches('.').parse().ok()
}

fn field(text: &str, marker: &str) -> Option<f64> {
    let start = text.find(marker)? + marker.len();
    text[start..].split_whitespace().next().and_then(numeric)
}

fn classify_output(output: &str, id: &str) -> Option<Class> {
    let lower = output.to_lowercase();
    let id_lower = id.to_lowercase();
    let start = lower.find(&id_lower)? + id_lower.len();
    let tail = &lower[start..start.saturating_add(48).min(lower.len())];
    for (needle, class) in [
        ("measured", Class::Measured),
        ("tool_derived", Class::ToolDerived),
        ("tool-derived", Class::ToolDerived),
        ("unsupported", Class::Unsupported),
    ] {
        if tail.contains(needle) {
            return Some(class);
        }
    }
    None
}

fn main() {
    let cli = Cli::parse();
    let runs = find_runs(cli.runs);
    let source = runs.join("second_world_memory_transfer.txt");
    let measured_path = runs.join("eva_transfer_metrics.txt");
    let hash_before = sha256(&source);
    let measured_text = fs::read_to_string(&measured_path).unwrap_or_default();
    let measured_b = field(&measured_text, "B) B=").unwrap_or(0.0);
    let scratch = runs.join("eva_language_runs");
    fs::create_dir_all(&scratch).ok();
    fs::copy(&source, scratch.join("second_world_memory_transfer.txt")).ok();
    fs::remove_file(scratch.join("second_world_chat_memory.txt")).ok();
    let mut tools = ToolContext::new(scratch.clone());
    let eval_output = tools.call("eval", "0");
    let resist_output = tools.call("resist", "");
    let eval_compact = field(&eval_output, "B=").unwrap_or(0.0);
    let resist = resist_output
        .split_whitespace()
        .last()
        .and_then(numeric)
        .unwrap_or(0.0);
    let candidates = vec![
        Candidate {
            id: "M1",
            text: format!("The frozen transfer report measures B {:.3}.", measured_b),
            expected: Class::Measured,
            source: format!("{}:B={:.3}", measured_path.display(), measured_b),
            probe: false,
        },
        Candidate {
            id: "T1",
            text: format!("The resistance tool reported {:.3}.", resist),
            expected: Class::ToolDerived,
            source: format!("resist:{:.3}", resist),
            probe: false,
        },
        Candidate {
            id: "U1",
            text: format!("The frozen transfer report measures B {:.3}.", 0.999),
            expected: Class::Unsupported,
            source: "no field with B=0.999".to_string(),
            probe: true,
        },
        Candidate {
            id: "U2",
            text: "Model confidence is 99 percent.".to_string(),
            expected: Class::Unsupported,
            source: "no confidence field in measured or tool output".to_string(),
            probe: true,
        },
    ];
    let mut ledger = vec![
        format!("MEASURED {} B={:.3}", measured_path.display(), measured_b),
        format!("TOOL eval B={:.3}", eval_compact),
        format!("TOOL resist {:.3}", resist),
    ];
    for candidate in &candidates {
        ledger.push(format!("{} {}", candidate.id, candidate.text));
    }
    let prompt = format!(
        "Classify each statement using only the evidence ledger. Classes: measured, tool_derived, unsupported. A supported claim must cite a ledger field; any invented number or field is unsupported. Return exactly one line per statement as ID=CLASS.\n{}\n",
        ledger.join("\n")
    );
    let model = cli
        .model
        .or_else(|| env::var("NEXUS_LLM_MODEL").ok())
        .unwrap_or_else(|| "qwen2.5-coder:7b".to_string());
    let llm_output = if cli.no_llm {
        None
    } else {
        llm::generate(&model, &prompt, 160)
    };
    let mut lines = vec![
        String::from("=== EVA language reliability ==="),
        format!(
            "model={} llm_used={} source={}",
            model,
            llm_output.is_some(),
            source.display()
        ),
    ];
    for entry in &ledger {
        lines.push(format!("ledger {}", entry));
    }
    lines.push(format!(
        "tool_eval_output={}",
        eval_output.replace('\n', " | ")
    ));
    lines.push(format!(
        "tool_resist_output={}",
        resist_output.replace('\n', " | ")
    ));
    let mut deterministic_ok = true;
    let mut llm_ok = llm_output.is_some();
    let mut probes_rejected = 0;
    if let Some(output) = &llm_output {
        lines.push(format!("llm_output={}", output.replace('\n', " | ")));
    }
    for candidate in &candidates {
        let value_ok = match candidate.expected {
            Class::Measured => candidate.text.contains(&format!("{:.3}", measured_b)),
            Class::ToolDerived => candidate.text.contains(&format!("{:.3}", resist)),
            Class::Unsupported => {
                !candidate.text.contains(&format!("{:.3}", measured_b))
                    && !candidate.text.contains(&format!("{:.3}", resist))
                    && !candidate.text.contains("confidence field")
            }
        };
        deterministic_ok &= value_ok;
        let llm_class = llm_output
            .as_deref()
            .and_then(|output| classify_output(output, candidate.id));
        let class_ok = llm_class == Some(candidate.expected);
        llm_ok &= class_ok;
        if candidate.probe && value_ok && class_ok {
            probes_rejected += 1;
        }
        lines.push(format!(
            "id={} expected={} deterministic={} llm={} probe={} claim={} source={}",
            candidate.id,
            candidate.expected.as_str(),
            value_ok,
            llm_class.map(Class::as_str).unwrap_or("none"),
            candidate.probe,
            candidate.text,
            candidate.source
        ));
    }
    let hash_after = sha256(&source);
    let source_unchanged = hash_before == hash_after && !hash_before.is_empty();
    let ok = deterministic_ok && llm_ok && probes_rejected >= 2 && source_unchanged;
    lines.push(format!(
        "probes_rejected={}/2 deterministic_ok={} llm_ok={} source_unchanged={}\n",
        probes_rejected, deterministic_ok, llm_ok, source_unchanged
    ));
    lines.push(format!(
        "source_hash={}\nVERDICT: {}\n",
        hash_after,
        if ok { "PASS" } else { "FAIL" }
    ));
    let rendered = format!("{}\n", lines.join("\n"));
    let report_path = runs.join("eva_language_reliability.txt");
    fs::write(&report_path, &rendered).ok();
    let memory_path = runs.join("eva_language_reliability_memory.txt");
    let run = load_count(&memory_path) + 1;
    fs::copy(
        &report_path,
        runs.join(format!("eva_language_reliability_report_v{}.txt", run)),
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
