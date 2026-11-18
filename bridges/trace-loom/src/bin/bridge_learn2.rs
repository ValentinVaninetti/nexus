use std::fs;
use std::path::Path;
use traza::config::Config;
use traza::machine::Machine;
use traza::store::{Addr, Flat, Span, Store};
use traza::teacher::{Exam, Match, Point, Topic};
use traza::trace::ReadSet;

fn main() -> anyhow::Result<()> {
    let corpus_path = Path::new("../../runs/bridge_corpus/prose.txt");
    fs::create_dir_all(corpus_path.parent().unwrap())?;

    let obs = fs::read(Path::new("../../runs/loom_obs_raw.txt"))?;
    fs::write(corpus_path, &obs)?;

    let store = Flat::load_with(&[corpus_path], &[] as &[&str])?.with_scratch(64);
    let prose = store.span_of("prose").expect("prose");
    println!("prose span: {:?}", prose);

    let mut probe = ReadSet::default();
    let at = |a: Addr| store.read(a, &mut probe.clone()).unwrap_or(0);
    let one = |a: Addr| Span {
        start: a,
        end: a + 1,
    };
    let b = prose.start;
    let mut out: Vec<Exam> = Vec::new();
    let mut push = |t: u64, n: u64, q: Span, a: Span, c: Match| {
        out.push(Exam {
            question: q,
            answer: a,
            source: prose,
            topic: Topic(t),
            point: Point(t * 10 + n),
            check: c,
            says: Vec::new(),
            ctx: Vec::new(),
        })
    };

    for (n, i) in (0..obs.len()).step_by(20).take(8).enumerate() {
        if i + 1 < obs.len() {
            push(
                0,
                n as u64,
                one(b + i as Addr),
                one(b + i as Addr + 1),
                Match::Span,
            );
        }
    }
    for (n, i) in (5..obs.len()).step_by(25).take(6).enumerate() {
        if i + 2 < obs.len() {
            push(
                1,
                n as u64,
                Span {
                    start: b + i as Addr,
                    end: b + (i + 2) as Addr,
                },
                one(b + i as Addr),
                Match::Span,
            );
        }
    }

    println!("created {} exams", out.len());

    Ok(())
}
