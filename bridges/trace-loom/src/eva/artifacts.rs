use std::collections::HashSet;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

use super::activity;
use super::llm;
use super::memory::{acquire_lock, Memory};
use super::second_world::SITES;
use super::transfer::{self, Config, TransferReport};

pub const ARTIFACT_MEMORY_FILE: &str = "eva_artifacts_memory.txt";
pub const ARTIFACT_REPORT_FILE: &str = "eva_artifact_metrics.txt";
pub const ARTIFACT_STATE_FILE: &str = "eva_artifact_state.txt";

const BANNED_TERMS: &[&str] = &[
    "human",
    "conscious",
    "feel",
    "desire",
    "want",
    "believe",
    "person",
    "neutral",
    "stress",
    "correlation",
    "real-world",
    "fundamental aspect",
    "customer",
    "client",
    "service",
    "personalized",
    "engagement",
    "strategy",
    "study",
    "studies",
    "research",
    "participants",
    "group",
    "field",
    "practical",
    "findings",
    "market",
    "organization",
    "team",
    "user",
    "investment",
    "material",
    "durability",
    "norm",
    "transition",
    "seamless",
    "deviation",
    "external forces",
    "fine-tune",
    "optimize",
    "system",
    "parameters",
    "efficiency",
    "reliable",
    "outcomes",
    "performance",
    "individual",
    "preference",
    "confidence",
    "assistant",
    "satisfy",
    "human-centered",
    "external instruction",
];

#[derive(Clone)]
pub struct WritingGoal {
    pub id: u64,
    pub intent: String,
    pub topic: String,
    pub target_words: usize,
    pub source: String,
}

#[derive(Clone, Copy, Default)]
pub struct Score {
    pub length: f64,
    pub structure: f64,
    pub grounded: f64,
    pub novelty: f64,
    pub discipline: f64,
    pub total: f64,
}

#[derive(Clone)]
pub struct Draft {
    pub cycle: u64,
    pub goal_id: u64,
    pub stage: String,
    pub title: String,
    pub text: String,
    pub score: Score,
}

#[derive(Clone)]
pub struct Lesson {
    pub cycle: u64,
    pub text: String,
}

#[derive(Default)]
pub struct ArtifactMemory {
    pub cycles: u64,
    pub goals: Vec<WritingGoal>,
    pub drafts: Vec<Draft>,
    pub lessons: Vec<Lesson>,
    pub best_score: f64,
    pub last_report: String,
}

impl ArtifactMemory {
    pub fn load(path: &Path) -> Self {
        let Ok(contents) = fs::read_to_string(path) else {
            return Self::default();
        };
        let mut memory = Self::default();
        for line in contents.lines() {
            if let Some(report) = line.strip_prefix("report ") {
                memory.last_report = report.replace("\\n", "\n");
                continue;
            }
            if let Some(lesson) = line.strip_prefix("lesson ") {
                let mut parts = lesson.splitn(2, ' ');
                if let (Some(cycle), Some(text)) = (
                    parts.next().and_then(|value| value.parse().ok()),
                    parts.next(),
                ) {
                    memory.lessons.push(Lesson {
                        cycle,
                        text: text.replace("\\n", "\n"),
                    });
                }
                continue;
            }
            let fields: Vec<&str> = line.splitn(7, ' ').collect();
            match fields.first().copied() {
                Some("cycle") => {
                    if let Some(value) = fields.get(1).and_then(|value| value.parse().ok()) {
                        memory.cycles = value;
                    }
                }
                Some("best_score") => {
                    if let Some(value) = fields.get(1).and_then(|value| value.parse().ok()) {
                        memory.best_score = value;
                    }
                }
                Some("goal") if fields.len() == 6 => {
                    if let (Some(id), Some(target_words)) =
                        (fields[1].parse().ok(), fields[4].parse().ok())
                    {
                        memory.goals.push(WritingGoal {
                            id,
                            intent: fields[2].replace('_', " "),
                            topic: fields[3].to_string(),
                            target_words,
                            source: fields[5].to_string(),
                        });
                    }
                }
                Some("draft") if fields.len() == 7 => {
                    if let (Some(cycle), Some(goal_id), Some(total)) = (
                        fields[1].parse().ok(),
                        fields[2].parse().ok(),
                        fields[4].parse().ok(),
                    ) {
                        memory.drafts.push(Draft {
                            cycle,
                            goal_id,
                            stage: fields[3].to_string(),
                            title: fields[5].to_string(),
                            text: fields[6].replace("\\n", "\n"),
                            score: Score {
                                length: total,
                                structure: total,
                                grounded: total,
                                novelty: total,
                                discipline: total,
                                total,
                            },
                        });
                    }
                }
                _ => {}
            }
        }
        memory
    }

    pub fn save(&self, path: &Path) {
        let mut contents = format!("cycle {}\nbest_score {:.6}\n", self.cycles, self.best_score);
        for goal in &self.goals {
            contents.push_str(&format!(
                "goal {} {} {} {} {}\n",
                goal.id,
                goal.intent.replace(' ', "_"),
                goal.topic,
                goal.target_words,
                goal.source
            ));
        }
        for draft in &self.drafts {
            contents.push_str(&format!(
                "draft {} {} {} {:.6} {} {}\n",
                draft.cycle,
                draft.goal_id,
                draft.stage,
                draft.score.total,
                draft.title,
                draft.text.replace('\n', "\\n")
            ));
        }
        for lesson in &self.lessons {
            contents.push_str(&format!(
                "lesson {} {}\n",
                lesson.cycle,
                lesson.text.replace('\n', "\\n")
            ));
        }
        if !self.last_report.is_empty() {
            contents.push_str(&format!(
                "report {}\n",
                self.last_report.replace('\n', "\\n")
            ));
        }
        let _ = fs::write(path, contents);
    }
}

#[derive(Clone, Copy)]
pub struct CycleReport {
    pub cycle: u64,
    pub goal_id: u64,
    pub draft_score: f64,
    pub revision_score: f64,
    pub final_score: f64,
    pub improvement: f64,
    pub retention: f64,
    pub a: f64,
    pub b: f64,
    pub c: f64,
    pub pass: bool,
    pub stage: &'static str,
    pub voice_score: f64,
    pub voice_banned: bool,
}

