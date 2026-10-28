use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use traza::machine::{Machine, Crystal, Op, Value};
use traza::store::{Addr, Flat, Span, Store};
use traza::teacher::{Exam, Match, Point, Topic};
use traza::trace::{Arg, ReadSet};
use traza::config::Config;

fn main() -> anyhow::Result<()> {
    // Load loom observations
    let obs = fs::read(Path::new("../../runs/loom_obs_raw.txt"))?;
    println!("obs: {} bytes", obs.len());
    // Build a store from obs as "prose"
    let store = Flat::load_with(&["../../runs/loom_obs_raw.txt"], &[] as &[&str])?;
    let prose = store.span_of("loom_obs_raw").expect("span");
    println!("prose span: {:?}", prose);
    Ok(())
}
