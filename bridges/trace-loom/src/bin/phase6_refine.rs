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

fn run_competitive(seed: u64, trace_weight: f64) -> (f64, usize) {
    let mut world = World::new(seed);
    world.serviced = 0.000_03;
    let mut here = Room::Living;
    let mut notes: [Option<Note>; COUNT] = [None; COUNT];
    let mut asked_count = [1.0f64; COUNT];
    let mut asked_when = [[1.0f64; PARTS]; COUNT];
    let mut lived: Vec<(Vec<f64>, f64)> = Vec::new();
    let mut probe: Option<Probe> = None;
    let (mut cost, mut n) = (0.0, 0usize);
    let mut trace_influence = 0;

    for step in 0..30000 {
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
        if step % 4 == 0 {
            here = here.step_towards(best(&|r| {
                rotting(r) * asked_count[r.index()] * trace_weight
            }));
            trace_influence += 1;
        } else {
            here = here.step_towards(best(&|r| {
                let doors = here.doors_away(r).max(1);
                let arriving = world.minute + doors as u64 * STEP_MINUTES;
                rotting(r) * asked_when[r.index()][part_of_day(arriving)] / doors as f64
            }));
        }

        if step % SETTLE == SETTLE - 1 && lived.len() > 400 {
            probe = Some(Probe::learn(&probe::thinned(&lived, 5000), NEIGHBOURS));
        }
    }
    let mae = if n > 0 { cost / n as f64 } else { 0.0 };
    (mae, trace_influence)
}

fn main() -> anyhow::Result<()> {
    println!("=== Phase 6: Competitive trace ===");
    let crystals = fs::read_to_string(Path::new("../../runs/trace_crystals.json"))?;
    println!("crystals: {} bytes", crystals.len());
    for w in [0.5f64, 1.0, 1.3, 1.5] {
        let (mae, inf) = run_competitive(42, w);
        println!("weight {}: mae={} inf={}", w, mae, inf);
    }
    fs::write(Path::new("../../runs/phase6.txt"), b"tested\n")?;
    Ok(())
}