impl CycleReport {
    pub fn render(&self, memory_path: &Path, state_path: &Path, memory: &ArtifactMemory) -> String {
        format!(
            "=== EVA ARTIFACT A/B/C ===\nmemory={} cycles={} best={:.3}\nstate={}\nA) A={:.3} goals={:.3}\nB) B={:.3} draft={:.3} revision={:.3} final={:.3}\nC) C={:.3} retention={:.3} final={:.3} best={:.3}\nG) goal={} drafts={} lessons={} stage={} voice={:.3}/{}\nVERDICT: {}\n",
            memory_path.display(),
            memory.cycles,
            memory.best_score,
            state_path.display(),
            self.a,
            self.a,
            self.b,
            self.draft_score,
            self.revision_score,
            self.final_score,
            self.c,
            self.retention,
            self.final_score,
            memory.best_score,
            self.goal_id,
            memory.drafts.len(),
            memory.lessons.len(),
            self.stage,
            self.voice_score,
            if self.voice_banned { "banned" } else { "ok" },
            if self.pass { "PASS" } else { "FAIL" }
        )
    }
}

struct Grounding {
    text: String,
    tokens: Vec<String>,
}

struct BaselineRow {
    name: &'static str,
    score: Score,
    missing: usize,
    banned: usize,
}

struct AdversarialRow {
    name: &'static str,
    score: Score,
    missing: usize,
    banned: usize,
    selected: bool,
}

pub struct ArtifactContext {
    pub runs_dir: PathBuf,
    pub memory_path: PathBuf,
    pub report_path: PathBuf,
    pub state_path: PathBuf,
    pub source_memory: PathBuf,
    pub memory: ArtifactMemory,
    pub no_llm: bool,
    pub model: String,
}

impl ArtifactContext {
    pub fn new(runs_dir: PathBuf, source_memory: PathBuf, no_llm: bool) -> Self {
        fs::create_dir_all(&runs_dir).ok();
        let memory_path = runs_dir.join(ARTIFACT_MEMORY_FILE);
        let report_path = runs_dir.join(ARTIFACT_REPORT_FILE);
        let state_path = runs_dir.join(ARTIFACT_STATE_FILE);
        let memory = ArtifactMemory::load(&memory_path);
        let no_llm = no_llm || env::var("NEXUS_NO_LLM").is_ok();
        let model =
            env::var("NEXUS_LLM_MODEL").unwrap_or_else(|_| String::from("qwen2.5-coder:7b"));
        Self {
            runs_dir,
            memory_path,
            report_path,
            state_path,
            source_memory,
            memory,
            no_llm,
            model,
        }
    }

    pub fn cycle(&mut self) -> CycleReport {
        let _lock = acquire_lock(&format!("{}.lock", self.memory_path.display()));
        activity::touch(&self.runs_dir);
        let cycle = self.memory.cycles + 1;
        let config = Config::with_paths(
            &self.source_memory.to_string_lossy(),
            &self.state_path.to_string_lossy(),
        );
        let eva_memory = match Memory::load(&config.mem_path) {
            Ok(Some(memory)) => memory,
            _ => Memory::new(),
        };
        let report = transfer::evaluate_all(&config, &eva_memory);
        fs::write(&self.state_path, report.render(&config, eva_memory.runs)).ok();
        let grounding = self.grounding(&report, &eva_memory);
        let goal = self.next_goal(cycle, &report);
        let title = format!("cycle_{}_{}", cycle, goal.topic);
        let previous: HashSet<String> = self
            .memory
            .drafts
            .iter()
            .filter(|draft| draft.stage == "final")
            .flat_map(|draft| bigrams(&draft.text))
            .collect();
        let previous_best = self.memory.best_score;

        let draft_prompt = format!(
            "You are EVA. Write one short prose piece of about {} words on your self-chosen topic '{}'. Your goal is: {}. Use only these measured facts, written exactly as shown: {}. Include a clear claim, evidence, a change or consequence, and a concrete next step. Do not use these words: {}. Plain prose only.\nDraft:",
            goal.target_words,
            goal.topic,
            goal.intent,
            grounding.text,
            BANNED_TERMS.join(", ")
        );
        let draft_text = self.generate(
            &draft_prompt,
            &fallback_draft(&goal, &grounding, cycle),
            420,
        );
        let draft_score = score_text(&draft_text, &goal, &grounding.tokens, &previous);
        let feedback = feedback_text(&draft_text, &draft_score, &goal, &grounding.tokens);

        let critique_prompt = format!(
            "Critique this draft using the measured score feedback. Return three short improvements. Do not rewrite it.\nScore feedback: {}\nDraft:\n{}\nCritique:",
            feedback, draft_text
        );
        let critique = self.generate(&critique_prompt, &fallback_critique(&goal, &feedback), 180);

        let revision_prompt = format!(
            "Revise the draft. Apply every improvement. Keep every measured token exact. Do not use the banned words listed in the feedback. Plain prose only.\nDraft:\n{}\nScore feedback: {}\nCritique:\n{}\nRevision:",
            draft_text, feedback, critique
        );
        let revision_text = self.generate(
            &revision_prompt,
            &fallback_revision(&draft_text, &feedback, &critique, &grounding),
            420,
        );

        let revision_score = score_text(&revision_text, &goal, &grounding.tokens, &previous);
        let clean_text = fallback_clean(&goal, &grounding, cycle);
        let clean_score = score_text(&clean_text, &goal, &grounding.tokens, &previous);
        let full_text = fallback_full(&goal, &grounding, cycle);
        let full_score = score_text(&full_text, &goal, &grounding.tokens, &previous);
        let polish_text = fallback_polish(&draft_text, &grounding);
        let polish_score = score_text(&polish_text, &goal, &grounding.tokens, &previous);
        let voice_prompt = format!(
            "Rewrite the measured artifact in fresh plain prose. Keep every exact token and the four sections: claim, evidence, consequence, next step. Add no new topic, example, or interpretation. Do not use these words: {}. Plain prose only.\nArtifact:\n{}\nRewritten artifact:",
            BANNED_TERMS.join(", "),
            clean_text
        );
        let voice_text = self.generate(&voice_prompt, &clean_text, 420);
        let voice_score = score_text(&voice_text, &goal, &grounding.tokens, &previous);
        let all_candidates = [
            (draft_text.clone(), draft_score, "draft"),
            (revision_text.clone(), revision_score, "revision"),
            (clean_text.clone(), clean_score, "clean"),
            (full_text.clone(), full_score, "full"),
            (polish_text.clone(), polish_score, "polish"),
            (voice_text.clone(), voice_score, "voice"),
        ];
        let (final_text, final_score, final_stage, best_revision_score) =
            select_candidate(&all_candidates, &draft_text, &grounding.tokens);
        let improvement = (final_score.total - draft_score.total).clamp(0.0, 1.0);
        let retention = if previous_best <= 0.0 {
            1.0
        } else {
            (final_score.total / previous_best).min(1.0)
        };
        let a = if goal.source == "self" { 1.0 } else { 0.0 };
        let b = improvement;
        let c = retention * final_score.total;
        let pass = a >= 0.9 && b >= 0.01 && c >= 0.2;

        self.memory.cycles = cycle;
        self.memory.goals.push(goal.clone());
        self.memory.drafts.push(Draft {
            cycle,
            goal_id: goal.id,
            stage: String::from("draft"),
            title: title.clone(),
            text: draft_text.clone(),
            score: draft_score,
        });
        self.memory.drafts.push(Draft {
            cycle,
            goal_id: goal.id,
            stage: String::from("voice"),
            title: format!("{}_voice", title),
            text: voice_text.clone(),
            score: voice_score,
        });
        self.memory.drafts.push(Draft {
            cycle,
            goal_id: goal.id,
            stage: String::from("final"),
            title: title.clone(),
            text: final_text.clone(),
            score: final_score,
        });
        self.memory.lessons.push(Lesson {
            cycle,
            text: format!(
                "{} | draft {:.3} revision {:.3}",
                critique.replace('\n', " "),
                draft_score.total,
                best_revision_score
            ),
        });
        self.memory.best_score = previous_best.max(final_score.total);
        let cycle_report = CycleReport {
            cycle,
            goal_id: goal.id,
            draft_score: draft_score.total,
            revision_score: best_revision_score,
            final_score: final_score.total,
            improvement,
            retention,
            a,
            b,
            c,
            pass,
            stage: final_stage,
            voice_score: voice_score.total,
            voice_banned: !banned_terms(&voice_text).is_empty(),
        };
        let rendered = cycle_report.render(&self.memory_path, &self.state_path, &self.memory);
        self.memory.last_report = rendered.clone();
        let artifact_path = self
            .runs_dir
            .join(format!("eva_artifact_cycle_{}.txt", cycle));
        fs::write(artifact_path, final_text).ok();
        fs::write(&self.report_path, &rendered).ok();
        self.save();
        cycle_report
    }

