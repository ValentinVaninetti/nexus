use std::collections::BTreeSet;
use std::fs;
use std::path::Path;
use traza::config::Config;
use traza::machine::{Crystal, Machine, Op};
use traza::store::{Addr, Flat, Span, Store};
use traza::teacher::{Exam, Match, Point, Teacher, Topic};
use traza::trace::ReadSet;

fn main() -> anyhow::Result<()> {
    let cfg_path = Path::new("../../../trace/bare.toml");
    let mut cfg = Config::load(cfg_path)?;

    let obs = fs::read(Path::new("../../runs/loom_obs_raw.txt"))?;
    let corpus_dir = Path::new("../../runs/bridge_corpus");
    fs::create_dir_all(corpus_dir)?;
    fs::write(corpus_dir.join("prose.txt"), &obs)?;

    cfg.store.docs = vec![corpus_dir
        .join("prose.txt")
        .to_string_lossy()
        .into_owned()
        .into()];
    cfg.exam.set = "bytes".to_string();
    cfg.memory.file = Path::new("../../runs/bridge_memory.json").to_path_buf();

    println!("loading...");
    let base = Flat::load_with(&cfg.store.docs, &cfg.store.sorted).unwrap();
    let store = base
        .with_code(&[])
        .with_life(&[])
        .with_past(&[])
        .with_scratch(cfg.machine.scratch);
    let prose = store.span_of("prose").expect("prose");
    let all = traza::exam::exams_bytes(&store, prose);
    println!("exams: {}", all.len());
    for e in all.iter().take(10) {
        println!(
            "topic {} point {} q:{} a:{} check:{:?}",
            e.topic.0, e.point.0, e.question.start, e.answer.start, e.check
        );
    }
    Ok(())
}
