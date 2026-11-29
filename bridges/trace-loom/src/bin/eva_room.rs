use std::fs;
use std::path::PathBuf;

use clap::Parser;

use trace_loom_bridge::eva::room::{Room, RoomConfig};

#[derive(Parser)]
#[command(
    name = "eva_room",
    version,
    about = "Run a bounded controlled room with persistent memory, art tools, revision, curation, provenance verification, deltas, baseline controls, replay, rejection ledger, sandbox manifest repair, corrupt-state resilience drill, artifact quarantine audit, deterministic artifact restore, bounded ledger recovery, durable tool accounting, bounded self-model, durable decision ledger, intervention budget, durable attestation, and bounded call transcript, and durable memory digest, and bounded snapshots, and snapshot restore, snapshot integrity, bounded evidence sweep, capability receipt, ledger tamper drill, and repairable continuity chain with field tamper sweep, bounded persistent goal ledger, and wake tool"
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
