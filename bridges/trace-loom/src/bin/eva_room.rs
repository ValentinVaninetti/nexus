use std::fs;
use std::path::PathBuf;

use clap::Parser;

use trace_loom_bridge::eva::room::{Room, RoomConfig};

#[derive(Parser)]
#[command(
    name = "eva_room",
    version,
    about = "Run a bounded controlled room with persistent memory, art tools, revision, curation, provenance verification, deltas, baseline controls, replay, rejection ledger, sandbox manifest repair, corrupt-state resilience drill, artifact quarantine audit, deterministic artifact restore, bounded ledger recovery, durable tool accounting, bounded self-model, durable decision ledger, intervention budget, durable attestation, and bounded call transcript, and durable memory digest, and bounded snapshots, and snapshot restore, snapshot integrity, bounded evidence sweep, capability receipt, ledger tamper drill, and repairable continuity chain with field tamper sweep, bounded persistent goal ledger, bounded preference ledger, bounded wake ledger, wake tool, and goal/preferences/creations/wakes/bare-or-targeted-wake/create-goal CLI actions"
)]
struct Cli {
    #[arg(long)]
    runs: Option<PathBuf>,
    #[arg(long, default_value_t = 16)]
    cycles: u64,
    #[arg(long, default_value_t = 20261126)]
    seed: u64,
    #[arg(long, default_value_t = 512)]
    max_artifacts: usize,
    #[arg(long)]
    reset: bool,
    #[arg(long, conflicts_with_all = ["wake", "preferences", "creations", "wakes", "goal"])]
    goals: bool,
    #[arg(long, conflicts_with_all = ["goals", "wake", "wakes", "goal"])]
    preferences: bool,
    #[arg(long, conflicts_with_all = ["goals", "preferences", "wake", "wakes", "goal"])]
    creations: bool,
    #[arg(long, conflicts_with_all = ["goals", "preferences", "wake", "goal"])]
    wakes: bool,
    #[arg(long, num_args = 0..=1, default_missing_value = "", value_name = "TOPIC", conflicts_with_all = ["goals", "preferences", "creations", "wakes", "goal"])]
    wake: Option<String>,
    #[arg(long, value_name = "TOPIC", conflicts_with_all = ["goals", "preferences", "creations", "wakes", "wake"])]
    goal: Option<String>,
}

fn write_action(runs: &std::path::Path, name: &str, version: u64, report: &str) {
    let path = runs.join(name);
    fs::write(&path, report).ok();
    fs::copy(
        &path,
        runs.join(format!(
            "{}_v{}.txt",
            name.trim_end_matches(".txt"),
            version.max(1)
        )),
    )
    .ok();
}

fn main() {
    let cli = Cli::parse();
    let runs = cli.runs.unwrap_or_else(|| PathBuf::from("../../runs"));
    let config = RoomConfig {
        runs,
        cycles: cli.cycles,
        seed: cli.seed,
        max_artifacts: cli.max_artifacts,
    };
    if cli.reset {
        Room::reset(&config);
    }
    let mut room = Room::load(config);
    if cli.preferences {
        let ledger = fs::read_to_string(room.preferences_path()).unwrap_or_default();
        let report = format!("runs={}\n{}", room.state.runs, ledger);
        write_action(
            &room.config.runs,
            "eva_room_preferences.txt",
            room.state.runs,
            &report,
        );
        print!("{}", report);
        return;
    }
    if cli.creations {
        let ledger = fs::read_to_string(room.creations_path()).unwrap_or_default();
        let report = format!(
            "runs={} creation_entries={} creation_ok={} last_created_goal={}\n{}",
            room.state.runs,
            room.state.creation_entries,
            room.state.creation_ok,
            room.state.last_created_goal,
            ledger
        );
        write_action(
            &room.config.runs,
            "eva_room_creations.txt",
            room.state.runs,
            &report,
        );
        print!("{}", report);
        return;
    }
    if let Some(topic) = cli.goal.as_deref() {
        let reply = room.call("goal", topic);
        let ledger = fs::read_to_string(room.goals_path()).unwrap_or_default();
        let report = format!(
            "{}\nruns={} goal_ledger_entries={} goal_ledger_ok={} goal_creations={} last_created_goal={}\n{}",
            reply,
            room.state.runs,
            room.state.goal_ledger_entries,
            room.state.goal_ledger_ok,
            room.state.goal_creations,
            room.state.last_created_goal,
            ledger
        );
        write_action(
            &room.config.runs,
            "eva_room_goal.txt",
            room.state.runs,
            &report,
        );
        room.save();
        print!("{}", report);
        return;
    }
    if cli.wakes {
        let ledger = fs::read_to_string(room.wakes_path()).unwrap_or_default();
        let report = format!("runs={}\n{}", room.state.runs, ledger);
        write_action(
            &room.config.runs,
            "eva_room_wakes.txt",
            room.state.runs,
            &report,
        );
        print!("{}", report);
        return;
    }
    if cli.goals {
        let selected = room.call("goal", "");
        let ledger = fs::read_to_string(room.goals_path()).unwrap_or_default();
        let report = format!(
            "goal={}\nruns={} goal_creations={} last_created_goal={}\n{}",
            selected,
            room.state.runs,
            room.state.goal_creations,
            room.state.last_created_goal,
            ledger
        );
        write_action(
            &room.config.runs,
            "eva_room_goals.txt",
            room.state.runs,
            &report,
        );
        room.save();
        print!("{}", report);
        return;
    }
    if let Some(topic) = cli.wake.as_deref() {
        let reply = room.call("wake", topic);
        let report = format!(
            "{}\nruns={} artifacts={} goal_ledger_entries={} goal_ledger_ok={} last_goal={}\n",
            reply,
            room.state.runs,
            room.state.artifacts,
            room.state.goal_ledger_entries,
            room.state.goal_ledger_ok,
            room.state.last_goal
        );
        write_action(
            &room.config.runs,
            "eva_room_wake.txt",
            room.state.runs,
            &report,
        );
        room.save();
        print!("{}", report);
        return;
    }
    let result = room.run();
    let report = room.render(&result);
    fs::write(room.report_path(), &report).ok();
    fs::copy(
        room.report_path(),
        room.config
            .runs
            .join(format!("eva_room_report_v{}.txt", room.state.runs.max(1))),
    )
    .ok();
    room.save();
    print!("{}", report);
}
