use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use telar::house::{Room, COUNT, ROOMS};
use telar::probe::{self, Probe};
use telar::world::World;
use traza::config::Config;
use traza::machine::{Machine, Op, Value};
use traza::store::{Flat, Span, Store};
use traza::trace::{Arg, ReadSet};

const NEIGHBOURS: usize = 8;
const HORIZON: u64 = 500;
const PARTS: usize = 6;

#[derive(Clone, Copy)]
struct Note {
    when: u64,
    light: f64,
    warmth: f64,
    sound: f64,
}

struct Sample {
    key: String,
    view: Vec<f64>,
    truth: f64,
    last: f64,
}

fn part_of_day(minute: u64) -> usize {
    ((minute / 240) % (PARTS as u64)) as usize
}

fn asked_about(_minute: u64, key: u64) -> Room {
    ROOMS[key as usize % ROOMS.len()]
}

fn view(minute: u64, daylight: f64, outside: f64, note: Note, here: Room) -> Vec<f64> {
    vec![
        daylight,
        outside,
        note.light,
        note.warmth,
        note.sound,
        (minute - note.when) as f64,
        here.index() as f64,
    ]
}

fn bucket(x: f64) -> usize {
    (x.clamp(0.0, 1.0) * 9.0).round() as usize
}

fn code(n: usize) -> char {
    (b'a' + (n % 26) as u8) as char
}

fn key_for(minute: u64, daylight: f64, outside: f64, note: Note, here: Room) -> String {
    let age = minute.saturating_sub(note.when).min(HORIZON);
    let age_bucket = (age as f64 / HORIZON as f64 * 9.0).round() as usize;
    let outside_bucket = bucket((outside + 20.0) / 60.0);
    format!(
        "r{}p{}d{}o{}l{}w{}s{}a{}",
        code(here.index()),
        code(part_of_day(minute)),
        code(bucket(daylight)),
        code(outside_bucket),
        code(bucket(note.light)),
        code(bucket(note.warmth)),
        code(bucket(note.sound)),
        code(age_bucket),
    )
}

fn value_code(x: f64) -> String {
    let v = (x.clamp(0.0, 1.0) * 99.0).round() as usize;
    format!("{}{}", code(v / 26), code(v % 26))
}

fn value_decode(b: &[u8]) -> Option<f64> {
    if b.len() != 2 {
        return None;
    }
    let a = b[0].wrapping_sub(b'a') as usize;
    let c = b[1].wrapping_sub(b'a') as usize;
    if a >= 26 || c >= 26 {
        return None;
    }
    Some(((a * 26 + c) as f64) / 99.0)
}

fn trace_lookup(corpus: &[u8], key: &str, cfg: &traza::config::MachineCfg) -> Option<f64> {
    let mut bytes = Vec::with_capacity(corpus.len() + key.len() + 1);
    bytes.extend_from_slice(corpus);
    let qstart = bytes.len() as u32;
    bytes.extend_from_slice(key.as_bytes());
    bytes.push(b'\n');

    let store = Flat::default().with_context(&bytes);
    let source = store.span_of("context")?;
    let question = Span {
        start: qstart,
        end: qstart + key.len() as u32,
    };
    let m = Machine::new(&store, cfg).ok()?;
    let input = [Value::Range(question), Value::Range(source)];
    let mut run = m.start(&input);
    m.step(&mut run, Op::Find, &[Arg::Slot(0), Arg::Slot(1)]).ok()?;
    m.step(&mut run, Op::Word, &[Arg::Slot(2)]).ok()?;
    let got = m.step(&mut run, Op::NextWord, &[Arg::Slot(3)]).ok()?;
    let Value::Range(r) = got else {
        return None;
    };
    if r.start >= qstart {
        return None;
    }
    let mut read = ReadSet::default();
    value_decode(store.read_span(r, &mut read)?)
}