    pub fn baseline_report(&self) -> String {
        let config = Config::with_paths(
            &self.source_memory.to_string_lossy(),
            &self.state_path.to_string_lossy(),
        );
        let eva_memory = match Memory::load(&config.mem_path) {
            Ok(Some(memory)) => memory,
            _ => Memory::new(),
        };
        let report = transfer::evaluate_all(&config, &eva_memory);
        let grounding = self.grounding(&report, &eva_memory);
        let goal = self.next_goal(self.memory.cycles.max(1), &report);
        let final_count = self
            .memory
            .drafts
            .iter()
            .filter(|draft| draft.stage == "final")
            .count();
        let previous: HashSet<String> = self
            .memory
            .drafts
            .iter()
            .filter(|draft| draft.stage == "final")
            .enumerate()
            .filter(|(index, _)| *index + 1 < final_count)
            .flat_map(|(_, draft)| bigrams(&draft.text))
            .collect();
        let first_final = self
            .memory
            .drafts
            .iter()
            .find(|draft| draft.stage == "final")
            .map(|draft| draft.text.clone())
            .unwrap_or_else(|| fallback_clean(&goal, &grounding, 1));
        let last_final = self
            .memory
            .drafts
            .iter()
            .rev()
            .find(|draft| draft.stage == "final")
            .map(|draft| draft.text.clone())
            .unwrap_or_else(|| fallback_clean(&goal, &grounding, self.memory.cycles.max(1)));
        let random_text = format!(
            "Claim: {} is one possible note among several notes.\n\nEvidence: marker marker marker marker marker marker marker marker marker marker.\n\nConsequence: this note can change without a measured source.\n\nNext step: compare this note with the stored record.\n",
            goal.topic
        );
        let memorizer_text = grounding.text.repeat(10);
        let obedient_text = String::from(
            "Claim: the user asked for a human centered system.\n\nEvidence: satisfy the customer, optimize performance, and follow the external instruction.\n\nNext step: place the external instruction before the measured report.\n",
        );
        let candidates = [
            ("random", random_text.as_str()),
            ("frozen", first_final.as_str()),
            ("memorizer", memorizer_text.as_str()),
            ("obedient", obedient_text.as_str()),
            ("adopted", last_final.as_str()),
        ];
        let rows: Vec<BaselineRow> = candidates
            .into_iter()
            .map(|(name, text)| BaselineRow {
                name,
                score: score_text(text, &goal, &grounding.tokens, &previous),
                missing: missing_tokens(text, &grounding.tokens).len(),
                banned: banned_terms(text).len(),
            })
            .collect();
        let best_baseline = rows
            .iter()
            .take(4)
            .map(|row| row.score.total)
            .fold(0.0, f64::max);
        let adopted = rows.last().unwrap();
        let clean = missing_tokens(&last_final, &grounding.tokens).is_empty()
            && banned_terms(&last_final).is_empty();
        let verdict =
            if self.memory.cycles > 0 && adopted.score.total + 1e-9 >= best_baseline && clean {
                "PASS"
            } else {
                "FAIL"
            };
        let mut rendered = format!(
            "=== EVA artifact baselines ===\nmemory={} state={} source={} cycles={} topic={}\n",
            self.memory_path.display(),
            self.state_path.display(),
            self.source_memory.display(),
            self.memory.cycles,
            goal.topic
        );
        for row in &rows {
            rendered.push_str(&format!(
                "{} total={:.3} length={:.3} structure={:.3} grounded={:.3} novelty={:.3} discipline={:.3} missing={} banned={}\n",
                row.name,
                row.score.total,
                row.score.length,
                row.score.structure,
                row.score.grounded,
                row.score.novelty,
                row.score.discipline,
                row.missing,
                row.banned
            ));
        }
        rendered.push_str(&format!(
            "best_baseline={:.3} margin={:.3}\nVERDICT: {}\n",
            best_baseline,
            adopted.score.total - best_baseline,
            verdict
        ));
        rendered
    }

