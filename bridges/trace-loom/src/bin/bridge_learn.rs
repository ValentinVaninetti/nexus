use std::fs;
use std::path::Path;
use traza::config::Config;
use traza::store::{Flat, Span};
use traza::teacher::{Exam, Match, Point, Topic};
use traza::machine::Machine;
use traza::trace::ReadSet;
use traza::store::Addr;

fn main() -> anyhow::Result<()> {
    // Load loom observations
    let obs = fs::read(Path::new("../../runs/loom_obs_raw.txt"))?;
    // Create a corpus file for trace
    let corpus_dir = Path::new("../../../nexus/runs/bridge_corpus");
    fs::create_dir_all(corpus_dir)?;
    fs::write(corpus_dir.join("prose.txt"), &obs)?;
    // Build minimal config style exam manually - easier to do custom
    println!("obs len {}", obs.len());
    Ok(())
}
