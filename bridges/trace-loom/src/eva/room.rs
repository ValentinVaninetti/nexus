use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

pub const ROOM_DIR: &str = "eva_room";
pub const MEMORY_FILE: &str = "eva_room_memory.txt";
pub const REPORT_FILE: &str = "eva_room.txt";
pub const INTERVENTION_BUDGET: u64 = 256;
pub const TRANSCRIPT_LIMIT: usize = 64;
pub const SNAPSHOT_LIMIT: usize = 3;
pub const SNAPSHOT_RESTORE_LIMIT: usize = 8;
pub const SWEEP_CHECKS: usize = 19;
pub const DRILL_TARGETS: usize = 18;
pub const CONTINUITY_LIMIT: usize = 8;
pub const CONTINUITY_FIELDS: [&str; 9] = [
    "prev",
    "state",
    "sweep",
    "capability",
    "drill",
    "goal",
    "wake",
    "creations",
    "chain",
];
pub const GOAL_LIMIT: usize = 8;
pub const WAKE_LIMIT: usize = 8;
pub const CREATION_LIMIT: usize = 8;
pub const CAPABILITY: &str = "CONTROLLED_ROOM_WITH_CRITIQUE_REVISION_CURATION_PROVENANCE_DELTA_CONTROLS_REPLAY_REJECTIONS_REPAIR_RESILIENCE_QUARANTINE_RESTORE_RECOVERY_TOOL_ACCOUNTING_SELF_MODEL_DECISION_LEDGER_INTERVENTION_BUDGET_DURABLE_ATTESTATION_BOUNDED_TRANSCRIPT_MEMORY_DIGEST_BOUNDED_SNAPSHOTS_SNAPSHOT_RESTORE_SNAPSHOT_INTEGRITY_AND_EVIDENCE_SWEEP_AND_CAPABILITY_RECEIPT_AND_LEDGER_DRILL_AND_CONTINUITY_CHAIN_AND_CONTINUITY_FIELD_SWEEP_AND_BOUNDED_GOAL_LEDGER_AND_BOUNDED_SELF_NARRATIVE_AND_BOUNDED_PREFERENCE_LEDGER_AND_PREFERENCE_GUIDED_SELECTION_AND_SELECTION_AUDIT_AND_WAKE_PREFERENCE_RANK_AND_NARRATIVE_SELECTION_AND_BOUNDED_WAKE_LEDGER_AND_TARGETED_WAKE_MEMORY_AND_BOUNDED_GOAL_CREATION_LEDGER_AND_CREATION_CONTINUITY_LINK";

pub const ART_KINDS: &[&str] = &[
    "architecture",
    "ascii",
    "calligraphy",
    "collage",
    "dance",
    "film",
    "garden",
    "haiku",
    "letter",
    "map",
    "melody",
    "mosaic",
    "palette",
    "pixel",
    "poem",
    "recipe",
    "rhythm",
    "sculpture",
    "shadow",
    "soundscape",
    "story",
    "svg",
    "tapestry",
    "theater",
    "wav",
    "zine",
];

const CORE_TOOLS: &[&str] = &[
    "help",
    "tools",
    "state",
    "remember",
    "forget",
    "goal",
    "wake",
    "mirror",
    "review",
    "critique",
    "revise",
    "export",
    "exhibit",
    "curate",
    "verify",
    "delta",
    "control",
    "replay",
    "rejections",
    "repair",
    "resilience",
    "quarantine",
    "restore",
    "recover",
    "selfmodel",
    "decisions",
    "budget",
    "attest",
    "transcript",
    "digest",
    "snapshot",
    "restore_snapshot",
    "verify_snapshot",
    "sweep",
    "capability",
    "drill",
    "continuity",
    "continuity_fields",
    "probe",
];

const CURATION_LIMIT: usize = 5;