fn collect(seed: u64, steps: usize) -> Vec<Sample> {
    let mut world = World::new(seed);
    world.serviced = 0.000_03;
    let mut here = Room::Living;
    let mut notes: [Option<Note>; COUNT] = [None; COUNT];
    let mut asked = [1.0f64; COUNT];
    let mut out = Vec::new();

    for step in 0..steps {
        world.step();
        let seen = world.seen_from(here);
        notes[here.index()] = Some(Note {
            when: world.minute,
            light: seen.light,
            warmth: seen.warmth,
            sound: seen.sound,
        });

        if step % 5 == 0 {
            let about = asked_about(world.minute, world.minute / 7 + step as u64 * 31);
            if about != here {
                asked[about.index()] += 1.0;
                if let Some(note) = notes[about.index()] {
                    let age = world.minute - note.when;
                    if age <= HORIZON {
                        let truth = world.seen_from(about).light;
                        out.push(Sample {
                            key: key_for(world.minute, seen.daylight, seen.outside, note, about),
                            view: view(world.minute, seen.daylight, seen.outside, note, about),
                            truth,
                            last: note.light,
                        });
                    }
                }
            }
        }

        let best = |worth: &dyn Fn(Room) -> f64| {
            ROOMS
                .iter()
                .filter(|r| **r != here)
                .max_by(|a, b| worth(**a).total_cmp(&worth(**b)))
                .copied()
                .unwrap_or(here)
        };
        let rotting = |r: Room| (world.minute - notes[r.index()].map_or(0, |n| n.when)) as f64;
        here = here.step_towards(best(&|r| rotting(r) * asked[r.index()] * 1.3));
    }

    out
}

fn build_corpus(table: &BTreeMap<String, f64>) -> Vec<u8> {
    let mut corpus = Vec::new();
    for (key, value) in table {
        corpus.extend_from_slice(key.as_bytes());
        corpus.push(b' ');
        corpus.extend_from_slice(value_code(*value).as_bytes());
        corpus.push(b'\n');
    }
    corpus
}

struct Report {
    coverage: f64,
    hit_mae: f64,
    all_mae: f64,
    first_mae: f64,
    last_mae: f64,
    first_cov: f64,
    last_cov: f64,
}

fn run_eval(
    eval: &[Sample],
    init: &BTreeMap<String, f64>,
    feedback: bool,
    cfg: &traza::config::MachineCfg,
) -> Report {
    let mut table = init.clone();
    let mut corpus = build_corpus(&table);
    let n = eval.len().max(1);
    let first_n = n / 4;
    let last_from = n * 3 / 4;
    let mut hit = 0usize;
    let mut hit_err = 0.0f64;
    let mut all_err = 0.0f64;
    let mut first_err = 0.0f64;
    let mut last_err = 0.0f64;
    let mut first_hit = 0usize;
    let mut last_hit = 0usize;
    let mut first_count = 0usize;
    let mut last_count = 0usize;

    for (i, s) in eval.iter().enumerate() {
        let t = trace_lookup(&corpus, &s.key, cfg);
        let (err, got) = match t {
            Some(p) => {
                hit += 1;
                hit_err += (p - s.truth).abs();
                ((p - s.truth).abs(), true)
            }
            None => ((s.last - s.truth).abs(), false),
        };
        all_err += err;
        if i < first_n {
            first_count += 1;
            first_err += err;
            if got {
                first_hit += 1;
            }
        }
        if i >= last_from {
            last_count += 1;
            last_err += err;
            if got {
                last_hit += 1;
            }
        }
        if feedback {
            table.insert(s.key.clone(), s.truth);
            corpus = build_corpus(&table);
        }
    }

    Report {
        coverage: hit as f64 / n as f64,
        hit_mae: if hit > 0 { hit_err / hit as f64 } else { 0.0 },
        all_mae: all_err / n as f64,
        first_mae: first_err / first_count.max(1) as f64,
        last_mae: last_err / last_count.max(1) as f64,
        first_cov: first_hit as f64 / first_count.max(1) as f64,
        last_cov: last_hit as f64 / last_count.max(1) as f64,
    }
}

