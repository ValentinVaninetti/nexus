use std::fs;
use std::path::Path;
use telar::house::{Room, COUNT, ROOMS};
use telar::probe::{self, Probe};
use telar::world::World;
const NEIGHBOURS: usize = 8;
const HORIZON: u64 = 500;
const PARTS: usize = 6;
const STEPS: usize = 3000;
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
fn self_zero() -> SelfDrive {
    SelfDrive {
        ops: vec![],
        w: [0.0; COUNT],
    }
}
fn self_rand(seed: u64, n_ops: usize, nc: usize) -> SelfDrive {
    let mut x = seed ^ 0xB5A5;
    let mut ops = Vec::new();
    for _ in 0..n_ops {
        ops.push(((rnd(&mut x) * 0.5 + 0.5) * (nc.max(1) as f64)) as usize % nc.max(1));
    }
    let mut w = [0.0; COUNT];
    for i in 0..COUNT {
        w[i] = rnd(&mut x) * 3.0;
    }
    SelfDrive { ops, w }
}
fn self_mut(base: &SelfDrive, seed: u64, nc: usize) -> SelfDrive {
    let mut x = seed ^ 0xD3C3;
    let mut s = base.clone();
    if !s.ops.is_empty() {
        let i = ((rnd(&mut x) * 0.5 + 0.5) * (s.ops.len() as f64)) as usize % s.ops.len();
        s.ops[i] = ((rnd(&mut x) * 0.5 + 0.5) * (nc.max(1) as f64)) as usize % nc.max(1);
    }
    if rnd(&mut x) > 0.3 && s.ops.len() < 12 {
        s.ops
            .push(((rnd(&mut x) * 0.5 + 0.5) * (nc.max(1) as f64)) as usize % nc.max(1));
    }
    for i in 0..COUNT {
        s.w[i] = (s.w[i] + rnd(&mut x) * 0.8).clamp(-6.0, 6.0);
    }
    s
}
fn drive(
    s: &SelfDrive,
    room: Room,
    minute: u64,
    asked_count: &[f64; COUNT],
    last_visit: &[u64; COUNT],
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
    let novelty = ((minute.saturating_sub(last_visit[room.index()])) as f64 / 400.0).min(4.0);
    (s.w[room.index()] + reg_match * 0.6 + ac * 0.1 + novelty * 0.4) * (hit as f64) * 0.05
}
fn run(seed: u64, s: &SelfDrive, use_self: bool, nc: usize) -> (u64, [usize; COUNT], f64) {
    let mut world = World::new(seed);
    world.serviced = 0.000_03;
    let mut here = Room::Living;
    let mut notes: [Option<Note>; COUNT] = [None; COUNT];
    let mut asked_count = [1.0f64; COUNT];
    let mut asked_when = [[1.0f64; PARTS]; COUNT];
    let mut last_visit = [0u64; COUNT];
    let mut lived: Vec<(Vec<f64>, f64)> = Vec::new();
    let mut probe: Option<Probe> = None;
    let mut visits = [0usize; COUNT];
    let mut path_sig: u64 = 1469598103934665603u64 ^ seed;
    let mut iq = 0.0;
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
        visits[here.index()] += 1;
        path_sig ^= here.index() as u64;
        path_sig = path_sig.wrapping_mul(1099511628211);
        if step % 5 == 0 {
            let about = asked_about(world.minute, world.minute / 7 + step as u64 * 31);
            if about != here {
                asked_count[about.index()] += 1.0;
                asked_when[about.index()][part_of_day(world.minute)] += 1.0;
                if let Some(note) = notes[about.index()] {
                    let age = world.minute - note.when;
                    if age <= HORIZON {
                        let point = view(world.minute, seen.daylight, seen.outside, note, about);
                        let truth = world.seen_from(about).light;
                        if let Some(p) = &probe {
                            let err = (p.guess(&point) - truth).abs();
                            iq += (1.0 - err.min(1.0))
                                * (1.0 - (age as f64 / HORIZON as f64).min(1.0));
                        }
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
            if use_self {
                score += drive(s, cand, world.minute, &asked_count, &last_visit, step, nc);
            }
            if score > best_score {
                best_score = score;
                best_room = cand;
            }
        }
        if best_room != here {
            here = best_room;
        }
    }
    (path_sig, visits, iq)
}
fn diversity_score(visits: &[usize; COUNT]) -> (f64, f64, usize) {
    let total: usize = visits.iter().sum();
    if total == 0 {
        return (0.0, 0.0, 0);
    }
    let mut ent = 0.0;
    let mut nv = 0usize;
    let mx = *visits.iter().max().unwrap_or(&0) as f64;
    for &v in visits {
        if v > 0 {
            nv += 1;
            let p = v as f64 / total as f64;
            ent -= p * p.ln();
        }
    }
    let frac = mx / total as f64;
    let pen = if frac > 0.6 {
        (frac - 0.6) * 120.0
    } else {
        0.0
    };
    (
        ent / (COUNT as f64).ln().max(1.0) * 10.0 + (nv as f64) * 4.0,
        pen,
        nv,
    )
}
fn fitness(s: &SelfDrive, use_self: bool, seeds: &[u64], nc: usize) -> (f64, f64, f64, i32, f64) {
    let mut tq = 0.0;
    let mut paths = std::collections::HashSet::new();
    let mut diff = 0i32;
    let mut tdiv = 0.0;
    let mut tpen = 0.0;
    let mut tnv = 0.0;
    let z = self_zero();
    for &seed in seeds {
        let (pb, _, _) = run(seed, &z, false, nc);
        let (pg, vg, qg) = run(seed, s, use_self, nc);
        tq += qg;
        paths.insert(pg);
        if pg != pb {
            diff += 1;
        }
        let (d, p, nv) = diversity_score(&vg);
        tdiv += d;
        tpen += p;
        tnv += nv as f64;
    }
    (
        tq,
        paths.len() as f64 + tdiv,
        tpen,
        diff,
        tnv / seeds.len() as f64,
    )
}
fn fit_score(q: f64, div: f64, pen: f64, diff: i32) -> f64 {
    q + div * 5.0 + (diff as f64) * 8.0 - pen * 10.0
}
fn main() {
    let nc = 73usize;
    let seeds = [1u64, 42, 123];
    let eval_seeds = [1u64, 7, 21, 42, 69, 123, 256, 777, 1024, 1337, 2024, 4096];
    let mut out = String::new();
    out.push_str(&format!(
        "=== TRACE EVOLVE DIVERSE3: crystals={} anti-collapse+novelty ===\n",
        nc
    ));
    let (bq, bd, bpen, bdiff, bnv) = fitness(&self_zero(), false, &seeds, nc);
    out.push_str(&format!(
        "BASE q={:.2} div={:.2} pen={:.2} diff={} avgRooms={:.1}\n",
        bq, bd, bpen, bdiff, bnv
    ));
    let mut best = self_zero();
    let mut best_fit = fit_score(bq, bd, bpen, bdiff);
    for gen in 0..6usize {
        for i in 0..12usize {
            let cand = if gen == 0 && i < 5 {
                self_rand(9000 + gen as u64 * 100 + i as u64, 7, nc)
            } else {
                self_mut(&best, 10000 + gen as u64 * 100 + i as u64 * 17, nc)
            };
            let (q, div, pen, diff, _) = fitness(&cand, true, &seeds, nc);
            let fs = fit_score(q, div, pen, diff);
            if fs > best_fit {
                best_fit = fs;
                best = cand;
            }
        }
        let (q, div, pen, diff, nv) = fitness(&best, true, &seeds, nc);
        out.push_str(&format!(
            "gen {} q={:.2} div={:.2} pen={:.2} diff={} rooms={:.1} fit={:.2}\n",
            gen,
            q,
            div,
            pen,
            diff,
            nv,
            fit_score(q, div, pen, diff)
        ));
    }
    let (eq, ed, epen, ediff, env) = fitness(&best, true, &eval_seeds, nc);
    let (ebq, ebd, ebpen, ebdiff, ebnv) = fitness(&self_zero(), false, &eval_seeds, nc);
    out.push_str(&format!(
        "EVAL base rooms={:.1} pen={:.2} diff={} | self rooms={:.1} pen={:.2} diff={}\n",
        ebnv, ebpen, ebdiff, env, epen, ediff
    ));
    for &s in &eval_seeds {
        let (pb, vb, _) = run(s, &self_zero(), false, nc);
        let (pg, vg, _) = run(s, &best, true, nc);
        let nv = vg.iter().filter(|&&v| v > 0).count();
        let top = vg.iter().cloned().max().unwrap_or(0);
        let tot: usize = vg.iter().sum();
        out.push_str(&format!(
            "seed={} changed={} rooms={} top%={:.0} self:l{}k{}b{}s{}ba{}\n",
            s,
            pb != pg || vb != vg,
            nv,
            if tot > 0 {
                top as f64 * 100.0 / tot as f64
            } else {
                0.0
            },
            vg[Room::Living.index()],
            vg[Room::Kitchen.index()],
            vg[Room::Bedroom.index()],
            vg[Room::Study.index()],
            vg[Room::Bath.index()]
        ));
    }
    out.push_str(&format!("SELF ops={:?} w={:?}\n", best.ops, best.w));
    let fb=format!("{{\"mode\":\"self-experience\",\"n_crystals\":{},\"ops\":{:?},\"w\":[{}],\"avg_rooms\":{:.2},\"collapse_pen\":{:.2},\"diff\":{},\"note\":\"evolve by own experience, anti-collapse, no external orders, nexus glue\"}}",
  nc,best.ops,(0..COUNT).map(|i|format!("{:.6}",best.w[i])).collect::<Vec<_>>().join(","),env,epen,ediff);
    let _ = fs::create_dir_all(Path::new("../../runs"));
    let _ = fs::write(
        Path::new("../../runs/trace_self_drive_diverse.json"),
        format!(
            "{{\"ops\":{:?},\"w\":[{}]}}",
            best.ops,
            (0..COUNT)
                .map(|i| format!("{:.6}", best.w[i]))
                .collect::<Vec<_>>()
                .join(",")
        ),
    );
    let _ = fs::write(Path::new("../../runs/trace_evolve_feedback.json"), fb);
    let _ = fs::write(Path::new("../../runs/trace_evolve_diverse.txt"), &out);
    print!("{}", out);
}
