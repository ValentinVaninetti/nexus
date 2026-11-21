use std::fs;
use std::path::Path;

use clap::{Parser, Subcommand};

use trace_loom_bridge::eva::memory::{acquire_lock, Memory};
use trace_loom_bridge::eva::transfer::{self, Config};

#[derive(Parser)]
#[command(
    name = "eva_transfer",
    version,
    about = "A/B/C transfer harness for the second world"
)]
struct Cli {
    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Subcommand)]
enum Command {
    Train,
    Eval,
}

fn main() {
    let cli = Cli::parse();
    let config = Config::from_env();
    let _lock = acquire_lock(&format!("{}.lock", config.mem_path));
    let mut memory = match Memory::load(&config.mem_path) {
        Ok(Some(memory)) => memory,
        _ => Memory::new(),
    };
    match cli.command {
        Some(Command::Train) => {
            transfer::train(&config, &mut memory);
            println!("trained runs={}", memory.runs);
        }
        _ => {
            let report = transfer::evaluate_all(&config, &memory).render(&config, memory.runs);
            print!("{}", report);
            let _ = fs::write(Path::new(&config.out_path), report);
        }
    }
}
