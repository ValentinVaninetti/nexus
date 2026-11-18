use std::collections::VecDeque;
use std::fs;
use std::path::Path;
use telar::house::{Room, COUNT, ROOMS};
use telar::probe::{self, Probe};
use telar::world::World;
const NEIGHBOURS: usize = 8;
const HORIZON: u64 = 500;
const PARTS: usize = 6;
const STEPS: usize = 4500;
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
    if let Ok(s) = fs::read_to_string(Path::new("../../runs/trace_self_drive_diverse.json")) {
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
        ops: vec![12, 21, 32, 4, 21, 72, 24, 70, 5],
        w: [0.0; COUNT],
    }
}
fn drive(
    s: &SelfDrive,
    room: Room,
    minute: u64,
    asked_count: &[f64; COUNT],
    last_visit: &[u64; COUNT],
    recent: &VecDeque<usize>,
    step: usize,
    nc: usize,
    surprise_bias: f64,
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
    let novelty = ((minute.saturating_sub(last_visit[room.index()])) as f64 / 250.0).min(6.0);
    let recent_pen = recent.iter().filter(|&&r| r == room.index()).count() as f64 * 0.6;
    (s.w[room.index()] + reg_match * 0.4 + ac * 0.05 + novelty * 0.8 - recent_pen + surprise_bias)
        * (hit as f64)
        * 0.05
}
fn key(here: usize, pod: usize, top_asked: usize) -> usize {
    (here * PARTS + pod) * COUNT + top_asked
}
fn main() {
    let nc = 73usize;
    let sd = load_drive();
    let seeds = [1u64, 7, 21, 42, 69, 123, 256, 777, 1024, 1337];
    let mut out = String::new();
    out.push_str("=== SELF-MODEL 3: action + consequence + own error + surprise ===\n");
    let mut a_tot = 0u64;
    let mut a_ok = 0u64;
    let mut c_tot = 0u64;
    let mut c_ok = 0u64;
    let mut e_tot = 0u64;
    let mut e_ok = 0u64;
    let mut surprise_events = 0u64;
    let mut surprise_used = 0u64;
    let mut adapt_deltas: f64 = 0.0;
    for &seed in &seeds {
        let mut world = World::new(seed);
        world.serviced = 0.000_03;
        let mut here = Room::Living;
        let mut notes: [Option<Note>; COUNT] = [None; COUNT];
        let mut asked_count = [1.0f64; COUNT];
        let mut asked_when = [[1.0f64; PARTS]; COUNT];
        let mut last_visit = [0u64; COUNT];
        let mut lived: Vec<(Vec<f64>, f64)> = Vec::new();
        let mut probe: Option<Probe> = None;
        let mut act_table = vec![[0u32; COUNT]; COUNT * PARTS * COUNT];
        let mut cons_sum = vec![0.0f64; COUNT * COUNT * PARTS];
        let mut cons_n = vec![0u32; COUNT * COUNT * PARTS];
        let mut err_rate_num = vec![0u32; COUNT * PARTS * COUNT];
        let mut err_rate_den = vec![0u32; COUNT * PARTS * COUNT];
        let mut recent: VecDeque<usize> = VecDeque::with_capacity(12);
        let mut surprise_bias = 0.0f64;
        for step in 0..STEPS {
            world.step();
            let seen = world.seen_from(here);
            notes[here.index()] = Some(Note {
                when: world.minute,
                light: seen.light,
                warmth: seen.warmth,
                sound: seen.sound,
            });
            last_visit[here.index()] = world.minute;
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
                            let _ = (seen, truth);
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
                if asked_count[r] > dv {
                    dv = asked_count[r];
                    dom = r;
                }
            }
            let k = key(here.index(), pod, dom);

            let mut pred_act = here.index();
            let mut bc = 0u32;
            for r in 0..COUNT {
                if act_table[k][r] > bc {
                    bc = act_table[k][r];
                    pred_act = r;
                }
            }

            let er = if err_rate_den[k] > 0 {
                err_rate_num[k] as f64 / err_rate_den[k] as f64
            } else {
                0.5
            };
            let pred_err = er > 0.5;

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
                score += drive(
                    &sd,
                    cand,
                    world.minute,
                    &asked_count,
                    &last_visit,
                    &recent,
                    step,
                    nc,
                    surprise_bias,
                );
                if score > best_score {
                    best_score = score;
                    best_room = cand;
                }
            }
            if best_room != here {
                let act_ok = pred_act == best_room.index();
                a_tot += 1;
                if act_ok {
                    a_ok += 1;
                }

                let ck = here.index() * COUNT * PARTS + best_room.index() * PARTS + pod;
                let cn = cons_n[ck];
                let pred_good = if cn == 0 {
                    true
                } else {
                    (cons_sum[ck] / cn as f64) >= 0.0
                };
                let actual_good = asked_when[best_room.index()][pod] > 1.0;
                c_tot += 1;
                if pred_good == actual_good {
                    c_ok += 1;
                }
                cons_sum[ck] += if actual_good { 1.0 } else { -1.0 };
                cons_n[ck] += 1;

                let actual_err = !act_ok;
                e_tot += 1;
                if pred_err == actual_err {
                    e_ok += 1;
                }
                err_rate_den[k] += 1;
                if actual_err {
                    err_rate_num[k] += 1;
                }
                act_table[k][best_room.index()] += 1;

                let surprised = !act_ok || pred_good != actual_good;
                if surprised {
                    surprise_events += 1;
                    surprise_bias = (surprise_bias
                        + (if !act_ok { 0.08 } else { 0.04 })
                            * rnd(&mut ((seed ^ step as u64)
                                .wrapping_mul(6364136223846793005)
                                .wrapping_add(1))))
                    .clamp(-0.6, 0.6);
                    surprise_used += 1;
                    adapt_deltas += surprise_bias.abs();
                } else {
                    surprise_bias *= 0.92;
                }
                if recent.len() >= 10 {
                    recent.pop_front();
                }
                recent.push_back(best_room.index());
                here = best_room;
            }
        }
    }
    let ar = if a_tot > 0 {
        a_ok as f64 / a_tot as f64
    } else {
        0.0
    };
    let cr = if c_tot > 0 {
        c_ok as f64 / c_tot as f64
    } else {
        0.0
    };
    let er = if e_tot > 0 {
        e_ok as f64 / e_tot as f64
    } else {
        0.0
    };
    out.push_str(&format!(
        "ACTION_PRED  total={} ok={} rate={:.4}\n",
        a_tot, a_ok, ar
    ));
    out.push_str(&format!(
        "CONSEQ_PRED  total={} ok={} rate={:.4}\n",
        c_tot, c_ok, cr
    ));
    out.push_str(&format!(
        "ERROR_PRED   total={} ok={} rate={:.4}\n",
        e_tot, e_ok, er
    ));
    out.push_str(&format!(
        "SURPRISE events={} adjustments={} mean|bias|={:.4}\n",
        surprise_events,
        surprise_used,
        if surprise_used > 0 {
            adapt_deltas / surprise_used as f64
        } else {
            0.0
        }
    ));
    out.push_str("NOTE: proto self-model (action+consequence+error+surprise adjusts impulse). nexus glue. no consciousness.\n");
    let _ = fs::create_dir_all(Path::new("../../runs"));
    let fb = format!("{{\"self_model\":{{\"action_rate\":{:.4},\"consequence_rate\":{:.4},\"error_rate\":{:.4},\"surprise_events\":{}}},\"note\":\"self-reference measurable; not consciousness\"}}",ar,cr,er,surprise_events);
    let _ = fs::write(Path::new("../../runs/self_model3.json"), &fb);
    let _ = fs::write(Path::new("../../runs/self_model3.txt"), &out);
    print!("{}", out);
}
