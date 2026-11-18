use std::fs;
use std::path::Path;
use traza::config::Config;
use traza::store::{Flat, Store};
use traza::trace::ReadSet;

fn main() -> anyhow::Result<()> {
    let obs = fs::read(Path::new("../../runs/loom_obs_raw.txt"))?;
    let corpus_dir = Path::new("../../runs/bridge_corpus");
    fs::create_dir_all(corpus_dir)?;
    fs::write(corpus_dir.join("prose.txt"), &obs)?;
    fs::write(corpus_dir.join("dictionary.txt"), b"dictionary\n")?;

    let cfg = Config::load(Path::new("../../../trace/bare.toml"))?;
    let base = Flat::load_with(
        &[
            corpus_dir.join("prose.txt").as_path(),
            corpus_dir.join("dictionary.txt").as_path(),
        ],
        &["dictionary"] as &[&str],
    )
    .unwrap();
    let store = base
        .with_code(&[])
        .with_life(&[])
        .with_past(&[])
        .with_scratch(cfg.machine.scratch);
    let prose = store.span_of("prose").expect("prose");
    let all = traza::exam::exams_bytes(&store, prose);
    println!("got {} exams", all.len());
    Ok(())
}