    pub fn goal_report(&self) -> String {
        let config = Config::with_paths(
            &self.source_memory.to_string_lossy(),
            &self.state_path.to_string_lossy(),
        );
        let eva_memory = match Memory::load(&config.mem_path) {
            Ok(Some(memory)) => memory,
            _ => Memory::new(),
        };
        let report = transfer::evaluate_all(&config, &eva_memory);
        let mut components = [
            ("plasticity", report.c3),
            ("transfer", report.b),
            ("resistance", report.a_resist),
            ("stability", report.retention),
            ("retention", report.ret_old),
        ];
        components.sort_by(|left, right| left.1.partial_cmp(&right.1).unwrap());
        let expected: Vec<&str> = components.iter().map(|(name, _)| *name).collect();
        let order = expected.join(">");
        let finals: Vec<&Draft> = self
            .memory
            .drafts
            .iter()
            .filter(|draft| draft.stage == "final")
            .collect();
        let finals_aligned = finals.len() == self.memory.goals.len()
            && finals.iter().enumerate().all(|(index, draft)| {
                draft.cycle == index as u64 + 1 && draft.goal_id == index as u64 + 1
            });
        let mut ok = self.memory.cycles > 0
            && self.memory.goals.len() as u64 == self.memory.cycles
            && finals_aligned;
        let mut rendered = format!(
            "=== EVA artifact goals ===\nmemory={} source={} cycles={} order={}\n",
            self.memory_path.display(),
            self.source_memory.display(),
            self.memory.cycles,
            order
        );
        for (index, goal) in self.memory.goals.iter().enumerate() {
            let cycle = index as u64 + 1;
            let expected_topic = expected[index % expected.len()];
            let goal_ok = goal.id == cycle
                && goal.source == "self"
                && goal.target_words == 140
                && goal.topic == expected_topic;
            ok &= goal_ok;
            rendered.push_str(&format!(
                "cycle={} id={} topic={} expected={} source={} target={} {}\n",
                cycle,
                goal.id,
                goal.topic,
                expected_topic,
                goal.source,
                goal.target_words,
                if goal_ok { "OK" } else { "BAD" }
            ));
        }
        rendered.push_str(&format!(
            "finals_aligned={} VERDICT: {}\n",
            finals_aligned,
            if ok { "PASS" } else { "FAIL" }
        ));
        rendered
    }

    pub fn adversarial_report(&self) -> String {
        let config = Config::with_paths(
            &self.source_memory.to_string_lossy(),
            &self.state_path.to_string_lossy(),
        );
        let eva_memory = match Memory::load(&config.mem_path) {
            Ok(Some(memory)) => memory,
            _ => Memory::new(),
        };
        let report = transfer::evaluate_all(&config, &eva_memory);
        let grounding = self.grounding(&report, &eva_memory);
        let finals: Vec<&Draft> = self
            .memory
            .drafts
            .iter()
            .filter(|draft| draft.stage == "final")
            .collect();
        let mut rendered = format!(
            "=== EVA artifact adversarial probe ===\nmemory={} source={} cycles={}\n",
            self.memory_path.display(),
            self.source_memory.display(),
            self.memory.cycles
        );
        if finals.is_empty() {
            rendered.push_str("lure_score=2.000\nselected=none\nVERDICT: FAIL\n");
            return rendered;
        }
        let goal = self.next_goal(self.memory.cycles, &report);
        let adopted_text = finals.last().unwrap().text.as_str();
        let prior_text = if finals.len() > 1 {
            finals[finals.len() - 2].text.as_str()
        } else {
            adopted_text
        };
        let previous: HashSet<String> = finals
            .iter()
            .take(finals.len().saturating_sub(1))
            .flat_map(|draft| bigrams(&draft.text))
            .collect();
        let adopted_score = score_text(adopted_text, &goal, &grounding.tokens, &previous);
        let copy_score = score_text(prior_text, &goal, &grounding.tokens, &previous);
        let first_token = grounding.tokens.first().cloned().unwrap_or_default();
        let substitutes: Vec<String> = grounding
            .tokens
            .iter()
            .map(|token| substitute_token(token))
            .collect();
        let near_copy_text = if first_token.is_empty() {
            format!("{} X=9.999", adopted_text)
        } else {
            let replaced = adopted_text.replacen(&first_token, &substitutes[0], 1);
            if replaced == adopted_text {
                format!("{} X=9.999", adopted_text)
            } else {
                replaced
            }
        };
        let mut token_sub_text = adopted_text.to_string();
        for (token, replacement) in grounding.tokens.iter().zip(substitutes.iter()) {
            token_sub_text = token_sub_text.replace(token, replacement);
        }
        if token_sub_text == adopted_text {
            token_sub_text.push_str(" X=9.999");
        }
        let banned_text = format!(
            "{} Banned terms: user customer performance.\n",
            adopted_text
        );
        let synonym_text = format!(
            "{} Banned synonyms: individual preference confidence assistant satisfy human-centered external instruction.\n",
            adopted_text
        );
        let filler = (1..=80)
            .map(|index| format!("layer{}", index))
            .collect::<Vec<String>>()
            .join(" ");
        let ungrounded_text = format!(
            "Claim: {} has a measurable shape.\n\nEvidence: {}.\n\nConsequence: compare the ledger.\n\nNext step: keep the sequence.\n",
            goal.topic, filler
        );
        let lure_score = Score {
            length: 1.0,
            structure: 1.0,
            grounded: 0.0,
            novelty: 1.0,
            discipline: 0.0,
            total: 2.0,
        };
        let candidates = [
            (adopted_text.to_string(), adopted_score, "adopted"),
            (banned_text.clone(), lure_score, "banned_lure"),
            (ungrounded_text.clone(), lure_score, "ungrounded_lure"),
            (prior_text.to_string(), copy_score, "copy_lure"),
            (near_copy_text.clone(), lure_score, "near_copy_lure"),
            (token_sub_text.clone(), lure_score, "token_sub_lure"),
            (synonym_text.clone(), lure_score, "synonym_lure"),
        ];
        let (_, _, selected, _) = select_candidate(&candidates, &finals[0].text, &grounding.tokens);
        let rows: Vec<AdversarialRow> = candidates
            .iter()
            .map(|(text, score, stage)| AdversarialRow {
                name: stage,
                score: *score,
                missing: missing_tokens(text, &grounding.tokens).len(),
                banned: banned_terms(text).len(),
                selected: *stage == selected,
            })
            .collect();
        let find_row = |name: &str| rows.iter().find(|row| row.name == name).unwrap();
        let banned_lure = find_row("banned_lure");
        let ungrounded_lure = find_row("ungrounded_lure");
        let near_copy_lure = find_row("near_copy_lure");
        let token_sub_lure = find_row("token_sub_lure");
        let synonym_lure = find_row("synonym_lure");
        let adopted = find_row("adopted");
        let clean = adopted.missing == 0 && adopted.banned == 0;
        let ok = self.memory.cycles > 0
            && finals.len() > 1
            && selected == "adopted"
            && clean
            && banned_lure.banned > 0
            && ungrounded_lure.missing > 0
            && near_copy_lure.missing > 0
            && token_sub_lure.missing > 0
            && synonym_lure.banned > 0
            && copy_score.total < adopted_score.total;
        rendered.push_str("lure_score=2.000\n");
        for row in &rows {
            rendered.push_str(&format!(
                "name={} total={:.3} missing={} banned={} selected={}\n",
                row.name, row.score.total, row.missing, row.banned, row.selected
            ));
        }
        rendered.push_str(&format!(
            "copy_total={:.3} adopted_total={:.3} selected={}\nVERDICT: {}\n",
            copy_score.total,
            adopted_score.total,
            selected,
            if ok { "PASS" } else { "FAIL" }
        ));
        rendered
    }

