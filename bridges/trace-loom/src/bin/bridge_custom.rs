use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use traza::config::Config;
use traza::machine::{Crystal, Machine, Op, Value};
use traza::store::{Addr, Flat, Span, Store};
use traza::teacher::{Exam, Match, Point, Topic};
use traza::trace::{Arg, ReadSet};

fn main() -> anyhow::Result<()> {
    let obs = fs::read(Path::new("../../runs/loom_obs_raw.txt"))?;
    println!("obs: {} bytes", obs.len());

    let store = Flat::load_with(&["../../runs/loom_obs_raw.txt"], &[] as &[&str])?;
    let prose = store.span_of("loom_obs_raw").expect("span");
    println!("prose span: {:?}", prose);
    Ok(())
}