fn main() -> anyhow::Result<()> {
    let cfg = Config::load(Path::new("../../../trace/corpus.toml"))?;

    let mut train = Vec::new();
    for seed in 0..20 {
        train.extend(collect(seed, 2500));
    }

    let use_last = std::env::var("TRACE_LAST").is_ok();
    let mut table: BTreeMap<String, (f64, usize, f64)> = BTreeMap::new();
    for s in &train {
        let e = table.entry(s.key.clone()).or_insert((0.0, 0, 0.0));
        e.0 += s.truth;
        e.1 += 1;
        e.2 = s.truth;
    }

    let mut init: BTreeMap<String, f64> = BTreeMap::new();
    for (key, (sum, count, last)) in &table {
        let value = if use_last { *last } else { sum / *count as f64 };
        init.insert(key.clone(), value);
    }
    let corpus = build_corpus(&init);

    let lived: Vec<(Vec<f64>, f64)> = train.iter().map(|s| (s.view.clone(), s.truth)).collect();
    let probe = Probe::learn(&probe::thinned(&lived, 4000), NEIGHBOURS);

    let mut eval = Vec::new();
    for seed in 1000..1010 {
        eval.extend(collect(seed, 3000));
    }

    let probe_mae = eval
        .iter()
        .map(|s| (probe.guess(&s.view) - s.truth).abs())
        .sum::<f64>()
        / eval.len().max(1) as f64;
    let last_mae = eval
        .iter()
        .map(|s| (s.last - s.truth).abs())
        .sum::<f64>()
        / eval.len().max(1) as f64;
    let mean_mae = eval
        .iter()
        .map(|s| (0.4 - s.truth).abs())
        .sum::<f64>()
        / eval.len().max(1) as f64;

    let frozen = run_eval(&eval, &init, false, &cfg.machine);
    let online = run_eval(&eval, &init, true, &cfg.machine);

    let mode = if use_last { "last" } else { "mean" };
    println!("mode: {}", mode);
    println!("train samples: {}", train.len());
    println!("eval samples: {}", eval.len());
    println!("keys: {}", init.len());
    println!(
        "frozen: coverage {:.3} hit_mae {:.4} all_mae {:.4} first {:.4} last {:.4} first_cov {:.3} last_cov {:.3}",
        frozen.coverage, frozen.hit_mae, frozen.all_mae, frozen.first_mae, frozen.last_mae,
        frozen.first_cov, frozen.last_cov
    );
    println!(
        "online: coverage {:.3} hit_mae {:.4} all_mae {:.4} first {:.4} last {:.4} first_cov {:.3} last_cov {:.3}",
        online.coverage, online.hit_mae, online.all_mae, online.first_mae, online.last_mae,
        online.first_cov, online.last_cov
    );
    println!("probe mae: {:.4}", probe_mae);
    println!("last-note mae: {:.4}", last_mae);
    println!("mean 0.4 mae: {:.4}", mean_mae);

    let line = |name: &str, r: &Report| {
        format!(
            "mode:{} feedback:{} coverage:{:.4} hit_mae:{:.4} all_mae:{:.4} first_mae:{:.4} last_mae:{:.4} first_cov:{:.4} last_cov:{:.4} probe_mae:{:.4} last_note_mae:{:.4} mean_mae:{:.4}\n",
            mode, name, r.coverage, r.hit_mae, r.all_mae, r.first_mae, r.last_mae,
            r.first_cov, r.last_cov, probe_mae, last_mae, mean_mae
        )
    };
    let off_path = if use_last {
        "../../runs/trace_feedback_last_off.txt"
    } else {
        "../../runs/trace_feedback_mean_off.txt"
    };
    let on_path = if use_last {
        "../../runs/trace_feedback_last_on.txt"
    } else {
        "../../runs/trace_feedback_mean_on.txt"
    };
    fs::write(Path::new(off_path), line("off", &frozen).as_bytes())?;
    fs::write(Path::new(on_path), line("on", &online).as_bytes())?;
    fs::write(Path::new("../../runs/trace_predictor_corpus.txt"), &corpus)?;
    Ok(())
}
