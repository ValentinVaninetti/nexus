use std::fs;
use std::path::Path;
use traza::config::Config;
use traza::machine::Machine;
use traza::store::Addr;
use traza::store::{Flat, Span};
use traza::teacher::{Exam, Match, Point, Topic};
use traza::trace::ReadSet;

fn main() -> anyhow::Result<()> {
    let obs = fs::read(Path::new("../../runs/loom_obs_raw.txt"))?;

    let corpus_dir = Path::new("../../../nexus/runs/bridge_corpus");
    fs::create_dir_all(corpus_dir)?;
    fs::write(corpus_dir.join("prose.txt"), &obs)?;

    println!("obs len {}", obs.len());
    Ok(())
}
