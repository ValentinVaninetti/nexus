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
fn rnd(x: &mut u64) -> f64 {
    *x ^= *x << 13;
    *x ^= *x >> 7;
    *x ^= *x << 17;
    ((*x as f64) / (u64::MAX as f64)) * 2.0 - 1.0
}

#[derive(Clone)]
struct SelfDrive {
    ops: Vec<usize>,
    w: [f64; COUNT],
}
fn load_drive() -> SelfDrive {
    if let Ok(s) = fs::read_to_string(Path::new("../../runs/trace_self_drive.json")) {
        let mut ops = Vec::new();
        let mut w = [0.0f64; COUNT];
        if let Some(a) = s
            .find("\"ops\":[")
            .and_then(|i| s[i..].find('[').map(|j| i + j))
            .and_then(|i| s[i..].find(']').map(|j| (i, i + j)))
        {
            let nums = &s[a.0 + 1..a.1];
            let mut n = String::new();
            for ch in nums.chars() {
                if ch.is_ascii_digit() {
                    n.push(ch);
                } else if !n.is_empty() {
                    if let Ok(v) = n.parse() {
                        ops.push(v);
                    }
                    n.clear();
                }
            }
            if !n.is_empty() {
                if let Ok(v) = n.parse() {
                    ops.push(v);
                }
            }
        }
        if let Some(a) = s
            .find("\"w\":[")
            .and_then(|i| s[i..].find('[').map(|j| i + j))
            .and_then(|i| s[i..].find(']').map(|j| (i, i + j)))
        {
            let nums = &s[a.0 + 1..a.1];
            let mut n = String::new();
            let mut wi = 0;
            for ch in nums.chars() {
                if ch == '-' || ch == '.' || ch.is_ascii_digit() {
                    n.push(ch);
                } else if !n.is_empty() {
                    if wi < COUNT {
                        if let Ok(v) = n.parse() {
                            w[wi] = v;
                            wi += 1;
                        }
                    }
                    n.clear();
                }
            }
            if !n.is_empty() && wi < COUNT {
                if let Ok(v) = n.parse() {
                    w[wi] = v;
                }
            }
        }
        return SelfDrive { ops, w };
    }
    SelfDrive {
        ops: vec![20, 60, 45, 33, 70],
        w: [
            0.391228, 1.299779, -0.318893, 0.185236, 0.009362, 0.139989, -0.511189, -1.338569,
            1.752395, 0.437929, -1.790593, 0.287543, 0.027634,
        ],
    }
}
fn drive(
    s: &SelfDrive,
    room: Room,
    minute: u64,
    asked_count: &[f64; COUNT],
    step: usize,
    nc: usize,
) -> f64 {
    if s.ops.is_empty() {
        return 0.0;
    }
    let mut hit = 0usize;
    for &op in &s.ops {
        let sig = (step as u64)
            .wrapping_add((room.index() as u64).wrapping_mul(1315423911))
            .wrapping_add((op as u64).wrapping_mul(1000000009))
            .wrapping_add((minute / 60).wrapping_mul(2654435761));
        if nc > 0 && (sig as usize) % nc == (op % nc) {
            hit += 1;
        }
    }
    if hit == 0 {
        return 0.0;
    }
    let reg = regime(minute);
    let ac = asked_count[room.index()].ln().max(1.0);
    let reg_match = 1.0 - (reg - (room.index() as f64 / COUNT as f64)).abs() / (PARTS as f64);
    (s.w[room.index()] + reg_match * 0.5 + ac * 0.1) * (hit as f64) * 0.03
}

fn key(here: usize, pod: usize, ab: usize) -> usize {
    (here * PARTS + pod) * 3 + ab.min(2)
}
fn main() {
    let nc = 73usize;
    let sd = load_drive();
    let seeds = [1u64, 7, 21, 42, 69, 123, 256, 777, 1024, 1337];
    let mut out = String::new();
    out.push_str("=== SELF-MODEL (proto): predicts its own action from its state ===\n");
    out.push_str("Without orders. nexus glue. no consciousness; measures self-prediction.\n");
    let mut total = 0u64;
    let mut correct = 0u64;
    let mut total_by_room = [0u64; COUNT];
    let mut corr_by_room = [0u64; COUNT];
    for &seed in &seeds {
        let mut world = World::new(seed);
        world.serviced = 0.000_03;
        let mut here = Room::Living;
        let mut notes: [Option<Note>; COUNT] = [None; COUNT];
        let mut asked_count = [1.0f64; COUNT];
        let mut asked_when = [[1.0f64; PARTS]; COUNT];
        let mut lived: Vec<(Vec<f64>, f64)> = Vec::new();
        let mut probe: Option<Probe> = None;

        let mut table = vec![[0u32; COUNT]; COUNT * PARTS * 3];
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
                            lived.push((point, truth));
                        }
                    }
                }
            }
            if probe.is_none() && lived.len() >= 64 {
                probe = Some(Probe::learn(&probe::thinned(&lived, 5000), NEIGHBOURS));
                lived.clear();
            } else if probe.is_some() && lived.len() >= 32 {
                if let Some(_p) = probe.take() {
                    probe = Some(Probe::learn(&probe::thinned(&lived, 5000), NEIGHBOURS));
                }
                lived.clear();
            }

            let pod = part_of_day(world.minute);
            let mut dom = 0usize;
            let mut dv = -1.0;
            for r in 0..COUNT {
                let v = asked_count[r];
                if v > dv {
                    dv = v;
                    dom = r;
                }
            }
            let ab = if asked_count[dom] < 5.0 {
                0
            } else if asked_count[dom] < 20.0 {
                1
            } else {
                2
            };
            let k = key(here.index(), pod, ab);

            let mut pred = here.index();
            let mut bc = 0u32;
            for r in 0..COUNT {
                if table[k][r] > bc {
                    bc = table[k][r];
                    pred = r;
                }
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
                score += drive(&sd, cand, world.minute, &asked_count, step, nc);
                if score > best_score {
                    best_score = score;
                    best_room = cand;
                }
            }

            if best_room != here {
                total += 1;
                total_by_room[here.index()] += 1;
                if pred == best_room.index() {
                    correct += 1;
                    corr_by_room[here.index()] += 1;
                }
                table[k][best_room.index()] += 1;
                here = best_room;
            }
        }
    }
    let rate = if total > 0 {
        correct as f64 / total as f64
    } else {
        0.0
    };
    out.push_str(&format!(
        "TOTAL_MOVES={} SELF_PRED_CORRECT={} RATE={:.4}\n",
        total, correct, rate
    ));
    for r in 0..COUNT {
        if total_by_room[r] > 0 {
            out.push_str(&format!(
                "room{} correct={}/{} rate={:.3}\n",
                r,
                corr_by_room[r],
                total_by_room[r],
                corr_by_room[r] as f64 / total_by_room[r] as f64
            ));
        }
    }
    out.push_str("NOTE: proto self-model (predicts its action). no consciousness, but measurable self-reference.\n");
    let _ = fs::create_dir_all(Path::new("../../runs"));
    let _ = fs::write(Path::new("../../runs/self_model.txt"), &out);
    print!("{}", out);
}