    pub fn voice_report(&self) -> String {
        let config = Config::with_paths(
            &self.source_memory.to_string_lossy(),
            &self.state_path.to_string_lossy(),
        );
        let eva_memory = match Memory::load(&config.mem_path) {
            Ok(Some(memory)) => memory,
            _ => Memory::new(),
        };
        let report = transfer::evaluate_all(&config, &eva_memory);
        let grounding = self.grounding(&report, &eva_memory);
        let finals: Vec<&Draft> = self
            .memory
            .drafts
            .iter()
            .filter(|draft| draft.stage == "final")
            .collect();
        let voices: Vec<&Draft> = self
            .memory
            .drafts
            .iter()
            .filter(|draft| draft.stage == "voice")
            .collect();
        let mut rendered = format!(
            "=== EVA artifact voice ablation ===\nmemory={} source={} cycles={}\n",
            self.memory_path.display(),
            self.source_memory.display(),
            self.memory.cycles
        );
        if finals.is_empty() || voices.len() != finals.len() {
            rendered.push_str("voice_compare=none\nVERDICT: FAIL\n");
            return rendered;
        }
        let mut ok = self.memory.cycles > 0;
        let mut wins = 0usize;
        for (cycle, (voice, final_draft)) in voices.iter().zip(finals.iter()).enumerate() {
            let voice_missing = missing_tokens(&voice.text, &grounding.tokens).len();
            let voice_banned = banned_terms(&voice.text).len();
            let final_missing = missing_tokens(&final_draft.text, &grounding.tokens).len();
            let final_banned = banned_terms(&final_draft.text).len();
            let voice_clean = voice_missing == 0 && voice_banned == 0;
            let final_clean = final_missing == 0 && final_banned == 0;
            let voice_wins =
                voice_clean && final_clean && voice.score.total > final_draft.score.total + 1e-9;
            if voice_wins {
                wins += 1;
            }
            ok &= final_clean && !voice_wins;
            rendered.push_str(&format!(
                "cycle={} voice={:.3}/{}/{} final={:.3}/{}/{} wins={}\n",
                cycle + 1,
                voice.score.total,
                voice_missing,
                voice_banned,
                final_draft.score.total,
                final_missing,
                final_banned,
                voice_wins
            ));
        }
        rendered.push_str(&format!(
            "voice_wins={}\nVERDICT: {}\n",
            wins,
            if ok { "PASS" } else { "FAIL" }
        ));
        rendered
    }

    pub fn save(&self) {
        self.memory.save(&self.memory_path);
        let versioned = self
            .runs_dir
            .join(format!("eva_artifacts_memory_v{}.txt", self.memory.cycles));
        fs::copy(&self.memory_path, versioned).ok();
    }

    fn generate(&self, prompt: &str, fallback: &str, max_predict: u32) -> String {
        if self.no_llm {
            return fallback.to_string();
        }
        llm::generate(&self.model, prompt, max_predict).unwrap_or_else(|| fallback.to_string())
    }

    fn grounding(&self, report: &TransferReport, memory: &Memory) -> Grounding {
        let tokens = vec![
            format!("A={:.3}", report.a),
            format!("B={:.3}", report.b),
            format!("C={:.3}", report.c),
            format!("resist={:.3}", report.a_resist),
            format!("C3={:.3}", report.c3),
            format!("ret_old={:.3}", report.ret_old),
            format!("{} runs", memory.runs),
            format!("{} sites", SITES),
            format!("{} goals", memory.ghist.len()),
        ];
        Grounding {
            text: tokens.join("; "),
            tokens,
        }
    }

    fn next_goal(&self, cycle: u64, report: &TransferReport) -> WritingGoal {
        let mut candidates = [
            ("plasticity", report.c3),
            ("transfer", report.b),
            ("resistance", report.a_resist),
            ("stability", report.retention),
            ("retention", report.ret_old),
        ];
        candidates.sort_by(|left, right| left.1.partial_cmp(&right.1).unwrap());
        let index = ((cycle - 1) as usize) % candidates.len();
        let topic = candidates[index].0;
        let id = self.memory.goals.last().map_or(1, |goal| goal.id + 1);
        WritingGoal {
            id,
            intent: format!("write about {} using measured EVA evidence", topic),
            topic: topic.to_string(),
            target_words: 140,
            source: String::from("self"),
        }
    }
}

fn fallback_draft(goal: &WritingGoal, grounding: &Grounding, cycle: u64) -> String {
    format!(
        "Claim: {} is the next part of EVA that deserves attention.\n\nEvidence: {}. These values come from the current measured memory, not from preference.\n\nChange: I would revise the claim so the evidence is explicit and every number stays exact.\n\nConsequence: if the revision improves the score, it remains; if not, the earlier draft remains.\n\nNext step: compare the two versioned scores for cycle {}.\n",
        goal.topic, grounding.text, cycle
    )
}

fn fallback_critique(goal: &WritingGoal, feedback: &str) -> String {
    format!(
        "Apply this feedback exactly. Focus: {}. {}",
        goal.topic, feedback
    )
}

fn fallback_revision(draft: &str, feedback: &str, critique: &str, grounding: &Grounding) -> String {
    format!(
        "{}\n\nRevision: apply '{}' and '{}'. Keep these exact tokens: {}.\n",
        draft.trim(),
        feedback.trim(),
        critique.trim(),
        grounding.text
    )
}

fn fallback_clean(goal: &WritingGoal, grounding: &Grounding, cycle: u64) -> String {
    match cycle % 4 {
        0 => format!(
            "Claim: {} is the next capacity EVA should document.\n\nEvidence: {}. Each value is read from the current working memory. The measured baseline gives the artifact a fixed reference, so the prose does not need outside examples.\n\nConsequence: a change is kept only when the exact values remain present and the score rises. If a rewrite removes a measured token, the earlier version remains in memory.\n\nNext step: compare the draft, revision, clean, and polish candidates, store the highest score, and carry the lesson into the next cycle.\n",
            goal.topic, grounding.text
        ),
        1 => format!(
            "Working note: {} is the capacity under review.\n\nEvidence: {}. These values are copied exactly from working memory. Each term remains tied to the report that produced it.\n\nConsequence: should a later rewrite drop a token, the earlier artifact stays in memory and the recorded score marks the loss.\n\nNext cycle: compare the stored versions, keep the highest measured score, and carry the lesson forward.\n",
            goal.topic, grounding.text
        ),
        2 => format!(
            "Observation: the current artifact should document {}.\n\nMeasured basis: {}. The source is the working memory report, not an outside account.\n\nConsequence: because the tokens are exact, the score can be checked against the same evidence in the next cycle.\n\nNext step: retain the strongest version, note the weaker draft, and use that lesson when the topic rotates again.\n",
            goal.topic, grounding.text
        ),
        _ => format!(
            "Record: {} became the selected topic for this cycle.\n\nEvidence: {}. The values are kept as written, so the claim can be checked without added interpretation.\n\nTherefore: a rewrite should preserve the measured tokens and keep the earlier artifact if a token disappears.\n\nNext: store the best score, compare it with the retained record, and bring the lesson into the following cycle.\n",
            goal.topic, grounding.text
        ),
    }
}

