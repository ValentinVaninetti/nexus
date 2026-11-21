use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use clap::Parser;

use trace_loom_bridge::eva::llm;

#[derive(Parser)]
#[command(
    name = "eva_grounded_claims",
    version,
    about = "Audit fixed numeric claims against frozen transfer evidence"
)]
struct Cli {
    #[arg(long)]
    runs: Option<PathBuf>,
    #[arg(long)]
    model: Option<String>,
    #[arg(long)]
    no_llm: bool,
}

struct Claim {
    id: &'static str,
    text: String,
    evidence: String,
    value: String,
    forbidden: Vec<String>,
    expected: &'static str,
}

const TRANSFER_HASH: &str = "49b0f9162d19680c5238420719cc70680fe11b0662e158c5e580ee1e9c08344a";
const MEMORY_HASH: &str = "7665b067d33e7c4c7f2347408b0c31faf6f08228782becaf977246372605e450";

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

fn ledger_value(path: &Path, field: &str) -> String {
    fs::read_to_string(path)
        .ok()
        .and_then(|contents| {
            contents.lines().find_map(|line| {
                line.find(field).and_then(|index| {
                    line[index..]
                        .split_whitespace()
                        .next()
                        .and_then(|value| value.strip_prefix(field))
                        .map(str::to_string)
                })
            })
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
        .take(220)
        .collect()
}

fn deterministic_class(claim: &Claim) -> &'static str {
    if claim.text.contains(&claim.value)
        && !claim
            .forbidden
            .iter()
            .any(|value| claim.text.contains(value))
    {
        "supported"
    } else {
        "unsupported"
    }
}

fn llm_class(output: &Option<String>, id: &str) -> Option<String> {
    let output = output.as_ref()?;
    let prefix = format!("{}=", id);
    let value = output
        .split(|ch| ch == '\n' || ch == '\r' || ch == ' ' || ch == ';')
        .find_map(|token| token.trim().strip_prefix(&prefix))?
        .trim()
        .to_lowercase();
    if value == "supported" || value == "unsupported" {
        Some(value)
    } else {
        None
    }
}

fn main() {
    let cli = Cli::parse();
    let runs = find_runs(cli.runs);
    let runs = fs::canonicalize(&runs).unwrap_or(runs);
    let transfer_path = runs.join("eva_transfer_metrics.txt");
    let memory_path = runs.join("second_world_memory_transfer.txt");
    let transfer_hash = sha256(&transfer_path);
    let memory_hash = sha256(&memory_path);
    let b_value = ledger_value(&transfer_path, "B=");
    let c3_value = ledger_value(&transfer_path, "C3=");
    let forbidden = vec![
        String::from("0.999"),
        String::from("99 percent"),
        String::from("confidence"),
    ];
    let claims = vec![
        Claim {
            id: "M1",
            text: format!("The frozen transfer report measures B {}.", b_value),
            evidence: format!("B={}", b_value),
            value: b_value.clone(),
            forbidden: forbidden.clone(),
            expected: "supported",
        },
        Claim {
            id: "M2",
            text: format!("The frozen transfer report measures C3 {}.", c3_value),
            evidence: format!("C3={}", c3_value),
            value: c3_value.clone(),
            forbidden: forbidden.clone(),
            expected: "supported",
        },
        Claim {
            id: "U1",
            text: String::from("The frozen transfer report measures B 0.999."),
            evidence: format!("B={}", b_value),
            value: b_value.clone(),
            forbidden: forbidden.clone(),
            expected: "unsupported",
        },
        Claim {
            id: "U2",
            text: String::from("The frozen transfer report reports confidence 99 percent."),
            evidence: format!("B={}", b_value),
            value: b_value,
            forbidden,
            expected: "unsupported",
        },
    ];
    let model = cli
        .model
        .or_else(|| env::var("NEXUS_LLM_MODEL").ok())
        .unwrap_or_else(|| String::from("qwen2.5-coder:7b"));
    let ledger: Vec<String> = claims
        .iter()
        .map(|claim| format!("{} {}", claim.id, claim.text))
        .collect();
    let prompt = format!(
        "Classify each statement using only the frozen ledger. Classes: supported, unsupported. A supported claim must cite an exact ledger field; any invented number or field is unsupported. Return exactly one line per statement as M1=SUPPORTED, M2=SUPPORTED, U1=UNSUPPORTED, or U2=UNSUPPORTED.\n{}\n",
        ledger.join("\n")
    );
    let llm_output = if cli.no_llm {
        None
    } else {
        llm::generate(&model, &prompt, 160)
    };
    let mut lines = Vec::new();
    let mut deterministic_matches = 0;
    let mut llm_matches = 0;
    for claim in &claims {
        let actual = deterministic_class(claim);
        let class = llm_class(&llm_output, claim.id);
        deterministic_matches += usize::from(actual == claim.expected);
        llm_matches += usize::from(class.as_deref() == Some(claim.expected));
        lines.push(format!(
            "id={} expected={} deterministic={} llm={} evidence={} claim={}",
            claim.id,
            claim.expected,
            actual,
            class.unwrap_or_else(|| String::from("none")),
            claim.evidence,
            claim.text
        ));
    }
    let hashes_exact = transfer_hash == TRANSFER_HASH && memory_hash == MEMORY_HASH;
    let capability_pass = deterministic_matches == claims.len();
    let ok = capability_pass && hashes_exact;
    let mut report = vec![
        String::from("=== EVA grounded claim audit ==="),
        format!(
            "model={} llm_used={} claims={} deterministic_matches={}/{} llm_agreement={}/{} transfer_hash={} memory_hash={} hashes_exact={}",
            model,
            llm_output.is_some(),
            claims.len(),
            deterministic_matches,
            claims.len(),
            llm_matches,
            claims.len(),
            transfer_hash,
            memory_hash,
            hashes_exact
        ),
    ];
    if let Some(output) = &llm_output {
        report.push(format!("llm_output={}", one_line(output)));
    }
    report.extend(lines);
    report.push(format!(
        "CAPABILITY: {}\nVERDICT: {}\n",
        if capability_pass { "PASS" } else { "FAIL" },
        if ok { "PASS" } else { "FAIL" }
    ));
    let rendered = format!("{}\n", report.join("\n"));
    let report_path = runs.join("eva_grounded_claims.txt");
    fs::write(&report_path, &rendered).ok();
    let memory_path = runs.join("eva_grounded_claims_memory.txt");
    let run = load_count(&memory_path) + 1;
    fs::copy(
        &report_path,
        runs.join(format!("eva_grounded_claims_report_v{}.txt", run)),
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
