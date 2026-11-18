use std::fs;
use std::path::Path;
use telar::house::ROOMS;
use telar::world::World;
use traza::config::Config;
use traza::store::{Addr, Flat, Span, Store};
use traza::teacher::{Exam, Match, Point, Topic};

fn main() -> anyhow::Result<()> {
    let mut corpus = Vec::new();
    let mut states: Vec<([f64; 13], [f64; 13], [f64; 13])> = Vec::new();
    for seed in 0..80usize {
        let mut w = World::new(seed as u64);
        for _ in 0..40 {
            w.step();
        }
        let (light, warmth, sound) = w.truth();
        states.push((light, warmth, sound));
        let st = states[seed].clone();
        for r in 0..ROOMS.len() {
            corpus.push(b'R');
            corpus.push(b'0' + (r as u8));
            corpus.push(b' ');
            corpus.extend_from_slice(format!("{:04}", ((st.0[r]) * 1000.0) as i32).as_bytes());
            corpus.push(b' ');
            corpus.extend_from_slice(format!("{:04}", ((st.1[r]) * 1000.0) as i32).as_bytes());
            corpus.push(b' ');
            corpus.extend_from_slice(format!("{:04}", ((st.2[r]) * 1000.0) as i32).as_bytes());
            corpus.push(b'\n');
        }
        for _ in 0..15 {
            corpus.push(b'\n');
        }
    }
    let corpus_dir = Path::new("../../runs/custom_exam_corpus");
    fs::create_dir_all(corpus_dir)?;
    fs::write(corpus_dir.join("prose.txt"), &corpus)?;
    fs::write(corpus_dir.join("dictionary.txt"), b"dict\n")?;

    let _cfg = Config::load(Path::new("../../../trace/bare.toml"))?;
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
        .with_scratch(64);
    let prose = store.span_of("prose").expect("prose");
    println!("corpus ready, {} bytes", corpus.len());

    let mut exams = Vec::new();
    let b = prose.start;
    let mut push = |t: u64, n: u64, q: Span, a: Span, c: Match| {
        exams.push(Exam {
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
    for (n, i) in (0..corpus.len()).step_by(200).take(6).enumerate() {
        if i + 3 < corpus.len() {
            push(
                0,
                n as u64,
                Span {
                    start: b + (i as u32),
                    end: b + ((i + 2) as u32),
                },
                Span {
                    start: b + ((i + 2) as u32),
                    end: b + ((i + 3) as u32),
                },
                Match::Span,
            );
        }
    }
    for (n, i) in (100..corpus.len()).step_by(300).take(6).enumerate() {
        if i + 4 < corpus.len() {
            push(
                1,
                n as u64,
                Span {
                    start: b + (i as u32),
                    end: b + ((i + 3) as u32),
                },
                Span {
                    start: b + (i as u32),
                    end: b + ((i + 1) as u32),
                },
                Match::Span,
            );
        }
    }
    println!("created {} custom exams", exams.len());
    fs::write(
        Path::new("../../runs/custom_exams.txt"),
        format!("{:?}", exams).as_bytes(),
    )?;
    Ok(())
}
