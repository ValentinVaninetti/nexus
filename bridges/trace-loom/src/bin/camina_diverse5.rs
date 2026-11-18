use std::collections::VecDeque;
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
    let mut x = seed ^ 0xB5A5E5A5;
    let mut ops = Vec::new();
    for _ in 0..n_ops {
        ops.push(((rnd(&mut x) * 0.5 + 0.5) * (nc.max(1) as f64)) as usize % nc.max(1));
    }
    let mut w = [0.0; COUNT];
    for i in 0..COUNT {
        w[i] = rnd(&mut x) * 5.0;
    }
    SelfDrive { ops, w }
}
fn self_mut(base: &SelfDrive, seed: u64, nc: usize) -> SelfDrive {
    let mut x = seed ^ 0xD3C3F3C3;
    let mut s = base.clone();
    if !s.ops.is_empty() {
        let i = ((rnd(&mut x) * 0.5 + 0.5) * (s.ops.len() as f64)) as usize % s.ops.len();
        s.ops[i] = ((rnd(&mut x) * 0.5 + 0.5) * (nc.max(1) as f64)) as usize % nc.max(1);
    }
    if rnd(&mut x) > 0.1 && s.ops.len() < 16 {
        s.ops
            .push(((rnd(&mut x) * 0.5 + 0.5) * (nc.max(1) as f64)) as usize % nc.max(1));
    }
    for i in 0..COUNT {
        s.w[i] = (s.w[i] + rnd(&mut x) * 1.2).clamp(-9.0, 9.0);
    }
    s
}
fn drive(
    s: &SelfDrive,
    room: Room,
    minute: u64,
    asked_count: &[f64; COUNT],
    last_visit: &[u64; COUNT],
    visit_ct: &[usize; COUNT],
    recent: &VecDeque<usize>,
    step: usize,
    nc: usize,
    total_steps: usize,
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
    let novelty = ((minute.saturating_sub(last_visit[room.index()])) as f64 / 200.0).min(8.0);
    let recent_pen = recent.iter().filter(|&&r| r == room.index()).count() as f64 * 0.8;
    let total_v: usize = visit_ct.iter().sum::<usize>().max(1);
    let overvisit = (visit_ct[room.index()] as f64 / total_v as f64) * (COUNT as f64) - 0.8;
    let over_pen = if overvisit > 0.0 {
        overvisit * 1.5
    } else {
        0.0
    };
    (s.w[room.index()] + reg_match * 0.3 + ac * 0.04 + novelty * 1.0 - recent_pen - over_pen)
        * (hit as f64)
        * 0.055
}
fn run(seed: u64, s: &SelfDrive, use_self: bool, nc: usize) -> ([usize; COUNT], usize) {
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
    let mut recent: VecDeque<usize> = VecDeque::with_capacity(14);
    let mut switches = 0usize;
    let mut last_here = here.index();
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
                score += drive(
                    s,
                    cand,
                    world.minute,
                    &asked_count,
                    &last_visit,
                    &visits,
                    &recent,
                    step,
                    nc,
                    STEPS,
                );
            }
            if score > best_score {
                best_score = score;
                best_room = cand;
            }
        }
        if best_room != here {
            if recent.len() >= 12 {
                recent.pop_front();
            }
            recent.push_back(best_room.index());
            if best_room.index() != last_here {
                switches += 1;
                last_here = best_room.index();
            }
            here = best_room;
        }
    }
    (visits, switches)
}
fn score_run(visits: &[usize; COUNT], switches: usize) -> (f64, f64, usize) {
    let total: usize = visits.iter().sum();
    if total == 0 {
        return (0.0, 999.0, 0);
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
    let pen = if frac > 0.40 {
        (frac - 0.40) * 250.0
    } else if nv < 6 {
        (6 - nv) as f64 * 80.0
    } else {
        0.0
    };
    let div = ent / (COUNT as f64).ln().max(1.0) * 18.0
        + (nv as f64) * 7.0
        + (switches as f64 / (STEPS as f64 / 6.0)).min(10.0);
    (div, pen, nv)
}
fn fitness(s: &SelfDrive, use_self: bool, seeds: &[u64], nc: usize) -> (f64, f64, f64) {
    let mut tdiv = 0.0;
    let mut tpen = 0.0;
    let mut tnv = 0.0;
    for &seed in seeds {
        let (vg, sw) = run(seed, s, use_self, nc);
        let (d, p, nv) = score_run(&vg, sw);
        tdiv += d;
        tpen += p;
        tnv += nv as f64;
    }
    let n = seeds.len() as f64;
    (tdiv / n, tpen / n, tnv / n)
}
fn fit_score(div: f64, pen: f64) -> f64 {
    div * 8.0 - pen * 18.0
}
fn main() {
    let nc = 73usize;
    let seeds = [1u64, 42, 123];
    let eval_seeds = [1u64, 7, 21, 42, 69, 123, 256, 777, 1024, 1337, 2024, 4096];
    let mut out = String::new();
    out.push_str(&format!(
        "=== DIVERSE5: crystals={} strong anti-collapse+cycle ===\n",
        nc
    ));
    let (bd, bpen, bnv) = fitness(&self_zero(), false, &seeds, nc);
    out.push_str(&format!(
        "BASE div={:.2} pen={:.2} rooms={:.1}\n",
        bd, bpen, bnv
    ));
    let mut best = self_zero();
    let mut best_fit = fit_score(bd, bpen);
    for gen in 0..10usize {
        for i in 0..18usize {
            let cand = if gen == 0 && i < 8 {
                self_rand(15000 + gen as u64 * 100 + i as u64, 10, nc)
            } else {
                self_mut(&best, 16000 + gen as u64 * 100 + i as u64 * 17, nc)
            };
            let (div, pen, _) = fitness(&cand, true, &seeds, nc);
            let fs = fit_score(div, pen);
            if fs > best_fit {
                best_fit = fs;
                best = cand;
            }
        }
        let (div, pen, nv) = fitness(&best, true, &seeds, nc);
        out.push_str(&format!(
            "gen {} div={:.2} pen={:.2} rooms={:.1} fit={:.1}\n",
            gen,
            div,
            pen,
            nv,
            fit_score(div, pen)
        ));
    }
    let (ed, epen, env) = fitness(&best, true, &eval_seeds, nc);
    out.push_str(&format!(
        "EVAL rooms={:.1} div={:.2} pen={:.2}\n",
        env, ed, epen
    ));
    let mut stable = 0usize;
    for &s in &eval_seeds {
        let (vg, sw) = run(s, &best, true, nc);
        let nv = vg.iter().filter(|&&v| v > 0).count();
        let top = vg.iter().cloned().max().unwrap_or(0);
        let tot: usize = vg.iter().sum();
        let topf = if tot > 0 {
            top as f64 * 100.0 / tot as f64
        } else {
            0.0
        };
        if nv >= 6 && topf <= 55.0 {
            stable += 1;
        }
        out.push_str(&format!("seed={} rooms={} top%={:.0} sw={} Hall{} Liv{} Kit{} Work{} Bed{} Bath{} Pan{} Stu{} Cor{} Att{} Cel{} Por{} Shed{}\n", s, nv, topf, sw,
   vg[Room::Hall.index()],vg[Room::Living.index()],vg[Room::Kitchen.index()],vg[Room::Workroom.index()],vg[Room::Bedroom.index()],vg[Room::Bath.index()],vg[Room::Pantry.index()],vg[Room::Study.index()],vg[Room::Corridor.index()],vg[Room::Attic.index()],vg[Room::Cellar.index()],vg[Room::Porch.index()],vg[Room::Shed.index()]));
    }
    out.push_str(&format!(
        "STABLE(>=6 rooms, top<=55%)={}/{}\n",
        stable,
        eval_seeds.len()
    ));
    out.push_str(&format!("SELF ops={:?}\n", best.ops));

    let fb=format!("{{\"mode\":\"self-experience-diverse\",\"n_crystals\":{},\"ops\":{:?},\"w\":[{}],\"avg_rooms\":{:.2},\"collapse_pen\":{:.2},\"stable_diverse\":\"{}/{}\",\"fitness_goal\":\"own_experience_diversity\",\"note\":\"evolved by own experience; feed as external signal to trace EAS without modifying trace code\"}}",
  nc,best.ops,(0..COUNT).map(|i|format!("{:.6}",best.w[i])).collect::<Vec<_>>().join(","),env,epen,stable,eval_seeds.len());

    let mut mem_fb = String::from("{\"experience_evolved\":true,\"avg_rooms\":");
    mem_fb.push_str(&format!("{:.2}", env));
    mem_fb.push_str(",\"collapse_pen\":");
    mem_fb.push_str(&format!("{:.2}", epen));
    mem_fb.push_str(",\"stable\":\"");
    mem_fb.push_str(&format!("{}/{}", stable, eval_seeds.len()));
    mem_fb.push_str("\"}");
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
    let _ = fs::write(Path::new("../../runs/trace_evolve_feedback.json"), &fb);
    let _ = fs::write(
        Path::new("../../runs/trace_experience_memory.json"),
        &mem_fb,
    );
    let _ = fs::write(Path::new("../../runs/trace_evolve_diverse.txt"), &out);
    print!("{}", out);
}