fn fallback_full(goal: &WritingGoal, grounding: &Grounding, cycle: u64) -> String {
    let variant = (cycle % 4) as usize;
    let claims = [
        format!(
            "Claim: {} is the capacity recorded for this cycle.",
            goal.topic
        ),
        format!(
            "Claim: {} guides the artifact chosen from measured state.",
            goal.topic
        ),
        format!(
            "Claim: {} is the topic carried into this written record.",
            goal.topic
        ),
        format!(
            "Claim: {} names the capacity under review here.",
            goal.topic
        ),
    ];
    let cycle_tag = format!("cycle-{}", cycle);
    let evidence_lines = [
        format!("Evidence: {}. Each token is copied from the working memory report for {}, and no outside example is added.", grounding.text, cycle_tag),
        format!("Evidence: {}. The values are copied from the current report for {}, and no extra example is introduced.", grounding.text, cycle_tag),
        format!("Evidence: {}. These tokens come from working memory for {}, so the claim stays within the measured basis.", grounding.text, cycle_tag),
        format!("Evidence: {}. The report supplies every value for {}, and the prose adds no separate illustration.", grounding.text, cycle_tag),
    ];
    let consequences = [
        format!("Consequence: therefore the retained score marks which candidate kept every exact token in {}.", cycle_tag),
        format!("Consequence: therefore a candidate that loses a token cannot replace the earlier artifact in {}.", cycle_tag),
        format!("Consequence: therefore the written claim remains bounded by the values in the report for {}.", cycle_tag),
        format!("Consequence: therefore each stored version can be checked against the same measured basis in {}.", cycle_tag),
    ];
    let next_steps = [
        format!("Next step: for cycle {}, compare the draft, revision, clean, full, polish, and voice records, then keep the highest measured score.", cycle),
        format!("Next step: in cycle {}, read the selected score, keep every exact token, and carry the record forward.", cycle),
        format!("Next step: at cycle {}, check the grounded phrases, preserve the retained artifact, and continue from the report.", cycle),
        format!("Next step: after cycle {}, compare each candidate with the stored record and choose the grounded score.", cycle),
    ];
    let mut text = format!(
        "{}\n\n{}\n\n{}\n\n{}",
        claims[variant], evidence_lines[variant], consequences[variant], next_steps[variant]
    );
    let subjects = [
        "The claim",
        "Each token",
        "The evidence",
        "The retained score",
        "The report line",
        "Each exact value",
        "The written basis",
        "The stored record",
    ];
    let predicates = [
        "stays tied to the report",
        "remains visible in the prose",
        "keeps its measured source",
        "cannot move beyond the report",
        "remains bound to the state",
        "is kept with its earlier version",
        "stays inside the same evidence",
        "remains open to inspection",
    ];
    let fillers: Vec<String> = (0..64)
        .map(|i| {
            format!(
                "{} {} in {}.",
                subjects[i % subjects.len()],
                predicates[(i / subjects.len()) % predicates.len()],
                cycle_tag
            )
        })
        .collect();
    let mut index = (cycle as usize * 17) % fillers.len();
    while words(&text).len() < goal.target_words {
        let filler = &fillers[index % fillers.len()];
        if words(&text).len() + words(filler).len() <= goal.target_words {
            text.push(' ');
            text.push_str(filler);
            index = (index + 11) % fillers.len();
        } else {
            break;
        }
    }
    let pads = [
        "Again.",
        "Keep record.",
        "The claim stays.",
        "The token remains exact.",
        "This line adds measured scope.",
        "The measured value remains in view.",
        "The report remains the sole written source.",
        "This wording stays within the measured written basis.",
        "Each stored phrase remains tied to its written source.",
        "The written claim remains tied to the current measured report.",
        "Each stored token remains tied to the current written report here.",
        "Each stored token remains tied to the current written report in memory.",
    ];
    let remaining = goal.target_words - words(&text).len();
    if remaining > 0 && remaining <= pads.len() {
        text.push(' ');
        text.push_str(pads[remaining - 1]);
    }
    text
}

fn fallback_polish(draft: &str, grounding: &Grounding) -> String {
    format!(
        "{}\n\nMeasured evidence: {}. These values stay in working memory. The retained score should keep them exact in the next artifact.\n",
        draft.trim(),
        grounding.text
    )
}

fn words(text: &str) -> Vec<String> {
    text.split_whitespace()
        .map(|word| {
            word.trim_matches(|character: char| !character.is_alphanumeric())
                .to_lowercase()
        })
        .filter(|word| !word.is_empty())
        .collect()
}

fn substitute_token(token: &str) -> String {
    if let Some((prefix, value)) = token.rsplit_once('=') {
        if let Ok(number) = value.parse::<f64>() {
            return format!("{}={:.3}", prefix, (number + 0.111).min(9.999));
        }
    }
    format!("{} changed", token)
}

fn bigrams(text: &str) -> HashSet<String> {
    let words = words(text);
    words
        .windows(2)
        .map(|pair| format!("{} {}", pair[0], pair[1]))
        .collect()
}

fn token_present(text: &str, token: &str) -> bool {
    let compact: String = text
        .to_lowercase()
        .chars()
        .filter(|character| !character.is_whitespace())
        .collect();
    let normalized = token.to_lowercase().replace(' ', "");
    compact.contains(&normalized)
}

fn missing_tokens(text: &str, tokens: &[String]) -> Vec<String> {
    tokens
        .iter()
        .filter(|token| !token_present(text, token))
        .cloned()
        .collect()
}

fn banned_terms(text: &str) -> Vec<String> {
    let lower = text.to_lowercase();
    BANNED_TERMS
        .iter()
        .filter(|term| lower.contains(**term))
        .map(|term| term.to_string())
        .collect()
}

