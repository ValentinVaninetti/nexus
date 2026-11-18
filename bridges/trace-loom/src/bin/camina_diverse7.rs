use std::collections::VecDeque;
use std::fs;
use std::path::Path;
use telar::house::{Room, COUNT, ROOMS};
use telar::probe::{self, Probe};
use telar::world::World;
const NEIGHBOURS: usize = 8;
const HORIZON: u64 = 500;
const PARTS: usize = 6;
const STEPS: usize = 2000;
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
fn asked_about(_m: u64, key: u64) -> Room {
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
struct SD {
    ops: Vec<usize>,
    w: [f64; COUNT],
    stepw: [f64; COUNT],
}
fn sd0() -> SD {
    SD {
        ops: vec![],
        w: [0.0; COUNT],
        stepw: [0.0; COUNT],
    }
}
fn sdr(seed: u64, nc: usize) -> SD {
    let mut x = seed ^ 0xB5A5;
    let mut ops = Vec::new();
    for _ in 0..10 {
        ops.push(((rnd(&mut x) * 0.5 + 0.5) * (nc.max(1) as f64)) as usize % nc.max(1));
    }
    let mut w = [0.0; COUNT];
    let mut sw = [0.0; COUNT];
    for i in 0..COUNT {
        w[i] = rnd(&mut x) * 6.0;
        sw[i] = rnd(&mut x) * 2.0;
    }
    SD { ops, w, stepw: sw }
}
fn sdm(b: &SD, seed: u64, nc: usize) -> SD {
    let mut x = seed ^ 0xD3C3;
    let mut s = b.clone();
    if !s.ops.is_empty() {
        let i = ((rnd(&mut x) * 0.5 + 0.5) * (s.ops.len() as f64)) as usize % s.ops.len();
        s.ops[i] = ((rnd(&mut x) * 0.5 + 0.5) * (nc.max(1) as f64)) as usize % nc.max(1);
    }
    if rnd(&mut x) > 0.2 && s.ops.len() < 14 {
        s.ops
            .push(((rnd(&mut x) * 0.5 + 0.5) * (nc.max(1) as f64)) as usize % nc.max(1));
    }
    for i in 0..COUNT {
        s.w[i] = (s.w[i] + rnd(&mut x) * 1.5).clamp(-12.0, 12.0);
        s.stepw[i] = (s.stepw[i] + rnd(&mut x) * 0.8).clamp(-4.0, 4.0);
    }
    s
}

fn drive(
    s: &SD,
    room: Room,
    minute: u64,
    last_visit: &[u64; COUNT],
    visit_ct: &[usize; COUNT],
    recent: &VecDeque<usize>,
    step: usize,
    nc: usize,
) -> f64 {
    if s.ops.is_empty() {
        return 0.0;
    }
    let mut hit = 0.0;
    for &op in &s.ops {
        let sig = (step as u64)
            .wrapping_add((room.index() as u64).wrapping_mul(1315423911))
            .wrapping_add((op as u64).wrapping_mul(1000000009))
            .wrapping_add((minute / 60).wrapping_mul(2654435761));
        if nc > 0 && (sig as usize) % nc == (op % nc) {
            hit += 1.0;
        }
    }
    if hit <= 0.0 {
        return 0.0;
    }
    let novelty = ((minute.saturating_sub(last_visit[room.index()])) as f64 / 120.0).min(15.0);
    let recent_pen = recent.iter().filter(|&&r| r == room.index()).count() as f64 * 1.5;
    let total_v: usize = visit_ct.iter().sum::<usize>().max(1);
    let share = visit_ct[room.index()] as f64 / total_v as f64;
    let over_pen = if share > (1.0 / COUNT as f64) * 1.3 {
        (share * COUNT as f64 - 1.3) * 4.0
    } else {
        0.0
    };
    let mut cycle_pen = 0.0;
    let n = recent.len();
    if n >= 2 && recent[n - 1] != room.index() && recent[n - 2] == room.index() {
        cycle_pen += 3.0;
    }
    let phase = ((step as f64) * 0.017 + room.index() as f64 * 0.9).sin() * s.stepw[room.index()];
    (s.w[room.index()] + novelty * 1.6 + phase - recent_pen - over_pen - cycle_pen) * hit * 0.08
}
fn run(seed: u64, s: &SD, use_self: bool, nc: usize) -> ([usize; COUNT], [u32; COUNT * COUNT]) {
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
    let mut recent: VecDeque<usize> = VecDeque::with_capacity(16);
    let mut trans = [0u32; COUNT * COUNT];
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
        let mut br = here;
        let mut bs = -1e18;
        let rotting = |r: Room| (world.minute - notes[r.index()].map_or(0, |n| n.when)) as f64;
        for &cand in ROOMS.iter() {
            if cand == here {
                continue;
            }
            let c = cand.index();
            let mut sc = -rotting(cand) * 0.001;
            sc += (asked_when[c][part_of_day(world.minute)] / (asked_count[c] + 1.0)) * 0.1;
            sc -= (regime(world.minute) - (c as f64 / COUNT as f64)).abs() * 0.05;
            if let Some(p) = &probe {
                if let Some(note) = notes[c] {
                    if world.minute - note.when <= HORIZON {
                        let pt = view(world.minute, seen.daylight, seen.outside, note, cand);
                        sc += p.guess(&pt) * 0.01;
                    }
                }
            }
            if use_self {
                sc += drive(
                    s,
                    cand,
                    world.minute,
                    &last_visit,
                    &visits,
                    &recent,
                    step,
                    nc,
                );
            }
            if sc > bs {
                bs = sc;
                br = cand;
            }
        }
        if br != here {
            trans[here.index() * COUNT + br.index()] += 1;
            if recent.len() >= 14 {
                recent.pop_front();
            }
            recent.push_back(br.index());
            here = br;
        }
    }
    (visits, trans)
}
fn score(vis: &[usize; COUNT], tr: &[u32; COUNT * COUNT]) -> (f64, f64, usize, f64) {
    let total: usize = vis.iter().sum();
    if total == 0 {
        return (0.0, 999.0, 0, 0.0);
    }
    let mut ent = 0.0;
    let mut nv = 0usize;
    let mx = *vis.iter().max().unwrap_or(&0) as f64;
    for &v in vis {
        if v > 0 {
            nv += 1;
            let p = v as f64 / total as f64;
            ent -= p * p.ln();
        }
    }
    let frac = mx / total as f64;
    let ttot: u32 = tr.iter().sum();
    let mut tent = 0.0;
    let mut tnz = 0usize;
    for &v in tr {
        if v > 0 {
            tnz += 1;
            let p = v as f64 / ttot.max(1) as f64;
            tent -= p * p.ln();
        }
    }
    let pen = if frac > 0.22 {
        (frac - 0.22) * 500.0
    } else if nv < 8 {
        (8 - nv) as f64 * 150.0
    } else {
        0.0
    };
    let div = ent / (COUNT as f64).ln().max(1.0) * 25.0
        + (nv as f64) * 10.0
        + tent * 6.0
        + (tnz as f64) * 0.4;
    (div, pen, nv, frac)
}
fn fitness(s: &SD, seeds: &[u64], nc: usize) -> (f64, f64, f64, f64) {
    let mut d = 0.0;
    let mut p = 0.0;
    let mut nv = 0.0;
    let mut t = 0.0;
    for &sd in seeds {
        let (v, tr) = run(sd, s, true, nc);
        let (a, b, n, f) = score(&v, &tr);
        d += a;
        p += b;
        nv += n as f64;
        t += f;
    }
    let n = seeds.len() as f64;
    (d / n, p / n, nv / n, t / n)
}
fn fsc(div: f64, pen: f64) -> f64 {
    div * 10.0 - pen * 25.0
}
fn main() {
    let nc = 73usize;
    let seeds = [1u64, 42, 123];
    let evals = [1u64, 7, 21, 42, 69, 123, 256, 777, 1024, 1337, 2024, 4096];
    let mut out = String::new();
    out.push_str("=== DIVERSE7: phase+anti-ciclo+trans-entropy (romper ciclo) ===\n");
    let mut best = sd0();
    let (bd, bp, bnv, bt) = {
        let (v, tr) = run(1, &best, false, nc);
        let (a, b, n, f) = score(&v, &tr);
        (a, b, n, f)
    };
    out.push_str(&format!(
        "BASE div={:.1} pen={:.1} rooms={} top={:.0}%\n",
        bd,
        bp,
        bnv,
        bt * 100.0
    ));
    let mut bf = fsc(bd, bp);
    for g in 0..10usize {
        for i in 0..16usize {
            let c = if g == 0 && i < 8 {
                sdr(21000 + g as u64 * 100 + i as u64, nc)
            } else {
                sdm(&best, 22000 + g as u64 * 100 + i as u64 * 17, nc)
            };
            let (d, p, _, _) = fitness(&c, &seeds, nc);
            let fs = fsc(d, p);
            if fs > bf {
                bf = fs;
                best = c;
            }
        }
        let (d, p, nv, top) = fitness(&best, &seeds, nc);
        out.push_str(&format!(
            "gen {} rooms={:.1} top={:.0}% div={:.1} pen={:.1} fit={:.1}\n",
            g,
            nv,
            top * 100.0,
            d,
            p,
            fsc(d, p)
        ));
    }
    let (ed, ep, env, etop) = fitness(&best, &evals, nc);
    out.push_str(&format!(
        "EVAL rooms={:.1} top={:.0}% div={:.1} pen={:.1}\n",
        env,
        etop * 100.0,
        ed,
        ep
    ));
    let mut stable = 0usize;
    let mut uniq = std::collections::HashSet::new();
    for &sd in &evals {
        let (v, _) = run(sd, &best, true, nc);
        let sig = v.iter().enumerate().fold(0u64, |a, (i, x)| {
            a.wrapping_add((*x as u64).wrapping_mul((i as u64 + 3) * 7919))
        });
        uniq.insert(sig);
        let nv = v.iter().filter(|&&x| x > 0).count();
        let mx = v.iter().cloned().max().unwrap_or(0);
        let tot: usize = v.iter().sum();
        let topf = if tot > 0 {
            mx as f64 * 100.0 / tot as f64
        } else {
            0.0
        };
        if nv >= 8 && topf <= 35.0 {
            stable += 1;
        }
        out.push_str(&format!("seed={} rooms={} top%={:.0} Hall{} Liv{} Kit{} Work{} Bed{} Bath{} Pan{} Stu{} Cor{} Att{} Cel{} Por{} Shed{}\n", sd,nv,topf, v[0],v[1],v[2],v[3],v[4],v[5],v[6],v[7],v[8],v[9],v[10],v[11],v[12]));
    }
    out.push_str(&format!(
        "STABLE(>=8 top<=35%)={}/{} uniq_dist={} \n",
        stable,
        evals.len(),
        uniq.len()
    ));
    let fb=format!("{{\"mode\":\"self-experience-diverse7\",\"n_crystals\":{},\"ops\":{:?},\"w\":[{}],\"stepw\":[{}],\"avg_rooms\":{:.2},\"avg_top\":{:.3},\"pen\":{:.2},\"stable\":\"{}/{}\",\"uniq\":{},\"note\":\"phase+anti-cycle+trans-entropy, nexus glue, trace/loom untouched\"}}",
  nc,best.ops,(0..COUNT).map(|i|format!("{:.6}",best.w[i])).collect::<Vec<_>>().join(","),(0..COUNT).map(|i|format!("{:.6}",best.stepw[i])).collect::<Vec<_>>().join(","),env,etop,ep,stable,evals.len(),uniq.len());
    let _ = fs::create_dir_all(Path::new("../../runs"));
    let _ = fs::write(
        Path::new("../../runs/trace_self_drive_diverse.json"),
        format!(
            "{{\"ops\":{:?},\"w\":[{}],\"stepw\":[{}]}}",
            best.ops,
            (0..COUNT)
                .map(|i| format!("{:.6}", best.w[i]))
                .collect::<Vec<_>>()
                .join(","),
            (0..COUNT)
                .map(|i| format!("{:.6}", best.stepw[i]))
                .collect::<Vec<_>>()
                .join(",")
        ),
    );
    let _ = fs::write(Path::new("../../runs/trace_evolve_feedback.json"), &fb);
    let _=fs::write(Path::new("../../runs/trace_experience_memory.json"),format!("{{\"experience_evolved\":true,\"avg_rooms\":{:.2},\"avg_top\":{:.3},\"pen\":{:.2},\"stable\":\"{}/{}\",\"uniq\":{}}}",env,etop,ep,stable,evals.len(),uniq.len()));
    let _ = fs::write(Path::new("../../runs/trace_evolve_diverse.txt"), &out);
    print!("{}", out);
}
