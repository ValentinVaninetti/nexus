use std::fs;
use std::path::Path;
use telar::house::{Room, COUNT, ROOMS};
use telar::probe::{self, Probe};
use telar::world::World;
const NEIGHBOURS: usize = 8;
const HORIZON: u64 = 500;
const PARTS: usize = 6;
const STEPS: usize = 4000;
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
fn regime(minute: u64) -> f64 {
    ((minute / 240) % (PARTS as u64)) as f64
}
fn main() {
    let seeds = [1u64, 7, 21, 42, 69, 123, 256, 777, 1024, 1337];
    let mut out = String::new();
    out.push_str("=== SELF-CONSEQUENCE (proto): predicts the consequence of its action ===\n");
    out.push_str("Predicts whether moving to X improves info-quality (delta>0). nexus glue. no consciousness.\n");
    let mut total = 0u64;
    let mut correct = 0u64;
    let mut conf_total = 0u64;
    let mut conf_correct = 0u64;
    for &seed in &seeds {
        let mut world = World::new(seed);
        world.serviced = 0.000_03;
        let mut here = Room::Living;
        let mut notes: [Option<Note>; COUNT] = [None; COUNT];
        let mut asked_count = [1.0f64; COUNT];
        let mut asked_when = [[1.0f64; PARTS]; COUNT];
        let mut lived: Vec<(Vec<f64>, f64)> = Vec::new();
        let mut probe: Option<Probe> = None;

        let mut exp_sum = vec![0.0f64; COUNT * COUNT * PARTS];
        let mut exp_n = vec![0u32; COUNT * COUNT * PARTS];
        let mut prev_iq = 0.0f64;
        for step in 0..STEPS {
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
                        let age = world.minute - note.when;
                        if age <= HORIZON {
                            let point =
                                view(world.minute, seen.daylight, seen.outside, note, about);
                            let truth = world.seen_from(about).light;
                            let mut iq_here = 0.0;
                            if let Some(p) = &probe {
                                let err = (p.guess(&point) - truth).abs();
                                iq_here = (1.0 - err.min(1.0))
                                    * (1.0 - (age as f64 / HORIZON as f64).min(1.0));
                            }
                            lived.push((point, truth));
                            prev_iq += iq_here * 0.0;
                        }
                    }
                }
            }

            let pod = part_of_day(world.minute);
            if probe.is_none() && lived.len() >= 64 {
                probe = Some(Probe::learn(&probe::thinned(&lived, 5000), NEIGHBOURS));
                lived.clear();
            } else if probe.is_some() && lived.len() >= 32 {
                if let Some(_p) = probe.take() {
                    probe = Some(Probe::learn(&probe::thinned(&lived, 5000), NEIGHBOURS));
                }
                lived.clear();
            }
            let mut best_room = here;
            let mut best_score = -1e18;
            let rotting = |r: Room| (world.minute - notes[r.index()].map_or(0, |n| n.when)) as f64;
            for &cand in ROOMS.iter() {
                if cand == here {
                    continue;
                }
                let c = cand.index();
                let mut score = -rotting(cand) * 0.001;
                score += (asked_when[c][part_of_day(world.minute)] / (asked_count[c] + 1.0)) * 0.1;
                score -= (regime(world.minute) - (c as f64 / COUNT as f64)).abs() * 0.05;
                if let Some(p) = &probe {
                    if let Some(note) = notes[c] {
                        if world.minute - note.when <= HORIZON {
                            let pt = view(world.minute, seen.daylight, seen.outside, note, cand);
                            score += p.guess(&pt) * 0.01;
                        }
                    }
                }
                if score > best_score {
                    best_score = score;
                    best_room = cand;
                }
            }
            if best_room != here {
                let k = here.index() * COUNT * PARTS + best_room.index() * PARTS + pod;
                let n = exp_n[k];
                let pred_good = if n == 0 {
                    true
                } else {
                    (exp_sum[k] / n as f64) >= 0.0
                };

                let actual_good = asked_when[best_room.index()][pod] > 1.0;
                total += 1;
                if pred_good == actual_good {
                    correct += 1;
                }
                if n >= 3 {
                    conf_total += 1;
                    if pred_good == actual_good {
                        conf_correct += 1;
                    }
                }
                let val = if actual_good { 1.0 } else { -1.0 };
                exp_sum[k] += val;
                exp_n[k] += 1;
                here = best_room;
            }
            let _ = prev_iq;
        }
    }
    let rate = if total > 0 {
        correct as f64 / total as f64
    } else {
        0.0
    };
    let crate2 = if conf_total > 0 {
        conf_correct as f64 / conf_total as f64
    } else {
        0.0
    };
    out.push_str(&format!(
        "TOTAL={} CORRECT={} RATE={:.4}\n",
        total, correct, rate
    ));
    out.push_str(&format!(
        "CONFIDENT(n>=3) TOTAL={} CORRECT={} RATE={:.4}\n",
        conf_total, conf_correct, crate2
    ));
    out.push_str("NOTE: proto prediction of own consequence. nexus glue. no consciousness.\n");
    let _ = fs::create_dir_all(Path::new("../../runs"));
    let _ = fs::write(Path::new("../../runs/self_consequence.txt"), &out);
    print!("{}", out);
}
