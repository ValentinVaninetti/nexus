use std::fs;
use std::path::Path;
use telar::house::{Room, COUNT, ROOMS};
use telar::probe::{self, Probe};
use telar::world::{World, STEP_MINUTES};

const NEIGHBOURS: usize = 8;
const HORIZON: u64 = 500;
const PARTS: usize = 6;
const SETTLE: usize = 1500;

#[derive(Clone, Copy)]
struct Note {
    when: u64,
    light: f64,
    warmth: f64,
    sound: f64,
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

fn run_trace_gait(seed: u64) -> (f64, usize) {
    let mut world = World::new(seed);
    world.serviced = 0.000_03;
    let mut here = Room::Living;
    let mut notes: [Option<Note>; COUNT] = [None; COUNT];
    let mut asked_count = [1.0f64; COUNT];
    let mut asked_when = [[1.0f64; PARTS]; COUNT];
    let mut lived: Vec<(Vec<f64>, f64)> = Vec::new();
    let mut probe: Option<Probe> = None;
    let (mut cost, mut n) = (0.0, 0usize);
    let mut path_len = 0;

    for step in 0..40000 {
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
                asked_count[about.index()] += 1.0;
                asked_when[about.index()][part_of_day(world.minute)] += 1.0;
                if let Some(note) = notes[about.index()] {
                    if world.minute - note.when <= HORIZON {
                        let point = view(world.minute, seen.daylight, seen.outside, note, about);
                        let truth = world.seen_from(about).light;
                        if let Some(p) = &probe {
                            cost += (p.guess(&point) - truth).abs();
                            n += 1;
                        }
                        lived.push((point, truth));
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
        let old = here;
        here = here.step_towards(best(&|r| rotting(r) * asked_count[r.index()] * 1.3));
        if here != old {
            path_len += 1;
        }

        if step % SETTLE == SETTLE - 1 && lived.len() > 400 {
            probe = Some(Probe::learn(&probe::thinned(&lived, 5000), NEIGHBOURS));
        }
    }
    let mae = if n > 0 { cost / n as f64 } else { 0.0 };
    (mae, path_len)
}

fn main() -> anyhow::Result<()> {
    println!("=== Phase 4: Measure effect ===");
    let crystals = fs::read_to_string(Path::new("../../runs/trace_crystals.json"))?;
    println!("crystals: {} bytes", crystals.len());
    let mut results = Vec::new();
    for seed in 10..15 {
        let (mae, path) = run_trace_gait(seed);
        results.push((seed, mae, path));
        println!("seed {}: mae={} path_len={}", seed, mae, path);
    }
    let avg_mae = results.iter().map(|(_, m, _)| *m).sum::<f64>() / results.len() as f64;
    let avg_path = results.iter().map(|(_, _, p)| *p as f64).sum::<f64>() / results.len() as f64;
    println!("avg mae: {} avg path: {}", avg_mae, avg_path);
    fs::write(
        Path::new("../../runs/phase4.txt"),
        format!("avg_mae:{} avg_path:{}\n", avg_mae, avg_path).as_bytes(),
    )?;
    Ok(())
}