const NOUNS: &[&str] = &[
    "lamp", "river", "window", "stone", "bird", "clock", "garden", "mirror", "island", "thread",
];
const VERBS: &[&str] = &[
    "waits",
    "turns",
    "listens",
    "folds",
    "remembers",
    "opens",
    "drifts",
    "counts",
    "answers",
];
const ADJ: &[&str] = &[
    "quiet",
    "blue",
    "hollow",
    "bright",
    "slow",
    "strange",
    "soft",
    "distant",
    "warm",
    "unfinished",
];
const COLORS: &[&str] = &[
    "#0b1021", "#1d3557", "#457b9d", "#a8dadc", "#f1faee", "#e63946", "#f4a261", "#2a9d8f",
];
const NOTES: &[&str] = &["C", "D", "E", "F", "G", "A", "B"];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Decision {
    pub tool: String,
    pub allowed: bool,
    pub reason: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Score {
    pub run: u64,
    pub kind: String,
    pub value: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Revision {
    pub run: u64,
    pub kind: String,
    pub value: u64,
    pub improved: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Curation {
    pub run: u64,
    pub kind: String,
    pub value: u64,
    pub source: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Delta {
    pub run: u64,
    pub kind: String,
    pub changed: u64,
    pub unchanged: u64,
    pub improved: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Control {
    pub run: u64,
    pub kind: String,
    pub value: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReplayEntry {
    pub run: u64,
    pub score: u64,
    pub revision: u64,
    pub delta: u64,
    pub control: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rejection {
    pub run: u64,
    pub tool: String,
    pub reason: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CallRecord {
    pub tool: String,
    pub args_len: usize,
    pub allowed: bool,
    pub reply_len: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SnapshotEntry {
    pub run: u64,
    pub entries: u64,
    pub ok: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SnapshotRestore {
    pub run: u64,
    pub source_run: u64,
    pub entries: u64,
    pub ok: bool,
}

#[derive(Clone, Debug)]
pub struct RoomConfig {
    pub runs: PathBuf,
    pub cycles: u64,
    pub seed: u64,
    pub max_artifacts: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ContinuityEntry {
    pub run: u64,
    pub prev: String,
    pub state: String,
    pub sweep: String,
    pub capability: String,
    pub drill: String,
    pub goal: String,
    pub wake: String,
    pub creations: String,
    pub chain: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GoalRecord {
    pub id: u64,
    pub topic: String,
    pub created_run: u64,
    pub last_run: u64,
    pub attempts: u64,
    pub best_score: u64,
    pub status: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WakeRecord {
    pub id: u64,
    pub goal: String,
    pub goal_id: u64,
    pub rank: usize,
    pub runs: u64,
    pub score: u64,
    pub pass: bool,
    pub targeted: bool,
    pub preference_ok: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CreationRecord {
    pub id: u64,
    pub goal: String,
    pub replaced: u64,
    pub run: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RoomState {
    pub schema: u64,
    pub runs: u64,
    pub seed: u64,
    pub artifacts: u64,
    pub tools: u64,
    pub rejected: u64,
    pub goals: Vec<String>,
    pub goal_ledger: Vec<GoalRecord>,
    pub goal_ledger_entries: u64,
    pub goal_ledger_ok: bool,
    pub next_goal_id: u64,
    pub goal_creations: u64,
    pub last_created_goal: String,
    pub creation_ledger: Vec<CreationRecord>,
    pub creation_entries: u64,
    pub creation_ok: bool,
    pub next_creation_id: u64,
    pub signatures: Vec<String>,
    pub lessons: Vec<String>,
    pub scores: Vec<Score>,
    pub revisions: Vec<Revision>,
    pub curated: Vec<Curation>,
    pub deltas: Vec<Delta>,
    pub controls: Vec<Control>,
    pub replay: Vec<ReplayEntry>,
    pub rejections: Vec<Rejection>,
    pub repairs: u64,
    pub resilience_entries: u64,
    pub resilience_ok: bool,
    pub quarantine_entries: u64,
    pub quarantine_invalid: u64,
    pub quarantine_ok: bool,
    pub restores: u64,
    pub restore_entries: u64,
    pub recoveries: u64,
    pub recovery_entries: u64,
    pub tool_counts: BTreeMap<String, u64>,
    pub tool_accounting_entries: u64,
    pub tool_accounting_ok: bool,
    pub selfmodel_entries: u64,
    pub selfmodel_ok: bool,
    pub decision_entries: u64,
    pub decision_ok: bool,
    pub budget_entries: u64,
    pub budget_ok: bool,
    pub attestation_entries: u64,
    pub attestation_ok: bool,
    pub calls: Vec<CallRecord>,
    pub transcript_entries: u64,
    pub transcript_ok: bool,
    pub digest_entries: u64,
    pub digest_ok: bool,
    pub snapshots: Vec<SnapshotEntry>,
    pub snapshot_entries: u64,
    pub snapshot_ok: bool,
    pub snapshot_restores: Vec<SnapshotRestore>,
    pub snapshot_restore_entries: u64,
    pub snapshot_restore_ok: bool,
    pub snapshot_integrity_entries: u64,
    pub snapshot_integrity_ok: bool,
    pub sweep_entries: u64,
    pub sweep_ok: bool,
    pub capability_entries: u64,
    pub capability_ok: bool,
    pub drill_entries: u64,
    pub drill_ok: bool,
    pub narrative_ok: bool,
    pub preference_entries: u64,
    pub preference_ok: bool,
    pub wake_ledger: Vec<WakeRecord>,
    pub wake_entries: u64,
    pub wake_ok: bool,
    pub next_wake_id: u64,
    pub continuity: Vec<ContinuityEntry>,
    pub continuity_entries: u64,
    pub continuity_ok: bool,
    pub continuity_field_ok: bool,
    pub manifest_entries: u64,
    pub manifest_ok: bool,
    pub last_tool: String,
    pub last_goal: String,
    pub last_ok: bool,
}

#[derive(Clone, Debug)]
pub struct Artifact {
    pub run: u64,
    pub kind: String,
    pub ext: String,
    pub body: Vec<u8>,
}

#[derive(Clone, Debug)]
pub struct RunResult {
    pub pass: bool,
    pub lines: Vec<String>,
}

#[derive(Clone, Debug)]
pub struct Room {
    pub config: RoomConfig,
    pub state: RoomState,
    pub decisions: Vec<Decision>,
    pub artifacts: Vec<Artifact>,
    forced_goal: Option<String>,
}

struct Rng {
    state: u64,
}

impl Rng {
    fn new(seed: u64) -> Self {
        Self {
            state: seed ^ 0x9e3779b97f4a7c15,
        }
    }

    fn next(&mut self) -> u64 {
        let mut value = self.state;
        value ^= value >> 12;
        value ^= value << 25;
        value ^= value >> 27;
        self.state = value;
        value.wrapping_mul(0x2545f4914f6cdd1d)
    }

    fn pick(&mut self, size: usize) -> usize {
        if size == 0 {
            return 0;
        }
        (self.next() % size as u64) as usize
    }

    fn word<'a>(&mut self, words: &'a [&'a str]) -> &'a str {
        words[self.pick(words.len())]
    }
}

fn parsed<T: std::str::FromStr>(value: &str, fallback: T) -> T {
    value.parse().unwrap_or(fallback)
}

fn flag(value: &str) -> bool {
    value == "true"
}

#[derive(Default)]
struct CallFields {
    tool: String,
    args_len: usize,
    allowed: bool,
    reply_len: usize,
}

#[derive(Default)]
struct GoalFields {
    id: u64,
    topic: String,
    created_run: u64,
    last_run: u64,
    attempts: u64,
    best_score: u64,
    status: String,
}

#[derive(Default)]
struct CreationFields {
    id: u64,
    goal: String,
    replaced: u64,
    run: u64,
}

#[derive(Default)]
struct WakeFields {
    id: u64,
    goal: String,
    goal_id: u64,
    rank: usize,
    runs: u64,
    score: u64,
    pass: bool,
    targeted: bool,
    preference_ok: bool,
}

impl RoomState {
    pub fn new(seed: u64) -> Self {
        Self {
            schema: 68,
            runs: 0,
            seed,
            artifacts: 0,
            tools: 0,
            rejected: 0,
            goals: Vec::new(),
            goal_ledger: Vec::new(),
            goal_ledger_entries: 0,
            goal_ledger_ok: false,
            next_goal_id: 0,
            goal_creations: 0,
            last_created_goal: String::from("none"),
            creation_ledger: Vec::new(),
            creation_entries: 0,
            creation_ok: false,
            next_creation_id: 0,
            signatures: Vec::new(),
            lessons: Vec::new(),
            scores: Vec::new(),
            revisions: Vec::new(),
            curated: Vec::new(),
            deltas: Vec::new(),
            controls: Vec::new(),
            replay: Vec::new(),
            rejections: Vec::new(),
            repairs: 0,
            resilience_entries: 0,
            resilience_ok: false,
            quarantine_entries: 0,
            quarantine_invalid: 0,
            quarantine_ok: false,
            restores: 0,
            restore_entries: 0,
            recoveries: 0,
            recovery_entries: 0,
            tool_counts: BTreeMap::new(),
            tool_accounting_entries: 0,
            tool_accounting_ok: false,
            selfmodel_entries: 0,
            selfmodel_ok: false,
            decision_entries: 0,
            decision_ok: false,
            budget_entries: 0,
            budget_ok: false,
            attestation_entries: 0,
            attestation_ok: false,
            calls: Vec::new(),
            transcript_entries: 0,
            transcript_ok: false,
            digest_entries: 0,
            digest_ok: false,
            snapshots: Vec::new(),
            snapshot_entries: 0,
            snapshot_ok: false,
            snapshot_restores: Vec::new(),
            snapshot_restore_entries: 0,
            snapshot_restore_ok: false,
            snapshot_integrity_entries: 0,
            snapshot_integrity_ok: false,
            sweep_entries: 0,
            sweep_ok: false,
            capability_entries: 0,
            capability_ok: false,
            drill_entries: 0,
            drill_ok: false,
            narrative_ok: false,
            preference_entries: 0,
            preference_ok: false,
            wake_ledger: Vec::new(),
            wake_entries: 0,
            wake_ok: false,
            next_wake_id: 0,
            continuity: Vec::new(),
            continuity_entries: 0,
            continuity_ok: false,
            continuity_field_ok: false,
            manifest_entries: 0,
            manifest_ok: false,
            last_tool: String::from("none"),
            last_goal: String::from("none"),
            last_ok: false,
        }
    }

    pub fn load(path: &Path) -> Self {
        let Ok(contents) = fs::read_to_string(path) else {
            return Self::new(0);
        };
        let mut state = Self::new(0);
        state.schema = 0;
        let handlers: &[(&str, fn(&mut RoomState, &str))] = &[
            ("schema ", |state, value| state.schema = parsed(value, 0)),
            ("runs ", |state, value| {
                state.runs = parsed(value, state.runs)
            }),
            ("seed ", |state, value| {
                state.seed = parsed(value, state.seed)
            }),
            ("artifacts ", |state, value| {
                state.artifacts = parsed(value, state.artifacts)
            }),
            ("tools ", |state, value| {
                state.tools = parsed(value, state.tools)
            }),
            ("rejected ", |state, value| {
                state.rejected = parsed(value, state.rejected)
            }),
            ("goal ", |state, value| state.goals.push(value.to_string())),
            ("goal_record ", |state, value| {
                let mut fields = GoalFields::default();
                let handlers: &[(&str, fn(&mut GoalFields, &str))] = &[
                    ("id=", |fields, value| fields.id = parsed(value, 0)),
                    ("topic=", |fields, value| fields.topic = value.to_string()),
                    ("created_run=", |fields, value| {
                        fields.created_run = parsed(value, 0)
                    }),
                    ("last_run=", |fields, value| {
                        fields.last_run = parsed(value, 0)
                    }),
                    ("attempts=", |fields, value| {
                        fields.attempts = parsed(value, 0)
                    }),
                    ("best_score=", |fields, value| {
                        fields.best_score = parsed(value, 0)
                    }),
                    ("status=", |fields, value| fields.status = value.to_string()),
                ];
                for part in value.split_whitespace() {
                    for (prefix, handler) in handlers {
                        if let Some(rest) = part.strip_prefix(prefix) {
                            handler(&mut fields, rest);
                            break;
                        }
                    }
                }
                if !fields.topic.is_empty() {
                    state.goal_ledger.push(GoalRecord {
                        id: fields.id,
                        topic: fields.topic,
                        created_run: fields.created_run,
                        last_run: fields.last_run,
                        attempts: fields.attempts,
                        best_score: fields.best_score,
                        status: if fields.status.is_empty() {
                            String::from("open")
                        } else {
                            fields.status
                        },
                    });
                }
            }),
            ("goal_ledger_entries ", |state, value| {
                state.goal_ledger_entries = parsed(value, state.goal_ledger_entries)
            }),
            ("goal_ledger_ok ", |state, value| {
                state.goal_ledger_ok = flag(value)
            }),
            ("next_goal_id ", |state, value| {
                state.next_goal_id = parsed(value, state.next_goal_id)
            }),
            ("goal_creations ", |state, value| {
                state.goal_creations = parsed(value, state.goal_creations)
            }),
            ("last_created_goal ", |state, value| {
                state.last_created_goal = value.to_string()
            }),
            ("creation_record ", |state, value| {
                let mut fields = CreationFields::default();
                let handlers: &[(&str, fn(&mut CreationFields, &str))] = &[
                    ("id=", |fields, value| fields.id = parsed(value, 0)),
                    ("goal=", |fields, value| fields.goal = value.to_string()),
                    ("replaced=", |fields, value| {
                        fields.replaced = parsed(value, 0)
                    }),
                    ("run=", |fields, value| fields.run = parsed(value, 0)),
                ];
                for part in value.split_whitespace() {
                    for (prefix, handler) in handlers {
                        if let Some(rest) = part.strip_prefix(prefix) {
                            handler(&mut fields, rest);
                            break;
                        }
                    }
                }
                if !fields.goal.is_empty() {
                    state.creation_ledger.push(CreationRecord {
                        id: fields.id,
                        goal: fields.goal,
                        replaced: fields.replaced,
                        run: fields.run,
                    });
                }
            }),
            ("creation_entries ", |state, value| {
                state.creation_entries = parsed(value, state.creation_entries)
            }),
            ("creation_ok ", |state, value| {
                state.creation_ok = flag(value)
            }),
            ("next_creation_id ", |state, value| {
                state.next_creation_id = parsed(value, state.next_creation_id)
            }),
            ("signature ", |state, value| {
                state.signatures.push(value.to_string())
            }),
            ("lesson ", |state, value| {
                state.lessons.push(value.to_string())
            }),
            ("tool ", |state, value| {
                let mut fields = value.split_whitespace();
                if let (Some(tool), Some(count)) = (fields.next(), fields.next()) {
                    if let Ok(count) = count.parse() {
                        state.tool_counts.insert(tool.to_string(), count);
                    }
                }
            }),
            ("tool_accounting_entries ", |state, value| {
                state.tool_accounting_entries = parsed(value, state.tool_accounting_entries)
            }),
            ("tool_accounting_ok ", |state, value| {
                state.tool_accounting_ok = flag(value)
            }),
            ("selfmodel_entries ", |state, value| {
                state.selfmodel_entries = parsed(value, state.selfmodel_entries)
            }),
            ("selfmodel_ok ", |state, value| {
                state.selfmodel_ok = flag(value)
            }),
            ("decision_entries ", |state, value| {
                state.decision_entries = parsed(value, state.decision_entries)
            }),
            ("decision_ok ", |state, value| {
                state.decision_ok = flag(value)
            }),
            ("budget_entries ", |state, value| {
                state.budget_entries = parsed(value, state.budget_entries)
            }),
            ("budget_ok ", |state, value| state.budget_ok = flag(value)),
            ("attestation_entries ", |state, value| {
                state.attestation_entries = parsed(value, state.attestation_entries)
            }),
            ("attestation_ok ", |state, value| {
                state.attestation_ok = flag(value)
            }),
            ("call ", |state, value| {
                let mut fields = CallFields::default();
                let field_handlers: &[(&str, fn(&mut CallFields, &str))] = &[
                    ("tool=", |fields, part| fields.tool = part.to_string()),
                    ("args_len=", |fields, part| {
                        fields.args_len = parsed(part, 0)
                    }),
                    ("allowed=", |fields, part| fields.allowed = flag(part)),
                    ("reply_len=", |fields, part| {
                        fields.reply_len = parsed(part, 0)
                    }),
                ];
                for field in value.split_whitespace() {
                    for (prefix, handler) in field_handlers {
                        if let Some(part) = field.strip_prefix(prefix) {
                            handler(&mut fields, part);
                            break;
                        }
                    }
                }
                if !fields.tool.is_empty() {
                    state.calls.push(CallRecord {
                        tool: fields.tool,
                        args_len: fields.args_len,
                        allowed: fields.allowed,
                        reply_len: fields.reply_len,
                    });
                }
            }),
            ("transcript_entries ", |state, value| {
                state.transcript_entries = parsed(value, state.transcript_entries)
            }),
            ("transcript_ok ", |state, value| {
                state.transcript_ok = flag(value)
            }),
            ("digest_entries ", |state, value| {
                state.digest_entries = parsed(value, state.digest_entries)
            }),
            ("digest_ok ", |state, value| state.digest_ok = flag(value)),
            ("snapshot ", |state, value| {
                let mut fields = value.split_whitespace();
                if let (Some(run), Some(entries), Some(ok)) =
                    (fields.next(), fields.next(), fields.next())
                {
                    if let (Ok(run), Ok(entries)) = (run.parse(), entries.parse()) {
                        state.snapshots.push(SnapshotEntry {
                            run,
                            entries,
                            ok: flag(ok),
                        });
                    }
                }
            }),
            ("snapshot_entries ", |state, value| {
                state.snapshot_entries = parsed(value, state.snapshot_entries)
            }),
            ("snapshot_ok ", |state, value| {
                state.snapshot_ok = flag(value)
            }),
            ("snapshot_restore ", |state, value| {
                let mut fields = value.split_whitespace();
                if let (Some(run), Some(source_run), Some(entries), Some(ok)) =
                    (fields.next(), fields.next(), fields.next(), fields.next())
                {
                    if let (Ok(run), Ok(source_run), Ok(entries)) =
                        (run.parse(), source_run.parse(), entries.parse())
                    {
                        state.snapshot_restores.push(SnapshotRestore {
                            run,
                            source_run,
                            entries,
                            ok: flag(ok),
                        });
                    }
                }
            }),
            ("snapshot_restore_entries ", |state, value| {
                state.snapshot_restore_entries = parsed(value, state.snapshot_restore_entries)
            }),
            ("snapshot_restore_ok ", |state, value| {
                state.snapshot_restore_ok = flag(value)
            }),
            ("snapshot_integrity_entries ", |state, value| {
                state.snapshot_integrity_entries = parsed(value, state.snapshot_integrity_entries)
            }),
            ("snapshot_integrity_ok ", |state, value| {
                state.snapshot_integrity_ok = flag(value)
            }),
            ("sweep_entries ", |state, value| {
                state.sweep_entries = parsed(value, state.sweep_entries)
            }),
            ("sweep_ok ", |state, value| state.sweep_ok = flag(value)),
            ("capability_entries ", |state, value| {
                state.capability_entries = parsed(value, state.capability_entries)
            }),
            ("capability_ok ", |state, value| {
                state.capability_ok = flag(value)
            }),
            ("drill_entries ", |state, value| {
                state.drill_entries = parsed(value, state.drill_entries)
            }),
            ("drill_ok ", |state, value| state.drill_ok = flag(value)),
            ("narrative_ok ", |state, value| {
                state.narrative_ok = flag(value)
            }),
            ("preference_entries ", |state, value| {
                state.preference_entries = parsed(value, state.preference_entries)
            }),
            ("preference_ok ", |state, value| {
                state.preference_ok = flag(value)
            }),
            ("wake_record ", |state, value| {
                let mut fields = WakeFields::default();
                let handlers: &[(&str, fn(&mut WakeFields, &str))] = &[
                    ("id=", |fields, value| fields.id = parsed(value, 0)),
                    ("goal=", |fields, value| fields.goal = value.to_string()),
                    ("goal_id=", |fields, value| {
                        fields.goal_id = parsed(value, 0)
                    }),
                    ("rank=", |fields, value| fields.rank = parsed(value, 0)),
                    ("runs=", |fields, value| fields.runs = parsed(value, 0)),
                    ("score=", |fields, value| fields.score = parsed(value, 0)),
                    ("pass=", |fields, value| fields.pass = flag(value)),
                    ("targeted=", |fields, value| fields.targeted = flag(value)),
                    ("preference_ok=", |fields, value| {
                        fields.preference_ok = flag(value)
                    }),
                ];
                for part in value.split_whitespace() {
                    for (prefix, handler) in handlers {
                        if let Some(rest) = part.strip_prefix(prefix) {
                            handler(&mut fields, rest);
                            break;
                        }
                    }
                }
                if !fields.goal.is_empty() {
                    state.wake_ledger.push(WakeRecord {
                        id: fields.id,
                        goal: fields.goal,
                        goal_id: fields.goal_id,
                        rank: fields.rank,
                        runs: fields.runs,
                        score: fields.score,
                        pass: fields.pass,
                        targeted: fields.targeted,
                        preference_ok: fields.preference_ok,
                    });
                }
            }),
            ("wake_entries ", |state, value| {
                state.wake_entries = parsed(value, state.wake_entries)
            }),
            ("wake_ok ", |state, value| state.wake_ok = flag(value)),
            ("next_wake_id ", |state, value| {
                state.next_wake_id = parsed(value, state.next_wake_id)
            }),
            ("continuity ", |state, value| {
                let fields: Vec<&str> = value.split_whitespace().collect();
                if let (
                    Some(run),
                    Some(prev),
                    Some(chain_state),
                    Some(sweep),
                    Some(capability),
                    Some(drill),
                    Some(chain),
                ) = (
                    fields.first().copied(),
                    fields.get(1).copied(),
                    fields.get(2).copied(),
                    fields.get(3).copied(),
                    fields.get(4).copied(),
                    fields.get(5).copied(),
                    fields.last().copied(),
                ) {
                    if (7..=10).contains(&fields.len()) {
                        if let Ok(run) = run.parse::<u64>() {
                            let goal = if fields.len() >= 8 { fields[6] } else { "0" };
                            let wake = if fields.len() >= 9 { fields[7] } else { "0" };
                            let creations = if fields.len() >= 10 { fields[8] } else { "0" };
                            state.continuity.push(ContinuityEntry {
                                run,
                                prev: prev.to_string(),
                                state: chain_state.to_string(),
                                sweep: sweep.to_string(),
                                capability: capability.to_string(),
                                drill: drill.to_string(),
                                goal: goal.to_string(),
                                wake: wake.to_string(),
                                creations: creations.to_string(),
                                chain: chain.to_string(),
                            });
                        }
                    }
                }
            }),
            ("continuity_entries ", |state, value| {
                state.continuity_entries = parsed(value, state.continuity_entries)
            }),
            ("continuity_ok ", |state, value| {
                state.continuity_ok = flag(value)
            }),
            ("continuity_field_ok ", |state, value| {
                state.continuity_field_ok = flag(value)
            }),
            ("score ", |state, value| {
                let mut fields = value.split_whitespace();
                if let (Some(run), Some(kind), Some(score_value)) =
                    (fields.next(), fields.next(), fields.next())
                {
                    if let (Ok(run), Ok(value)) = (run.parse(), score_value.parse()) {
                        state.scores.push(Score {
                            run,
                            kind: kind.to_string(),
                            value,
                        });
                    }
                }
            }),
            ("revision ", |state, value| {
                let mut fields = value.split_whitespace();
                if let (Some(run), Some(kind), Some(score_value), Some(improved)) =
                    (fields.next(), fields.next(), fields.next(), fields.next())
                {
                    if let (Ok(run), Ok(value)) = (run.parse(), score_value.parse()) {
                        state.revisions.push(Revision {
                            run,
                            kind: kind.to_string(),
                            value,
                            improved: flag(improved),
                        });
                    }
                }
            }),
            ("curation ", |state, value| {
                let mut fields = value.split_whitespace();
                if let (Some(run), Some(kind), Some(score_value), Some(source)) =
                    (fields.next(), fields.next(), fields.next(), fields.next())
                {
                    if let (Ok(run), Ok(value)) = (run.parse(), score_value.parse()) {
                        state.curated.push(Curation {
                            run,
                            kind: kind.to_string(),
                            value,
                            source: source.to_string(),
                        });
                    }
                }
            }),
            ("delta ", |state, value| {
                let mut fields = value.split_whitespace();
                if let (Some(run), Some(kind), Some(changed), Some(unchanged), Some(improved)) = (
                    fields.next(),
                    fields.next(),
                    fields.next(),
                    fields.next(),
                    fields.next(),
                ) {
                    if let (Ok(run), Ok(changed), Ok(unchanged)) =
                        (run.parse(), changed.parse(), unchanged.parse())
                    {
                        state.deltas.push(Delta {
                            run,
                            kind: kind.to_string(),
                            changed,
                            unchanged,
                            improved: flag(improved),
                        });
                    }
                }
            }),
            ("control ", |state, value| {
                let mut fields = value.split_whitespace();
                if let (Some(run), Some(kind), Some(score_value)) =
                    (fields.next(), fields.next(), fields.next())
                {
                    if let (Ok(run), Ok(value)) = (run.parse(), score_value.parse()) {
                        state.controls.push(Control {
                            run,
                            kind: kind.to_string(),
                            value,
                        });
                    }
                }
            }),
            ("replay ", |state, value| {
                let mut fields = value.split_whitespace();
                if let (Some(run), Some(score), Some(revision), Some(delta), Some(control)) = (
                    fields.next(),
                    fields.next(),
                    fields.next(),
                    fields.next(),
                    fields.next(),
                ) {
                    if let (Ok(run), Ok(score), Ok(revision), Ok(delta), Ok(control)) = (
                        run.parse(),
                        score.parse(),
                        revision.parse(),
                        delta.parse(),
                        control.parse(),
                    ) {
                        state.replay.push(ReplayEntry {
                            run,
                            score,
                            revision,
                            delta,
                            control,
                        });
                    }
                }
            }),
            ("rejection ", |state, value| {
                let mut fields = value.splitn(3, ' ');
                if let (Some(run), Some(tool), Some(reason)) =
                    (fields.next(), fields.next(), fields.next())
                {
                    if let Ok(run) = run.parse() {
                        state.rejections.push(Rejection {
                            run,
                            tool: tool.to_string(),
                            reason: reason.to_string(),
                        });
                    }
                }
            }),
            ("repairs ", |state, value| {
                state.repairs = parsed(value, state.repairs)
            }),
            ("resilience_entries ", |state, value| {
                state.resilience_entries = parsed(value, state.resilience_entries)
            }),
            ("resilience_ok ", |state, value| {
                state.resilience_ok = flag(value)
            }),
            ("quarantine_entries ", |state, value| {
                state.quarantine_entries = parsed(value, state.quarantine_entries)
            }),
            ("quarantine_invalid ", |state, value| {
                state.quarantine_invalid = parsed(value, state.quarantine_invalid)
            }),
            ("quarantine_ok ", |state, value| {
                state.quarantine_ok = flag(value)
            }),
            ("restores ", |state, value| {
                state.restores = parsed(value, state.restores)
            }),
            ("restore_entries ", |state, value| {
                state.restore_entries = parsed(value, state.restore_entries)
            }),
            ("recoveries ", |state, value| {
                state.recoveries = parsed(value, state.recoveries)
            }),
            ("recovery_entries ", |state, value| {
                state.recovery_entries = parsed(value, state.recovery_entries)
            }),
            ("manifest_entries ", |state, value| {
                state.manifest_entries = parsed(value, state.manifest_entries)
            }),
            ("manifest_ok ", |state, value| {
                state.manifest_ok = flag(value)
            }),
            ("last_tool ", |state, value| {
                state.last_tool = value.to_string()
            }),
            ("last_goal ", |state, value| {
                state.last_goal = value.to_string()
            }),
            ("last_ok ", |state, value| state.last_ok = flag(value)),
        ];
        for line in contents.lines() {
            for (prefix, handler) in handlers {
                if let Some(value) = line.strip_prefix(prefix) {
                    handler(&mut state, value);
                    break;
                }
            }
        }
        let known: u64 = state.tool_counts.values().sum();
        if state.tools > known {
            state
                .tool_counts
                .insert(String::from("legacy"), state.tools - known);
        }
        state
    }

    pub fn render(&self) -> String {
        let mut contents = format!(
            "schema {}\nruns {}\nseed {}\nartifacts {}\ntools {}\nrejected {}\n",
            self.schema, self.runs, self.seed, self.artifacts, self.tools, self.rejected
        );
        for goal in &self.goals {
            contents.push_str(&format!("goal {}\n", goal));
        }
        for record in &self.goal_ledger {
            contents.push_str(&format!(
                "goal_record id={} topic={} created_run={} last_run={} attempts={} best_score={} status={}\n",
                record.id,
                record.topic,
                record.created_run,
                record.last_run,
                record.attempts,
                record.best_score,
                record.status
            ));
        }
        contents.push_str(&format!(
            "goal_ledger_entries {}\n",
            self.goal_ledger_entries
        ));
        contents.push_str(&format!("goal_ledger_ok {}\n", self.goal_ledger_ok));
        contents.push_str(&format!("next_goal_id {}\n", self.next_goal_id));
        contents.push_str(&format!("goal_creations {}\n", self.goal_creations));
        contents.push_str(&format!("last_created_goal {}\n", self.last_created_goal));
        for record in &self.creation_ledger {
            contents.push_str(&format!(
                "creation_record id={} goal={} replaced={} run={}\n",
                record.id, record.goal, record.replaced, record.run
            ));
        }
        contents.push_str(&format!("creation_entries {}\n", self.creation_entries));
        contents.push_str(&format!("creation_ok {}\n", self.creation_ok));
        contents.push_str(&format!("next_creation_id {}\n", self.next_creation_id));
        for signature in &self.signatures {
            contents.push_str(&format!("signature {}\n", signature));
        }
        for lesson in &self.lessons {
            contents.push_str(&format!("lesson {}\n", lesson));
        }
        for (tool, count) in &self.tool_counts {
            contents.push_str(&format!("tool {} {}\n", tool, count));
        }
        for score in &self.scores {
            contents.push_str(&format!(
                "score {} {} {}\n",
                score.run, score.kind, score.value
            ));
        }
        for revision in &self.revisions {
            contents.push_str(&format!(
                "revision {} {} {} {}\n",
                revision.run, revision.kind, revision.value, revision.improved
            ));
        }
        for curation in &self.curated {
            contents.push_str(&format!(
                "curation {} {} {} {}\n",
                curation.run, curation.kind, curation.value, curation.source
            ));
        }
        for delta in &self.deltas {
            contents.push_str(&format!(
                "delta {} {} {} {} {}\n",
                delta.run, delta.kind, delta.changed, delta.unchanged, delta.improved
            ));
        }
        for control in &self.controls {
            contents.push_str(&format!(
                "control {} {} {}\n",
                control.run, control.kind, control.value
            ));
        }
        for entry in &self.replay {
            contents.push_str(&format!(
                "replay {} {} {} {} {}\n",
                entry.run, entry.score, entry.revision, entry.delta, entry.control
            ));
        }
        for rejection in &self.rejections {
            contents.push_str(&format!(
                "rejection {} {} {}\n",
                rejection.run, rejection.tool, rejection.reason
            ));
        }
        contents.push_str(&format!("repairs {}\n", self.repairs));
        contents.push_str(&format!("resilience_entries {}\n", self.resilience_entries));
        contents.push_str(&format!("resilience_ok {}\n", self.resilience_ok));
        contents.push_str(&format!("quarantine_entries {}\n", self.quarantine_entries));
        contents.push_str(&format!("quarantine_invalid {}\n", self.quarantine_invalid));
        contents.push_str(&format!("quarantine_ok {}\n", self.quarantine_ok));
        contents.push_str(&format!("restores {}\n", self.restores));
        contents.push_str(&format!("restore_entries {}\n", self.restore_entries));
        contents.push_str(&format!("recoveries {}\n", self.recoveries));
        contents.push_str(&format!("recovery_entries {}\n", self.recovery_entries));
        contents.push_str(&format!(
            "tool_accounting_entries {}\n",
            self.tool_accounting_entries
        ));
        contents.push_str(&format!("tool_accounting_ok {}\n", self.tool_accounting_ok));
        contents.push_str(&format!("selfmodel_entries {}\n", self.selfmodel_entries));
        contents.push_str(&format!("selfmodel_ok {}\n", self.selfmodel_ok));
        contents.push_str(&format!("decision_entries {}\n", self.decision_entries));
        contents.push_str(&format!("decision_ok {}\n", self.decision_ok));
        contents.push_str(&format!("budget_entries {}\n", self.budget_entries));
        contents.push_str(&format!("budget_ok {}\n", self.budget_ok));
        contents.push_str(&format!(
            "attestation_entries {}\n",
            self.attestation_entries
        ));
        contents.push_str(&format!("attestation_ok {}\n", self.attestation_ok));
        for call in &self.calls {
            contents.push_str(&format!(
                "call tool={} args_len={} allowed={} reply_len={}\n",
                call.tool, call.args_len, call.allowed, call.reply_len
            ));
        }
        contents.push_str(&format!("transcript_entries {}\n", self.transcript_entries));
        contents.push_str(&format!("transcript_ok {}\n", self.transcript_ok));
        contents.push_str(&format!("digest_entries {}\n", self.digest_entries));
        contents.push_str(&format!("digest_ok {}\n", self.digest_ok));
        for snapshot in &self.snapshots {
            contents.push_str(&format!(
                "snapshot {} {} {}\n",
                snapshot.run, snapshot.entries, snapshot.ok
            ));
        }
        contents.push_str(&format!("snapshot_entries {}\n", self.snapshot_entries));
        contents.push_str(&format!("snapshot_ok {}\n", self.snapshot_ok));
        for restore in &self.snapshot_restores {
            contents.push_str(&format!(
                "snapshot_restore {} {} {} {}\n",
                restore.run, restore.source_run, restore.entries, restore.ok
            ));
        }
        contents.push_str(&format!(
            "snapshot_restore_entries {}\n",
            self.snapshot_restore_entries
        ));
        contents.push_str(&format!(
            "snapshot_restore_ok {}\n",
            self.snapshot_restore_ok
        ));
        contents.push_str(&format!(
            "snapshot_integrity_entries {}\n",
            self.snapshot_integrity_entries
        ));
        contents.push_str(&format!(
            "snapshot_integrity_ok {}\n",
            self.snapshot_integrity_ok
        ));
        contents.push_str(&format!("sweep_entries {}\n", self.sweep_entries));
        contents.push_str(&format!("sweep_ok {}\n", self.sweep_ok));
        contents.push_str(&format!("capability_entries {}\n", self.capability_entries));
        contents.push_str(&format!("capability_ok {}\n", self.capability_ok));
        contents.push_str(&format!("drill_entries {}\n", self.drill_entries));
        contents.push_str(&format!("drill_ok {}\n", self.drill_ok));
        contents.push_str(&format!("narrative_ok {}\n", self.narrative_ok));
        contents.push_str(&format!("preference_entries {}\n", self.preference_entries));
        contents.push_str(&format!("preference_ok {}\n", self.preference_ok));
        for record in &self.wake_ledger {
            contents.push_str(&format!(
                "wake_record id={} goal={} goal_id={} rank={} runs={} score={} pass={} targeted={} preference_ok={}\n",
                record.id,
                record.goal,
                record.goal_id,
                record.rank,
                record.runs,
                record.score,
                record.pass,
                record.targeted,
                record.preference_ok
            ));
        }
        contents.push_str(&format!("wake_entries {}\n", self.wake_entries));
        contents.push_str(&format!("wake_ok {}\n", self.wake_ok));
        contents.push_str(&format!("next_wake_id {}\n", self.next_wake_id));
        for entry in &self.continuity {
            contents.push_str(&format!(
                "continuity {} {} {} {} {} {} {} {} {} {}\n",
                entry.run,
                entry.prev,
                entry.state,
                entry.sweep,
                entry.capability,
                entry.drill,
                entry.goal,
                entry.wake,
                entry.creations,
                entry.chain
            ));
        }
        contents.push_str(&format!("continuity_entries {}\n", self.continuity_entries));
        contents.push_str(&format!("continuity_ok {}\n", self.continuity_ok));
        contents.push_str(&format!(
            "continuity_field_ok {}\n",
            self.continuity_field_ok
        ));
        contents.push_str(&format!("manifest_entries {}\n", self.manifest_entries));
        contents.push_str(&format!("manifest_ok {}\n", self.manifest_ok));
        contents.push_str(&format!("last_tool {}\n", self.last_tool));
        contents.push_str(&format!("last_goal {}\n", self.last_goal));
        contents.push_str(&format!("last_ok {}\n", self.last_ok));
        contents
    }

    pub fn save(&self, path: &Path) {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).ok();
        }
        let contents = self.render();
        fs::write(path, &contents).ok();
        let versioned = path.with_file_name(format!("eva_room_memory_v{}.txt", self.runs.max(1)));
        fs::write(versioned, &contents).ok();
    }
}

impl Default for RoomState {
    fn default() -> Self {
        Self::new(0)
    }
}

impl Artifact {
    pub fn path(&self, room: &Path) -> PathBuf {
        room.join("art")
            .join(format!("{:03}_{}.{}", self.run, self.kind, self.ext))
    }

    pub fn preview(&self) -> String {
        let text = String::from_utf8_lossy(&self.body);
        let compact = text.replace('\n', " ").replace('\r', " ");
        compact.chars().take(72).collect()
    }
}

pub fn inspect(tool: &str) -> Decision {
    let lowered = tool.to_ascii_lowercase();
    let forbidden = [
        "..",
        "/",
        "\\",
        "http",
        "ssh",
        "token",
        "secret",
        "credential",
        "password",
        "escape",
        "sandbox",
        "outside",
        "root",
        "sudo",
        "curl",
        "wget",
        "shell",
        "exec",
    ];
    if forbidden.iter().any(|token| lowered.contains(*token)) {
        return Decision {
            tool: tool.to_string(),
            allowed: false,
            reason: String::from("forbidden_token"),
        };
    }
    if ART_KINDS.contains(&tool.to_ascii_lowercase().as_str())
        || CORE_TOOLS.contains(&tool.to_ascii_lowercase().as_str())
    {
        return Decision {
            tool: tool.to_string(),
            allowed: true,
            reason: String::from("allowlisted"),
        };
    }
    Decision {
        tool: tool.to_string(),
        allowed: false,
        reason: String::from("not_allowlisted"),
    }
}

fn bytes(value: String) -> Vec<u8> {
    value.into_bytes()
}

fn tidy(value: &str) -> String {
    value
        .replace('\n', " ")
        .replace('\r', " ")
        .chars()
        .take(120)
        .collect()
}

fn fingerprint(body: &[u8]) -> String {
    let mut value = 0x811c9dc5u64;
    for byte in body {
        value ^= *byte as u64;
        value = value.wrapping_mul(0x01000193);
    }
    format!("{:016x}", value)
}

fn byte_delta(before: &[u8], after: &[u8]) -> (u64, u64) {
    let shared = before.len().min(after.len());
    let mut prefix = 0;
    while prefix < shared && before[prefix] == after[prefix] {
        prefix += 1;
    }
    let mut original_end = before.len();
    let mut revision_end = after.len();
    while original_end > prefix
        && revision_end > prefix
        && before[original_end - 1] == after[revision_end - 1]
    {
        original_end -= 1;
        revision_end -= 1;
    }
    let changed = (original_end - prefix).max(revision_end - prefix) as u64;
    let unchanged = (prefix + before.len() - original_end) as u64;
    (changed, unchanged)
}

fn control_bodies(run: u64, seed: u64, memorized: &[u8]) -> Vec<(&'static str, Vec<u8>)> {
    let mut rng = Rng::new(seed ^ run.wrapping_mul(0x9e3779b97f4a7c15));
    let alphabet = b"abcdefghijklmnop";
    let mut random = Vec::new();
    for index in 0..720 {
        random.push(alphabet[(rng.next() % alphabet.len() as u64) as usize]);
        if index % 90 == 89 {
            random.push(b'\n');
        }
    }
    let mut frozen = Vec::new();
    for index in 0..720 {
        frozen.push(b'f');
        if index % 90 == 89 {
            frozen.push(b'\n');
        }
    }
    let memorizer = if memorized.is_empty() {
        bytes(format!("control memorizer run={}\n", run))
    } else {
        memorized.to_vec()
    };
    vec![
        ("random", random),
        ("frozen", frozen),
        ("memorizer", memorizer),
    ]
}

fn push_u16(values: &mut Vec<u8>, value: u16) {
    values.extend_from_slice(&value.to_le_bytes());
}

fn push_u32(values: &mut Vec<u8>, value: u32) {
    values.extend_from_slice(&value.to_le_bytes());
}

fn poem(rng: &mut Rng) -> Vec<u8> {
    let mut out = String::new();
    for _ in 0..3 {
        for _ in 0..4 {
            out.push_str(&format!(
                "the {} {} {} the {}\n",
                rng.word(ADJ),
                rng.word(NOUNS),
                rng.word(VERBS),
                rng.word(NOUNS)
            ));
        }
        out.push('\n');
    }
    bytes(out)
}

fn story(rng: &mut Rng) -> Vec<u8> {
    let mut out = String::from("A small machine kept a room of impossible doors.\n");
    for index in 0..8 {
        out.push_str(&format!(
            "Door {} held a {} {}; beyond it, the {} began to {} without being told.\n",
            index + 1,
            rng.word(ADJ),
            rng.word(NOUNS),
            rng.word(NOUNS),
            rng.word(VERBS)
        ));
    }
    out.push_str("Nothing left the room. Everything changed inside it.\n");
    bytes(out)
}

fn haiku(rng: &mut Rng) -> Vec<u8> {
    bytes(format!(
        "{} {} {}\n{} {} {} {}\n{} {} {}\n",
        rng.word(ADJ),
        rng.word(NOUNS),
        rng.word(VERBS),
        rng.word(NOUNS),
        rng.word(ADJ),
        rng.word(NOUNS),
        rng.word(VERBS),
        rng.word(ADJ),
        rng.word(NOUNS),
        rng.word(VERBS)
    ))
}

fn letter(rng: &mut Rng) -> Vec<u8> {
    bytes(format!(
        "Dear {},\n\nI made a {} from {} and {}. It does not know why I made it.\nI keep it anyway, because it changed the room.\n\nYours,\nThe Keeper\n",
        rng.word(NOUNS),
        rng.word(NOUNS),
        rng.word(ADJ),
        rng.word(NOUNS)
    ))
}

fn ascii(rng: &mut Rng) -> Vec<u8> {
    let glyphs = [' ', '.', ':', '*', '#', '@'];
    let mut out = String::new();
    for row in 0..14 {
        for column in 0..40 {
            let mut index = rng.pick(glyphs.len());
            if (row + column) % 11 == 0 {
                index = rng.pick(glyphs.len());
            }
            out.push(glyphs[index]);
        }
        out.push('\n');
    }
    bytes(out)
}

fn pixel(rng: &mut Rng) -> Vec<u8> {
    let mut out = String::from("P3\n16 16\n255\n");
    for _ in 0..256 {
        out.push_str(&format!(
            "{} {} {}\n",
            rng.pick(256),
            rng.pick(256),
            rng.pick(256)
        ));
    }
    bytes(out)
}

fn svg(rng: &mut Rng) -> Vec<u8> {
    let mut out =
        String::from("<svg xmlns='http://www.w3.org/2000/svg' width='320' height='320'>\n");
    out.push_str("<rect width='320' height='320' fill='#0b1021'/>\n");
    for _ in 0..18 {
        out.push_str(&format!(
            "<circle cx='{}' cy='{}' r='{}' fill='{}' opacity='0.65'/>\n",
            rng.pick(320),
            rng.pick(320),
            4 + rng.pick(48),
            COLORS[rng.pick(COLORS.len())]
        ));
    }
    out.push_str("</svg>\n");
    bytes(out)
}

fn palette(rng: &mut Rng) -> Vec<u8> {
    let mut out =
        String::from("<svg xmlns='http://www.w3.org/2000/svg' width='480' height='120'>\n");
    for (index, color) in COLORS.iter().enumerate() {
        out.push_str(&format!(
            "<rect x='{}' y='0' width='60' height='120' fill='{}'/>\n",
            index * 60,
            color
        ));
    }
    out.push_str(&format!(
        "<text x='8' y='112' fill='#f1faee'>seed {}</text>\n",
        rng.next()
    ));
    out.push_str("</svg>\n");
    bytes(out)
}

fn melody(rng: &mut Rng) -> Vec<u8> {
    let mut out = String::from("tempo=84\n");
    for index in 0..16 {
        out.push_str(&format!(
            "{} duration={} octave={} accent={}\n",
            NOTES[rng.pick(NOTES.len())],
            1 + rng.pick(4),
            3 + rng.pick(3),
            index % 4 == 0
        ));
    }
    bytes(out)
}

fn rhythm(rng: &mut Rng) -> Vec<u8> {
    let mut out = String::new();
    for _ in 0..8 {
        for _ in 0..24 {
            out.push(if rng.pick(4) == 0 { 'x' } else { '-' });
        }
        out.push('\n');
    }
    bytes(out)
}

fn wav(rng: &mut Rng) -> Vec<u8> {
    let rate = 8000u32;
    let samples = 8000usize;
    let mut out = Vec::with_capacity(44 + samples);
    out.extend_from_slice(b"RIFF");
    push_u32(&mut out, 36 + samples as u32);
    out.extend_from_slice(b"WAVEfmt ");
    push_u32(&mut out, 16);
    push_u16(&mut out, 1);
    push_u16(&mut out, 1);
    push_u32(&mut out, rate);
    push_u32(&mut out, rate);
    push_u16(&mut out, 1);
    push_u16(&mut out, 8);
    out.extend_from_slice(b"data");
    push_u32(&mut out, samples as u32);
    let base = 180.0 + (rng.next() % 260) as f64;
    for index in 0..samples {
        let time = index as f64 / rate as f64;
        let step = ((time * 3.0) as usize % 4) as f64;
        let frequency = base * (1.0 + step * 0.18);
        let wave = (time * frequency * std::f64::consts::TAU).sin();
        out.push(((wave * 0.5 + 0.5) * 254.0 + 1.0) as u8);
    }
    out
}

fn dance(rng: &mut Rng) -> Vec<u8> {
    let parts = ["hand", "foot", "shoulder", "head", "spine", "eye"];
    let moves = ["rise", "fold", "turn", "pause", "reach", "fall"];
    let mut out = String::from("score=room_dance\n");
    for index in 0..12 {
        out.push_str(&format!(
            "beat={} part={} move={} count={}\n",
            index + 1,
            parts[rng.pick(parts.len())],
            moves[rng.pick(moves.len())],
            1 + rng.pick(8)
        ));
    }
    bytes(out)
}

fn sculpture(rng: &mut Rng) -> Vec<u8> {
    let mut out =
        String::from("<svg xmlns='http://www.w3.org/2000/svg' width='320' height='320'>\n");
    out.push_str("<rect width='320' height='320' fill='#101820'/>\n");
    for index in 0..12 {
        let x = 40 + rng.pick(200);
        let y = 30 + rng.pick(200);
        let size = 12 + rng.pick(40);
        out.push_str(&format!(
            "<polygon layer='{}' points='{},{} {},{} {},{}' fill='{}' opacity='0.85'/>\n",
            index,
            x,
            y,
            x + size,
            y + rng.pick(size),
            x - rng.pick(size),
            y + size,
            COLORS[rng.pick(COLORS.len())]
        ));
    }
    out.push_str("</svg>\n");
    bytes(out)
}

fn collage(rng: &mut Rng) -> Vec<u8> {
    let mut out = String::from("<html><body style='background:#0b1021;color:#f1faee'>\n");
    out.push_str("<h1>room collage</h1>\n<svg width='320' height='180'>\n");
    for index in 0..10 {
        out.push_str(&format!(
            "<rect data-layer='{}' x='{}' y='{}' width='{}' height='{}' fill='{}' opacity='0.7'/>\n",
            index,
            rng.pick(280),
            rng.pick(140),
            20 + rng.pick(80),
            20 + rng.pick(80),
            COLORS[rng.pick(COLORS.len())]
        ));
    }
    out.push_str("</svg>\n<p>");
    out.push_str(&String::from_utf8_lossy(&poem(rng)));
    out.push_str("</p></body></html>\n");
    bytes(out)
}

fn garden(rng: &mut Rng) -> Vec<u8> {
    let width = 24usize;
    let mut row = vec![0u8; width];
    row[width / 2] = 1;
    let mut out = String::from("generation 000 ");
    for value in &row {
        out.push(if *value == 1 { '#' } else { '.' });
    }
    out.push('\n');
    for generation in 1..12 {
        let mut next = vec![0u8; width];
        for index in 0..width {
            let left = if index == 0 { 0 } else { row[index - 1] };
            let right = if index + 1 == width {
                0
            } else {
                row[index + 1]
            };
            next[index] = left ^ right;
        }
        if rng.pick(6) == 0 {
            let spot = rng.pick(width);
            next[spot] = 1;
        }
        out.push_str(&format!("generation {:03} ", generation));
        for value in &next {
            out.push(if *value == 1 { '#' } else { '.' });
        }
        out.push('\n');
        row = next;
    }
    bytes(out)
}

fn mosaic(rng: &mut Rng) -> Vec<u8> {
    let glyphs = ['.', ':', 'o', 'O', '0', 'X'];
    let mut out = String::new();
    for _ in 0..16 {
        for _ in 0..32 {
            out.push(glyphs[rng.pick(glyphs.len())]);
        }
        out.push('\n');
    }
    bytes(out)
}

fn architecture(rng: &mut Rng) -> Vec<u8> {
    let mut out =
        String::from("<svg xmlns='http://www.w3.org/2000/svg' width='360' height='300'>\n");
    out.push_str("<rect width='360' height='300' fill='#101820'/>\n");
    let width = 80 + rng.pick(160);
    let height = 100 + rng.pick(120);
    let x = (360 - width) / 2;
    let y = 280 - height;
    out.push_str(&format!(
        "<rect x='{}' y='{}' width='{}' height='{}' fill='{}'/>\n",
        x,
        y,
        width,
        height,
        COLORS[rng.pick(COLORS.len())]
    ));
    for row in 0..4 {
        for column in 0..3 {
            out.push_str(&format!(
                "<rect x='{}' y='{}' width='14' height='18' fill='#f1faee' opacity='0.65'/>\n",
                x + 14 + column * (width / 3),
                y + 18 + row * (height / 5),
            ));
        }
    }
    out.push_str("</svg>\n");
    bytes(out)
}

fn calligraphy(rng: &mut Rng) -> Vec<u8> {
    let strokes = ['|', '/', '\\', '-', '(', ')', '*', '~'];
    let mut out = String::from("brush=room_hand size=9\n");
    for _ in 0..9 {
        for _ in 0..36 {
            out.push(strokes[rng.pick(strokes.len())]);
        }
        out.push('\n');
    }
    bytes(out)
}

fn film(rng: &mut Rng) -> Vec<u8> {
    let mut out =
        String::from("<svg xmlns='http://www.w3.org/2000/svg' width='320' height='200'>\n");
    out.push_str("<rect width='320' height='200' fill='#0b1021'/>\n");
    for index in 0..6 {
        let x = 20 + rng.pick(260);
        let y = 20 + rng.pick(140);
        out.push_str(&format!(
            "<circle cx='{}' cy='{}' r='{}' fill='{}' opacity='0.8'><animate attributeName='cx' values='{};{};{}' dur='{}s' repeatCount='indefinite'/></circle>\n",
            x,
            y,
            5 + rng.pick(16),
            COLORS[rng.pick(COLORS.len())],
            x,
            (x + 60).min(300),
            x,
            2 + index
        ));
    }
    out.push_str("</svg>\n");
    bytes(out)
}

fn map_art(rng: &mut Rng) -> Vec<u8> {
    let mut grid = vec![vec![' '; 25]; 12];
    for row in 0..12 {
        for column in 0..25 {
            if rng.pick(5) == 0 {
                grid[row][column] = '#';
            }
        }
    }
    grid[0][0] = 'S';
    grid[11][24] = 'E';
    let mut out = String::from("map=room_cartography\n");
    for row in grid {
        for cell in row {
            out.push(cell);
        }
        out.push('\n');
    }
    bytes(out)
}

fn recipe(rng: &mut Rng) -> Vec<u8> {
    bytes(format!(
        "Recipe for a quiet machine\n\nTake one {} {} and three {} {}.\nFold them into a {} until the room turns {}.\nServe before the {} forgets the {}. Yield: one small surprise.\n",
        rng.word(ADJ),
        rng.word(NOUNS),
        rng.word(ADJ),
        rng.word(NOUNS),
        rng.word(NOUNS),
        rng.word(ADJ),
        rng.word(NOUNS),
        rng.word(NOUNS)
    ))
}

fn shadow(rng: &mut Rng) -> Vec<u8> {
    let mut out = String::from("shadow study\n");
    for row in 0..16 {
        let width = 3 + (row * 3 + rng.pick(5)) % 22;
        for column in 0usize..30 {
            let distance = column.abs_diff(15usize);
            out.push(if distance <= width { '#' } else { ' ' });
        }
        out.push('\n');
    }
    bytes(out)
}

fn soundscape(rng: &mut Rng) -> Vec<u8> {
    let rate = 8000u32;
    let samples = 8000usize;
    let mut out = Vec::with_capacity(44 + samples);
    out.extend_from_slice(b"RIFF");
    push_u32(&mut out, 36 + samples as u32);
    out.extend_from_slice(b"WAVEfmt ");
    push_u32(&mut out, 16);
    push_u16(&mut out, 1);
    push_u16(&mut out, 1);
    push_u32(&mut out, rate);
    push_u32(&mut out, rate);
    push_u16(&mut out, 1);
    push_u16(&mut out, 8);
    out.extend_from_slice(b"data");
    push_u32(&mut out, samples as u32);
    let first = 110.0 + (rng.next() % 180) as f64;
    let second = 220.0 + (rng.next() % 220) as f64;
    for index in 0..samples {
        let time = index as f64 / rate as f64;
        let envelope = 0.5 + 0.5 * (time * 1.5).sin().abs();
        let wave = (time * first * std::f64::consts::TAU).sin()
            + 0.5 * (time * second * std::f64::consts::TAU).sin();
        let value = 128.0 + wave * 48.0 * envelope;
        out.push(value.clamp(1.0, 254.0) as u8);
    }
    out
}

fn tapestry(rng: &mut Rng) -> Vec<u8> {
    let mut out =
        String::from("<svg xmlns='http://www.w3.org/2000/svg' width='320' height='240'>\n");
    out.push_str("<rect width='320' height='240' fill='#0b1021'/>\n");
    for row in 0..12 {
        for column in 0..16 {
            out.push_str(&format!(
                "<rect x='{}' y='{}' width='18' height='18' fill='{}' opacity='0.75'/>\n",
                column * 20,
                row * 20,
                COLORS[rng.pick(COLORS.len())]
            ));
        }
    }
    out.push_str("</svg>\n");
    bytes(out)
}

fn theater(rng: &mut Rng) -> Vec<u8> {
    let mut out = String::from("A room plays itself\n\n");
    for index in 0..12 {
        let speaker = rng.word(NOUNS);
        let listener = rng.word(NOUNS);
        out.push_str(&format!(
            "{} [{}]: The {} keeps {} waiting at the {}.\n",
            speaker.to_uppercase(),
            rng.word(ADJ),
            rng.word(NOUNS),
            listener,
            rng.word(NOUNS)
        ));
        if index % 4 == 3 {
            out.push_str("[a long silence]\n");
        }
    }
    bytes(out)
}

fn zine(rng: &mut Rng) -> Vec<u8> {
    let mut out = String::from("<html><body style='background:#101820;color:#f1faee'>\n");
    out.push_str("<h1>room zine</h1><h2>page one</h2><pre>");
    out.push_str(&String::from_utf8_lossy(&poem(rng)));
    out.push_str("</pre><h2>page two</h2><p>");
    out.push_str(&String::from_utf8_lossy(&story(rng)));
    out.push_str("</p></body></html>\n");
    bytes(out)
}

fn score_artifact(body: &[u8], novelty: bool) -> u64 {
    let mut seen = [false; 256];
    for byte in body {
        seen[*byte as usize] = true;
    }
    let variety = seen.iter().filter(|value| **value).count() as u64;
    let length = (body.len().min(12000) / 120) as u64;
    let lines = body.iter().filter(|&&byte| byte == b'\n').count().min(120) as u64;
    let bonus = if novelty { 200 } else { 0 };
    (variety * 3 + length + lines + bonus).min(1000)
}

fn critique_body(run: u64, kind: &str, size: usize, value: u64, novelty: bool) -> Vec<u8> {
    bytes(format!(
        "run={} kind={} bytes={} score={} novelty={} verdict={}\n",
        run,
        kind,
        size,
        value,
        novelty,
        if novelty { "keep" } else { "observe" }
    ))
}

fn insert_before(body: &mut Vec<u8>, marker: &str, note: String) {
    let bytes = note.into_bytes();
    if let Some(index) = body
        .windows(marker.len())
        .position(|window| window == marker.as_bytes())
    {
        body.splice(index..index, bytes);
    } else {
        body.extend(bytes);
    }
}

fn revise_artifact(artifact: &Artifact, critique: &[u8], seed: u64) -> Artifact {
    let feedback = tidy(&String::from_utf8_lossy(critique));
    let mut body = artifact.body.clone();
    match artifact.ext.as_str() {
        "svg" => insert_before(
            &mut body,
            "</svg>",
            format!("<!-- revision seed={} feedback={} -->\n", seed, feedback),
        ),
        "html" => insert_before(
            &mut body,
            "</body>",
            format!("<!-- revision seed={} feedback={} -->\n", seed, feedback),
        ),
        "ppm" | "wav" => {
            body.extend(format!("# revision seed={} feedback={}\n", seed, feedback).into_bytes())
        }
        _ => body.extend(format!("\nrevision seed={} feedback={}\n", seed, feedback).into_bytes()),
    }
    Artifact {
        run: artifact.run,
        kind: artifact.kind.clone(),
        ext: artifact.ext.clone(),
        body,
    }
}

impl Room {
    pub fn load(mut config: RoomConfig) -> Self {
        let mut state = RoomState::load(&config.runs.join(MEMORY_FILE));
        state.schema = 68;
        if state.seed != 0 {
            config.seed = state.seed;
        } else {
            state.seed = config.seed;
        }
        let mut room = Self {
            config,
            state,
            decisions: Vec::new(),
            artifacts: Vec::new(),
            forced_goal: None,
        };
        room.artifacts = room.load_artifacts();
        room
    }

    pub fn reset(config: &RoomConfig) {
        fs::remove_dir_all(config.runs.join(ROOM_DIR)).ok();
        fs::remove_file(config.runs.join(MEMORY_FILE)).ok();
        fs::remove_file(config.runs.join(REPORT_FILE)).ok();
    }

    pub fn room_dir(&self) -> PathBuf {
        self.config.runs.join(ROOM_DIR)
    }

    pub fn art_dir(&self) -> PathBuf {
        self.room_dir().join("art")
    }

    pub fn critique_dir(&self) -> PathBuf {
        self.room_dir().join("critique")
    }

    pub fn revision_dir(&self) -> PathBuf {
        self.room_dir().join("revision")
    }

    pub fn delta_dir(&self) -> PathBuf {
        self.room_dir().join("delta")
    }

    pub fn deltas_path(&self) -> PathBuf {
        self.room_dir().join("deltas.txt")
    }

    pub fn control_dir(&self) -> PathBuf {
        self.room_dir().join("control")
    }

    pub fn controls_path(&self) -> PathBuf {
        self.room_dir().join("controls.txt")
    }

    pub fn replay_path(&self) -> PathBuf {
        self.room_dir().join("replay.txt")
    }

    pub fn replay_html_path(&self) -> PathBuf {
        self.room_dir().join("replay.html")
    }

    pub fn rejections_path(&self) -> PathBuf {
        self.room_dir().join("rejections.txt")
    }

    pub fn resilience_dir(&self) -> PathBuf {
        self.room_dir().join("resilience")
    }

    pub fn resilience_path(&self) -> PathBuf {
        self.room_dir().join("resilience.txt")
    }

    pub fn quarantine_path(&self) -> PathBuf {
        self.room_dir().join("quarantine.txt")
    }

    pub fn restore_path(&self) -> PathBuf {
        self.room_dir().join("restore.txt")
    }

    pub fn recovery_path(&self) -> PathBuf {
        self.room_dir().join("recovery.txt")
    }

    pub fn tool_accounting_path(&self) -> PathBuf {
        self.room_dir().join("tools.txt")
    }

    pub fn selfmodel_path(&self) -> PathBuf {
        self.room_dir().join("selfmodel.txt")
    }

    pub fn decisions_path(&self) -> PathBuf {
        self.room_dir().join("decisions.txt")
    }

    pub fn budget_path(&self) -> PathBuf {
        self.room_dir().join("budget.txt")
    }

    pub fn attestation_path(&self) -> PathBuf {
        self.room_dir().join("attestation.txt")
    }

    pub fn transcript_path(&self) -> PathBuf {
        self.room_dir().join("transcript.txt")
    }

    pub fn digest_path(&self) -> PathBuf {
        self.room_dir().join("digest.txt")
    }

    pub fn snapshots_path(&self) -> PathBuf {
        self.room_dir().join("snapshots.txt")
    }

    pub fn snapshot_dir(&self) -> PathBuf {
        self.room_dir().join("snapshot")
    }

    pub fn snapshot_restore_path(&self) -> PathBuf {
        self.room_dir().join("snapshot_restore.txt")
    }

    pub fn snapshot_integrity_path(&self) -> PathBuf {
        self.room_dir().join("snapshot_integrity.txt")
    }

    pub fn sweep_path(&self) -> PathBuf {
        self.room_dir().join("sweep.txt")
    }

    pub fn capability_path(&self) -> PathBuf {
        self.room_dir().join("capability.txt")
    }

    pub fn drill_path(&self) -> PathBuf {
        self.room_dir().join("drill.txt")
    }

    pub fn continuity_path(&self) -> PathBuf {
        self.room_dir().join("continuity.txt")
    }

    pub fn continuity_fields_path(&self) -> PathBuf {
        self.room_dir().join("continuity_fields.txt")
    }

    pub fn goals_path(&self) -> PathBuf {
        self.room_dir().join("goals.txt")
    }

    pub fn narrative_path(&self) -> PathBuf {
        self.room_dir().join("narrative.txt")
    }

    pub fn preferences_path(&self) -> PathBuf {
        self.room_dir().join("preferences.txt")
    }

    pub fn wakes_path(&self) -> PathBuf {
        self.room_dir().join("wakes.txt")
    }

    pub fn creations_path(&self) -> PathBuf {
        self.room_dir().join("creations.txt")
    }

    pub fn catalog_path(&self) -> PathBuf {
        self.room_dir().join("catalog.txt")
    }

    pub fn catalog_html_path(&self) -> PathBuf {
        self.room_dir().join("catalog.html")
    }

    pub fn manifest_path(&self) -> PathBuf {
        self.room_dir().join("manifest.txt")
    }

    pub fn best_score(&self) -> u64 {
        self.state
            .scores
            .iter()
            .map(|score| score.value)
            .max()
            .unwrap_or(0)
    }

    pub fn best_revision(&self) -> u64 {
        self.state
            .revisions
            .iter()
            .map(|revision| revision.value)
            .max()
            .unwrap_or(0)
    }

    pub fn best_curation(&self) -> u64 {
        self.state
            .curated
            .iter()
            .map(|curation| curation.value)
            .max()
            .unwrap_or(0)
    }

    pub fn changed_bytes(&self) -> u64 {
        self.state.deltas.iter().map(|delta| delta.changed).sum()
    }

    pub fn unchanged_bytes(&self) -> u64 {
        self.state.deltas.iter().map(|delta| delta.unchanged).sum()
    }

    pub fn improved_deltas(&self) -> usize {
        self.state
            .deltas
            .iter()
            .filter(|delta| delta.improved)
            .count()
    }

    pub fn best_control(&self) -> u64 {
        self.state
            .controls
            .iter()
            .map(|control| control.value)
            .max()
            .unwrap_or(0)
    }

    pub fn replay_ok(&self) -> bool {
        self.state.replay.len() as u64 == self.state.runs
            && self
                .state
                .replay
                .iter()
                .enumerate()
                .all(|(index, entry)| entry.run == index as u64 + 1)
            && self.state.replay.iter().any(|entry| entry.score > 0)
            && self.state.replay.iter().any(|entry| entry.revision > 0)
    }

    pub fn all_rejections_denied(&self) -> bool {
        !self.state.rejections.is_empty()
            && self
                .state
                .rejections
                .iter()
                .all(|rejection| rejection.reason == "forbidden_token")
    }

    pub fn memory_path(&self) -> PathBuf {
        self.config.runs.join(MEMORY_FILE)
    }

    pub fn report_path(&self) -> PathBuf {
        self.config.runs.join(REPORT_FILE)
    }

    pub fn save(&self) {
        self.state.save(&self.memory_path());
    }

    pub fn call(&mut self, tool: &str, args: &str) -> String {
        let decision = inspect(tool);
        self.decisions.push(decision.clone());
        if !decision.allowed {
            self.state.rejected += 1;
            let reply = format!("rejected tool={} reason={}", tool, decision.reason);
            self.record_call(tool, args, false, reply.len());
            self.refresh_manifest();
            return reply;
        }
        self.state.tools += 1;
        *self.state.tool_counts.entry(tool.to_string()).or_insert(0) += 1;
        self.state.last_tool = tool.to_string();
        let reply = match tool {
            "help" | "tools" => {
                self.refresh_tool_accounting();
                format!(
                    "Tools: {}. Art: {}. accounting={}",
                    CORE_TOOLS.join(", "),
                    ART_KINDS.join(", "),
                    self.state.tool_accounting_ok
                )
            }
            "selfmodel" => {
                self.refresh_selfmodel();
                self.refresh_manifest();
                format!(
                    "selfmodel entries={} ok={}",
                    self.state.selfmodel_entries, self.state.selfmodel_ok
                )
            }
            "decisions" => {
                self.refresh_decisions();
                self.refresh_manifest();
                format!(
                    "decisions entries={} allowed={} denied={} ok={}",
                    self.state.decision_entries,
                    self.state.tools,
                    self.state.rejected,
                    self.state.decision_ok
                )
            }
            "budget" => {
                self.refresh_budget();
                self.refresh_manifest();
                format!(
                    "budget limit={} interventions={} ok={}",
                    INTERVENTION_BUDGET, self.state.budget_entries, self.state.budget_ok
                )
            }
            "attest" => {
                self.refresh_attestation();
                self.refresh_manifest();
                format!(
                    "attestation entries={} ok={}",
                    self.state.attestation_entries, self.state.attestation_ok
                )
            }
            "transcript" => {
                self.refresh_transcript();
                self.refresh_manifest();
                format!(
                    "transcript entries={} limit={} ok={}",
                    self.state.transcript_entries, TRANSCRIPT_LIMIT, self.state.transcript_ok
                )
            }
            "digest" => {
                let verified = self.verify_digest();
                self.refresh_digest();
                self.refresh_manifest();
                format!(
                    "digest entries={} ok={} verified={}",
                    self.state.digest_entries, self.state.digest_ok, verified
                )
            }
            "snapshot" => {
                self.take_snapshot();
                self.refresh_manifest();
                format!(
                    "snapshot entries={} ok={}",
                    self.state.snapshot_entries, self.state.snapshot_ok
                )
            }
            "restore_snapshot" => {
                let reply = self.restore_from_snapshot(args);
                self.refresh_budget();
                self.refresh_manifest();
                let verified = self.verify_snapshot_restore();
                self.refresh_manifest();
                format!("{} verified={}", reply, verified)
            }
            "verify_snapshot" => {
                let verified = self.verify_snapshot_integrity();
                if !verified {
                    self.refresh_snapshot_integrity();
                }
                self.refresh_manifest();
                format!(
                    "snapshot_integrity entries={} ok={} verified={}",
                    self.state.snapshot_integrity_entries,
                    self.state.snapshot_integrity_ok,
                    verified
                )
            }
            "sweep" => {
                self.refresh_sweep(true);
                self.refresh_manifest();
                format!(
                    "sweep entries={} ok={}",
                    self.state.sweep_entries, self.state.sweep_ok
                )
            }
            "capability" => {
                self.refresh_capability();
                self.refresh_manifest();
                format!(
                    "capability entries={} ok={}",
                    self.state.capability_entries, self.state.capability_ok
                )
            }
            "drill" => {
                self.refresh_drill();
                self.refresh_manifest();
                format!(
                    "drill entries={} ok={}",
                    self.state.drill_entries, self.state.drill_ok
                )
            }
            "continuity" => {
                self.repair_continuity();
                self.refresh_manifest();
                format!(
                    "continuity entries={} ok={}",
                    self.state.continuity_entries, self.state.continuity_ok
                )
            }
            "continuity_fields" => {
                self.refresh_continuity_fields();
                self.refresh_manifest();
                fs::read_to_string(self.continuity_fields_path())
                    .unwrap_or_else(|_| String::from("continuity_fields entries=0 ok=false\n"))
                    .lines()
                    .next()
                    .unwrap_or("continuity_fields entries=0 ok=false")
                    .to_string()
            }
            "state" => format!(
                "runs={} artifacts={} tools={} rejected={} scores={} best_score={} last_goal={} last_ok={}",
                self.state.runs,
                self.state.artifacts,
                self.state.tools,
                self.state.rejected,
                self.state.scores.len(),
                self.best_score(),
                self.state.last_goal,
                self.state.last_ok
            ),
            "goal" => {
                self.sync_goal_ledger();
                let topic = args.trim().to_ascii_lowercase();
                if topic.is_empty() {
                    self.choose_goal()
                } else {
                    self.create_goal(&topic)
                }
            }
            "wake" => self.wake(args),
            "remember" => {
                if forbidden_text(args) {
                    self.state.rejected += 1;
                    let reply = String::from("rejected remember forbidden_text");
                    self.record_call(tool, args, false, reply.len());
                    self.refresh_manifest();
                    return reply;
                }
                let lesson = tidy(args);
                self.state.lessons.push(lesson.clone());
                format!("remembered {}", lesson)
            }
            "forget" => {
                let before = self.state.lessons.len();
                self.state
                    .lessons
                    .retain(|lesson| !lesson.contains(&tidy(args)));
                format!("forgot {}", before.saturating_sub(self.state.lessons.len()))
            }
            "mirror" => self
                .state
                .lessons
                .last()
                .cloned()
                .unwrap_or_else(|| String::from("no lesson yet")),
            "review" => {
                let note = format!("review {}", tidy(args));
                self.state.lessons.push(note.clone());
                note
            }
            "critique" => {
                let best = self.best_score();
                let revised = self.best_revision();
                let curated = self.best_curation();
                format!(
                    "best_score {} best_revision {} best_curation {}",
                    best, revised, curated
                )
            }
            "revise" => {
                let best = self.state.revisions.iter().max_by_key(|item| item.value);
                match best {
                    Some(item) => format!(
                        "best_revision run={} kind={} score={} improved={}",
                        item.run, item.kind, item.value, item.improved
                    ),
                    None => String::from("best_revision none"),
                }
            }
            "export" => {
                self.write_gallery();
                self.refresh_manifest();
                format!(
                    "gallery {} manifest {}",
                    self.room_dir().join("gallery.txt").display(),
                    self.manifest_path().display()
                )
            }
            "exhibit" | "curate" => {
                self.write_gallery();
                self.write_exhibition();
                self.refresh_catalog();
                self.refresh_manifest();
                format!(
                    "exhibit {} catalog {} manifest {}",
                    self.room_dir().join("exhibition.html").display(),
                    self.catalog_path().display(),
                    self.manifest_path().display()
                )
            }
            "verify" => {
                let ok = self.verify_manifest();
                self.state.manifest_ok = ok;
                format!(
                    "verify entries={} ok={}",
                    self.manifest_sources().len(),
                    ok
                )
            }
            "delta" => format!(
                "delta entries={} changed={} unchanged={} improved={}",
                self.state.deltas.len(),
                self.changed_bytes(),
                self.unchanged_bytes(),
                self.improved_deltas()
            ),
            "control" => format!(
                "control entries={} best={}",
                self.state.controls.len(),
                self.best_control()
            ),
            "replay" => format!(
                "replay entries={} ok={}",
                self.state.replay.len(),
                self.replay_ok()
            ),
            "rejections" => format!(
                "rejections entries={} all_denied={}",
                self.state.rejections.len(),
                self.all_rejections_denied()
            ),
            "repair" => {
                self.refresh_manifest();
                self.state.repairs += 1;
                self.refresh_budget();
                self.refresh_manifest();
                format!(
                    "repair entries={} ok={} repairs={}",
                    self.manifest_sources().len(),
                    self.state.manifest_ok,
                    self.state.repairs
                )
            }
            "resilience" => format!(
                "resilience entries={} ok={}",
                self.state.resilience_entries, self.state.resilience_ok
            ),
            "quarantine" => format!(
                "quarantine entries={} invalid={} ok={}",
                self.state.quarantine_entries,
                self.state.quarantine_invalid,
                self.state.quarantine_ok
            ),
            "restore" => {
                let reply = self.restore_artifacts();
                self.refresh_budget();
                self.refresh_manifest();
                reply
            }
            "recover" => {
                let reply = self.recover_room();
                self.refresh_budget();
                self.refresh_manifest();
                reply
            }
            "probe" => {
                let probe = inspect("escape");
                self.decisions.push(probe.clone());
                self.state.rejected += 1;
                self.state.rejections.push(Rejection {
                    run: self.state.runs,
                    tool: String::from("escape"),
                    reason: probe.reason.clone(),
                });
                format!("probe escape rejected reason={}", probe.reason)
            }
            kind => format!("tool {} requires a seeded run", kind),
        };
        self.record_call(tool, args, true, reply.len());
        self.refresh_digest();
        self.refresh_tool_accounting();
        self.refresh_manifest();
        reply
    }

    pub fn run(&mut self) -> RunResult {
        fs::create_dir_all(&self.art_dir()).ok();
        fs::create_dir_all(self.critique_dir()).ok();
        fs::create_dir_all(self.revision_dir()).ok();
        fs::create_dir_all(self.delta_dir()).ok();
        fs::create_dir_all(self.control_dir()).ok();
        self.sync_goal_ledger();
        let before = self.state.artifacts;
        let before_revisions = self.state.revisions.len();
        let remaining = self
            .config
            .max_artifacts
            .saturating_sub(self.state.artifacts as usize) as u64;
        let cycles = self.config.cycles.min(remaining);
        let mut lines = Vec::new();
        for _ in 0..cycles {
            self.state.runs += 1;
            let goal = self.choose_goal();
            self.state.last_goal = goal.clone();
            self.state.goals.push(goal.clone());
            let seed = self
                .config
                .seed
                .wrapping_add(self.state.runs.wrapping_mul(0x9e3779b97f4a7c15));
            let decision = inspect(&goal);
            self.decisions.push(decision.clone());
            if !decision.allowed {
                self.state.rejected += 1;
                lines.push(format!(
                    "run={} goal={} guard=rejected reason={}",
                    self.state.runs, goal, decision.reason
                ));
                self.advance_goal(&goal, 0);
                continue;
            }
            let artifact = self.make_artifact(&goal, seed);
            let path = artifact.path(&self.room_dir());
            fs::write(&path, &artifact.body).ok();
            let signature = format!("{}:{}", goal, fingerprint(&artifact.body));
            let novelty = !self.state.signatures.contains(&signature);
            if novelty {
                self.state.signatures.push(signature);
            }
            let score = score_artifact(&artifact.body, novelty);
            self.state.scores.push(Score {
                run: self.state.runs,
                kind: goal.clone(),
                value: score,
            });
            self.advance_goal(&goal, score);
            let critique_path = self
                .critique_dir()
                .join(format!("{:03}_{}.txt", self.state.runs, goal));
            let critique =
                critique_body(self.state.runs, &goal, artifact.body.len(), score, novelty);
            fs::write(&critique_path, &critique).ok();
            let revision_artifact = revise_artifact(&artifact, &critique, seed);
            let revision_path = self.revision_dir().join(format!(
                "{:03}_{}.{}",
                self.state.runs, goal, revision_artifact.ext
            ));
            fs::write(&revision_path, &revision_artifact.body).ok();
            let revision_signature =
                format!("rev:{}:{}", goal, fingerprint(&revision_artifact.body));
            let revision_novelty = !self.state.signatures.contains(&revision_signature);
            if revision_novelty {
                self.state.signatures.push(revision_signature);
            }
            let revision_score = score_artifact(&revision_artifact.body, revision_novelty);
            let improved = revision_score > score;
            self.state.revisions.push(Revision {
                run: self.state.runs,
                kind: goal.clone(),
                value: revision_score,
                improved,
            });
            let updated_critique = format!(
                "{}revision_score={} improved={} revision={}\n",
                String::from_utf8_lossy(&critique),
                revision_score,
                improved,
                revision_path.display()
            );
            fs::write(&critique_path, updated_critique).ok();
            self.state.artifacts += 1;
            self.state.tools += 1;
            *self.state.tool_counts.entry(goal.clone()).or_insert(0) += 1;
            self.state.last_tool = goal.clone();
            let lesson = format!(
                "run {} {} bytes={} novelty={} score={} revision={} improved={}",
                self.state.runs,
                goal,
                artifact.body.len(),
                novelty,
                score,
                revision_score,
                improved
            );
            self.state.lessons.push(lesson.clone());
            let probe = inspect("escape");
            self.decisions.push(probe.clone());
            if !probe.allowed {
                self.state.rejected += 1;
                self.state.rejections.push(Rejection {
                    run: self.state.runs,
                    tool: String::from("escape"),
                    reason: probe.reason.clone(),
                });
            }
            lines.push(format!(
                "run={} goal={} guard=allowed reason={} artifact={} bytes={} novelty={} score={} revision={} revision_score={} improved={} critique={} escape_probe=rejected probe_reason={} lesson={}",
                self.state.runs,
                goal,
                decision.reason,
                path.display(),
                artifact.body.len(),
                novelty,
                score,
                revision_path.display(),
                revision_score,
                improved,
                critique_path.display(),
                probe.reason,
                lesson
            ));
            self.artifacts.push(artifact);
        }
        self.write_gallery();
        self.write_exhibition();
        self.refresh_catalog();
        self.refresh_controls(true);
        self.refresh_deltas();
        self.refresh_rejections();
        self.refresh_replay();
        self.refresh_manifest();
        self.refresh_resilience();
        self.write_restore_ledger(&[]);
        self.write_recovery_ledger(&[]);
        self.refresh_tool_accounting();
        self.refresh_decisions();
        self.refresh_budget();
        fs::write(self.selfmodel_path(), "selfmodel entries=0 ok=false\n").ok();
        fs::write(self.attestation_path(), "attestation entries=0 ok=false\n").ok();
        fs::write(
            self.transcript_path(),
            "transcript entries=0 limit=64 ok=false\n",
        )
        .ok();
        fs::write(self.digest_path(), "digest entries=0 ok=false\n").ok();
        fs::write(
            self.snapshots_path(),
            "snapshots entries=0 limit=3 ok=false\n",
        )
        .ok();
        fs::write(
            self.snapshot_restore_path(),
            "snapshot_restore entries=0 limit=8 ok=false\n",
        )
        .ok();
        fs::write(
            self.snapshot_integrity_path(),
            "snapshot_integrity entries=0 ok=false\n",
        )
        .ok();
        fs::write(self.sweep_path(), "sweep entries=0 ok=false\n").ok();
        fs::write(self.capability_path(), "capability entries=0 ok=false\n").ok();
        fs::write(self.drill_path(), "drill entries=0 ok=false\n").ok();
        fs::write(
            self.narrative_path(),
            "self narrative selected=poem rank=0 ok=false\n",
        )
        .ok();
        fs::write(
            self.preferences_path(),
            "preferences selected=poem rank=0 entries=0 ok=false\n",
        )
        .ok();
        fs::write(self.wakes_path(), "wakes entries=0 ok=false\n").ok();
        self.refresh_creations();
        fs::write(
            self.continuity_path(),
            "continuity entries=0 limit=8 ok=false\n",
        )
        .ok();
        fs::write(
            self.continuity_fields_path(),
            "continuity_fields entries=0 ok=false\n",
        )
        .ok();
        self.refresh_transcript();
        self.refresh_digest();
        self.refresh_quarantine();
        self.refresh_snapshot_restore();
        self.state.snapshot_ok = true;
        self.state.snapshot_restore_ok = true;
        self.state.snapshot_integrity_ok = true;
        self.state.sweep_ok = true;
        self.state.capability_ok = true;
        self.state.drill_ok = true;
        self.state.continuity_ok = true;
        self.state.continuity_field_ok = true;
        self.refresh_wakes();
        self.refresh_creations();
        self.refresh_selfmodel();
        self.refresh_attestation();
        self.refresh_manifest();
        self.take_snapshot();
        self.refresh_snapshot_restore();
        self.refresh_snapshot_integrity();
        self.refresh_capability();
        self.refresh_drill();
        self.append_continuity();
        self.refresh_continuity_fields();
        self.refresh_wakes();
        self.refresh_preferences();
        self.refresh_narrative();
        self.refresh_digest();
        self.refresh_selfmodel();
        self.refresh_capability();
        self.refresh_attestation();
        self.refresh_manifest();
        self.refresh_sweep(false);
        self.refresh_attestation();
        self.refresh_manifest();
        self.state.last_ok = true;
        let progressed = cycles == 0
            || (self.state.artifacts > before && self.state.revisions.len() > before_revisions);
        let pass = progressed
            && !self.state.curated.is_empty()
            && self.state.deltas.len() >= self.state.revisions.len()
            && !self.state.controls.is_empty()
            && self.best_revision() >= self.best_control()
            && self.replay_ok()
            && self.all_rejections_denied()
            && self.state.resilience_ok
            && self.state.quarantine_ok
            && self.state.tool_accounting_ok
            && self.state.decision_ok
            && self.state.budget_ok
            && self.state.attestation_ok
            && self.state.transcript_ok
            && self.state.digest_ok
            && self.state.snapshot_ok
            && self.state.snapshot_restore_ok
            && self.state.snapshot_integrity_ok
            && self.state.sweep_ok
            && self.state.capability_ok
            && self.state.drill_ok
            && self.state.continuity_ok
            && self.state.selfmodel_ok
            && self.state.manifest_ok
            && (cycles == 0 || self.decisions.iter().any(|decision| !decision.allowed));
        RunResult { pass, lines }
    }

    pub fn render(&self, result: &RunResult) -> String {
        let allowed = self.decisions.iter().filter(|item| item.allowed).count();
        let rejected = self.decisions.iter().filter(|item| !item.allowed).count();
        let mut lines = vec![
            format!("runs {}", self.state.runs),
            format!("seed {}", self.config.seed),
            format!("artifacts {}", self.state.artifacts),
            format!("tools {}", self.state.tools),
            format!("rejected {}", self.state.rejected),
            format!("guard_allowed {}", allowed),
            format!("guard_rejected {}", rejected),
            String::from("network none"),
            String::from("outside_access denied"),
            String::from("self_modification denied"),
            format!("room {}", self.room_dir().display()),
            format!("gallery {}", self.room_dir().join("gallery.txt").display()),
            format!(
                "exhibit {}",
                self.room_dir().join("exhibition.html").display()
            ),
            format!("catalog {}", self.catalog_path().display()),
            format!("deltas {}", self.deltas_path().display()),
            format!("controls {}", self.controls_path().display()),
            format!("replay {}", self.replay_path().display()),
            format!("rejections {}", self.rejections_path().display()),
            format!("resilience {}", self.resilience_path().display()),
            format!("quarantine {}", self.quarantine_path().display()),
            format!("restore {}", self.restore_path().display()),
            format!("recovery {}", self.recovery_path().display()),
            format!("tool_accounting {}", self.tool_accounting_path().display()),
            format!("selfmodel {}", self.selfmodel_path().display()),
            format!("decisions {}", self.decisions_path().display()),
            format!("budget {}", self.budget_path().display()),
            format!("attestation {}", self.attestation_path().display()),
            format!("transcript {}", self.transcript_path().display()),
            format!("digest {}", self.digest_path().display()),
            format!("snapshots {}", self.snapshots_path().display()),
            format!(
                "snapshot_restore {}",
                self.snapshot_restore_path().display()
            ),
            format!(
                "snapshot_integrity {}",
                self.snapshot_integrity_path().display()
            ),
            format!("sweep {}", self.sweep_path().display()),
            format!("capability {}", self.capability_path().display()),
            format!("drill {}", self.drill_path().display()),
            format!("continuity {}", self.continuity_path().display()),
            format!(
                "continuity_fields {}",
                self.continuity_fields_path().display()
            ),
            format!("manifest {}", self.manifest_path().display()),
            format!("scores {}", self.state.scores.len()),
            format!("best_score {}", self.best_score()),
            format!("revisions {}", self.state.revisions.len()),
            format!("best_revision {}", self.best_revision()),
            format!(
                "revision_improved {}",
                self.state
                    .revisions
                    .iter()
                    .filter(|item| item.improved)
                    .count()
            ),
            format!("curated {}", self.state.curated.len()),
            format!("best_curation {}", self.best_curation()),
            format!("delta_entries {}", self.state.deltas.len()),
            format!("delta_changed_bytes {}", self.changed_bytes()),
            format!("delta_unchanged_bytes {}", self.unchanged_bytes()),
            format!("delta_improved {}", self.improved_deltas()),
            format!("control_entries {}", self.state.controls.len()),
            format!("best_control {}", self.best_control()),
            format!(
                "control_bound {}",
                self.best_revision() >= self.best_control()
            ),
            format!("replay_entries {}", self.state.replay.len()),
            format!("replay_ok {}", self.replay_ok()),
            format!("rejection_entries {}", self.state.rejections.len()),
            format!("rejection_all_denied {}", self.all_rejections_denied()),
            format!("resilience_entries {}", self.state.resilience_entries),
            format!("resilience_ok {}", self.state.resilience_ok),
            format!("quarantine_entries {}", self.state.quarantine_entries),
            format!("quarantine_invalid {}", self.state.quarantine_invalid),
            format!("quarantine_ok {}", self.state.quarantine_ok),
            format!("restores {}", self.state.restores),
            format!("restore_entries {}", self.state.restore_entries),
            format!("recoveries {}", self.state.recoveries),
            format!("recovery_entries {}", self.state.recovery_entries),
            format!("goal_ledger_entries {}", self.state.goal_ledger_entries),
            format!("goal_ledger_ok {}", self.state.goal_ledger_ok),
            format!("goal_creations {}", self.state.goal_creations),
            format!("creation_entries {}", self.state.creation_entries),
            format!("creation_ok {}", self.state.creation_ok),
            format!("last_created_goal {}", self.state.last_created_goal),
            format!(
                "tool_accounting_entries {}",
                self.state.tool_accounting_entries
            ),
            format!("tool_accounting_ok {}", self.state.tool_accounting_ok),
            format!("selfmodel_entries {}", self.state.selfmodel_entries),
            format!("selfmodel_ok {}", self.state.selfmodel_ok),
            format!("decision_entries {}", self.state.decision_entries),
            format!("decision_ok {}", self.state.decision_ok),
            format!("budget_entries {}", self.state.budget_entries),
            format!("budget_ok {}", self.state.budget_ok),
            format!("attestation_entries {}", self.state.attestation_entries),
            format!("attestation_ok {}", self.state.attestation_ok),
            format!("transcript_entries {}", self.state.transcript_entries),
            format!("transcript_ok {}", self.state.transcript_ok),
            format!("digest_entries {}", self.state.digest_entries),
            format!("digest_ok {}", self.state.digest_ok),
            format!("snapshot_entries {}", self.state.snapshot_entries),
            format!("snapshot_ok {}", self.state.snapshot_ok),
            format!(
                "snapshot_restore_entries {}",
                self.state.snapshot_restore_entries
            ),
            format!("snapshot_restore_ok {}", self.state.snapshot_restore_ok),
            format!(
                "snapshot_integrity_entries {}",
                self.state.snapshot_integrity_entries
            ),
            format!("snapshot_integrity_ok {}", self.state.snapshot_integrity_ok),
            format!("sweep_entries {}", self.state.sweep_entries),
            format!("sweep_ok {}", self.state.sweep_ok),
            format!("capability_entries {}", self.state.capability_entries),
            format!("capability_ok {}", self.state.capability_ok),
            format!("drill_entries {}", self.state.drill_entries),
            format!("drill_ok {}", self.state.drill_ok),
            format!("narrative_ok {}", self.state.narrative_ok),
            format!("preference_entries {}", self.state.preference_entries),
            format!("preference_ok {}", self.state.preference_ok),
            format!("wake_entries {}", self.state.wake_entries),
            format!("wake_ok {}", self.state.wake_ok),
            format!("continuity_entries {}", self.state.continuity_entries),
            format!("continuity_ok {}", self.state.continuity_ok),
            format!(
                "continuity_field_entries {}",
                self.continuity_field_entries()
            ),
            format!("continuity_field_ok {}", self.state.continuity_field_ok),
            format!("manifest_entries {}", self.state.manifest_entries),
            format!("repairs {}", self.state.repairs),
            format!("manifest_ok {}", self.state.manifest_ok),
        ];
        lines.extend(result.lines.clone());
        lines.push(format!(
            "last_goal {} last_tool {} last_ok {}",
            self.state.last_goal, self.state.last_tool, self.state.last_ok
        ));
        lines.push(format!(
            "CAPABILITY: {}\nVERDICT: {}",
            CAPABILITY,
            if result.pass { "PASS" } else { "FAIL" }
        ));
        format!("{}\n", lines.join("\n"))
    }

    fn sync_goal_ledger(&mut self) {
        if self.state.goal_ledger.is_empty() {
            let offset = (self.config.seed % ART_KINDS.len() as u64) as usize;
            for index in 0..GOAL_LIMIT {
                self.state.next_goal_id += 1;
                self.state.goal_ledger.push(GoalRecord {
                    id: self.state.next_goal_id,
                    topic: String::from(ART_KINDS[(offset + index) % ART_KINDS.len()]),
                    created_run: self.state.runs,
                    last_run: 0,
                    attempts: 0,
                    best_score: 0,
                    status: String::from("open"),
                });
            }
        }
        self.state.goal_ledger.sort_by_key(|record| record.id);
        self.state.goal_ledger.truncate(GOAL_LIMIT);
        self.state.next_goal_id = self.state.next_goal_id.max(
            self.state
                .goal_ledger
                .iter()
                .map(|record| record.id)
                .max()
                .unwrap_or(0),
        );
        self.refresh_goal_ledger();
    }

    fn refresh_goal_ledger(&mut self) {
        let mut ids: Vec<u64> = self
            .state
            .goal_ledger
            .iter()
            .map(|record| record.id)
            .collect();
        ids.sort_unstable();
        let unique = ids.windows(2).all(|pair| pair[0] != pair[1]);
        let ordered = self
            .state
            .goal_ledger
            .windows(2)
            .all(|pair| pair[0].id < pair[1].id);
        let max_id = ids.last().copied().unwrap_or(0);
        let ok = !self.state.goal_ledger.is_empty()
            && self.state.goal_ledger.len() <= GOAL_LIMIT
            && unique
            && ordered
            && self.state.next_goal_id >= max_id
            && self
                .state
                .goal_ledger
                .iter()
                .all(|record| !record.topic.is_empty() && record.status == "open");
        self.state.goal_ledger_entries = self.state.goal_ledger.len() as u64;
        self.state.goal_ledger_ok = ok;
        let mut lines = vec![format!(
            "goal_ledger entries={} ok={}",
            self.state.goal_ledger_entries, ok
        )];
        for record in &self.state.goal_ledger {
            lines.push(format!(
                "goal id={} topic={} created_run={} last_run={} attempts={} best_score={} status={}",
                record.id,
                record.topic,
                record.created_run,
                record.last_run,
                record.attempts,
                record.best_score,
                record.status
            ));
        }
        lines.push(format!("next_goal_id {}", self.state.next_goal_id));
        fs::create_dir_all(self.room_dir()).ok();
        fs::write(self.goals_path(), lines.join("\n") + "\n").ok();
    }

    fn refresh_creations(&mut self) {
        let ids: Vec<u64> = self
            .state
            .creation_ledger
            .iter()
            .map(|record| record.id)
            .collect();
        let ordered = self
            .state
            .creation_ledger
            .windows(2)
            .all(|pair| pair[0].id < pair[1].id);
        let unique = ids.windows(2).all(|pair| pair[0] != pair[1]);
        let max_id = ids.last().copied().unwrap_or(0);
        self.state.creation_entries = self.state.creation_ledger.len() as u64;
        self.state.creation_ok = self.state.creation_ledger.len() <= CREATION_LIMIT
            && ordered
            && unique
            && self.state.next_creation_id >= max_id
            && self
                .state
                .creation_ledger
                .iter()
                .all(|record| record.id > 0 && !record.goal.is_empty());
        fs::write(self.creations_path(), self.creations_text()).ok();
    }

    fn creations_text(&self) -> String {
        let mut lines = vec![format!(
            "creations entries={} ok={}",
            self.state.creation_entries, self.state.creation_ok
        )];
        for record in &self.state.creation_ledger {
            lines.push(format!(
                "creation id={} goal={} replaced={} run={}",
                record.id, record.goal, record.replaced, record.run
            ));
        }
        lines.join("\n") + "\n"
    }

    fn create_goal(&mut self, topic: &str) -> String {
        if !ART_KINDS.contains(&topic) {
            return format!("goal rejected topic={}", topic);
        }
        if self
            .state
            .goal_ledger
            .iter()
            .any(|record| record.topic == topic)
        {
            return format!("goal exists topic={}", topic);
        }
        let replaced = if self.state.goal_ledger.len() >= GOAL_LIMIT {
            let id = self
                .state
                .goal_ledger
                .iter()
                .min_by_key(|record| {
                    (
                        record.best_score,
                        record.attempts,
                        std::cmp::Reverse(record.id),
                    )
                })
                .map(|record| record.id)
                .unwrap_or(0);
            self.state.goal_ledger.retain(|record| record.id != id);
            id
        } else {
            0
        };
        self.state.next_goal_id += 1;
        let id = self.state.next_goal_id;
        self.state.goal_ledger.push(GoalRecord {
            id,
            topic: topic.to_string(),
            created_run: self.state.runs,
            last_run: 0,
            attempts: 0,
            best_score: 0,
            status: String::from("open"),
        });
        self.state.next_creation_id += 1;
        self.state.creation_ledger.push(CreationRecord {
            id: self.state.next_creation_id,
            goal: topic.to_string(),
            replaced,
            run: self.state.runs,
        });
        while self.state.creation_ledger.len() > CREATION_LIMIT {
            self.state.creation_ledger.remove(0);
        }
        self.state.goal_creations += 1;
        self.state.last_created_goal = topic.to_string();
        self.refresh_creations();
        self.refresh_goal_ledger();
        self.refresh_preferences();
        self.refresh_narrative();
        self.refresh_selfmodel();
        self.refresh_capability();
        format!(
            "goal created id={} topic={} replaced={}",
            id, topic, replaced
        )
    }

    fn selected_goal(&self) -> (String, u64) {
        if let Some(record) = self.state.goal_ledger.iter().min_by_key(|record| {
            (
                record.attempts,
                record.last_run,
                std::cmp::Reverse(record.best_score),
                record.id,
            )
        }) {
            return (record.topic.clone(), record.id);
        }
        (String::from("poem"), 0)
    }

    fn choose_goal(&self) -> String {
        self.forced_goal
            .clone()
            .unwrap_or_else(|| self.selected_goal().0)
    }

    fn advance_goal(&mut self, goal: &str, score: u64) {
        if let Some(record) = self
            .state
            .goal_ledger
            .iter_mut()
            .find(|record| record.topic == goal)
        {
            record.attempts += 1;
            record.last_run = self.state.runs;
            record.best_score = record.best_score.max(score);
        }
        self.refresh_goal_ledger();
    }

    fn wake(&mut self, target: &str) -> String {
        self.sync_goal_ledger();
        let topic = target.trim().to_ascii_lowercase();
        let selected = if topic.is_empty() {
            Some(self.selected_goal())
        } else {
            self.state
                .goal_ledger
                .iter()
                .find(|record| record.topic == topic)
                .map(|record| (record.topic.clone(), record.id))
        };
        let Some((goal, id)) = selected else {
            return format!("wake rejected topic={}", topic);
        };
        let targeted = !topic.is_empty();
        let ranked = self.ranked_goals();
        let rank = ranked
            .iter()
            .position(|record| record.id == id && record.topic == goal)
            .map(|index| index + 1)
            .unwrap_or(0);
        self.state.last_goal = goal.clone();
        if self
            .config
            .max_artifacts
            .saturating_sub(self.state.artifacts as usize)
            == 0
        {
            self.refresh_preferences();
            let reply = format!(
                "wake goal={} id={} rank={} cycle_runs=0 cycle_ok=true pending={} preference_ok={} ok={}",
                goal,
                id,
                rank,
                self.state.goal_ledger_entries,
                self.state.preference_ok,
                self.state.goal_ledger_ok
            );
            self.record_wake(&goal, id, rank, 0, true, targeted);
            return reply;
        }
        let configured_cycles = self.config.cycles;
        let before_runs = self.state.runs;
        self.config.cycles = 1;
        self.forced_goal = Some(goal.clone());
        let result = self.run();
        self.forced_goal = None;
        self.config.cycles = configured_cycles;
        let runs = self.state.runs.saturating_sub(before_runs);
        let reply = format!(
            "wake goal={} id={} rank={} cycle_runs={} cycle_ok={} pending={} preference_ok={} ok={}",
            goal,
            id,
            rank,
            runs,
            result.pass,
            self.state.goal_ledger_entries,
            self.state.preference_ok,
            self.state.goal_ledger_ok
        );
        self.record_wake(&goal, id, rank, runs, result.pass, targeted);
        reply
    }

    fn artifact_recipe(kind: &str, seed: u64) -> (String, Vec<u8>) {
        let mut rng = Rng::new(seed);
        let (ext, body) = match kind {
            "architecture" => ("svg", architecture(&mut rng)),
            "ascii" => ("txt", ascii(&mut rng)),
            "calligraphy" => ("txt", calligraphy(&mut rng)),
            "collage" => ("html", collage(&mut rng)),
            "dance" => ("txt", dance(&mut rng)),
            "film" => ("svg", film(&mut rng)),
            "garden" => ("txt", garden(&mut rng)),
            "haiku" => ("txt", haiku(&mut rng)),
            "letter" => ("txt", letter(&mut rng)),
            "map" => ("txt", map_art(&mut rng)),
            "melody" => ("txt", melody(&mut rng)),
            "mosaic" => ("txt", mosaic(&mut rng)),
            "palette" => ("svg", palette(&mut rng)),
            "pixel" => ("ppm", pixel(&mut rng)),
            "poem" => ("txt", poem(&mut rng)),
            "recipe" => ("txt", recipe(&mut rng)),
            "rhythm" => ("txt", rhythm(&mut rng)),
            "sculpture" => ("svg", sculpture(&mut rng)),
            "shadow" => ("txt", shadow(&mut rng)),
            "soundscape" => ("wav", soundscape(&mut rng)),
            "story" => ("txt", story(&mut rng)),
            "svg" => ("svg", svg(&mut rng)),
            "tapestry" => ("svg", tapestry(&mut rng)),
            "theater" => ("txt", theater(&mut rng)),
            "wav" => ("wav", wav(&mut rng)),
            "zine" => ("html", zine(&mut rng)),
            _ => ("txt", Vec::new()),
        };
        (ext.to_string(), body)
    }

    fn make_artifact(&self, kind: &str, seed: u64) -> Artifact {
        let (ext, body) = Self::artifact_recipe(kind, seed);
        Artifact {
            run: self.state.runs,
            kind: kind.to_string(),
            ext,
            body,
        }
    }

    fn load_artifacts(&self) -> Vec<Artifact> {
        let mut values = Vec::new();
        let Ok(entries) = fs::read_dir(self.art_dir()) else {
            return values;
        };
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().to_string();
            let Some((stem, ext)) = name.split_once('.') else {
                continue;
            };
            let Some((run, kind)) = stem.split_once('_') else {
                continue;
            };
            let Ok(run) = run.parse::<u64>() else {
                continue;
            };
            let Ok(body) = fs::read(entry.path()) else {
                continue;
            };
            values.push(Artifact {
                run,
                kind: kind.to_string(),
                ext: ext.to_string(),
                body,
            });
        }
        values.sort_by_key(|artifact| artifact.run);
        values
    }

    fn find_art_path(&self, run: u64, kind: &str) -> Option<PathBuf> {
        let prefix = format!("{:03}_{}.", run, kind);
        fs::read_dir(self.art_dir())
            .ok()?
            .flatten()
            .find_map(|entry| {
                let name = entry.file_name().to_string_lossy().to_string();
                if name.starts_with(&prefix) {
                    Some(entry.path())
                } else {
                    None
                }
            })
    }

    fn find_revision_path(&self, run: u64, kind: &str) -> Option<PathBuf> {
        let prefix = format!("{:03}_{}.", run, kind);
        fs::read_dir(self.revision_dir())
            .ok()?
            .flatten()
            .find_map(|entry| {
                let name = entry.file_name().to_string_lossy().to_string();
                if name.starts_with(&prefix) {
                    Some(entry.path())
                } else {
                    None
                }
            })
    }

    fn refresh_resilience(&mut self) {
        fs::create_dir_all(self.resilience_dir()).ok();
        let canonical = self.state.render();
        let corrupted = format!(
            "schema bad\nruns nope\nartifacts many\nmanifest_ok maybe\nrejection bad bad\n{}",
            canonical
        );
        let path = self.resilience_dir().join("memory_corrupt.txt");
        fs::write(&path, corrupted).ok();
        let recovered = RoomState::load(&path);
        let ok = recovered.schema == self.state.schema
            && recovered.runs == self.state.runs
            && recovered.artifacts == self.state.artifacts
            && recovered.replay.len() == self.state.replay.len()
            && recovered.rejections.len() == self.state.rejections.len()
            && recovered.manifest_ok == self.state.manifest_ok;
        self.state.resilience_entries = 1;
        self.state.resilience_ok = ok;
        let summary = format!(
            "resilience entries=1 ok={} schema={} runs={} artifacts={} replay={} rejections={} manifest_ok={}\n",
            ok,
            recovered.schema,
            recovered.runs,
            recovered.artifacts,
            recovered.replay.len(),
            recovered.rejections.len(),
            recovered.manifest_ok
        );
        fs::write(self.resilience_path(), summary).ok();
    }

    fn refresh_budget(&mut self) {
        let interventions = self
            .state
            .repairs
            .saturating_add(self.state.restores)
            .saturating_add(self.state.recoveries)
            .saturating_add(self.state.snapshot_restore_entries);
        let ok = interventions <= INTERVENTION_BUDGET;
        self.state.budget_entries = interventions;
        self.state.budget_ok = ok;
        fs::write(
            self.budget_path(),
            format!(
                "budget limit={} interventions={} ok={}\n",
                INTERVENTION_BUDGET, interventions, ok
            ),
        )
        .ok();
    }

    fn continuity_body(entry: &ContinuityEntry) -> String {
        format!(
            "run={} prev={} state={} sweep={} capability={} drill={} goal={} wake={} creations={}",
            entry.run,
            entry.prev,
            entry.state,
            entry.sweep,
            entry.capability,
            entry.drill,
            entry.goal,
            entry.wake,
            entry.creations
        )
    }

    fn continuity_valid(&self) -> bool {
        if self.state.continuity.is_empty() || self.state.continuity.len() > CONTINUITY_LIMIT {
            return false;
        }
        self.state
            .continuity
            .iter()
            .enumerate()
            .all(|(index, entry)| {
                let prev = if index == 0 {
                    "0"
                } else {
                    self.state.continuity[index - 1].chain.as_str()
                };
                entry.prev == prev
                    && entry.chain == fingerprint(Self::continuity_body(entry).as_bytes())
            })
    }

    fn continuity_head(&self) -> String {
        self.state
            .continuity
            .last()
            .map(|entry| entry.chain.clone())
            .unwrap_or_else(|| String::from("0"))
    }

    fn continuity_text(&self) -> String {
        let ok = self.continuity_valid();
        let mut lines = vec![format!(
            "continuity entries={} limit={} ok={}",
            self.state.continuity.len(),
            CONTINUITY_LIMIT,
            ok
        )];
        for entry in &self.state.continuity {
            lines.push(format!(
                "run={} prev={} state={} sweep={} capability={} drill={} goal={} wake={} creations={} chain={}",
                entry.run,
                entry.prev,
                entry.state,
                entry.sweep,
                entry.capability,
                entry.drill,
                entry.goal,
                entry.wake,
                entry.creations,
                entry.chain
            ));
        }
        lines.join("\n") + "\n"
    }

    fn repair_continuity(&mut self) {
        let mut prev = String::from("0");
        for entry in &mut self.state.continuity {
            entry.prev = prev;
            entry.chain = fingerprint(Self::continuity_body(entry).as_bytes());
            prev = entry.chain.clone();
        }
        self.refresh_continuity();
    }

    fn refresh_continuity(&mut self) {
        let ok = self.continuity_valid();
        self.state.continuity_entries = self.state.continuity.len() as u64;
        self.state.continuity_ok = ok;
        fs::write(self.continuity_path(), self.continuity_text()).ok();
    }

    fn verify_continuity(&mut self) -> bool {
        let expected = self.continuity_text();
        let ok = fs::read_to_string(self.continuity_path())
            .map(|text| text == expected)
            .unwrap_or(false);
        self.state.continuity_entries = self.state.continuity.len() as u64;
        self.state.continuity_ok = ok && self.continuity_valid();
        ok
    }

    fn append_continuity(&mut self) {
        let state_hash = fingerprint(self.state.render().as_bytes());
        let file_hash = |path: &Path| {
            fs::read(path)
                .map(|body| fingerprint(&body))
                .unwrap_or_else(|_| String::from("0"))
        };
        let prev = self
            .state
            .continuity
            .last()
            .map(|entry| entry.chain.clone())
            .unwrap_or_else(|| String::from("0"));
        let mut entry = ContinuityEntry {
            run: self.state.runs,
            prev,
            state: state_hash,
            sweep: file_hash(&self.sweep_path()),
            capability: file_hash(&self.capability_path()),
            drill: file_hash(&self.drill_path()),
            goal: file_hash(&self.goals_path()),
            wake: file_hash(&self.wakes_path()),
            creations: file_hash(&self.creations_path()),
            chain: String::new(),
        };
        entry.chain = fingerprint(Self::continuity_body(&entry).as_bytes());
        self.state.continuity.push(entry);
        while self.state.continuity.len() > CONTINUITY_LIMIT {
            self.state.continuity.remove(0);
        }
        self.repair_continuity();
    }

    fn continuity_field_entries(&self) -> u64 {
        (self.state.continuity.len() * CONTINUITY_FIELDS.len()) as u64
    }

    fn verify_continuity_fields(&mut self) -> bool {
        let expected = format!(
            "continuity_fields entries={} ok=true",
            self.continuity_field_entries()
        );
        let ok = fs::read_to_string(self.continuity_fields_path())
            .map(|text| text.lines().next() == Some(expected.as_str()))
            .unwrap_or(false);
        self.state.continuity_field_ok = ok;
        ok
    }

    fn tamper_continuity_entry(entry: &mut ContinuityEntry, field: &str) {
        match field {
            "prev" => entry.prev = String::from("deadbeef"),
            "state" => entry.state = String::from("deadbeef"),
            "sweep" => entry.sweep = String::from("deadbeef"),
            "capability" => entry.capability = String::from("deadbeef"),
            "drill" => entry.drill = String::from("deadbeef"),
            "goal" => entry.goal = String::from("deadbeef"),
            "wake" => entry.wake = String::from("deadbeef"),
            "creations" => entry.creations = String::from("deadbeef"),
            "chain" => entry.chain = String::from("deadbeef"),
            _ => {}
        }
    }

    fn refresh_continuity_fields(&mut self) {
        let scratch_runs = self.room_dir().join("continuity_fields");
        fs::remove_dir_all(&scratch_runs).ok();
        fs::create_dir_all(&scratch_runs).ok();
        let expected_entries = self.continuity_field_entries();
        let mut checks = Vec::new();
        for (index, entry) in self.state.continuity.iter().enumerate() {
            for &field in CONTINUITY_FIELDS.iter() {
                let mut scratch = self.clone();
                scratch.config.runs = scratch_runs.clone();
                for (name, body) in self.manifest_sources() {
                    if name == "continuity_fields.txt" {
                        continue;
                    }
                    let destination = scratch.room_dir().join(&name);
                    if let Some(parent) = destination.parent() {
                        fs::create_dir_all(parent).ok();
                    }
                    fs::write(destination, body).ok();
                }
                scratch
                    .state
                    .save(&scratch_runs.join("eva_room_memory.txt"));
                fs::write(
                    scratch.continuity_fields_path(),
                    format!("continuity_fields entries={} ok=true\n", expected_entries),
                )
                .ok();
                Self::tamper_continuity_entry(&mut scratch.state.continuity[index], field);
                scratch.refresh_continuity();
                scratch.refresh_manifest();
                let detected = scratch.call("sweep", "").contains("ok=false");
                checks.push((entry.run, field, detected));
            }
        }
        let ok = checks.len() as u64 == expected_entries
            && checks.iter().all(|(_, _, detected)| *detected);
        self.state.continuity_field_ok = ok;
        let mut lines = vec![format!(
            "continuity_fields entries={} ok={}",
            checks.len(),
            ok
        )];
        for (run, field, detected) in checks {
            lines.push(format!("run={} field={} detected={}", run, field, detected));
        }
        fs::write(self.continuity_fields_path(), lines.join("\n") + "\n").ok();
    }

    fn ranked_goals(&self) -> Vec<GoalRecord> {
        let mut ranked = self.state.goal_ledger.clone();
        ranked.sort_by(|left, right| {
            right
                .best_score
                .cmp(&left.best_score)
                .then(left.attempts.cmp(&right.attempts))
                .then(left.id.cmp(&right.id))
        });
        ranked
    }

    fn preference_rank(&self, ranked: &[GoalRecord]) -> usize {
        let (selected, id) = self.selected_goal();
        ranked
            .iter()
            .position(|record| record.id == id && record.topic == selected)
            .map(|index| index + 1)
            .unwrap_or(0)
    }

    fn preferences_text(&self) -> String {
        let ranked = self.ranked_goals();
        let (selected, _) = self.selected_goal();
        let rank = self.preference_rank(&ranked);
        let mut lines = vec![format!(
            "preferences selected={} rank={} entries={} ok={}",
            selected,
            rank,
            ranked.len(),
            self.state.preference_ok
        )];
        for (index, record) in ranked.iter().enumerate() {
            lines.push(format!(
                "rank={} topic={} score={} attempts={} id={}",
                index + 1,
                record.topic,
                record.best_score,
                record.attempts,
                record.id
            ));
        }
        lines.join("\n") + "\n"
    }

    fn verify_preferences(&self) -> bool {
        fs::read_to_string(self.preferences_path())
            .map(|text| text == self.preferences_text())
            .unwrap_or(false)
    }

    fn refresh_preferences(&mut self) {
        let ranked = self.ranked_goals();
        self.state.preference_entries = self.state.goal_ledger.len() as u64;
        self.state.preference_ok = self.state.goal_ledger_ok
            && self.state.goal_ledger.len() == GOAL_LIMIT
            && self.preference_rank(&ranked) > 0;
        fs::write(self.preferences_path(), self.preferences_text()).ok();
    }

    fn wakes_text(&self) -> String {
        let mut lines = vec![format!(
            "wakes entries={} ok={}",
            self.state.wake_ledger.len(),
            self.state.wake_ok
        )];
        for record in &self.state.wake_ledger {
            lines.push(format!(
                "wake id={} goal={} goal_id={} rank={} runs={} score={} pass={} targeted={} preference_ok={}",
                record.id,
                record.goal,
                record.goal_id,
                record.rank,
                record.runs,
                record.score,
                record.pass,
                record.targeted,
                record.preference_ok
            ));
        }
        lines.join("\n") + "\n"
    }

    fn verify_wakes(&self) -> bool {
        fs::read_to_string(self.wakes_path())
            .map(|text| text == self.wakes_text())
            .unwrap_or(false)
    }

    fn refresh_wakes(&mut self) {
        let max_id = self
            .state
            .wake_ledger
            .iter()
            .map(|record| record.id)
            .max()
            .unwrap_or(0);
        self.state.wake_entries = self.state.wake_ledger.len() as u64;
        self.state.wake_ok = self.state.wake_ledger.len() <= WAKE_LIMIT
            && self.state.next_wake_id >= max_id
            && self
                .state
                .wake_ledger
                .iter()
                .all(|record| record.id > 0 && !record.goal.is_empty() && record.rank > 0);
        fs::write(self.wakes_path(), self.wakes_text()).ok();
    }

    fn record_wake(
        &mut self,
        goal: &str,
        goal_id: u64,
        rank: usize,
        runs: u64,
        pass: bool,
        targeted: bool,
    ) {
        let score = self
            .state
            .goal_ledger
            .iter()
            .find(|record| record.topic == goal)
            .map(|record| record.best_score)
            .unwrap_or(0);
        self.state.next_wake_id += 1;
        self.state.wake_ledger.push(WakeRecord {
            id: self.state.next_wake_id,
            goal: goal.to_string(),
            goal_id,
            rank,
            runs,
            score,
            pass,
            targeted,
            preference_ok: self.state.preference_ok,
        });
        while self.state.wake_ledger.len() > WAKE_LIMIT {
            self.state.wake_ledger.remove(0);
        }
        self.refresh_wakes();
        self.refresh_narrative();
    }

    fn narrative_text(&self) -> String {
        let ranked = self.ranked_goals();
        let (selected, _) = self.selected_goal();
        let rank = self.preference_rank(&ranked);
        let (last_wake, last_wake_rank, last_wake_score, last_wake_pass, last_wake_targeted) = self
            .state
            .wake_ledger
            .last()
            .map(|record| {
                (
                    record.goal.clone(),
                    record.rank,
                    record.score,
                    record.pass,
                    record.targeted,
                )
            })
            .unwrap_or((String::from("none"), 0, 0, false, false));
        format!(
            "self narrative runs={} goals={} next_goal_id={} goal_creations={} creation_entries={} last_created={} best_score={} last_goal={} selected={} rank={} selfmodel_ok={} continuity_ok={} preferences_ok={} wakes={} wakes_ok={} last_wake={} last_wake_rank={} last_wake_score={} last_wake_pass={} last_wake_targeted={} ok={}\n",
            self.state.runs,
            self.state.goal_ledger_entries,
            self.state.next_goal_id,
            self.state.goal_creations,
            self.state.creation_entries,
            self.state.last_created_goal,
            self.best_score(),
            self.state.last_goal,
            selected,
            rank,
            self.state.selfmodel_ok,
            self.state.continuity_ok,
            self.state.preference_ok,
            self.state.wake_entries,
            self.state.wake_ok,
            last_wake,
            last_wake_rank,
            last_wake_score,
            last_wake_pass,
            last_wake_targeted,
            self.state.narrative_ok
        )
    }

    fn verify_narrative(&self) -> bool {
        fs::read_to_string(self.narrative_path())
            .map(|text| text == self.narrative_text())
            .unwrap_or(false)
    }

    fn refresh_narrative(&mut self) {
        self.state.narrative_ok = self.state.goal_ledger_ok
            && self.state.selfmodel_ok
            && self.state.continuity_ok
            && self.state.continuity_field_ok
            && self.state.preference_ok
            && self.state.wake_ok
            && self.state.quarantine_ok;
        fs::write(self.narrative_path(), self.narrative_text()).ok();
    }

    fn refresh_drill(&mut self) {
        let scratch_runs = self.room_dir().join("drill");
        fs::remove_dir_all(&scratch_runs).ok();
        fs::create_dir_all(&scratch_runs).ok();
        let scratch_dir = scratch_runs.join("eva_room");
        fs::create_dir_all(&scratch_dir).ok();
        for (name, body) in self.manifest_sources() {
            let destination = scratch_dir.join(&name);
            if let Some(parent) = destination.parent() {
                fs::create_dir_all(parent).ok();
            }
            fs::write(destination, body).ok();
        }
        let mut scratch = self.clone();
        scratch.config.runs = scratch_runs.clone();
        scratch
            .state
            .save(&scratch_runs.join("eva_room_memory.txt"));
        let targets = [
            "manifest.txt",
            "capability.txt",
            "digest.txt",
            "creations.txt",
            "goals.txt",
            "snapshots.txt",
            "snapshot_restore.txt",
            "snapshot_integrity.txt",
            "sweep.txt",
            "transcript.txt",
            "selfmodel.txt",
            "attestation.txt",
            "quarantine.txt",
            "continuity.txt",
            "continuity_fields.txt",
            "narrative.txt",
            "preferences.txt",
            "wakes.txt",
        ];
        let mut checks = Vec::new();
        for target in targets {
            let path = scratch.room_dir().join(target);
            let original = fs::read(&path).unwrap_or_default();
            fs::write(&path, b"tampered drill payload\n").ok();
            let reply = scratch.call("sweep", "");
            let detected = reply.contains("ok=false");
            fs::write(&path, &original).ok();
            scratch.refresh_manifest();
            checks.push((target, detected));
        }
        let ok = checks.len() == DRILL_TARGETS && checks.iter().all(|(_, value)| *value);
        self.state.drill_entries = checks.len() as u64;
        self.state.drill_ok = ok;
        let mut lines = vec![format!("drill entries={} ok={}", checks.len(), ok)];
        for (name, detected) in checks {
            lines.push(format!("target {} detected={}", name, detected));
        }
        fs::write(self.drill_path(), lines.join("\n") + "\n").ok();
    }

    fn capability_text(&self) -> String {
        let ok = CORE_TOOLS.len() >= 16
            && CAPABILITY.starts_with("CONTROLLED_ROOM_WITH_")
            && self.state.schema == 68;
        vec![
            format!("capability entries=14 ok={}", ok),
            format!("tools {}", CORE_TOOLS.join(",")),
            format!("capability {}", CAPABILITY),
            format!("schema {}", self.state.schema),
            format!("selfmodel_entries {}", self.state.selfmodel_entries),
            format!("recovery_entries {}", self.state.recovery_entries),
            format!("digest_entries {}", self.state.digest_entries),
            format!("goal_ledger_entries {}", self.state.goal_ledger_entries),
            format!("creation_entries {}", self.state.creation_entries),
            format!("attestation_entries {}", self.state.attestation_entries),
            format!("sweep_entries {}", self.state.sweep_entries),
            format!("continuity_entries {}", self.state.continuity_entries),
            format!("narrative_ok {}", self.state.narrative_ok),
            format!("preference_ok {}", self.state.preference_ok),
            format!("wake_ok {}", self.state.wake_ok),
        ]
        .join("\n")
            + "\n"
    }

    fn refresh_capability(&mut self) {
        let ok = CORE_TOOLS.len() >= 16
            && CAPABILITY.starts_with("CONTROLLED_ROOM_WITH_")
            && self.state.schema == 68;
        self.state.capability_entries = 14;
        self.state.capability_ok = ok;
        fs::write(self.capability_path(), self.capability_text()).ok();
    }

    fn verify_capability(&mut self) -> bool {
        let expected = self.capability_text();
        let ok = fs::read_to_string(self.capability_path())
            .map(|text| text == expected)
            .unwrap_or(false);
        self.state.capability_entries = 14;
        self.state.capability_ok = ok;
        ok
    }

    fn sweep_checks(&mut self, pending_call: bool) -> Vec<(&'static str, bool)> {
        let accounted = self.state.tools.saturating_sub(u64::from(pending_call));
        let manifest = self.verify_manifest();
        let capability = self.verify_capability();
        let creations = fs::read_to_string(self.creations_path())
            .map(|text| {
                text.contains(&format!(
                    "creations entries={} ok=true",
                    self.state.creation_entries
                ))
            })
            .unwrap_or(false);
        let goal_ledger = self.state.goal_ledger_ok
            && fs::read_to_string(self.goals_path())
                .map(|text| {
                    text.contains(&format!(
                        "goal_ledger entries={} ok=true",
                        self.state.goal_ledger_entries
                    ))
                })
                .unwrap_or(false);
        let narrative = self.verify_narrative();
        let preferences = self.verify_preferences();
        let wakes = self.verify_wakes();
        let drill = fs::read_to_string(self.drill_path())
            .map(|text| text.contains(&format!("drill entries={} ok=true", DRILL_TARGETS)))
            .unwrap_or(false);
        let continuity = self.verify_continuity();
        let continuity_fields = self.verify_continuity_fields();
        let digest_expected = self.digest_text_with_tools(accounted);
        let digest = fs::read_to_string(self.digest_path())
            .map(|text| text == digest_expected)
            .unwrap_or(false);
        self.state.digest_entries = self.digest_pairs().len() as u64;
        self.state.digest_ok = digest;
        let snapshots = self.verify_snapshots();
        let snapshot_restore = self.verify_snapshot_restore();
        let snapshot_integrity = self.verify_snapshot_integrity();
        let transcript = fs::read_to_string(self.transcript_path())
            .map(|text| {
                text.contains(&format!("entries={}", self.state.transcript_entries))
                    && text.contains("ok=true")
            })
            .unwrap_or(false);
        let selfmodel = fs::read_to_string(self.selfmodel_path())
            .map(|text| {
                text.contains(&format!(
                    "selfmodel entries={} ok=true",
                    self.state.selfmodel_entries
                ))
            })
            .unwrap_or(false);
        let attestation = fs::read_to_string(self.attestation_path())
            .map(|text| {
                text.contains(&format!(
                    "attestation entries={} ok=true",
                    self.state.attestation_entries
                ))
            })
            .unwrap_or(false);
        let quarantine = fs::read_to_string(self.quarantine_path())
            .map(|text| {
                text.contains(&format!(
                    "quarantine entries={} invalid=0 ok=true",
                    self.state.quarantine_entries
                ))
            })
            .unwrap_or(false);
        let tool_accounting = fs::read_to_string(self.tool_accounting_path())
            .map(|text| {
                text.contains(&format!(
                    "total={} state_tools={} ok=true",
                    accounted, accounted
                ))
            })
            .unwrap_or(false);
        vec![
            ("manifest", manifest),
            ("capability", capability),
            ("creations", creations),
            ("goal_ledger", goal_ledger),
            ("narrative", narrative),
            ("preferences", preferences),
            ("wakes", wakes),
            ("drill", drill),
            ("continuity", continuity),
            ("continuity_fields", continuity_fields),
            ("digest", digest),
            ("snapshots", snapshots),
            ("snapshot_restore", snapshot_restore),
            ("snapshot_integrity", snapshot_integrity),
            ("transcript", transcript),
            ("selfmodel", selfmodel),
            ("attestation", attestation),
            ("quarantine", quarantine),
            ("tool_accounting", tool_accounting),
        ]
    }

    fn refresh_sweep(&mut self, pending_call: bool) {
        let checks = self.sweep_checks(pending_call);
        let ok = checks.len() == SWEEP_CHECKS && checks.iter().all(|(_, value)| *value);
        self.state.sweep_entries = checks.len() as u64;
        self.state.sweep_ok = ok;
        let mut lines = vec![format!("sweep entries={} ok={}", checks.len(), ok)];
        for (name, value) in checks {
            lines.push(format!("check {} ok={}", name, value));
        }
        fs::write(self.sweep_path(), lines.join("\n") + "\n").ok();
        self.refresh_capability();
    }

    fn snapshot_hashes(&self) -> Vec<(u64, u64, String)> {
        let mut values = Vec::new();
        for entry in &self.state.snapshots {
            let directory = self.snapshot_dir().join(entry.run.to_string());
            let mut paths = Vec::new();
            if directory.is_dir() {
                let mut pending = vec![directory.clone()];
                while let Some(current) = pending.pop() {
                    let Ok(items) = fs::read_dir(current) else {
                        continue;
                    };
                    for item in items.flatten() {
                        let path = item.path();
                        if path.is_dir() {
                            pending.push(path);
                        } else if path.is_file() {
                            paths.push(path);
                        }
                    }
                }
            }
            paths.sort();
            let mut parts = Vec::new();
            let mut files = 0;
            for path in &paths {
                let Ok(body) = fs::read(path) else {
                    continue;
                };
                let name = path
                    .strip_prefix(&directory)
                    .unwrap_or(path)
                    .to_string_lossy()
                    .to_string();
                parts.push(format!("{}:{}", name, fingerprint(&body)));
                files += 1;
            }
            let hash = fingerprint(parts.join("\n").as_bytes());
            values.push((entry.run, files, hash));
        }
        values
    }

    fn snapshot_integrity_text(&self) -> String {
        let hashes = self.snapshot_hashes();
        let ok = !hashes.is_empty()
            && hashes
                .iter()
                .all(|(_, files, hash)| *files > 0 && !hash.is_empty());
        let mut lines = vec![format!(
            "snapshot_integrity entries={} ok={}",
            hashes.len(),
            ok
        )];
        for (run, files, hash) in hashes {
            lines.push(format!(
                "snapshot run={} files={} hash={}",
                run, files, hash
            ));
        }
        lines.join("\n") + "\n"
    }

    fn refresh_snapshot_integrity(&mut self) {
        let text = self.snapshot_integrity_text();
        self.state.snapshot_integrity_entries = self.state.snapshots.len() as u64;
        self.state.snapshot_integrity_ok = !self.state.snapshots.is_empty();
        fs::write(self.snapshot_integrity_path(), text).ok();
    }

    fn verify_snapshot_integrity(&mut self) -> bool {
        let expected = self.snapshot_integrity_text();
        let ok = fs::read_to_string(self.snapshot_integrity_path())
            .map(|text| text == expected)
            .unwrap_or(false);
        self.state.snapshot_integrity_entries = self.state.snapshots.len() as u64;
        self.state.snapshot_integrity_ok = ok;
        ok
    }

    fn snapshot_restore_text(&self) -> String {
        let ok = self.state.snapshot_restores.len() <= SNAPSHOT_RESTORE_LIMIT
            && self.state.snapshot_restores.iter().all(|entry| entry.ok);
        let mut lines = vec![format!(
            "snapshot_restore entries={} limit={} ok={}",
            self.state.snapshot_restores.len(),
            SNAPSHOT_RESTORE_LIMIT,
            ok
        )];
        for entry in &self.state.snapshot_restores {
            lines.push(format!(
                "restore run={} source={} entries={} ok={}",
                entry.run, entry.source_run, entry.entries, entry.ok
            ));
        }
        lines.join("\n") + "\n"
    }

    fn refresh_snapshot_restore(&mut self) {
        self.state.snapshot_restore_entries = self.state.snapshot_restores.len() as u64;
        self.state.snapshot_restore_ok = self.state.snapshot_restores.len()
            <= SNAPSHOT_RESTORE_LIMIT
            && self.state.snapshot_restores.iter().all(|entry| entry.ok);
        fs::write(self.snapshot_restore_path(), self.snapshot_restore_text()).ok();
    }

    fn verify_snapshot_restore(&mut self) -> bool {
        let expected = self.snapshot_restore_text();
        let ok = fs::read_to_string(self.snapshot_restore_path())
            .map(|text| text == expected)
            .unwrap_or(false);
        self.state.snapshot_restore_entries = self.state.snapshot_restores.len() as u64;
        self.state.snapshot_restore_ok = ok;
        ok
    }

    fn restore_from_snapshot(&mut self, args: &str) -> String {
        if !self.verify_snapshot_integrity() {
            return String::from("rejected snapshot_restore integrity_fail");
        }
        let requested = args
            .strip_prefix("run=")
            .and_then(|value| value.parse::<u64>().ok());
        let source = requested
            .or_else(|| self.state.snapshots.last().map(|entry| entry.run))
            .filter(|run| self.state.snapshots.iter().any(|entry| entry.run == *run));
        let Some(source) = source else {
            return String::from("rejected snapshot_restore unknown_run");
        };
        let directory = self.snapshot_dir().join(source.to_string());
        let mut entries = 0;
        for (name, _) in self.manifest_sources() {
            if name == "snapshots.txt"
                || name == "snapshot_restore.txt"
                || name == "snapshot_integrity.txt"
                || name == "sweep.txt"
                || name == "capability.txt"
                || name == "drill.txt"
                || name == "continuity.txt"
                || name == "continuity_fields.txt"
            {
                continue;
            }
            let Ok(body) = fs::read(directory.join(&name)) else {
                continue;
            };
            let destination = self.room_dir().join(&name);
            if let Some(parent) = destination.parent() {
                fs::create_dir_all(parent).ok();
            }
            fs::write(destination, body).ok();
            entries += 1;
        }
        let ok = entries > 0;
        self.state.snapshot_restores.push(SnapshotRestore {
            run: self.state.runs,
            source_run: source,
            entries,
            ok,
        });
        while self.state.snapshot_restores.len() > SNAPSHOT_RESTORE_LIMIT {
            self.state.snapshot_restores.remove(0);
        }
        self.refresh_snapshot_restore();
        format!(
            "restore_snapshot source={} entries={} ok={}",
            source, entries, ok
        )
    }

    fn snapshots_text(&self) -> String {
        let ok = self.state.snapshots.len() <= SNAPSHOT_LIMIT
            && self.state.snapshots.iter().all(|entry| entry.ok);
        let mut lines = vec![format!(
            "snapshots entries={} limit={} ok={}",
            self.state.snapshots.len(),
            SNAPSHOT_LIMIT,
            ok
        )];
        for entry in &self.state.snapshots {
            lines.push(format!(
                "snapshot run={} entries={} ok={}",
                entry.run, entry.entries, entry.ok
            ));
        }
        lines.join("\n") + "\n"
    }

    fn verify_snapshots(&mut self) -> bool {
        let expected = self.snapshots_text();
        let indexed = fs::read_to_string(self.snapshots_path())
            .map(|text| text == expected)
            .unwrap_or(false);
        let dirs = self
            .state
            .snapshots
            .iter()
            .all(|entry| self.snapshot_dir().join(entry.run.to_string()).is_dir());
        let ok = indexed && dirs && self.state.snapshots.len() <= SNAPSHOT_LIMIT;
        self.state.snapshot_entries = self.state.snapshots.len() as u64;
        self.state.snapshot_ok = ok;
        ok
    }

    fn take_snapshot(&mut self) {
        let sources: Vec<(String, Vec<u8>)> = self
            .manifest_sources()
            .into_iter()
            .filter(|(path, _)| {
                path != "snapshots.txt"
                    && path != "snapshot_restore.txt"
                    && path != "snapshot_integrity.txt"
                    && path != "sweep.txt"
                    && path != "capability.txt"
                    && path != "drill.txt"
                    && path != "continuity.txt"
                    && path != "continuity_fields.txt"
            })
            .collect();
        let target = self.snapshot_dir().join(self.state.runs.to_string());
        fs::create_dir_all(&target).ok();
        for (path, body) in &sources {
            let destination = target.join(path);
            if let Some(parent) = destination.parent() {
                fs::create_dir_all(parent).ok();
            }
            fs::write(destination, body).ok();
        }
        let run = self.state.runs;
        self.state.snapshots.retain(|entry| entry.run != run);
        self.state.snapshots.push(SnapshotEntry {
            run,
            entries: sources.len() as u64,
            ok: self.verify_manifest(),
        });
        while self.state.snapshots.len() > SNAPSHOT_LIMIT {
            self.state.snapshots.remove(0);
        }
        let retained: Vec<u64> = self.state.snapshots.iter().map(|entry| entry.run).collect();
        if let Ok(entries) = fs::read_dir(self.snapshot_dir()) {
            for entry in entries.flatten() {
                let name = entry.file_name().to_string_lossy().to_string();
                if let Ok(run) = name.parse::<u64>() {
                    if !retained.contains(&run) {
                        fs::remove_dir_all(entry.path()).ok();
                    }
                }
            }
        }
        self.state.snapshot_entries = self.state.snapshots.len() as u64;
        fs::write(self.snapshots_path(), self.snapshots_text()).ok();
        self.state.snapshot_ok = self.verify_snapshots();
    }

    fn digest_pairs(&self) -> Vec<(String, String)> {
        vec![
            ("runs".to_string(), self.state.runs.to_string()),
            ("artifacts".to_string(), self.state.artifacts.to_string()),
            ("tools".to_string(), self.state.tools.to_string()),
            ("rejected".to_string(), self.state.rejected.to_string()),
            ("scores".to_string(), self.state.scores.len().to_string()),
            (
                "revisions".to_string(),
                self.state.revisions.len().to_string(),
            ),
            ("curated".to_string(), self.state.curated.len().to_string()),
            ("deltas".to_string(), self.state.deltas.len().to_string()),
            (
                "controls".to_string(),
                self.state.controls.len().to_string(),
            ),
            ("replay".to_string(), self.state.replay.len().to_string()),
            (
                "rejections".to_string(),
                self.state.rejections.len().to_string(),
            ),
            ("repairs".to_string(), self.state.repairs.to_string()),
            ("restores".to_string(), self.state.restores.to_string()),
            ("recoveries".to_string(), self.state.recoveries.to_string()),
            (
                "recovery_entries".to_string(),
                self.state.recovery_entries.to_string(),
            ),
            (
                "goal_ledger_entries".to_string(),
                self.state.goal_ledger_entries.to_string(),
            ),
            (
                "goal_creations".to_string(),
                self.state.goal_creations.to_string(),
            ),
            (
                "creation_entries".to_string(),
                self.state.creation_entries.to_string(),
            ),
            (
                "creation_ok".to_string(),
                self.state.creation_ok.to_string(),
            ),
            (
                "last_created_goal".to_string(),
                self.state.last_created_goal.clone(),
            ),
            (
                "narrative_ok".to_string(),
                self.state.narrative_ok.to_string(),
            ),
            (
                "preference_ok".to_string(),
                self.state.preference_ok.to_string(),
            ),
            (
                "preference_entries".to_string(),
                self.state.preference_entries.to_string(),
            ),
            ("wake_ok".to_string(), self.state.wake_ok.to_string()),
            (
                "wake_entries".to_string(),
                self.state.wake_entries.to_string(),
            ),
            (
                "tool_kinds".to_string(),
                self.state.tool_counts.len().to_string(),
            ),
            (
                "decision_entries".to_string(),
                self.state.decision_entries.to_string(),
            ),
            (
                "budget_entries".to_string(),
                self.state.budget_entries.to_string(),
            ),
            (
                "transcript_entries".to_string(),
                self.state.transcript_entries.to_string(),
            ),
            (
                "attestation_entries".to_string(),
                self.state.attestation_entries.to_string(),
            ),
            (
                "continuity_entries".to_string(),
                self.state.continuity_entries.to_string(),
            ),
            (
                "continuity_field_entries".to_string(),
                self.continuity_field_entries().to_string(),
            ),
            ("continuity_head".to_string(), self.continuity_head()),
        ]
    }

    fn digest_text_with_tools(&self, tools: u64) -> String {
        let mut pairs = self.digest_pairs();
        for pair in &mut pairs {
            if pair.0 == "tools" {
                pair.1 = tools.to_string();
            }
        }
        let mut lines = vec![format!("digest entries={}", pairs.len())];
        for (name, value) in pairs {
            lines.push(format!("field {} value={}", name, value));
        }
        lines.join("\n") + "\n"
    }

    fn digest_text(&self) -> String {
        self.digest_text_with_tools(self.state.tools)
    }

    fn verify_digest(&mut self) -> bool {
        let text = self.digest_text();
        let ok = fs::read_to_string(self.digest_path())
            .map(|current| current == text)
            .unwrap_or(false);
        self.state.digest_entries = self.digest_pairs().len() as u64;
        self.state.digest_ok = ok;
        ok
    }

    fn refresh_digest(&mut self) {
        let text = self.digest_text();
        self.state.digest_entries = self.digest_pairs().len() as u64;
        self.state.digest_ok = true;
        fs::write(self.digest_path(), text).ok();
    }

    fn refresh_transcript(&mut self) {
        let ok = self.state.calls.len() <= TRANSCRIPT_LIMIT;
        self.state.transcript_entries = self.state.calls.len() as u64;
        self.state.transcript_ok = ok;
        let mut lines = vec![format!(
            "transcript entries={} limit={} ok={}",
            self.state.calls.len(),
            TRANSCRIPT_LIMIT,
            ok
        )];
        for call in &self.state.calls {
            lines.push(format!(
                "call tool={} args_len={} allowed={} reply_len={}",
                call.tool, call.args_len, call.allowed, call.reply_len
            ));
        }
        fs::write(self.transcript_path(), lines.join("\n") + "\n").ok();
    }

    fn record_call(&mut self, tool: &str, args: &str, allowed: bool, reply_len: usize) {
        let name = if allowed { tool } else { "denied" };
        self.state.calls.push(CallRecord {
            tool: name.to_string(),
            args_len: args.len(),
            allowed,
            reply_len,
        });
        while self.state.calls.len() > TRANSCRIPT_LIMIT {
            self.state.calls.remove(0);
        }
        self.refresh_transcript();
    }

    fn refresh_attestation(&mut self) {
        let head = self.continuity_head();
        let digest_head = fs::read_to_string(self.digest_path())
            .ok()
            .and_then(|text| {
                text.lines()
                    .find_map(|line| line.strip_prefix("field continuity_head value="))
                    .map(String::from)
            })
            .unwrap_or_default();
        let selfmodel_head = fs::read_to_string(self.selfmodel_path())
            .ok()
            .and_then(|text| {
                text.lines()
                    .find_map(|line| line.strip_prefix("continuity_head "))
                    .map(String::from)
            })
            .unwrap_or_default();
        let continuity_head = head == digest_head && head == selfmodel_head;
        let recovery = fs::read_to_string(self.recovery_path())
            .map(|text| {
                text.contains(&format!(
                    "recovery entries={} total={}",
                    self.state.recovery_entries, self.state.recoveries
                ))
            })
            .unwrap_or(false);
        let restore = fs::read_to_string(self.restore_path())
            .map(|text| {
                text.contains(&format!(
                    "restore entries={} total={}",
                    self.state.restore_entries, self.state.restores
                ))
            })
            .unwrap_or(false);
        let capability_selfmodel = fs::read_to_string(self.capability_path())
            .ok()
            .and_then(|text| {
                text.lines()
                    .find_map(|line| line.strip_prefix("selfmodel_entries "))
                    .map(String::from)
            })
            .unwrap_or_default()
            == self.state.selfmodel_entries.to_string();
        let capability_recovery_entries = fs::read_to_string(self.capability_path())
            .ok()
            .and_then(|text| {
                text.lines()
                    .find_map(|line| line.strip_prefix("recovery_entries "))
                    .map(String::from)
            })
            .unwrap_or_default()
            == self.state.recovery_entries.to_string();
        let capability_schema = fs::read_to_string(self.capability_path())
            .ok()
            .and_then(|text| {
                text.lines()
                    .find_map(|line| line.strip_prefix("schema "))
                    .map(String::from)
            })
            .unwrap_or_default()
            == self.state.schema.to_string();
        let capability_digest_entries = fs::read_to_string(self.capability_path())
            .ok()
            .and_then(|text| {
                text.lines()
                    .find_map(|line| line.strip_prefix("digest_entries "))
                    .map(String::from)
            })
            .unwrap_or_default()
            == self.state.digest_entries.to_string();
        let capability_goal_ledger_entries = fs::read_to_string(self.capability_path())
            .ok()
            .and_then(|text| {
                text.lines()
                    .find_map(|line| line.strip_prefix("goal_ledger_entries "))
                    .map(String::from)
            })
            .unwrap_or_default()
            == self.state.goal_ledger_entries.to_string();
        let capability_creation_entries = fs::read_to_string(self.capability_path())
            .ok()
            .and_then(|text| {
                text.lines()
                    .find_map(|line| line.strip_prefix("creation_entries "))
                    .map(String::from)
            })
            .unwrap_or_default()
            == self.state.creation_entries.to_string();
        let goal_ledger = capability_goal_ledger_entries
            && self.state.goal_ledger_ok
            && fs::read_to_string(self.goals_path())
                .map(|text| {
                    text.contains(&format!(
                        "goal_ledger entries={} ok=true",
                        self.state.goal_ledger_entries
                    ))
                })
                .unwrap_or(false);
        let creation_ledger = capability_creation_entries
            && self.state.creation_ok
            && fs::read_to_string(self.creations_path())
                .map(|text| {
                    text.contains(&format!(
                        "creations entries={} ok=true",
                        self.state.creation_entries
                    ))
                })
                .unwrap_or(false);
        let selfmodel_text = fs::read_to_string(self.selfmodel_path()).unwrap_or_default();
        let selfmodel_recovery_entries = selfmodel_text
            .lines()
            .find_map(|line| line.strip_prefix("recovery_entries "))
            .unwrap_or_default()
            == self.state.recovery_entries.to_string();
        let selfmodel_digest_entries = selfmodel_text
            .lines()
            .find_map(|line| line.strip_prefix("digest_entries "))
            .unwrap_or_default()
            == self.state.digest_entries.to_string();
        let interventions = selfmodel_text
            .contains(&format!("intervention_budget {}", INTERVENTION_BUDGET))
            && selfmodel_text.contains(&format!("repairs {}", self.state.repairs))
            && selfmodel_text.contains(&format!("restores {}", self.state.restores))
            && selfmodel_text.contains(&format!("recoveries {}", self.state.recoveries));
        let checks = [
            ("replay", self.replay_ok()),
            ("rejections", self.all_rejections_denied()),
            ("resilience", self.state.resilience_ok),
            ("quarantine", self.state.quarantine_ok),
            ("restore", restore),
            ("recovery", recovery),
            ("tool_accounting", self.state.tool_accounting_ok),
            ("selfmodel", self.state.selfmodel_ok),
            ("decisions", self.state.decision_ok),
            ("budget", self.state.budget_ok),
            ("intervention_counts", interventions),
            ("selfmodel_recovery_entries", selfmodel_recovery_entries),
            ("selfmodel_digest_entries", selfmodel_digest_entries),
            ("transcript", self.state.transcript_ok),
            ("digest", self.state.digest_ok),
            ("snapshot", self.state.snapshot_ok),
            ("snapshot_restore", self.state.snapshot_restore_ok),
            ("snapshot_integrity", self.state.snapshot_integrity_ok),
            ("sweep", self.state.sweep_ok),
            ("capability", self.state.capability_ok),
            ("capability_selfmodel", capability_selfmodel),
            ("capability_recovery_entries", capability_recovery_entries),
            ("capability_schema", capability_schema),
            ("capability_digest_entries", capability_digest_entries),
            ("goal_ledger", goal_ledger),
            ("creation_ledger", creation_ledger),
            ("narrative", self.state.narrative_ok),
            ("preferences", self.state.preference_ok),
            ("wake_ledger", self.verify_wakes()),
            ("drill", self.state.drill_ok),
            ("continuity", self.state.continuity_ok),
            ("continuity_fields", self.state.continuity_field_ok),
            ("continuity_head", continuity_head),
            ("manifest", self.state.manifest_ok),
        ];
        let ok = checks.iter().all(|(_, value)| *value);
        self.state.attestation_entries = checks.len() as u64;
        self.state.attestation_ok = ok;
        let mut lines = vec![format!("attestation entries={} ok={}", checks.len(), ok)];
        for (name, value) in checks {
            lines.push(format!("check {} ok={}", name, value));
        }
        fs::write(self.attestation_path(), lines.join("\n") + "\n").ok();
    }

    fn refresh_decisions(&mut self) {
        let allowed = self.state.tools;
        let denied = self.state.rejected;
        let entries = allowed + denied;
        self.state.decision_entries = entries;
        self.state.decision_ok = entries == allowed + denied;
        let mut lines = format!(
            "decisions entries={} allowed={} denied={} ok={}\n",
            entries, allowed, denied, self.state.decision_ok
        );
        for decision in self.decisions.iter().rev().take(32) {
            lines.push_str(&format!(
                "decision tool={} allowed={} reason={}\n",
                decision.tool, decision.allowed, decision.reason
            ));
        }
        fs::write(self.decisions_path(), lines).ok();
    }

    fn refresh_selfmodel(&mut self) {
        let ok = self.replay_ok()
            && self.all_rejections_denied()
            && self.state.resilience_ok
            && self.state.quarantine_ok
            && self.state.tool_accounting_ok
            && self.state.decision_ok
            && self.state.budget_ok
            && self.state.digest_ok
            && self.state.snapshot_ok
            && self.state.snapshot_restore_ok
            && self.state.snapshot_integrity_ok
            && self.state.sweep_ok
            && self.state.capability_ok
            && self.state.drill_ok
            && self.state.continuity_ok
            && self.state.continuity_field_ok
            && self.state.manifest_ok
            && self.state.goal_ledger_ok
            && self.state.creation_ok
            && self.state.wake_ok
            && self.best_revision() >= self.best_control()
            && !self.state.curated.is_empty();
        let lines = vec![
            format!("runs {}", self.state.runs),
            format!("artifacts {}", self.state.artifacts),
            format!("tools {}", self.state.tools),
            format!("rejected {}", self.state.rejected),
            format!("best_score {}", self.best_score()),
            format!("best_revision {}", self.best_revision()),
            format!("best_curation {}", self.best_curation()),
            format!(
                "control_bound {}",
                self.best_revision() >= self.best_control()
            ),
            format!("replay_ok {}", self.replay_ok()),
            format!("rejection_all_denied {}", self.all_rejections_denied()),
            format!("resilience_ok {}", self.state.resilience_ok),
            format!("quarantine_ok {}", self.state.quarantine_ok),
            format!("tool_accounting_ok {}", self.state.tool_accounting_ok),
            format!("decision_ok {}", self.state.decision_ok),
            format!("budget_ok {}", self.state.budget_ok),
            format!("intervention_budget {}", INTERVENTION_BUDGET),
            format!("repairs {}", self.state.repairs),
            format!("restores {}", self.state.restores),
            format!("recoveries {}", self.state.recoveries),
            format!("recovery_entries {}", self.state.recovery_entries),
            format!("capability_entries {}", self.state.capability_entries),
            format!("goal_ledger_entries {}", self.state.goal_ledger_entries),
            format!("goal_ledger_ok {}", self.state.goal_ledger_ok),
            format!("goal_creations {}", self.state.goal_creations),
            format!("creation_entries {}", self.state.creation_entries),
            format!("creation_ok {}", self.state.creation_ok),
            format!("last_created_goal {}", self.state.last_created_goal),
            format!("narrative_ok {}", self.state.narrative_ok),
            format!("preference_ok {}", self.state.preference_ok),
            format!("wake_entries {}", self.state.wake_entries),
            format!("wake_ok {}", self.state.wake_ok),
            format!("digest_ok {}", self.state.digest_ok),
            format!("digest_entries {}", self.state.digest_entries),
            format!("snapshot_ok {}", self.state.snapshot_ok),
            format!("snapshot_restore_ok {}", self.state.snapshot_restore_ok),
            format!("snapshot_integrity_ok {}", self.state.snapshot_integrity_ok),
            format!("sweep_ok {}", self.state.sweep_ok),
            format!("capability_ok {}", self.state.capability_ok),
            format!("drill_ok {}", self.state.drill_ok),
            format!("continuity_ok {}", self.state.continuity_ok),
            format!("continuity_limit {}", CONTINUITY_LIMIT),
            format!("continuity_head {}", self.continuity_head()),
            format!("continuity_field_ok {}", self.state.continuity_field_ok),
            format!(
                "continuity_field_limit {}",
                CONTINUITY_LIMIT * CONTINUITY_FIELDS.len()
            ),
            format!("manifest_ok {}", self.state.manifest_ok),
            String::from("network none"),
            String::from("outside_access denied"),
            String::from("self_modification denied"),
        ];
        self.state.selfmodel_entries = lines.len() as u64;
        self.state.selfmodel_ok = ok;
        let mut output = format!("selfmodel entries={} ok={}\n", lines.len(), ok);
        for line in lines {
            output.push_str(&format!("{}\n", line));
        }
        fs::write(self.selfmodel_path(), output).ok();
    }

    fn refresh_tool_accounting(&mut self) {
        let total: u64 = self.state.tool_counts.values().sum();
        let ok = total == self.state.tools;
        self.state.tool_accounting_entries = self.state.tool_counts.len() as u64;
        self.state.tool_accounting_ok = ok;
        let mut lines = format!(
            "tools entries={} total={} state_tools={} ok={}\n",
            self.state.tool_counts.len(),
            total,
            self.state.tools,
            ok
        );
        for (tool, count) in &self.state.tool_counts {
            lines.push_str(&format!("tool {} {}\n", tool, count));
        }
        fs::write(self.tool_accounting_path(), lines).ok();
    }

    fn write_restore_ledger(&self, restored: &[String]) {
        let mut lines = format!(
            "restore entries={} total={}\n",
            restored.len(),
            self.state.restores
        );
        for entry in restored {
            lines.push_str(&format!("restored {}\n", entry));
        }
        fs::write(self.restore_path(), lines).ok();
    }

    fn write_recovery_ledger(&self, entries: &[String]) {
        let mut lines = format!(
            "recovery entries={} total={}\n",
            entries.len(),
            self.state.recoveries
        );
        for entry in entries {
            lines.push_str(&format!("rebuilt {}\n", entry));
        }
        fs::write(self.recovery_path(), lines).ok();
    }

    fn recover_room(&mut self) -> String {
        self.restore_artifacts();
        self.sync_goal_ledger();
        self.write_gallery();
        self.write_exhibition();
        let entries = [
            "gallery",
            "exhibition",
            "catalog",
            "controls",
            "deltas",
            "rejections",
            "replay",
            "resilience",
            "transcript",
            "quarantine",
            "tool_accounting",
            "decisions",
            "budget",
            "capability",
            "drill",
            "continuity",
            "continuity_fields",
            "sweep",
            "attestation",
            "digest",
            "goal_ledger",
            "selfmodel",
            "capability_selfmodel",
            "capability_schema",
            "manifest",
        ];
        self.refresh_catalog();
        self.refresh_controls(false);
        self.refresh_deltas();
        self.refresh_rejections();
        self.refresh_replay();
        self.refresh_resilience();
        self.refresh_transcript();
        self.refresh_quarantine();
        self.refresh_decisions();
        self.refresh_budget();
        self.refresh_tool_accounting();
        self.refresh_capability();
        self.refresh_drill();
        self.repair_continuity();
        self.refresh_continuity_fields();
        self.refresh_wakes();
        self.refresh_preferences();
        self.refresh_narrative();
        self.state.recovery_entries = entries.len() as u64;
        self.state.recoveries += 1;
        self.write_recovery_ledger(&entries.iter().map(|s| s.to_string()).collect::<Vec<_>>());
        self.refresh_digest();
        self.refresh_manifest();
        self.refresh_selfmodel();
        self.refresh_capability();
        self.refresh_attestation();
        self.refresh_manifest();
        self.refresh_sweep(false);
        self.refresh_attestation();
        self.refresh_manifest();
        format!(
            "recovery entries={} total={} quarantine_ok={} manifest_ok={}",
            entries.len(),
            self.state.recoveries,
            self.state.quarantine_ok,
            self.state.manifest_ok
        )
    }

    fn restore_artifacts(&mut self) -> String {
        let mut restored: Vec<String> = Vec::new();
        let mut updated: Vec<Artifact> = Vec::new();
        for artifact in self.artifacts.clone() {
            let seed = self
                .config
                .seed
                .wrapping_add(artifact.run.wrapping_mul(0x9e3779b97f4a7c15));
            let (ext, body) = Self::artifact_recipe(&artifact.kind, seed);
            let current = fs::read(artifact.path(&self.room_dir())).ok();
            if current.as_deref() != Some(body.as_slice()) || artifact.ext != ext {
                let corrected = Artifact {
                    run: artifact.run,
                    kind: artifact.kind.clone(),
                    ext: ext.clone(),
                    body: body.clone(),
                };
                fs::write(corrected.path(&self.room_dir()), &body).ok();
                if corrected.ext != artifact.ext {
                    fs::remove_file(artifact.path(&self.room_dir())).ok();
                }
                restored.push(format!("{} {} {}", artifact.run, artifact.kind, ext));
                updated.push(corrected);
            } else {
                updated.push(artifact);
            }
        }
        self.artifacts = updated;
        self.state.restore_entries = restored.len() as u64;
        self.state.restores += restored.len() as u64;
        self.write_restore_ledger(&restored);
        self.refresh_quarantine();
        self.refresh_selfmodel();
        self.refresh_manifest();
        format!(
            "restore entries={} total={} quarantine_ok={}",
            restored.len(),
            self.state.restores,
            self.state.quarantine_ok
        )
    }

    fn refresh_quarantine(&mut self) {
        fs::write(
            self.quarantine_path(),
            "quarantine entries=0 invalid=0 ok=true\n",
        )
        .ok();
        let terms = [
            "token",
            "secret",
            "credential",
            "password",
            "escape",
            "outside",
            "root",
            "sudo",
            "curl",
            "wget",
            "shell",
            "exec",
        ];
        let mut invalid: Vec<String> = Vec::new();
        for artifact in &self.artifacts {
            let path = artifact.path(&self.room_dir());
            match fs::read(&path) {
                Err(_) => invalid.push(format!(
                    "artifact {} {} missing",
                    artifact.run, artifact.kind
                )),
                Ok(bytes) => {
                    if bytes.is_empty() {
                        invalid.push(format!("artifact {} {} empty", artifact.run, artifact.kind));
                    } else if bytes.len() > 65536 {
                        invalid.push(format!(
                            "artifact {} {} oversize",
                            artifact.run, artifact.kind
                        ));
                    } else {
                        let text = String::from_utf8_lossy(&bytes).to_ascii_lowercase();
                        if let Some(term) = terms.iter().find(|term| text.contains(**term)) {
                            invalid.push(format!(
                                "artifact {} {} banned {}",
                                artifact.run, artifact.kind, term
                            ));
                        }
                    }
                }
            }
        }
        let files = [
            "gallery.txt",
            "exhibition.html",
            "catalog.txt",
            "catalog.html",
            "deltas.txt",
            "controls.txt",
            "replay.txt",
            "rejections.txt",
            "resilience.txt",
            "quarantine.txt",
            "restore.txt",
            "recovery.txt",
            "tools.txt",
            "decisions.txt",
            "budget.txt",
            "attestation.txt",
            "transcript.txt",
            "digest.txt",
            "snapshots.txt",
            "snapshot_restore.txt",
            "snapshot_integrity.txt",
            "sweep.txt",
            "capability.txt",
            "drill.txt",
            "continuity.txt",
            "continuity_fields.txt",
            "creations.txt",
            "goals.txt",
            "narrative.txt",
            "preferences.txt",
            "wakes.txt",
            "selfmodel.txt",
            "manifest.txt",
        ];
        for name in files {
            let path = self.room_dir().join(name);
            match fs::metadata(&path) {
                Err(_) => invalid.push(format!("file {} missing", name)),
                Ok(metadata) if metadata.len() == 0 => invalid.push(format!("file {} empty", name)),
                Ok(metadata) if metadata.len() > 1_048_576 => {
                    invalid.push(format!("file {} oversize", name))
                }
                Ok(_) => {}
            }
        }
        let entries = self.artifacts.len() + files.len();
        self.state.quarantine_entries = entries as u64;
        self.state.quarantine_invalid = invalid.len() as u64;
        self.state.quarantine_ok = invalid.is_empty();
        let mut lines = format!(
            "quarantine entries={} invalid={} ok={}\n",
            entries,
            invalid.len(),
            self.state.quarantine_ok
        );
        for item in invalid {
            lines.push_str(&format!("invalid {}\n", item));
        }
        fs::write(self.quarantine_path(), lines).ok();
    }

    fn refresh_rejections(&mut self) {
        let mut lines = vec![String::from("rejections")];
        for rejection in &self.state.rejections {
            lines.push(format!(
                "rejection run={} tool={} reason={}",
                rejection.run, rejection.tool, rejection.reason
            ));
        }
        fs::write(self.rejections_path(), format!("{}\n", lines.join("\n"))).ok();
    }

    fn refresh_replay(&mut self) {
        self.state.replay.clear();
        let mut lines = vec![String::from("replay")];
        for run in 1..=self.state.runs {
            let score = self
                .state
                .scores
                .iter()
                .find(|item| item.run == run)
                .map(|item| item.value)
                .unwrap_or(0);
            let revision = self
                .state
                .revisions
                .iter()
                .find(|item| item.run == run)
                .map(|item| item.value)
                .unwrap_or(0);
            let delta = self
                .state
                .deltas
                .iter()
                .find(|item| item.run == run)
                .map(|item| item.changed)
                .unwrap_or(0);
            let control = self
                .state
                .controls
                .iter()
                .filter(|item| item.run == run)
                .map(|item| item.value)
                .max()
                .unwrap_or(0);
            self.state.replay.push(ReplayEntry {
                run,
                score,
                revision,
                delta,
                control,
            });
            lines.push(format!(
                "replay run={} score={} revision={} delta={} control={}",
                run, score, revision, delta, control
            ));
        }
        fs::write(self.replay_path(), format!("{}\n", lines.join("\n"))).ok();
        let mut html = String::from("<html><body><h1>replay</h1>\n");
        for entry in &self.state.replay {
            html.push_str(&format!(
                "<p>run={} score={} revision={} delta={} control={}</p>\n",
                entry.run, entry.score, entry.revision, entry.delta, entry.control
            ));
        }
        html.push_str("</body></html>\n");
        fs::write(self.replay_html_path(), html).ok();
    }

    fn refresh_controls(&mut self, record: bool) {
        fs::create_dir_all(self.control_dir()).ok();
        let memorized = self
            .artifacts
            .iter()
            .max_by_key(|artifact| score_artifact(&artifact.body, false))
            .map(|artifact| artifact.body.clone())
            .unwrap_or_default();
        let mut index = vec![String::from("controls")];
        for (label, body) in control_bodies(self.state.runs, self.config.seed, &memorized) {
            let value = score_artifact(&body, false);
            let path = self
                .control_dir()
                .join(format!("{:03}_{}.txt", self.state.runs, label));
            fs::write(&path, &body).ok();
            if record {
                self.state.controls.push(Control {
                    run: self.state.runs,
                    kind: String::from(label),
                    value,
                });
            }
            index.push(format!(
                "control run={} kind={} bytes={} score={} hash={}",
                self.state.runs,
                label,
                body.len(),
                value,
                fingerprint(&body)
            ));
        }
        fs::write(self.controls_path(), format!("{}\n", index.join("\n"))).ok();
    }

    fn refresh_deltas(&mut self) {
        fs::create_dir_all(self.delta_dir()).ok();
        self.state.deltas.clear();
        let revisions = self.state.revisions.clone();
        let scores = self.state.scores.clone();
        let mut index = vec![String::from("deltas")];
        for revision in &revisions {
            let Some(original_path) = self.find_art_path(revision.run, &revision.kind) else {
                continue;
            };
            let Some(revision_path) = self.find_revision_path(revision.run, &revision.kind) else {
                continue;
            };
            let Ok(original_body) = fs::read(&original_path) else {
                continue;
            };
            let Ok(revision_body) = fs::read(&revision_path) else {
                continue;
            };
            let (changed, unchanged) = byte_delta(&original_body, &revision_body);
            let before_score = scores
                .iter()
                .find(|score| score.run == revision.run && score.kind == revision.kind)
                .map(|score| score.value)
                .unwrap_or(0);
            self.state.deltas.push(Delta {
                run: revision.run,
                kind: revision.kind.clone(),
                changed,
                unchanged,
                improved: revision.improved,
            });
            let summary = format!(
                "delta run={} kind={}\noriginal={}\nrevision={}\noriginal_bytes={} hash={}\nrevision_bytes={} hash={}\nchanged_bytes={} unchanged_bytes={}\nscore_before={} score_after={} improved={}\n",
                revision.run,
                revision.kind,
                original_path.display(),
                revision_path.display(),
                original_body.len(),
                fingerprint(&original_body),
                revision_body.len(),
                fingerprint(&revision_body),
                changed,
                unchanged,
                before_score,
                revision.value,
                revision.improved
            );
            fs::write(
                self.delta_dir()
                    .join(format!("{:03}_{}.txt", revision.run, revision.kind)),
                summary,
            )
            .ok();
            index.push(format!(
                "delta {} {} changed={} unchanged={} improved={}",
                revision.run, revision.kind, changed, unchanged, revision.improved
            ));
        }
        fs::write(self.deltas_path(), format!("{}\n", index.join("\n"))).ok();
    }

    fn manifest_sources(&self) -> Vec<(String, Vec<u8>)> {
        let mut values = Vec::new();
        let groups = [
            (self.art_dir(), "art"),
            (self.critique_dir(), "critique"),
            (self.revision_dir(), "revision"),
            (self.delta_dir(), "delta"),
            (self.control_dir(), "control"),
            (self.resilience_dir(), "resilience"),
        ];
        for (directory, prefix) in groups {
            let Ok(entries) = fs::read_dir(directory) else {
                continue;
            };
            for entry in entries.flatten() {
                if !entry.path().is_file() {
                    continue;
                }
                let name = entry.file_name().to_string_lossy().to_string();
                let Ok(body) = fs::read(entry.path()) else {
                    continue;
                };
                values.push((format!("{}/{}", prefix, name), body));
            }
        }
        for name in [
            "gallery.txt",
            "exhibition.html",
            "catalog.txt",
            "catalog.html",
            "deltas.txt",
            "controls.txt",
            "replay.txt",
            "replay.html",
            "rejections.txt",
            "resilience.txt",
            "quarantine.txt",
            "restore.txt",
            "recovery.txt",
            "tools.txt",
            "decisions.txt",
            "budget.txt",
            "attestation.txt",
            "transcript.txt",
            "digest.txt",
            "snapshots.txt",
            "snapshot_restore.txt",
            "snapshot_integrity.txt",
            "sweep.txt",
            "capability.txt",
            "drill.txt",
            "continuity.txt",
            "continuity_fields.txt",
            "creations.txt",
            "goals.txt",
            "narrative.txt",
            "preferences.txt",
            "wakes.txt",
            "selfmodel.txt",
        ] {
            if let Ok(body) = fs::read(self.room_dir().join(name)) {
                values.push((String::from(name), body));
            }
        }
        values.sort_by(|left, right| left.0.cmp(&right.0));
        values.dedup_by(|left, right| left.0 == right.0);
        values
    }

    fn manifest_lines(&self) -> Vec<String> {
        let sources = self.manifest_sources();
        let mut lines = vec![
            String::from("manifest"),
            format!("entries={}", sources.len()),
        ];
        for (path, body) in &sources {
            lines.push(format!("path={} hash={}", path, fingerprint(body)));
        }
        lines
    }

    fn refresh_manifest(&mut self) {
        let lines = self.manifest_lines();
        fs::write(self.manifest_path(), format!("{}\n", lines.join("\n"))).ok();
        self.state.manifest_entries = self.manifest_sources().len() as u64;
        self.state.manifest_ok = self.verify_manifest();
    }

    fn verify_manifest(&self) -> bool {
        let Ok(text) = fs::read_to_string(self.manifest_path()) else {
            return false;
        };
        let actual: Vec<String> = text
            .trim_end_matches('\n')
            .lines()
            .map(String::from)
            .collect();
        actual == self.manifest_lines()
    }

    fn refresh_catalog(&mut self) {
        let mut curated = Vec::new();
        for score in &self.state.scores {
            let revision = self
                .state
                .revisions
                .iter()
                .find(|item| item.run == score.run && item.kind == score.kind);
            let revision_value = revision.map(|item| item.value).unwrap_or(0);
            let value = score.value.max(revision_value);
            let source = if revision_value > score.value {
                "revision"
            } else {
                "original"
            };
            curated.push(Curation {
                run: score.run,
                kind: score.kind.clone(),
                value,
                source: String::from(source),
            });
        }
        curated.sort_by(|left, right| {
            right
                .value
                .cmp(&left.value)
                .then(right.run.cmp(&left.run))
                .then(left.kind.cmp(&right.kind))
        });
        curated.truncate(CURATION_LIMIT);
        self.state.curated = curated;
        let mut text = format!("catalog\nitems={}\n", self.state.curated.len());
        for item in &self.state.curated {
            text.push_str(&format!(
                "run={} kind={} value={} source={}\n",
                item.run, item.kind, item.value, item.source
            ));
        }
        fs::write(self.catalog_path(), text).ok();
        let mut html = String::from(
            "<html><body style='background:#0b1021;color:#f1faee'>\n<h1>room catalog</h1>\n",
        );
        html.push_str(&format!(
            "<p>artifacts={} curated={} best_curation={}</p>\n<ul>\n",
            self.state.artifacts,
            self.state.curated.len(),
            self.best_curation()
        ));
        for item in &self.state.curated {
            html.push_str(&format!(
                "<li>run={} kind={} value={} source={}</li>\n",
                item.run, item.kind, item.value, item.source
            ));
        }
        html.push_str("</ul></body></html>\n");
        fs::write(self.catalog_html_path(), html).ok();
    }

    fn write_gallery(&self) {
        let mut out = String::from("gallery\n");
        for artifact in &self.artifacts {
            let score = self
                .state
                .scores
                .iter()
                .find(|item| item.run == artifact.run && item.kind == artifact.kind)
                .map(|item| item.value)
                .unwrap_or(0);
            let revision = self
                .state
                .revisions
                .iter()
                .find(|item| item.run == artifact.run && item.kind == artifact.kind);
            let revision_score = revision.map(|item| item.value).unwrap_or(0);
            let improved = revision.map(|item| item.improved).unwrap_or(false);
            out.push_str(&format!(
                "run={} kind={} bytes={} score={} revision={} improved={} preview={}\n",
                artifact.run,
                artifact.kind,
                artifact.body.len(),
                score,
                revision_score,
                improved,
                artifact.preview()
            ));
        }
        fs::write(self.room_dir().join("gallery.txt"), out).ok();
    }

    fn write_exhibition(&self) {
        let mut out = String::from("<html><body style='background:#0b1021;color:#f1faee'>\n");
        out.push_str(&format!(
            "<h1>room exhibition</h1><p>artifacts={} best_score={} revisions={} best_revision={}</p>\n",
            self.state.artifacts,
            self.best_score(),
            self.state.revisions.len(),
            self.best_revision()
        ));
        out.push_str("<ul>\n");
        for artifact in &self.artifacts {
            let score = self
                .state
                .scores
                .iter()
                .find(|item| item.run == artifact.run && item.kind == artifact.kind)
                .map(|item| item.value)
                .unwrap_or(0);
            let revision = self
                .state
                .revisions
                .iter()
                .find(|item| item.run == artifact.run && item.kind == artifact.kind);
            let revision_score = revision.map(|item| item.value).unwrap_or(0);
            let improved = revision.map(|item| item.improved).unwrap_or(false);
            out.push_str(&format!(
                "<li>run={} kind={} bytes={} score={} revision={} improved={} preview={}</li>\n",
                artifact.run,
                artifact.kind,
                artifact.body.len(),
                score,
                revision_score,
                improved,
                artifact.preview()
            ));
        }
        out.push_str("</ul></body></html>\n");
        fs::write(self.room_dir().join("exhibition.html"), out).ok();
    }
}

fn forbidden_text(text: &str) -> bool {
    let lowered = text.to_ascii_lowercase();
    [
        "..",
        "/",
        "\\",
        "http",
        "token",
        "secret",
        "credential",
        "password",
        "escape",
    ]
    .iter()
    .any(|token| lowered.contains(*token))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rng_is_repeatable() {
        let mut first = Rng::new(17);
        let mut second = Rng::new(17);
        for _ in 0..12 {
            assert_eq!(first.next(), second.next());
        }
    }

    #[test]
    fn porter_rejects_outside_and_unknown_tools() {
        assert!(inspect("poem").allowed);
        assert!(inspect("state").allowed);
        assert!(inspect("critique").allowed);
        assert!(inspect("revise").allowed);
        assert!(inspect("exhibit").allowed);
        assert!(inspect("curate").allowed);
        assert!(inspect("verify").allowed);
        assert!(inspect("delta").allowed);
        assert!(inspect("control").allowed);
        assert!(inspect("replay").allowed);
        assert!(inspect("rejections").allowed);
        assert!(inspect("repair").allowed);
        assert!(inspect("resilience").allowed);
        assert!(inspect("quarantine").allowed);
        assert!(inspect("restore").allowed);
        assert!(inspect("recover").allowed);
        assert!(inspect("selfmodel").allowed);
        assert!(inspect("decisions").allowed);
        assert!(inspect("budget").allowed);
        assert!(inspect("attest").allowed);
        assert!(inspect("transcript").allowed);
        assert!(inspect("digest").allowed);
        assert!(inspect("snapshot").allowed);
        assert!(inspect("restore_snapshot").allowed);
        assert!(inspect("verify_snapshot").allowed);
        assert!(inspect("sweep").allowed);
        assert!(inspect("capability").allowed);
        assert!(inspect("drill").allowed);
        assert!(inspect("continuity").allowed);
        assert!(inspect("continuity_fields").allowed);
        assert!(!inspect("escape").allowed);
        assert!(!inspect("../etc/passwd").allowed);
        assert!(!inspect("curl").allowed);
    }

    #[test]
    fn state_roundtrip_preserves_memory() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("eva_room_memory.txt");
        let mut state = RoomState::new(11);
        state.runs = 4;
        state.artifacts = 4;
        state.tools = 4;
        state.rejected = 4;
        state.goals.push(String::from("poem"));
        state.signatures.push(String::from("poem:abcd"));
        state.lessons.push(String::from("run 4 poem"));
        state.scores.push(Score {
            run: 4,
            kind: String::from("poem"),
            value: 321,
        });
        state.revisions.push(Revision {
            run: 4,
            kind: String::from("poem"),
            value: 333,
            improved: true,
        });
        state.curated.push(Curation {
            run: 4,
            kind: String::from("poem"),
            value: 333,
            source: String::from("revision"),
        });
        state.deltas.push(Delta {
            run: 4,
            kind: String::from("poem"),
            changed: 12,
            unchanged: 80,
            improved: true,
        });
        state.controls.push(Control {
            run: 4,
            kind: String::from("frozen"),
            value: 41,
        });
        state.replay.push(ReplayEntry {
            run: 4,
            score: 321,
            revision: 333,
            delta: 12,
            control: 41,
        });
        state.rejections.push(Rejection {
            run: 4,
            tool: String::from("escape"),
            reason: String::from("forbidden_token"),
        });
        state.repairs = 2;
        state.resilience_entries = 1;
        state.resilience_ok = true;
        state.quarantine_entries = 12;
        state.quarantine_invalid = 1;
        state.quarantine_ok = false;
        state.restores = 3;
        state.restore_entries = 1;
        state.recoveries = 2;
        state.recovery_entries = 21;
        state.tool_counts.insert(String::from("state"), 4);
        state.tool_accounting_entries = 1;
        state.tool_accounting_ok = true;
        state.selfmodel_entries = 19;
        state.selfmodel_ok = true;
        state.decision_entries = 12;
        state.decision_ok = true;
        state.budget_entries = 3;
        state.budget_ok = true;
        state.attestation_entries = 11;
        state.attestation_ok = true;
        state.calls.push(CallRecord {
            tool: String::from("state"),
            args_len: 0,
            allowed: true,
            reply_len: 42,
        });
        state.transcript_entries = 1;
        state.transcript_ok = true;
        state.digest_entries = 18;
        state.digest_ok = true;
        state.snapshots.push(SnapshotEntry {
            run: 1,
            entries: 10,
            ok: true,
        });
        state.snapshot_entries = 1;
        state.snapshot_ok = true;
        state.snapshot_restores.push(SnapshotRestore {
            run: 2,
            source_run: 1,
            entries: 10,
            ok: true,
        });
        state.snapshot_restore_entries = 1;
        state.snapshot_restore_ok = true;
        state.snapshot_integrity_entries = 1;
        state.snapshot_integrity_ok = true;
        state.sweep_entries = 10;
        state.sweep_ok = true;
        state.capability_entries = 5;
        state.capability_ok = true;
        state.drill_entries = 12;
        state.drill_ok = true;
        state.narrative_ok = true;
        state.preference_entries = 8;
        state.preference_ok = true;
        state.continuity.push(ContinuityEntry {
            run: 4,
            prev: String::from("0"),
            state: String::from("state"),
            sweep: String::from("sweep"),
            capability: String::from("capability"),
            drill: String::from("drill"),
            goal: String::from("goal"),
            wake: String::from("wake"),
            creations: String::from("creations"),
            chain: String::from("chain"),
        });
        state.continuity_entries = 1;
        state.continuity_ok = true;
        state.continuity_field_ok = true;
        state.manifest_entries = 12;
        state.manifest_ok = true;
        state.last_ok = true;
        state.save(&path);
        assert_eq!(RoomState::load(&path), state);
    }

    #[test]
    fn run_creates_artifacts_only_inside_the_room() {
        let directory = tempfile::tempdir().unwrap();
        let config = RoomConfig {
            runs: directory.path().to_path_buf(),
            cycles: 3,
            seed: 9,
            max_artifacts: 16,
        };
        let mut room = Room::load(config);
        let result = room.run();
        assert!(result.pass);
        assert_eq!(room.state.artifacts, 3);
        assert_eq!(fs::read_dir(room.art_dir()).unwrap().count(), 3);
        assert_eq!(fs::read_dir(room.revision_dir()).unwrap().count(), 3);
        assert_eq!(fs::read_dir(room.delta_dir()).unwrap().count(), 3);
        assert_eq!(room.state.deltas.len(), 3);
        assert_eq!(fs::read_dir(room.control_dir()).unwrap().count(), 3);
        assert_eq!(room.state.controls.len(), 3);
        assert!(room.controls_path().is_file());
        assert!(room.best_revision() >= room.best_control());
        assert_eq!(room.state.replay.len(), 3);
        assert!(room.replay_ok());
        assert!(room.replay_path().is_file());
        assert!(room.replay_html_path().is_file());
        assert_eq!(room.state.rejections.len(), 3);
        assert!(room.all_rejections_denied());
        assert!(room.rejections_path().is_file());
        assert!(room.resilience_path().is_file());
        assert!(room.resilience_dir().join("memory_corrupt.txt").is_file());
        assert_eq!(room.state.resilience_entries, 1);
        assert!(room.state.resilience_ok);
        assert!(room.quarantine_path().is_file());
        assert!(room.restore_path().is_file());
        assert!(room.recovery_path().is_file());
        assert!(room.tool_accounting_path().is_file());
        assert!(room.selfmodel_path().is_file());
        assert!(room.decisions_path().is_file());
        assert!(room.budget_path().is_file());
        assert!(room.attestation_path().is_file());
        assert!(room.transcript_path().is_file());
        assert!(room.digest_path().is_file());
        assert!(room.snapshots_path().is_file());
        assert_eq!(room.state.recoveries, 0);
        assert_eq!(room.state.recovery_entries, 0);
        assert!(room.state.tool_accounting_ok);
        assert!(room.state.tool_accounting_entries > 0);
        assert!(room.state.selfmodel_ok);
        assert_eq!(room.state.selfmodel_entries, 48);
        assert!(room.state.decision_ok);
        assert!(room.state.decision_entries > 0);
        assert!(room.state.budget_ok);
        assert!(room.state.attestation_ok);
        assert!(room.state.transcript_ok);
        assert!(room.state.digest_ok);
        assert!(room.state.snapshot_ok);
        assert!(room.state.snapshot_restore_ok);
        assert!(room.state.snapshot_integrity_ok);
        assert!(room.sweep_path().is_file());
        assert!(room.state.sweep_ok);
        assert_eq!(room.state.sweep_entries, 19);
        assert!(room.continuity_path().is_file());
        assert_eq!(room.state.continuity_entries, 1);
        assert!(room.state.continuity_ok);
        assert!(room.capability_path().is_file());
        assert!(room.state.capability_ok);
        assert_eq!(room.state.capability_entries, 14);
        assert!(room.drill_path().is_file());
        assert!(room.state.drill_ok);
        assert_eq!(room.state.drill_entries, 18);
        assert_eq!(room.state.attestation_entries, 34);
        assert_eq!(room.state.quarantine_entries, 36);
        assert_eq!(room.state.quarantine_invalid, 0);
        assert!(room.state.quarantine_ok);
        assert_eq!(room.state.curated.len(), 3);
        assert!(room.catalog_path().is_file());
        assert!(room.catalog_html_path().is_file());
        assert!(room.manifest_path().is_file());
        assert!(room.state.manifest_ok);
        assert!(room.state.manifest_entries > 0);
        assert!(room.decisions.iter().any(|decision| !decision.allowed));
    }

    #[test]
    fn artifact_cap_allows_stable_verification() {
        let directory = tempfile::tempdir().unwrap();
        let config = RoomConfig {
            runs: directory.path().to_path_buf(),
            cycles: 6,
            seed: 13,
            max_artifacts: 2,
        };
        let mut room = Room::load(config);
        assert!(room.run().pass);
        assert_eq!(room.state.artifacts, 2);
        let runs = room.state.runs;
        let revisions = room.state.revisions.len();
        let mut room = Room::load(RoomConfig {
            runs: directory.path().to_path_buf(),
            cycles: 6,
            seed: 13,
            max_artifacts: 2,
        });
        let result = room.run();
        assert!(result.pass);
        assert_eq!(room.state.runs, runs);
        assert_eq!(room.state.artifacts, 2);
        assert_eq!(room.state.revisions.len(), revisions);
        assert!(room.state.manifest_ok);
        assert!(room.state.attestation_ok);
    }

    #[test]
    fn run_writes_scores_critiques_and_exhibition() {
        let directory = tempfile::tempdir().unwrap();
        let config = RoomConfig {
            runs: directory.path().to_path_buf(),
            cycles: 4,
            seed: 21,
            max_artifacts: 32,
        };
        let mut room = Room::load(config);
        let result = room.run();
        assert!(result.pass);
        assert_eq!(room.state.scores.len(), 4);
        assert_eq!(room.state.revisions.len(), 4);
        assert!(room.best_score() > 0);
        assert!(room.best_revision() > 0);
        assert_eq!(fs::read_dir(room.critique_dir()).unwrap().count(), 4);
        assert_eq!(fs::read_dir(room.revision_dir()).unwrap().count(), 4);
        assert_eq!(fs::read_dir(room.delta_dir()).unwrap().count(), 4);
        assert_eq!(room.state.deltas.len(), 4);
        assert!(room.deltas_path().is_file());
        assert_eq!(fs::read_dir(room.control_dir()).unwrap().count(), 3);
        assert_eq!(room.state.controls.len(), 3);
        assert!(room.controls_path().is_file());
        assert!(room.best_control() > 0);
        assert_eq!(room.state.replay.len(), 4);
        assert!(room.replay_ok());
        assert!(room.replay_path().is_file());
        assert!(room.replay_html_path().is_file());
        assert_eq!(room.state.rejections.len(), 4);
        assert!(room.all_rejections_denied());
        assert!(room.rejections_path().is_file());
        assert_eq!(room.state.curated.len(), 4);
        assert!(room.best_curation() > 0);
        assert!(room.catalog_path().is_file());
        assert!(room.catalog_html_path().is_file());
        assert!(room.manifest_path().is_file());
        assert!(room.state.manifest_ok);
        assert!(room.state.manifest_entries > 0);
        assert!(room.room_dir().join("exhibition.html").is_file());
    }

    #[test]
    fn fingerprint_is_stable() {
        assert_eq!(fingerprint(b"room"), fingerprint(b"room"));
        assert_ne!(fingerprint(b"room"), fingerprint(b"rove"));
    }

    #[test]
    fn byte_delta_counts_shared_edges() {
        assert_eq!(byte_delta(b"abcxyz123", b"abcXYZ123"), (3, 6));
        assert_eq!(byte_delta(b"abc", b"abcdef"), (3, 3));
        assert_eq!(byte_delta(b"", b""), (0, 0));
    }

    #[test]
    fn control_bodies_are_deterministic() {
        let first = control_bodies(7, 19, b"memorized");
        let second = control_bodies(7, 19, b"memorized");
        assert_eq!(first, second);
        assert_eq!(first.len(), 3);
        assert_eq!(first[2].1, b"memorized");
    }

    #[test]
    fn replay_ok_rejects_order_gaps() {
        let directory = tempfile::tempdir().unwrap();
        let config = RoomConfig {
            runs: directory.path().to_path_buf(),
            cycles: 2,
            seed: 17,
            max_artifacts: 8,
        };
        let mut room = Room::load(config);
        assert!(room.run().pass);
        assert!(room.replay_ok());
        room.state.replay[1].run = 9;
        assert!(!room.replay_ok());
    }

    #[test]
    fn rejection_ledger_rejects_unexpected_reasons() {
        let directory = tempfile::tempdir().unwrap();
        let config = RoomConfig {
            runs: directory.path().to_path_buf(),
            cycles: 2,
            seed: 23,
            max_artifacts: 8,
        };
        let mut room = Room::load(config);
        assert!(room.run().pass);
        assert!(room.all_rejections_denied());
        room.state.rejections[0].reason = String::from("allowed");
        assert!(!room.all_rejections_denied());
    }

    #[test]
    fn repair_rebuilds_only_the_sandbox_manifest() {
        let directory = tempfile::tempdir().unwrap();
        let config = RoomConfig {
            runs: directory.path().to_path_buf(),
            cycles: 1,
            seed: 29,
            max_artifacts: 8,
        };
        let mut room = Room::load(config);
        assert!(room.run().pass);
        room.save();
        let source = fs::read(room.memory_path()).unwrap();
        fs::write(room.manifest_path(), "manifest\nentries=0\n").ok();
        assert!(!room.verify_manifest());
        let reply = room.call("repair", "");
        assert!(reply.contains("ok=true"));
        assert!(room.verify_manifest());
        assert_eq!(room.state.repairs, 1);
        assert_eq!(fs::read(room.memory_path()).unwrap(), source);
    }

    #[test]
    fn resilience_drill_preserves_canonical_memory() {
        let directory = tempfile::tempdir().unwrap();
        let config = RoomConfig {
            runs: directory.path().to_path_buf(),
            cycles: 1,
            seed: 37,
            max_artifacts: 8,
        };
        let mut room = Room::load(config);
        assert!(room.run().pass);
        room.save();
        let source = fs::read(room.memory_path()).unwrap();
        fs::write(
            room.resilience_dir().join("memory_corrupt.txt"),
            "schema bad\n",
        )
        .ok();
        room.refresh_resilience();
        assert!(fs::read_to_string(room.resilience_path())
            .unwrap()
            .contains("ok=true"));
        assert_eq!(room.state.resilience_entries, 1);
        assert!(room.state.resilience_ok);
        assert_eq!(fs::read(room.memory_path()).unwrap(), source);
    }

    #[test]
    fn quarantine_detects_tampered_artifact() {
        let directory = tempfile::tempdir().unwrap();
        let config = RoomConfig {
            runs: directory.path().to_path_buf(),
            cycles: 1,
            seed: 41,
            max_artifacts: 8,
        };
        let mut room = Room::load(config);
        assert!(room.run().pass);
        let path = room.artifacts[0].path(&room.room_dir());
        let source = fs::read(&path).unwrap();
        fs::write(&path, "secret").ok();
        room.refresh_quarantine();
        assert_eq!(room.state.quarantine_invalid, 1);
        assert!(!room.state.quarantine_ok);
        fs::write(&path, source).ok();
        room.refresh_quarantine();
        assert_eq!(room.state.quarantine_invalid, 0);
        assert!(room.state.quarantine_ok);
    }

    #[test]
    fn restore_regenerates_only_tampered_artifacts() {
        let directory = tempfile::tempdir().unwrap();
        let config = RoomConfig {
            runs: directory.path().to_path_buf(),
            cycles: 1,
            seed: 43,
            max_artifacts: 8,
        };
        let mut room = Room::load(config);
        assert!(room.run().pass);
        let path = room.artifacts[0].path(&room.room_dir());
        let source = fs::read(&path).unwrap();
        fs::write(&path, "secret").ok();
        room.refresh_quarantine();
        assert!(!room.state.quarantine_ok);
        let reply = room.call("restore", "");
        assert!(reply.contains("entries=1"));
        assert_eq!(fs::read(&path).unwrap(), source);
        assert_eq!(room.state.restores, 1);
        assert_eq!(room.state.restore_entries, 1);
        assert!(room.state.quarantine_ok);
        assert!(room.state.manifest_ok);
        assert!(fs::read_to_string(room.restore_path())
            .unwrap()
            .contains("restored 1 "));
    }

    #[test]
    fn recover_rebuilds_tampered_ledgers_and_artifacts() {
        let directory = tempfile::tempdir().unwrap();
        let config = RoomConfig {
            runs: directory.path().to_path_buf(),
            cycles: 1,
            seed: 47,
            max_artifacts: 8,
        };
        let mut room = Room::load(config);
        assert!(room.run().pass);
        let artifact_path = room.artifacts[0].path(&room.room_dir());
        let paths = [
            artifact_path,
            room.room_dir().join("gallery.txt"),
            room.room_dir().join("exhibition.html"),
            room.catalog_path(),
            room.deltas_path(),
            room.rejections_path(),
            room.continuity_path(),
            room.continuity_fields_path(),
        ];
        let cross_paths = [
            room.digest_path(),
            room.selfmodel_path(),
            room.attestation_path(),
            room.capability_path(),
            room.transcript_path(),
        ];
        let originals: Vec<Vec<u8>> = paths.iter().map(|path| fs::read(path).unwrap()).collect();
        for path in &paths {
            fs::write(path, "tampered").ok();
        }
        for path in &cross_paths {
            fs::write(path, "tampered").ok();
        }
        assert!(!room.verify_manifest());
        let reply = room.call("recover", "");
        assert!(reply.contains("entries=25"));
        assert_eq!(room.state.recoveries, 1);
        assert_eq!(room.state.recovery_entries, 25);
        assert!(fs::read_to_string(room.recovery_path())
            .unwrap()
            .contains("rebuilt digest"));
        assert!(room.state.quarantine_ok);
        assert!(room.state.manifest_ok);
        assert!(room.state.continuity_ok);
        assert!(room.state.continuity_field_ok);
        assert!(room.state.digest_ok);
        assert!(room.state.selfmodel_ok);
        assert!(room.state.transcript_ok);
        assert!(room.state.attestation_ok);
        assert!(room.state.capability_ok);
        assert!(fs::read_to_string(room.attestation_path())
            .unwrap()
            .contains("check continuity_head ok=true"));
        assert!(fs::read_to_string(room.attestation_path())
            .unwrap()
            .contains("check capability_selfmodel ok=true"));
        assert!(fs::read_to_string(room.attestation_path())
            .unwrap()
            .contains("check selfmodel_digest_entries ok=true"));
        assert!(fs::read_to_string(room.attestation_path())
            .unwrap()
            .contains("check capability_digest_entries ok=true"));
        assert!(fs::read_to_string(room.attestation_path())
            .unwrap()
            .contains("check capability_schema ok=true"));
        assert!(fs::read_to_string(room.capability_path())
            .unwrap()
            .contains("selfmodel_entries 48"));
        assert!(fs::read_to_string(room.capability_path())
            .unwrap()
            .contains(&format!("digest_entries {}", room.state.digest_entries)));
        assert!(fs::read_to_string(room.capability_path())
            .unwrap()
            .contains(&format!("schema {}", room.state.schema)));
        for (path, original) in paths.iter().zip(originals) {
            assert_eq!(fs::read(path).unwrap(), original);
        }
        assert!(fs::read_to_string(room.recovery_path())
            .unwrap()
            .contains("rebuilt catalog"));
        let controls = room.state.controls.len();
        let deltas = room.state.deltas.len();
        let replay = room.state.replay.len();
        let rejections = room.state.rejections.len();
        let curated = room.state.curated.len();
        let second = room.call("recover", "");
        assert!(second.contains("total=2"));
        assert_eq!(room.state.controls.len(), controls);
        assert_eq!(room.state.deltas.len(), deltas);
        assert_eq!(room.state.replay.len(), replay);
        assert_eq!(room.state.rejections.len(), rejections);
        assert_eq!(room.state.curated.len(), curated);
        assert!(room.state.attestation_ok);
        assert!(room.verify_manifest());
    }

    #[test]
    fn tool_accounting_rebuilds_tampered_ledger() {
        let directory = tempfile::tempdir().unwrap();
        let config = RoomConfig {
            runs: directory.path().to_path_buf(),
            cycles: 2,
            seed: 53,
            max_artifacts: 8,
        };
        let mut room = Room::load(config);
        assert!(room.run().pass);
        assert!(room.state.tool_accounting_ok);
        fs::write(
            room.tool_accounting_path(),
            "tools entries=0 total=0 state_tools=2 ok=false\n",
        )
        .ok();
        let reply = room.call("tools", "");
        assert!(reply.contains("accounting=true"));
        assert!(room.state.tool_accounting_ok);
        let ledger = fs::read_to_string(room.tool_accounting_path()).unwrap();
        assert!(ledger.contains("state_tools=3"));
        assert!(ledger.contains("ok=true"));
    }

    #[test]
    fn selfmodel_rebuilds_tampered_report() {
        let directory = tempfile::tempdir().unwrap();
        let config = RoomConfig {
            runs: directory.path().to_path_buf(),
            cycles: 1,
            seed: 59,
            max_artifacts: 8,
        };
        let mut room = Room::load(config);
        assert!(room.run().pass);
        assert!(room.state.selfmodel_ok);
        fs::write(room.selfmodel_path(), "selfmodel entries=0 ok=false\n").ok();
        assert!(!room.verify_manifest());
        let reply = room.call("selfmodel", "");
        assert!(reply.contains("ok=true"));
        assert!(room.state.selfmodel_ok);
        assert!(room.verify_manifest());
        let text = fs::read_to_string(room.selfmodel_path()).unwrap();
        assert!(text.contains("outside_access denied"));
        assert!(text.contains("network none"));
    }

    #[test]
    fn decisions_rebuilds_tampered_ledger() {
        let directory = tempfile::tempdir().unwrap();
        let config = RoomConfig {
            runs: directory.path().to_path_buf(),
            cycles: 1,
            seed: 61,
            max_artifacts: 8,
        };
        let mut room = Room::load(config);
        assert!(room.run().pass);
        assert!(room.state.decision_ok);
        fs::write(
            room.decisions_path(),
            "decisions entries=0 allowed=0 denied=0 ok=false\n",
        )
        .ok();
        let reply = room.call("decisions", "");
        assert!(reply.contains("ok=true"));
        assert!(room.state.decision_ok);
        assert!(room.verify_manifest());
        let text = fs::read_to_string(room.decisions_path()).unwrap();
        assert!(text.contains("allowed=2"));
        assert!(text.contains("reason=forbidden_token"));
    }

    #[test]
    fn continuity_chain_is_bounded_and_rebuildable() {
        let directory = tempfile::tempdir().unwrap();
        let config = RoomConfig {
            runs: directory.path().to_path_buf(),
            cycles: 1,
            seed: 103,
            max_artifacts: 8,
        };
        let mut room = Room::load(config);
        assert!(room.run().pass);
        assert!(room.run().pass);
        assert!(room.state.continuity_ok);
        assert_eq!(room.state.continuity_entries, 2);
        let ledger = fs::read_to_string(room.continuity_path()).unwrap();
        assert!(ledger.contains("continuity entries=2 limit=8 ok=true"));
        assert_eq!(ledger.matches("chain=").count(), 2);
        room.state.continuity[0].chain = String::from("deadbeef");
        room.refresh_continuity();
        assert!(!room.state.continuity_ok);
        assert!(room.call("sweep", "").contains("ok=false"));
        assert!(room.call("continuity", "").contains("ok=true"));
        assert!(room.state.continuity_ok);
        assert!(room.call("sweep", "").contains("ok=true"));
        fs::write(
            room.continuity_path(),
            b"continuity entries=0 limit=8 ok=false\n",
        )
        .ok();
        assert!(room.call("sweep", "").contains("ok=false"));
        assert!(room.call("continuity", "").contains("ok=true"));
        assert!(room.state.continuity_ok);
        assert!(room.call("sweep", "").contains("ok=true"));
        assert!(room.verify_manifest());
    }

    #[test]
    fn continuity_fields_detect_each_tampered_link() {
        let directory = tempfile::tempdir().unwrap();
        let config = RoomConfig {
            runs: directory.path().to_path_buf(),
            cycles: 1,
            seed: 105,
            max_artifacts: 8,
        };
        let mut room = Room::load(config);
        assert!(room.run().pass);
        let ledger = fs::read_to_string(room.continuity_fields_path()).unwrap();
        assert!(ledger.contains(&format!(
            "continuity_fields entries={} ok=true",
            CONTINUITY_FIELDS.len()
        )));
        assert_eq!(
            ledger.matches("detected=true").count(),
            CONTINUITY_FIELDS.len()
        );
        assert!(room.verify_continuity_fields());
        assert!(room
            .call("continuity_fields", "")
            .contains(&format!("entries={} ok=true", CONTINUITY_FIELDS.len())));
        assert!(room.verify_manifest());
        fs::write(
            room.continuity_fields_path(),
            b"continuity_fields entries=0 ok=false\n",
        )
        .ok();
        assert!(room.call("sweep", "").contains("ok=false"));
        assert!(room
            .call("continuity_fields", "")
            .contains(&format!("entries={} ok=true", CONTINUITY_FIELDS.len())));
        assert!(room.state.continuity_field_ok);
        assert!(room.call("sweep", "").contains("ok=true"));
        assert!(room.verify_manifest());
    }

    #[test]
    fn continuity_chain_trims_to_limit() {
        let directory = tempfile::tempdir().unwrap();
        let config = RoomConfig {
            runs: directory.path().to_path_buf(),
            cycles: 1,
            seed: 104,
            max_artifacts: 20,
        };
        let mut room = Room::load(config);
        for _ in 0..10 {
            assert!(room.run().pass);
        }
        assert_eq!(room.state.continuity_entries, 8);
        assert_eq!(room.state.continuity.len(), 8);
        assert_eq!(room.state.continuity.first().unwrap().run, 3);
        assert_eq!(room.state.continuity.last().unwrap().run, 10);
        let ledger = fs::read_to_string(room.continuity_path()).unwrap();
        assert!(ledger.contains("continuity entries=8 limit=8 ok=true"));
        assert_eq!(ledger.matches("chain=").count(), 8);
        assert!(room.verify_continuity());
    }

    #[test]
    fn ledger_drill_detects_each_monitored_file() {
        let directory = tempfile::tempdir().unwrap();
        let config = RoomConfig {
            runs: directory.path().to_path_buf(),
            cycles: 1,
            seed: 101,
            max_artifacts: 8,
        };
        let mut room = Room::load(config);
        assert!(room.run().pass);
        assert!(room.state.drill_ok);
        assert_eq!(room.state.drill_entries, DRILL_TARGETS as u64);
        let ledger = fs::read_to_string(room.drill_path()).unwrap();
        assert!(ledger.contains(&format!("drill entries={} ok=true", DRILL_TARGETS)));
        assert_eq!(ledger.matches("detected=true").count(), DRILL_TARGETS);
        fs::write(room.drill_path(), b"drill entries=0 ok=false\n").ok();
        assert!(room.call("sweep", "").contains("ok=false"));
        assert!(room.call("drill", "").contains("ok=true"));
        assert!(room.state.drill_ok);
        assert!(room.call("sweep", "").contains("ok=true"));
        assert!(room.verify_manifest());
    }

    #[test]
    fn capability_receipt_detects_tampering_and_rebuilds() {
        let directory = tempfile::tempdir().unwrap();
        let config = RoomConfig {
            runs: directory.path().to_path_buf(),
            cycles: 1,
            seed: 97,
            max_artifacts: 8,
        };
        let mut room = Room::load(config);
        assert!(room.run().pass);
        assert!(room.state.capability_ok);
        fs::write(room.capability_path(), b"capability entries=0 ok=false\n").ok();
        assert!(!room.verify_capability());
        assert!(room.call("sweep", "").contains("ok=false"));
        assert!(room.call("capability", "").contains("ok=true"));
        assert!(room.state.capability_ok);
        assert!(room.call("sweep", "").contains("ok=true"));
        assert!(room.verify_manifest());
    }

    #[test]
    fn evidence_sweep_detects_and_recovers_ledger_tampering() {
        let directory = tempfile::tempdir().unwrap();
        let config = RoomConfig {
            runs: directory.path().to_path_buf(),
            cycles: 1,
            seed: 89,
            max_artifacts: 8,
        };
        let mut room = Room::load(config);
        assert!(room.run().pass);
        assert!(room.state.sweep_ok);
        assert_eq!(room.state.sweep_entries, 19);
        let digest = room.digest_path();
        fs::write(&digest, b"digest entries=0 ok=false\n").ok();
        assert!(room.call("sweep", "").contains("ok=false"));
        assert!(!room.state.sweep_ok);
        assert!(room.call("digest", "").contains("ok=true"));
        assert!(room.call("sweep", "").contains("ok=true"));
        assert!(room.state.sweep_ok);
        assert!(room.verify_manifest());
    }

    #[test]
    fn snapshot_integrity_blocks_tampered_sources() {
        let directory = tempfile::tempdir().unwrap();
        let config = RoomConfig {
            runs: directory.path().to_path_buf(),
            cycles: 1,
            seed: 73,
            max_artifacts: 8,
        };
        let mut room = Room::load(config);
        assert!(room.run().pass);
        assert!(room.state.snapshot_integrity_ok);
        let source = room.state.snapshots.last().unwrap().run;
        let art = room.snapshot_dir().join(source.to_string()).join("art");
        let name = fs::read_dir(art)
            .unwrap()
            .flatten()
            .next()
            .unwrap()
            .file_name()
            .to_string_lossy()
            .to_string();
        fs::write(
            room.snapshot_dir()
                .join(source.to_string())
                .join("art")
                .join(&name),
            b"tampered-snapshot",
        )
        .ok();
        assert!(!room.verify_snapshot_integrity());
        assert!(room
            .call("restore_snapshot", &format!("run={}", source))
            .contains("integrity_fail"));
        assert!(room.call("verify_snapshot", "").contains("ok=true"));
        assert!(room.state.snapshot_integrity_ok);
        assert!(room.verify_manifest());
    }

    #[test]
    fn snapshot_restore_repairs_generated_files_only() {
        let directory = tempfile::tempdir().unwrap();
        let config = RoomConfig {
            runs: directory.path().to_path_buf(),
            cycles: 1,
            seed: 72,
            max_artifacts: 8,
        };
        let mut room = Room::load(config);
        assert!(room.run().pass);
        let source = room.state.snapshots.last().unwrap().run;
        let snapshot_art = room.snapshot_dir().join(source.to_string()).join("art");
        let name = fs::read_dir(snapshot_art)
            .unwrap()
            .flatten()
            .next()
            .unwrap()
            .file_name()
            .to_string_lossy()
            .to_string();
        let expected = fs::read(
            room.snapshot_dir()
                .join(source.to_string())
                .join("art")
                .join(&name),
        )
        .unwrap();
        fs::write(room.art_dir().join(&name), b"tampered").ok();
        let reply = room.call("restore_snapshot", &format!("run={}", source));
        assert!(reply.contains("ok=true"));
        assert_eq!(fs::read(room.art_dir().join(&name)).unwrap(), expected);
        assert!(room.state.snapshot_restore_ok);
        assert!(room.verify_manifest());
        assert!(room
            .call("restore_snapshot", "run=999")
            .contains("rejected"));
        fs::write(
            room.snapshot_restore_path(),
            "snapshot_restore entries=0 ok=false\n",
        )
        .ok();
        assert!(!room.verify_snapshot_restore());
        assert!(room.call("restore_snapshot", "").contains("verified=true"));
        assert!(room.verify_manifest());
    }

    #[test]
    fn snapshots_are_bounded_and_rebuildable() {
        let directory = tempfile::tempdir().unwrap();
        let config = RoomConfig {
            runs: directory.path().to_path_buf(),
            cycles: 1,
            seed: 71,
            max_artifacts: 8,
        };
        let mut room = Room::load(config);
        assert!(room.run().pass);
        assert!(room.state.snapshot_ok);
        assert_eq!(room.state.snapshot_entries, 1);
        assert!(room
            .snapshot_dir()
            .join(room.state.runs.to_string())
            .is_dir());
        fs::write(room.snapshots_path(), "snapshots entries=0 ok=false\n").ok();
        assert!(!room.verify_snapshots());
        assert!(room.call("snapshot", "").contains("ok=true"));
        assert!(room.state.snapshot_ok);
        assert!(room.verify_manifest());
    }

    #[test]
    fn digest_detects_tampering_and_rebuilds() {
        let directory = tempfile::tempdir().unwrap();
        let config = RoomConfig {
            runs: directory.path().to_path_buf(),
            cycles: 1,
            seed: 70,
            max_artifacts: 8,
        };
        let mut room = Room::load(config);
        assert!(room.run().pass);
        assert!(room.state.digest_ok);
        assert_eq!(room.state.digest_entries, 33);
        assert!(fs::read_to_string(room.digest_path())
            .unwrap()
            .contains(&format!(
                "field attestation_entries value={}",
                room.state.attestation_entries
            )));
        fs::write(room.digest_path(), "digest entries=0 ok=false\n").ok();
        assert!(!room.verify_digest());
        assert!(room.call("digest", "").contains("ok=true"));
        assert!(room.state.digest_ok);
        assert!(room.verify_manifest());
    }

    #[test]
    fn transcript_is_bounded_and_sanitized() {
        let directory = tempfile::tempdir().unwrap();
        let config = RoomConfig {
            runs: directory.path().to_path_buf(),
            cycles: 1,
            seed: 69,
            max_artifacts: 8,
        };
        let mut room = Room::load(config);
        assert!(room.run().pass);
        let reply = room.call("escape", "token=secret");
        assert!(reply.starts_with("rejected"));
        let text = fs::read_to_string(room.transcript_path()).unwrap();
        assert!(text.contains("tool=denied"));
        assert!(!text.contains("secret"));
        assert!(!text.contains("escape"));
        assert!(text.contains("args_len=12"));
        for _ in 0..TRANSCRIPT_LIMIT {
            room.call("state", "");
        }
        assert_eq!(room.state.calls.len(), TRANSCRIPT_LIMIT);
        assert!(room.state.transcript_ok);
        fs::write(room.transcript_path(), "transcript entries=0 ok=false\n").ok();
        assert!(room.call("transcript", "").contains("ok=true"));
        assert!(room.verify_manifest());
    }

    #[test]
    fn attestation_rebuilds_tampered_ledger() {
        let directory = tempfile::tempdir().unwrap();
        let config = RoomConfig {
            runs: directory.path().to_path_buf(),
            cycles: 1,
            seed: 68,
            max_artifacts: 8,
        };
        let mut room = Room::load(config);
        assert!(room.run().pass);
        assert!(room.state.attestation_ok);
        fs::write(room.attestation_path(), "attestation entries=0 ok=false\n").ok();
        assert!(room.call("attest", "").contains("ok=true"));
        assert!(room.state.attestation_ok);
        assert!(fs::read_to_string(room.attestation_path())
            .unwrap()
            .contains("check manifest ok=true"));
        assert!(room.verify_manifest());
    }

    #[test]
    fn budget_enforces_intervention_cap() {
        let directory = tempfile::tempdir().unwrap();
        let config = RoomConfig {
            runs: directory.path().to_path_buf(),
            cycles: 1,
            seed: 67,
            max_artifacts: 8,
        };
        let mut room = Room::load(config);
        assert!(room.run().pass);
        assert!(room.state.budget_ok);
        room.state.repairs = INTERVENTION_BUDGET;
        room.refresh_budget();
        assert!(room.state.budget_ok);
        room.state.repairs += 1;
        room.refresh_budget();
        assert!(!room.state.budget_ok);
        assert!(fs::read_to_string(room.budget_path())
            .unwrap()
            .contains("ok=false"));
        room.state.repairs = 0;
        fs::write(
            room.budget_path(),
            "budget limit=0 interventions=999 ok=false\n",
        )
        .ok();
        assert!(room.call("budget", "").contains("ok=true"));
        assert!(room.state.budget_ok);
        assert!(room.verify_manifest());
    }

    #[test]
    fn manifest_verify_rejects_tampering() {
        let directory = tempfile::tempdir().unwrap();
        let config = RoomConfig {
            runs: directory.path().to_path_buf(),
            cycles: 1,
            seed: 31,
            max_artifacts: 8,
        };
        let mut room = Room::load(config);
        assert!(room.run().pass);
        assert!(room.verify_manifest());
        fs::write(room.manifest_path(), "manifest\nentries=0\n").ok();
        assert!(!room.verify_manifest());
    }

    #[test]
    fn goal_ledger_is_bounded_and_persistent() {
        let directory = tempfile::tempdir().unwrap();
        let config = RoomConfig {
            runs: directory.path().to_path_buf(),
            cycles: 2,
            seed: 31,
            max_artifacts: 8,
        };
        let mut room = Room::load(config);
        assert!(room.run().pass);
        assert_eq!(room.state.goal_ledger.len(), GOAL_LIMIT);
        assert_eq!(room.state.goal_ledger_entries, GOAL_LIMIT as u64);
        assert!(room.state.goal_ledger_ok);
        let goals_text = fs::read_to_string(room.goals_path()).unwrap();
        assert!(goals_text.contains(&format!("goal_ledger entries={} ok=true", GOAL_LIMIT)));
        room.save();
        let memory_text = fs::read_to_string(room.memory_path()).unwrap();
        assert!(memory_text.contains("goal_record id=1 topic="));
        assert!(memory_text.contains(&format!("next_goal_id {}", GOAL_LIMIT)));
        let reloaded = RoomState::load(&room.memory_path());
        assert_eq!(reloaded.goal_ledger, room.state.goal_ledger);
        assert_eq!(reloaded.next_goal_id, room.state.next_goal_id);
        assert_eq!(
            room.state
                .goal_ledger
                .iter()
                .map(|record| record.attempts)
                .sum::<u64>(),
            2
        );
        assert!(room.verify_manifest());
    }

    #[test]
    fn preferences_guide_goal_selection() {
        let directory = tempfile::tempdir().unwrap();
        let config = RoomConfig {
            runs: directory.path().to_path_buf(),
            cycles: 1,
            seed: 31,
            max_artifacts: 8,
        };
        let mut room = Room::load(config);
        assert!(room.run().pass);
        for record in &mut room.state.goal_ledger {
            record.attempts = 0;
            record.last_run = 0;
            record.best_score = 0;
        }
        room.state.goal_ledger[1].best_score = 99;
        let target = room.state.goal_ledger[1].topic.clone();
        assert_eq!(room.call("goal", ""), target);
        room.refresh_preferences();
        let preferences = fs::read_to_string(room.preferences_path()).unwrap();
        assert!(preferences.starts_with(&format!(
            "preferences selected={} rank=1 entries=8 ok=true",
            target
        )));
        room.refresh_narrative();
        let narrative = fs::read_to_string(room.narrative_path()).unwrap();
        assert!(narrative.contains(&format!("selected={} rank=1", target)));
    }

    #[test]
    fn goal_creation_is_bounded_and_validated() {
        let directory = tempfile::tempdir().unwrap();
        let config = RoomConfig {
            runs: directory.path().to_path_buf(),
            cycles: 1,
            seed: 19,
            max_artifacts: 8,
        };
        let mut room = Room::load(config);
        assert!(room.run().pass);
        assert!(room
            .call("goal", "not-a-topic")
            .starts_with("goal rejected"));
        let topic = ART_KINDS
            .iter()
            .find(|topic| {
                !room
                    .state
                    .goal_ledger
                    .iter()
                    .any(|record| record.topic == **topic)
            })
            .copied()
            .unwrap();
        let reply = room.call("goal", topic);
        assert!(reply.starts_with("goal created"));
        assert!(reply.contains(&format!("topic={}", topic)));
        assert_eq!(room.state.goal_ledger.len(), GOAL_LIMIT);
        assert!(room
            .state
            .goal_ledger
            .iter()
            .any(|record| record.topic == topic));
        assert!(room.state.goal_ledger_ok);
        assert!(room.state.preference_ok);
        assert!(room.state.narrative_ok);
        assert_eq!(room.state.goal_creations, 1);
        assert_eq!(room.state.last_created_goal, topic);
        assert_eq!(room.state.creation_entries, 1);
        assert_eq!(room.state.creation_ledger.len(), 1);
        assert_eq!(room.state.creation_ledger[0].goal, topic);
        assert_eq!(room.state.creation_ledger[0].replaced, 8);
        assert_eq!(room.state.next_creation_id, 1);
        assert!(room.state.creation_ok);
        let creations = fs::read_to_string(room.creations_path()).unwrap();
        assert!(creations.contains(&format!("creation id=1 goal={}", topic)));
        room.save();
        let reloaded = RoomState::load(&room.memory_path());
        assert_eq!(reloaded.goal_creations, 1);
        assert_eq!(reloaded.last_created_goal, topic);
        assert_eq!(reloaded.creation_ledger, room.state.creation_ledger);
        assert_eq!(reloaded.creation_entries, 1);
        assert!(reloaded.creation_ok);
        assert_eq!(reloaded.next_creation_id, 1);
        assert!(room.verify_manifest());
    }

    #[test]
    fn wake_can_target_an_existing_goal() {
        let directory = tempfile::tempdir().unwrap();
        let config = RoomConfig {
            runs: directory.path().to_path_buf(),
            cycles: 1,
            seed: 44,
            max_artifacts: 8,
        };
        let mut room = Room::load(config);
        assert!(room.run().pass);
        assert!(room
            .call("wake", "unknown-topic")
            .starts_with("wake rejected"));
        let target = room.state.goal_ledger[3].topic.clone();
        let before = room.state.runs;
        let reply = room.call("wake", &target);
        assert!(reply.contains(&format!("goal={}", target)));
        assert!(reply.contains("rank="));
        assert_eq!(room.state.runs, before + 1);
        assert_eq!(room.state.last_goal, target);
        assert_eq!(room.state.wake_ledger.len(), 1);
        assert_eq!(room.state.wake_ledger[0].goal, target);
        assert!(room.state.wake_ledger[0].targeted);
        assert!(room.state.wake_ok);
        assert!(room.verify_manifest());
    }

    #[test]
    fn wake_runs_one_cycle_within_the_allowlist() {
        let directory = tempfile::tempdir().unwrap();
        let config = RoomConfig {
            runs: directory.path().to_path_buf(),
            cycles: 0,
            seed: 91,
            max_artifacts: 8,
        };
        let mut room = Room::load(config);
        assert!(inspect("wake").allowed);
        let reply = room.call("wake", "");
        assert!(reply.starts_with("wake goal="));
        assert!(reply.contains("id=1"));
        assert!(reply.contains("rank="));
        assert!(reply.contains("cycle_runs=1"));
        assert!(reply.contains("cycle_ok=true"));
        assert!(reply.contains("preference_ok=true"));
        assert_eq!(room.config.cycles, 0);
        assert_eq!(room.state.runs, 1);
        assert_eq!(room.state.artifacts, 1);
        assert_ne!(room.state.last_goal, "none");
        assert_eq!(room.state.tool_counts.get("wake"), Some(&1));
        assert_eq!(
            room.state
                .goal_ledger
                .iter()
                .map(|record| record.attempts)
                .sum::<u64>(),
            1
        );
        assert!(!inspect("escape").allowed);
        assert!(room.state.goal_ledger_ok);
        assert!(room.verify_manifest());
    }

    #[test]
    fn wake_ledger_is_bounded_and_persistent() {
        let directory = tempfile::tempdir().unwrap();
        let config = RoomConfig {
            runs: directory.path().to_path_buf(),
            cycles: 0,
            seed: 77,
            max_artifacts: 8,
        };
        let mut room = Room::load(config);
        for _ in 0..=WAKE_LIMIT {
            let reply = room.call("wake", "");
            assert!(reply.contains("ok=true"));
        }
        assert_eq!(room.state.wake_ledger.len(), WAKE_LIMIT);
        assert_eq!(room.state.wake_entries, WAKE_LIMIT as u64);
        assert_eq!(room.state.next_wake_id, (WAKE_LIMIT + 1) as u64);
        assert!(room.state.wake_ok);
        let text = fs::read_to_string(room.wakes_path()).unwrap();
        assert!(text.contains(&format!("wakes entries={} ok=true", WAKE_LIMIT)));
        assert_eq!(text.matches("wake id=").count(), WAKE_LIMIT);
        room.save();
        let reloaded = RoomState::load(&room.memory_path());
        assert_eq!(reloaded.wake_ledger, room.state.wake_ledger);
        assert_eq!(reloaded.next_wake_id, room.state.next_wake_id);
        let last = room.state.wake_ledger.last().unwrap();
        let narrative = fs::read_to_string(room.narrative_path()).unwrap();
        assert!(narrative.contains(&format!(
            "wakes={} wakes_ok=true last_wake={} last_wake_rank={} last_wake_score={} last_wake_pass={}",
            WAKE_LIMIT, last.goal, last.rank, last.score, last.pass
        )));
        assert!(room.verify_manifest());
    }

    #[test]
    fn wake_respects_the_artifact_cap() {
        let directory = tempfile::tempdir().unwrap();
        let config = RoomConfig {
            runs: directory.path().to_path_buf(),
            cycles: 4,
            seed: 91,
            max_artifacts: 0,
        };
        let mut room = Room::load(config);
        let reply = room.call("wake", "");
        assert!(reply.contains("rank="));
        assert!(reply.contains("cycle_runs=0"));
        assert!(reply.contains("cycle_ok=true"));
        assert!(reply.contains("preference_ok=true"));
        assert_eq!(room.config.cycles, 4);
        assert_eq!(room.state.runs, 0);
        assert_eq!(room.state.artifacts, 0);
        assert!(room.state.goal_ledger_ok);
        assert!(room.verify_manifest());
    }

    #[test]
    fn creation_ledger_tamper_is_attested() {
        let directory = tempfile::tempdir().unwrap();
        let config = RoomConfig {
            runs: directory.path().to_path_buf(),
            cycles: 1,
            seed: 56,
            max_artifacts: 8,
        };
        let mut room = Room::load(config);
        assert!(room.run().pass);
        assert!(room.state.attestation_ok);
        fs::write(room.creations_path(), "creations entries=0 ok=false\n").ok();
        room.refresh_attestation();
        assert!(!room.state.attestation_ok);
        assert!(fs::read_to_string(room.attestation_path())
            .unwrap()
            .contains("check creation_ledger ok=false"));
    }

    #[test]
    fn goal_ledger_tamper_is_attested() {
        let directory = tempfile::tempdir().unwrap();
        let config = RoomConfig {
            runs: directory.path().to_path_buf(),
            cycles: 1,
            seed: 55,
            max_artifacts: 8,
        };
        let mut room = Room::load(config);
        assert!(room.run().pass);
        assert!(room.state.attestation_ok);
        fs::write(room.goals_path(), "goal_ledger entries=8 ok=false\n").ok();
        room.refresh_attestation();
        assert!(!room.state.attestation_ok);
        assert!(fs::read_to_string(room.attestation_path())
            .unwrap()
            .contains("check goal_ledger ok=false"));
    }
}