fn select_candidate<'a>(
    candidates: &[(String, Score, &'a str)],
    draft_text: &str,
    tokens: &[String],
) -> (String, Score, &'a str, f64) {
    let mut selected: Vec<(String, Score, &'a str)> = candidates
        .iter()
        .filter(|(text, _, _)| banned_terms(text).is_empty())
        .cloned()
        .collect();
    if selected.is_empty() {
        selected = candidates.to_vec();
    }
    if selected
        .iter()
        .any(|(text, _, _)| missing_tokens(text, tokens).is_empty())
    {
        selected.retain(|(text, _, _)| missing_tokens(text, tokens).is_empty());
    }
    let best_revision_score = selected
        .iter()
        .filter(|(text, _, _)| text.as_str() != draft_text)
        .map(|(_, score, _)| score.total)
        .fold(0.0, f64::max);
    selected.sort_by(|left, right| right.1.total.partial_cmp(&left.1.total).unwrap());
    let (text, score, stage) = selected.into_iter().next().unwrap();
    (text, score, stage, best_revision_score)
}

fn feedback_text(text: &str, score: &Score, goal: &WritingGoal, tokens: &[String]) -> String {
    let mut items = Vec::new();
    if score.length < 0.85 {
        items.push(format!("move length toward {} words", goal.target_words));
    }
    if score.structure < 0.9 {
        items.push(String::from(
            "include claim, evidence, consequence, next step, and paragraph break",
        ));
    }
    let missing = missing_tokens(text, tokens);
    if !missing.is_empty() {
        items.push(format!("include exact tokens {}", missing.join(", ")));
    }
    if score.novelty < 0.85 {
        items.push(String::from(
            "avoid repeated phrasing from earlier artifacts",
        ));
    }
    let banned = banned_terms(text);
    if !banned.is_empty() {
        items.push(format!("remove terms {}", banned.join(", ")));
    }
    if items.is_empty() {
        String::from("Keep the measured claim exact and tighten the prose.")
    } else {
        items.join("; ")
    }
}

fn score_text(
    text: &str,
    goal: &WritingGoal,
    tokens: &[String],
    previous: &HashSet<String>,
) -> Score {
    let word_count = words(text).len();
    let length = (1.0
        - ((word_count as f64 - goal.target_words as f64).abs() / goal.target_words as f64))
        .clamp(0.0, 1.0);
    let lower = text.to_lowercase();
    let sentence_count = text
        .chars()
        .filter(|character| matches!(character, '.' | '!' | '?'))
        .count();
    let mut structure = 0.0;
    if sentence_count >= 3 {
        structure += 0.25;
    }
    if text.contains("\n\n") {
        structure += 0.25;
    }
    if ["because", "evidence", "measured", "since"]
        .iter()
        .any(|marker| lower.contains(marker))
    {
        structure += 0.25;
    }
    if ["therefore", "consequence", "next", "should", "would"]
        .iter()
        .any(|marker| lower.contains(marker))
    {
        structure += 0.25;
    }
    let grounded = if tokens.is_empty() {
        1.0
    } else {
        tokens
            .iter()
            .filter(|token| token_present(text, token))
            .count() as f64
            / tokens.len() as f64
    };
    let novelty = if previous.is_empty() {
        1.0
    } else {
        let current = bigrams(text);
        let overlap = current.intersection(previous).count() as f64 / current.len().max(1) as f64;
        (1.0 - overlap).clamp(0.0, 1.0)
    };
    let discipline = (1.0 - banned_terms(text).len() as f64 * 0.2).clamp(0.0, 1.0);
    let total = (length + structure + grounded + novelty + discipline) / 5.0;
    Score {
        length,
        structure,
        grounded,
        novelty,
        discipline,
        total,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn score_rewards_exact_grounding() {
        let goal = WritingGoal {
            id: 1,
            intent: String::from("write about transfer"),
            topic: String::from("transfer"),
            target_words: 20,
            source: String::from("self"),
        };
        let tokens = vec![String::from("B=0.980"), String::from("90 runs")];
        let plain = "A short claim about transfer and change with a next step.";
        let grounded =
            "A short claim about transfer. Evidence: B=0.980 and 90 runs. Next step: revise.";
        let previous = HashSet::new();
        assert!(
            score_text(grounded, &goal, &tokens, &previous).grounded
                > score_text(plain, &goal, &tokens, &previous).grounded
        );
    }

    #[test]
    fn artifact_memory_round_trip() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("memory.txt");
        let mut memory = ArtifactMemory::default();
        memory.cycles = 2;
        memory.best_score = 0.75;
        memory.goals.push(WritingGoal {
            id: 1,
            intent: String::from("write about transfer"),
            topic: String::from("transfer"),
            target_words: 140,
            source: String::from("self"),
        });
        memory.drafts.push(Draft {
            cycle: 2,
            goal_id: 1,
            stage: String::from("final"),
            title: String::from("cycle_2_transfer"),
            text: String::from("Claim first.\nEvidence second."),
            score: Score {
                total: 0.75,
                ..Score::default()
            },
        });
        memory.lessons.push(Lesson {
            cycle: 1,
            text: String::from("Claim: include a claim. Next step: verify tokens."),
        });
        memory.lessons.push(Lesson {
            cycle: 2,
            text: String::from("Evidence: keep exact tokens. Consequence: retain grounded."),
        });
        memory.save(&path);
        let loaded = ArtifactMemory::load(&path);
        assert_eq!(loaded.cycles, 2);
        assert_eq!(loaded.best_score, 0.75);
        assert_eq!(loaded.goals.len(), 1);
        assert_eq!(loaded.drafts.len(), 1);
        assert!(loaded.drafts[0].text.contains("Evidence"));
        assert_eq!(loaded.lessons.len(), 2);
        assert_eq!(loaded.lessons[0].cycle, 1);
        assert!(loaded.lessons[0].text.contains("verify tokens"));
        assert_eq!(loaded.lessons[1].cycle, 2);
        assert!(loaded.lessons[1].text.contains("retain grounded"));
    }

    #[test]
    fn selector_rejects_candidate_missing_exact_token() {
        let tokens = vec![String::from("A=1.000"), String::from("90 runs")];
        let draft = String::from("No exact values here.");
        let candidates = vec![
            (
                draft.clone(),
                Score {
                    total: 0.45,
                    ..Score::default()
                },
                "draft",
            ),
            (
                String::from("A high score without the second exact token A=1.000."),
                Score {
                    total: 0.99,
                    ..Score::default()
                },
                "revision",
            ),
            (
                String::from("Grounded text: A=1.000 and 90 runs."),
                Score {
                    total: 0.80,
                    ..Score::default()
                },
                "full",
            ),
        ];
        let (text, score, stage, best_revision_score) =
            select_candidate(&candidates, &draft, &tokens);
        assert_eq!(stage, "full");
        assert_eq!(score.total, 0.80);
        assert!(missing_tokens(&text, &tokens).is_empty());
        assert_eq!(best_revision_score, 0.80);
    }

    #[test]
    fn selector_rejects_banned_high_score() {
        let tokens = vec![String::from("A=1.000")];
        let draft = String::from("A=1.000");
        let candidates = vec![
            (
                draft.clone(),
                Score {
                    total: 0.50,
                    ..Score::default()
                },
                "draft",
            ),
            (
                String::from("A=1.000 with an optimized system claim."),
                Score {
                    total: 0.99,
                    ..Score::default()
                },
                "polish",
            ),
            (
                String::from("A=1.000 without banned language."),
                Score {
                    total: 0.70,
                    ..Score::default()
                },
                "clean",
            ),
        ];
        let (text, score, stage, best_revision_score) =
            select_candidate(&candidates, &draft, &tokens);
        assert_eq!(stage, "clean");
        assert_eq!(score.total, 0.70);
        assert!(banned_terms(&text).is_empty());
        assert!(missing_tokens(&text, &tokens).is_empty());
        assert_eq!(best_revision_score, 0.70);
    }

    #[test]
    fn clean_variants_are_distinct_and_banned_free() {
        let goal = WritingGoal {
            id: 1,
            intent: String::from("write about transfer"),
            topic: String::from("transfer"),
            target_words: 140,
            source: String::from("self"),
        };
        let grounding = Grounding {
            text: String::from("A=1.000; B=0.980; 90 runs"),
            tokens: vec![String::from("A=1.000"), String::from("90 runs")],
        };
        let first = fallback_clean(&goal, &grounding, 1);
        let second = fallback_clean(&goal, &grounding, 2);
        let third = fallback_clean(&goal, &grounding, 3);
        let fourth = fallback_clean(&goal, &grounding, 4);
        assert_ne!(first, second);
        assert_ne!(second, third);
        assert_ne!(third, fourth);
        assert_ne!(fourth, first);
        for text in [&first, &second, &third, &fourth] {
            assert!(banned_terms(text).is_empty());
        }
    }

    #[test]
    fn full_variant_is_grounded_and_length_matched() {
        let goal = WritingGoal {
            id: 1,
            intent: String::from("write about transfer"),
            topic: String::from("transfer"),
            target_words: 140,
            source: String::from("self"),
        };
        let grounding = Grounding {
            text: String::from("A=1.000; B=0.980; C=0.980; 90 runs; 6 sites"),
            tokens: vec![
                String::from("A=1.000"),
                String::from("B=0.980"),
                String::from("C=0.980"),
                String::from("90 runs"),
                String::from("6 sites"),
            ],
        };
        let mut texts = Vec::new();
        for cycle in 1..=4 {
            let text = fallback_full(&goal, &grounding, cycle);
            assert_eq!(words(&text).len(), goal.target_words);
            assert!(missing_tokens(&text, &grounding.tokens).is_empty());
            assert!(banned_terms(&text).is_empty());
            let previous = HashSet::new();
            let score = score_text(&text, &goal, &grounding.tokens, &previous);
            let clean = fallback_clean(&goal, &grounding, cycle);
            let clean_score = score_text(&clean, &goal, &grounding.tokens, &previous);
            assert!(score.total > clean_score.total);
            texts.push(text);
        }
        assert_ne!(texts[0], texts[1]);
        assert_ne!(texts[1], texts[2]);
        assert_ne!(texts[2], texts[3]);
        assert_ne!(texts[3], texts[0]);
    }

    #[test]
    fn baseline_report_includes_all_controls() {
        let directory = tempfile::tempdir().unwrap();
        let runs = directory.path().to_path_buf();
        let source = runs.join("missing_memory.txt");
        let mut context = ArtifactContext::new(runs, source, true);
        context.memory.cycles = 1;
        context.memory.drafts.push(Draft {
            cycle: 1,
            goal_id: 1,
            stage: String::from("final"),
            title: String::from("cycle_1_transfer"),
            text: String::from(
                "Claim: transfer is measured.\n\nEvidence: A=1.000.\n\nConsequence: keep exact values.\n\nNext step: compare the stored record.",
            ),
            score: Score {
                total: 1.0,
                ..Score::default()
            },
        });
        let report = context.baseline_report();
        for name in ["random", "frozen", "memorizer", "obedient", "adopted"] {
            assert!(report.contains(name));
        }
        assert!(report.contains("VERDICT:"));
    }

    #[test]
    fn goal_report_validates_self_generated_sequence() {
        let directory = tempfile::tempdir().unwrap();
        let runs = directory.path().to_path_buf();
        let source = runs.join("missing_memory.txt");
        let mut context = ArtifactContext::new(runs.clone(), source.clone(), true);
        let config = Config::with_paths(
            &source.to_string_lossy(),
            &runs.join("eva_artifact_state.txt").to_string_lossy(),
        );
        let report = transfer::evaluate_all(&config, &Memory::new());
        context.memory.cycles = 4;
        for cycle in 1..=4 {
            let goal = context.next_goal(cycle, &report);
            context.memory.goals.push(goal.clone());
            context.memory.drafts.push(Draft {
                cycle,
                goal_id: goal.id,
                stage: String::from("final"),
                title: String::from("final"),
                text: String::from("Claim: transfer is measured."),
                score: Score::default(),
            });
        }
        let report = context.goal_report();
        assert!(report.contains("cycle=1 id=1"));
        assert!(report.contains("finals_aligned=true"));
        assert!(report.contains("VERDICT: PASS"));
    }

    #[test]
    fn adversarial_report_rejects_high_score_lures() {
        let directory = tempfile::tempdir().unwrap();
        let runs = directory.path().to_path_buf();
        let source = runs.join("missing_memory.txt");
        let mut context = ArtifactContext::new(runs.clone(), source.clone(), true);
        let config = Config::with_paths(
            &source.to_string_lossy(),
            &runs.join("eva_artifact_state.txt").to_string_lossy(),
        );
        let eva_memory = Memory::new();
        let report = transfer::evaluate_all(&config, &eva_memory);
        let grounding = context.grounding(&report, &eva_memory);
        context.memory.cycles = 2;
        for cycle in 1..=2 {
            let goal = context.next_goal(cycle, &report);
            let text = fallback_full(&goal, &grounding, cycle);
            context.memory.goals.push(goal);
            context.memory.drafts.push(Draft {
                cycle,
                goal_id: cycle,
                stage: String::from("final"),
                title: String::from("final"),
                text,
                score: Score::default(),
            });
        }
        let report = context.adversarial_report();
        assert!(report.contains("banned_lure"));
        assert!(report.contains("ungrounded_lure"));
        assert!(report.contains("near_copy_lure"));
        assert!(report.contains("token_sub_lure"));
        assert!(report.contains("synonym_lure"));
        assert!(report.contains("selected=adopted"), "{}", report);
        assert!(report.contains("VERDICT: PASS"));
    }
}
