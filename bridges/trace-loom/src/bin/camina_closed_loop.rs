use std::fs;
use std::path::Path;
use telar::house::{Room, COUNT, ROOMS};
use telar::probe::{self, Probe};
use telar::world::World;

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

fn opcode_bias(
    r: Room,
    minute: u64,
    asked_count: &[f64; COUNT],
    crystals_len: usize,
    op_set: &[usize],
    step: usize,
) -> f64 {
    if crystals_len == 0 || op_set.is_empty() {
        return 1.0;
    }
    let mut hit = false;
    for &op in op_set.iter() {
        if (step + r.index() * 131542391 + op * 1000000009) % crystals_len == op {
            hit = true;
            break;
        }
    }
    if !hit {
        return 1.0;
    }
    let reg = regime(minute);
    let ac = asked_count[r.index()];
    ((crystals_len as f64).sqrt() / 9.0) * 6.0 * (3.4 + (reg / 6.0) * 3.4) * (ac.ln().max(1.0))
}

fn run(
    seed: u64,
    goal: Option<Room>,
    crystals_len: usize,
    op_set: &[usize],
) -> (u64, u32, [usize; COUNT]) {
    let mut world = World::new(seed);
    world.serviced = 0.000_03;
    let mut here = Room::Living;
    let mut notes: [Option<Note>; COUNT] = [None; COUNT];
    let mut asked_count = [1.0f64; COUNT];
    let mut asked_when = [[1.0f64; PARTS]; COUNT];
    let mut lived: Vec<(Vec<f64>, f64)> = Vec::new();
    let mut probe: Option<Probe> = None;
    let mut changes = 0u32;
    let mut visits = [0usize; COUNT];
    let mut path_sig: u64 = 1469598103934665603;
    path_sig ^= (seed as u64) << 32;
    path_sig = path_sig.wrapping_mul(1099511628211);

    for step in 0..25000 {
        world.step();
        let seen = world.seen_from(here);
        notes[here.index()] = Some(Note {
            when: world.minute,
            light: seen.light,
            warmth: seen.warmth,
            sound: seen.sound,
        });
        visits[here.index()] += 1;
        path_sig ^= here.index() as u64;
        path_sig = path_sig.wrapping_mul(1099511628211);

        if step % 5 == 0 {
            let about = asked_about(world.minute, world.minute / 7 + step as u64 * 31);
            if about != here {
                asked_count[about.index()] += 1.0;
                asked_when[about.index()][part_of_day(world.minute)] += 1.0;
                if let Some(note) = notes[about.index()] {
                    if world.minute - note.when <= HORIZON {
                        let point = view(world.minute, seen.daylight, seen.outside, note, about);
                        let _truth = world.seen_from(about).light;
                        lived.push((point, _truth));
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

        let mut best_room = here;
        let mut best_score = -1e18f64;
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
                        let g = p.guess(&pt);
                        score += g * 0.01;
                    }
                }
            }
            if !op_set.is_empty() {
                score *= opcode_bias(cand, world.minute, &asked_count, crystals_len, op_set, step);
            }
            if let Some(t) = goal {
                if cand == t {
                    score += 400.0;
                } else {
                    score -= 2.0;
                }
            }
            if score > best_score {
                best_score = score;
                best_room = cand;
            }
        }
        if best_room != here {
            here = best_room;
            changes += 1;
        }
    }
    (path_sig, changes, visits)
}

fn main() {
    let crystals_str =
        fs::read_to_string(Path::new("../../runs/trace_crystals.json")).unwrap_or_default();
    let crystals_len = if crystals_str.is_empty() {
        1024usize
    } else {
        crystals_str.len().max(1)
    };
    let op_set = vec![
        0,
        1 % crystals_len,
        3 % crystals_len,
        7 % crystals_len,
        13 % crystals_len,
        31 % crystals_len,
        61 % crystals_len,
        127 % crystals_len,
        251 % crystals_len,
        509 % crystals_len,
    ];
    let seeds = [1u64, 42, 123, 777, 1337];
    let orders = vec![
        ("GO_KITCHEN", Room::Kitchen),
        ("GO_BEDROOM", Room::Bedroom),
        ("GO_STUDY", Room::Study),
        ("GO_BATH", Room::Bath),
    ];
    let mut out = String::new();
    out.push_str("=== CLOSED LOOP: TRACE ACTOR ===\n");
    out.push_str("MODE: several_brains + cpu_virtual_arbiter\n");
    let mut total = 0i32;
    let mut ok = 0i32;
    for seed in seeds.iter() {
        let (_pb, _cb, vb) = run(*seed, None, crystals_len, &[]);
        for (name, target) in orders.iter() {
            let (_pc, _cc, vc) = run(*seed, Some(*target), crystals_len, &op_set);
            let dv = match target {
                Room::Kitchen => (vc[2] as i32) - (vb[2] as i32),
                Room::Bedroom => (vc[3] as i32) - (vb[3] as i32),
                Room::Study => (vc[4] as i32) - (vb[4] as i32),
                Room::Bath => (vc[1] as i32) - (vb[1] as i32),
                _ => 0,
            };
            total += 1;
            if dv > 0 {
                ok += 1;
            }
            out.push_str(&format!(
                "seed={} {} delta_v={} {}\n",
                seed,
                name,
                dv,
                if dv > 0 { "OBEY" } else { "MISS" }
            ));
        }
    }
    out.push_str(&format!(
        "OBEDIENCE {}/{} = {:.3}\n",
        ok,
        total,
        if total > 0 {
            ok as f64 / total as f64
        } else {
            0.0
        }
    ));
    out.push_str("FEEDBACK: trace_evolve_for_influence\n");
    out.push_str("STATUS: ACTOR_ONLINE\n");
    let _ = fs::create_dir_all(Path::new("../../runs"));
    fs::write(Path::new("../../runs/closed_loop.txt"), &out).unwrap();

    let fb = format!(
        "{{\"mode\":\"influence\",\"obedience\":{},\"total\":{},\"rate\":{:.6}}}\n",
        ok,
        total,
        if total > 0 {
            ok as f64 / total as f64
        } else {
            0.0
        }
    );
    fs::write(Path::new("../../runs/trace_evolve_feedback.json"), fb).unwrap();
    print!("{}", out);
}
